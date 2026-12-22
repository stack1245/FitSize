mod commands;
mod context_menu;
mod core;
mod models;
#[cfg(test)]
mod smoke;
mod tray;
mod updates;
use commands::*;
use tauri::{Emitter, Manager};
fn cli(args: Vec<String>, cwd: &std::path::Path) -> Option<serde_json::Value> {
    if args.len() < 4 || args[1] != "--preset" {
        return None;
    }
    let paths: Vec<_> = args[3..].iter().map(|s| cwd.join(s)).collect();
    Some(serde_json::json!({"preset":args[2],"paths":paths}))
}
pub fn run() {
    let state = State::default();
    if let Ok(mut q) = state.cli.lock() {
        *q = Some(
            cli(
                std::env::args().collect(),
                &std::env::current_dir().unwrap_or_default(),
            )
            .into_iter()
            .collect(),
        );
    }
    tauri::Builder::default()
        .manage(state)
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            tray::show(app);
            if let Some(data) = cli(args, std::path::Path::new(&cwd)) {
                if let Ok(mut pending) = app.state::<State>().cli.lock() {
                    if let Some(q) = pending.as_mut() {
                        q.push(data);
                        return;
                    }
                }
                let _ = app.emit("cli:files", data);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(tray::setup)
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                shutdown(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            updates::check_update,
            updates::install_update,
            detect_engines,
            inspect_files,
            start_jobs,
            cancel_job,
            merge_pdfs,
            reveal_in_explorer,
            copy_file_to_clipboard,
            get_settings,
            save_settings,
            set_context_menu_enabled,
            take_cli
        ])
        .run(tauri::generate_context!())
        .expect("FitSize 시작 실패");
}
