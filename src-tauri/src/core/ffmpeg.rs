use crate::models::AppSettings;
use std::{
    env,
    path::{Path, PathBuf},
};

#[cfg(any(target_os = "macos", test))]
const HOMEBREW: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];

fn find(dir: &Path, name: &str, windows: bool) -> Option<PathBuf> {
    let names: &[&str] = if windows && name == "gs" {
        &["gswin64c", "gswin32c", "gs"]
    } else {
        &[name]
    };
    names
        .iter()
        .map(|n| {
            dir.join(if windows {
                format!("{n}.exe")
            } else {
                n.to_string()
            })
        })
        .find(|p| p.is_file())
}

#[cfg(any(windows, test))]
fn program_files(root: &Path, name: &str) -> Option<PathBuf> {
    let (base, prefix) = match name {
        "ffmpeg" | "ffprobe" => (root.to_owned(), "ffmpeg"),
        "gs" => (root.join("gs"), "gs"),
        "qpdf" => (root.to_owned(), "qpdf"),
        _ => return None,
    };
    let mut folders: Vec<_> = base
        .read_dir()
        .ok()?
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(prefix)
        })
        .map(|e| e.path())
        .collect();
    folders.sort();
    folders
        .into_iter()
        .rev()
        .find_map(|dir| find(&dir.join("bin"), name, true).or_else(|| find(&dir, name, true)))
}

pub fn engine(name: &str, settings: &AppSettings) -> Option<PathBuf> {
    if matches!(name, "ffmpeg" | "ffprobe") {
        if let Some(path) = settings
            .ffmpeg_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(Path::new)
        {
            let dir = if path.is_file() {
                if name == "ffmpeg" {
                    return Some(path.to_owned());
                }
                path.parent()?
            } else {
                path
            };
            if let Some(found) = find(dir, name, cfg!(windows)) {
                return Some(found);
            }
        }
    }
    if let Some(found) = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .find_map(|dir| find(&dir, name, cfg!(windows)))
    {
        return Some(found);
    }
    #[cfg(target_os = "macos")]
    return HOMEBREW
        .into_iter()
        .find_map(|dir| find(Path::new(dir), name, false));
    #[cfg(windows)]
    return ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .find_map(|root| program_files(&root, name));
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn configured_file_and_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let ffmpeg = dir.join(format!("ffmpeg{}", env::consts::EXE_SUFFIX));
        let probe = dir.join(format!("ffprobe{}", env::consts::EXE_SUFFIX));
        fs::write(&ffmpeg, []).unwrap();
        fs::write(&probe, []).unwrap();
        for path in [dir, ffmpeg.as_path()] {
            let settings = AppSettings {
                ffmpeg_path: Some(path.to_string_lossy().into_owned()),
                ..Default::default()
            };
            assert_eq!(
                engine("ffmpeg", &settings).as_deref(),
                Some(ffmpeg.as_path())
            );
            assert_eq!(
                engine("ffprobe", &settings).as_deref(),
                Some(probe.as_path())
            );
        }
    }

    #[test]
    fn windows_installations() {
        for arch in ["arm64", "x64"] {
            let tmp = tempfile::tempdir().unwrap();
            for (name, folder, exe) in [
                ("ffmpeg", "FFmpeg", "ffmpeg"),
                ("ffprobe", "FFmpeg", "ffprobe"),
                ("gs", "gs/gs10", "gswin64c"),
                ("qpdf", "QPDF 12", "qpdf"),
            ] {
                let dir = tmp.path().join(format!("{folder}-{arch}/bin"));
                fs::create_dir_all(&dir).unwrap();
                let file = dir.join(format!("{exe}.exe"));
                fs::write(&file, []).unwrap();
                assert_eq!(program_files(tmp.path(), name), Some(file));
            }
        }
    }

    #[test]
    fn homebrew_paths() {
        assert_eq!(HOMEBREW, ["/opt/homebrew/bin", "/usr/local/bin"]);
    }
}
