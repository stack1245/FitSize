use crate::{context_menu, core, models::*};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
};
use tauri::{AppHandle, Emitter, Manager};
#[derive(Default)]
pub struct State {
    pub cli: Mutex<Option<Vec<Value>>>,
    jobs: Mutex<HashMap<String, Arc<AtomicBool>>>,
    serial: Mutex<()>,
    settings: Mutex<()>,
}
fn lock<T>(m: &Mutex<T>) -> Res<std::sync::MutexGuard<'_, T>> {
    m.lock()
        .map_err(|_| Failure::new("state", "작업 상태 오류"))
}
fn config(app: &AppHandle) -> Res<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|e| Failure::new("config", e.to_string()))?
        .join("settings.json"))
}
#[tauri::command]
pub fn get_settings(app: AppHandle) -> Res<AppSettings> {
    let p = config(&app)?;
    let mut settings: AppSettings = match fs::read(p) {
        Ok(data) => serde_json::from_slice(&data)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => AppSettings::default(),
        Err(e) => return Err(e.into()),
    };
    settings.context_menu = context_menu::enabled()?;
    Ok(settings)
}
#[tauri::command]
pub fn save_settings(app: AppHandle, settings: AppSettings) -> Res<()> {
    let state = app.state::<State>();
    let _guard = lock(&state.settings)?;
    let old = get_settings(app.clone())?;
    let path = config(&app)?;
    let dir = path
        .parent()
        .ok_or_else(|| Failure::new("config", "경로 오류"))?;
    fs::create_dir_all(dir)?;
    let file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(file.as_file(), &settings)?;
    let changed = old.context_menu != settings.context_menu;
    if changed {
        context_menu::set(settings.context_menu)?
    }
    if let Err(e) = file.persist(path) {
        if changed {
            let _ = context_menu::set(old.context_menu);
        }
        return Err(e.error.into());
    }
    Ok(())
}
#[tauri::command]
pub fn set_context_menu_enabled(app: AppHandle, enabled: bool) -> Res<()> {
    let mut s = get_settings(app.clone())?;
    s.context_menu = enabled;
    save_settings(app, s)
}
#[tauri::command]
pub fn detect_engines(app: AppHandle) -> Res<EngineStatus> {
    let s = get_settings(app)?;
    let has = |n| engine(n, &s).is_some();
    Ok(EngineStatus {
        ffmpeg: has("ffmpeg"),
        ffprobe: has("ffprobe"),
        qpdf: has("qpdf"),
        gs: has("gs"),
    })
}
async fn background<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| Failure::new("worker", e.to_string()))?
}
#[tauri::command]
pub async fn inspect_files(app: AppHandle, paths: Vec<String>) -> Res<Vec<FileProbe>> {
    let s = get_settings(app)?;
    background(move || {
        Ok(paths
            .into_iter()
            .map(|path| {
                let p = Path::new(&path);
                let mut file = FileProbe {
                    path: path.clone(),
                    kind: core::kind(p).into(),
                    ..Default::default()
                };
                match fs::metadata(p) {
                    Ok(m) if m.is_file() => file.bytes = m.len(),
                    _ => {
                        file.warning = Some("파일을 읽을 수 없습니다.".into());
                        file.kind = "unknown".into();
                        return file;
                    }
                }
                if file.kind == "video" {
                    if let Err(e) = core::video::probe(p, &s, &mut file) {
                        file.warning = Some(e.message)
                    }
                }
                if file.kind == "image" {
                    if let Ok((w, h)) = image::image_dimensions(p) {
                        file.width = Some(w);
                        file.height = Some(h)
                    }
                }
                file
            })
            .collect())
    })
    .await
}
#[tauri::command]
pub fn cancel_job(app: AppHandle, job_id: String) -> Res<()> {
    if let Some(token) = lock(&app.state::<State>().jobs)?.get(&job_id) {
        token.store(true, Ordering::Release)
    }
    Ok(())
}
#[tauri::command]
pub fn start_jobs(app: AppHandle, requests: Vec<JobRequest>) -> Res<Vec<String>> {
    let work = crate::updates::Work::begin()?;
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let settings = get_settings(app.clone())?;
    let mut jobs = Vec::new();
    let mut ids = Vec::new();
    for r in requests {
        let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        lock(&app.state::<State>().jobs)?.insert(id.clone(), cancel.clone());
        ids.push(id.clone());
        jobs.push((id, cancel, r));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<State>();
        let _work = work;
        for (id, cancel, r) in jobs {
            let task = Task {
                settings: settings.clone(),
                cancel,
                ui: Some((app.clone(), id.clone())),
            };
            let result = lock(&state.serial).and_then(|_guard| core::execute(&task, &r));
            if let Ok(mut map) = state.jobs.lock() {
                map.remove(&id);
            }
            match result {
                Ok(o) => {
                    task.progress(100., "done", "완료");
                    let copy_error = if settings.auto_copy {
                        copy_file_to_clipboard(o.output.to_string_lossy().into()).err()
                    } else {
                        None
                    };
                    let _=app.emit("job:completed",json!({"job_id":id,"input_path":r.path,"output_path":o.output,"input_bytes":o.before,"output_bytes":o.after,"retried":o.retried,"copy_error":copy_error}));
                }
                Err(e) => {
                    let _=app.emit("job:failed",json!({"job_id":id,"input_path":r.path,"error_code":e.code,"message":e.message}));
                }
            }
        }
    });
    Ok(ids)
}
#[tauri::command]
pub async fn merge_pdfs(
    app: AppHandle,
    paths: Vec<String>,
    output_dir: Option<String>,
    target_bytes: Option<u64>,
) -> Res<String> {
    let settings = get_settings(app)?;
    let work = crate::updates::Work::begin()?;
    background(move || {
        let _work = work;
        let task = Task {
            settings,
            cancel: Default::default(),
            ui: None,
        };
        Ok(core::execute(
            &task,
            &JobRequest {
                preset: "pdf_merge".into(),
                paths,
                output_dir,
                target_bytes,
                ..Default::default()
            },
        )?
        .output
        .to_string_lossy()
        .into())
    })
    .await
}
#[tauri::command]
pub fn copy_file_to_clipboard(path: String) -> Res<()> {
    let p = std::path::absolute(path)?;
    fs::metadata(&p)?;
    arboard::Clipboard::new()
        .and_then(|mut c| c.set().file_list(&[p]))
        .map_err(|e| Failure::new("clipboard", e.to_string()))
}
#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Res<()> {
    let p = std::path::absolute(path)?;
    fs::metadata(&p)?;
    #[cfg(target_os = "windows")]
    Command::new("explorer.exe")
        .arg(format!("/select,{}", p.display()))
        .spawn()?;
    #[cfg(target_os = "macos")]
    Command::new("/usr/bin/open").arg("-R").arg(&p).spawn()?;
    #[cfg(target_os = "linux")]
    Command::new("xdg-open")
        .arg(p.parent().unwrap_or(&p))
        .spawn()?;
    Ok(())
}
#[tauri::command]
pub fn take_cli(app: AppHandle) -> Res<Option<Value>> {
    Ok(lock(&app.state::<State>().cli)?.take().map(Value::Array))
}

pub fn shutdown(app: &AppHandle) {
    let state = app.state::<State>();
    if let Ok(map) = state.jobs.lock() {
        for token in map.values() {
            token.store(true, Ordering::Release);
        }
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        while handle
            .state::<State>()
            .jobs
            .lock()
            .is_ok_and(|m| !m.is_empty())
        {
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        handle.exit(0);
    });
}
