pub use crate::core::ffmpeg::engine;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};
use tauri::Emitter;
#[derive(Debug, Serialize, Clone)]
pub struct Failure {
    pub code: String,
    pub message: String,
}
impl Failure {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Self::new("io", e.to_string())
    }
}
impl From<serde_json::Error> for Failure {
    fn from(e: serde_json::Error) -> Self {
        Self::new("json", e.to_string())
    }
}
pub type Res<T> = Result<T, Failure>;
#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AppSettings {
    pub output_dir: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub auto_copy: bool,
    pub context_menu: bool,
}
#[derive(Serialize)]
pub struct EngineStatus {
    pub ffmpeg: bool,
    pub ffprobe: bool,
    pub qpdf: bool,
    pub gs: bool,
}
#[derive(Default, Serialize)]
pub struct FileProbe {
    pub path: String,
    pub bytes: u64,
    pub kind: String,
    pub duration_sec: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub warning: Option<String>,
    pub audio_bps: Option<u64>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct JobRequest {
    pub path: String,
    pub preset: String,
    pub target_bytes: Option<u64>,
    pub format: Option<String>,
    pub force: bool,
    pub paths: Vec<String>,
    pub output_dir: Option<String>,
}
pub struct Task {
    pub settings: AppSettings,
    pub cancel: Arc<AtomicBool>,
    pub ui: Option<(tauri::AppHandle, String)>,
}
impl Task {
    pub fn check(&self) -> Res<()> {
        if self.cancel.load(Ordering::Acquire) {
            Err(Failure::new("cancelled", "작업을 취소했습니다."))
        } else {
            Ok(())
        }
    }
    pub fn progress(&self, pct: f64, stage: &str, msg: &str) {
        if let Some((app, id)) = &self.ui {
            let _=app.emit("job:progress",serde_json::json!({"job_id":id,"progress_pct":pct.clamp(0.,100.),"stage":stage,"message":msg}));
        }
    }
    pub fn run(&self, cmd: &mut Command, mut line: impl FnMut(&str)) -> Res<String> {
        self.check()?;
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| Failure::new("pipe", "stdout"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| Failure::new("pipe", "stderr"))?;
        let (tx, rx) = std::sync::mpsc::channel();
        let reader = thread::spawn(move || {
            for bytes in BufReader::new(stdout).split(b'\n') {
                let Ok(b) = bytes else { break };
                if tx.send(String::from_utf8_lossy(&b).into_owned()).is_err() {
                    break;
                }
            }
        });
        let err = thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = BufReader::new(stderr).read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        });
        let mut output = String::new();
        let mut record = |s: String| {
            line(s.trim_end());
            output.push_str(&s);
            output.push('\n');
        };
        let status = loop {
            if self.check().is_err() {
                let _ = child.kill();
                break child.wait();
            }
            for s in rx.try_iter() {
                record(s)
            }
            match child.try_wait() {
                Ok(Some(s)) => break Ok(s),
                Ok(None) => thread::sleep(Duration::from_millis(30)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(e);
                }
            }
        };
        let _ = reader.join();
        for s in rx {
            record(s)
        }
        let errors = err.join().unwrap_or_default();
        self.check()?;
        let status = status?;
        if !status.success() {
            return Err(Failure::new(
                "engine",
                format!("{status} {errors} {output}")
                    .chars()
                    .take(1800)
                    .collect::<String>(),
            ));
        }
        Ok(output)
    }
}
