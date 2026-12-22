pub mod ffmpeg;
mod image;
mod path_util;
mod pdf;
pub mod video;
use crate::models::*;
use std::{
    fs,
    path::{Path, PathBuf},
};
fn ext(p: &Path) -> String {
    p.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
pub fn kind(p: &Path) -> &'static str {
    match ext(p).as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "heic" | "heif" => "image",
        "mp4" | "webm" | "mov" | "avi" | "mkv" | "m4v" | "wmv" | "flv" | "mpeg" | "mpg" | "ts"
        | "m2ts" => "video",
        "pdf" => "pdf",
        _ => "unknown",
    }
}
pub struct Outcome {
    pub output: PathBuf,
    pub before: u64,
    pub after: u64,
    pub retried: bool,
}
pub fn execute(task: &Task, r: &JobRequest) -> Res<Outcome> {
    task.check()?;
    let invalid = || Failure::new("invalid", "파일 형식과 프리셋 또는 목표 용량을 확인하세요.");
    let merge = r.preset == "pdf_merge";
    let paths = if merge {
        if r.paths.len() < 2 {
            return Err(invalid());
        }
        &r.paths[..]
    } else {
        std::slice::from_ref(&r.path)
    };
    let p = Path::new(&paths[0]);
    let mut before = 0;
    for path in paths {
        let m = fs::metadata(path)?;
        if !m.is_file() || m.len() == 0 || merge && kind(Path::new(path)) != "pdf" {
            return Err(invalid());
        }
        before += m.len();
    }
    let k = kind(p);
    let target = match r.preset.as_str() {
        "discord_10mb" => Some(10_000_000),
        "email_25mb" => Some(25_000_000),
        "web_5mb" => Some(5_000_000),
        "custom_mb" => Some(r.target_bytes.ok_or_else(invalid)?),
        "pdf_compress" | "pdf_merge" if k == "pdf" => r.target_bytes,
        "image_format" if k == "image" => None,
        _ => return Err(invalid()),
    };
    if k == "unknown" || target.is_some_and(|n| !(100_000..=5_000_000_000).contains(&n)) {
        return Err(invalid());
    }
    if !merge && target.is_some_and(|n| before <= n) {
        task.progress(100., "skipped", "이미 목표 이하입니다.");
        return Ok(Outcome {
            output: p.into(),
            before,
            after: before,
            retried: false,
        });
    }
    let extension = match k {
        "pdf" => "pdf",
        "video" => "mp4",
        _ if r.preset == "image_format" => match r.format.as_deref() {
            Some(f @ ("jpg" | "png" | "webp")) => f,
            _ => return Err(invalid()),
        },
        _ => match ext(p).as_str() {
            "webp" => "webp",
            "png" => "png",
            _ => "jpg",
        },
    };
    let dir = r
        .output_dir
        .as_ref()
        .or(task.settings.output_dir.as_ref())
        .map(PathBuf::from)
        .unwrap_or_else(|| p.parent().unwrap_or(Path::new(".")).to_owned());
    fs::create_dir_all(&dir)?;
    let tmp = tempfile::Builder::new()
        .suffix(".fitsize.tmp")
        .tempfile_in(dir)?
        .into_temp_path();
    let retried = match k {
        "video" => video::encode(task, p, &tmp, target.ok_or_else(invalid)?, r.force)?,
        "image" => {
            image::encode(task, p, &tmp, target, extension)?;
            false
        }
        "pdf" => {
            pdf::encode(task, paths, &tmp, target)?;
            false
        }
        _ => return Err(invalid()),
    };
    task.check()?;
    let after = fs::metadata(&tmp)?.len();
    if after == 0 || target.is_some_and(|n| after > n) {
        return Err(Failure::new("size", "목표 용량을 충족하지 못했습니다."));
    }
    let output = path_util::commit(tmp, p, extension)?;
    Ok(Outcome {
        output,
        before,
        after,
        retried,
    })
}
