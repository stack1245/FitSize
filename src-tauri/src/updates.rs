use semver::Version;
use serde_json::{json, Value};
use std::{
    sync::atomic::{AtomicIsize, Ordering},
    time::Duration,
};
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

// Count running batches and PDF merges. -1 reserves the app for an update.
static ACTIVE: AtomicIsize = AtomicIsize::new(0);
pub struct Work(bool);
impl Work {
    pub fn begin() -> Result<Self, crate::models::Failure> {
        ACTIVE
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n >= 0).then_some(n + 1)
            })
            .map_err(|_| crate::models::Failure::new("busy", "업데이트가 진행 중입니다."))?;
        Ok(Self(false))
    }
    fn exclusive() -> Result<Self, String> {
        ACTIVE
            .compare_exchange(0, -1, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "진행 중인 작업을 마친 뒤 다시 시도하세요.".to_string())?;
        Ok(Self(true))
    }
}
impl Drop for Work {
    fn drop(&mut self) {
        ACTIVE.fetch_add(if self.0 { 1 } else { -1 }, Ordering::Release);
    }
}

fn newer(current: &Version, offered: &Version) -> bool {
    offered.pre.is_empty() && offered.cmp_precedence(current).is_gt()
}

fn asset(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("windows", "x86_64") => Some("FitSize-windows-x64-setup.exe"),
        ("windows", "aarch64") => Some("FitSize-windows-arm64-setup.exe"),
        ("macos", "aarch64" | "x86_64") => Some("FitSize-macos-universal.app.tar.gz"),
        _ => None,
    }
}

async fn available(app: &AppHandle) -> Result<Option<Update>, String> {
    let name = asset(std::env::consts::OS, std::env::consts::ARCH).ok_or("unsupported platform")?;
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(20))
        .version_comparator(|current, release| newer(&current, &release.version))
        .build()
        .map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    if let Some(u) = &update {
        let expected = format!(
            "https://github.com/stack1245/FitSize/releases/download/v{}/{name}",
            u.version
        );
        if u.download_url.as_str() != expected || u.signature.trim().is_empty() {
            return Err("unexpected release asset".into());
        }
    }
    Ok(update)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<Value>, String> {
    Ok(available(&app).await?.map(|u| json!({
        "version": u.version,
        "notes": u.body.unwrap_or_default().split("\n##").next().unwrap_or_default().trim().chars().take(320).collect::<String>()
    })))
}

#[tauri::command]
pub async fn install_update(app: AppHandle, version: String) -> Result<(), String> {
    let _guard = Work::exclusive()?;
    let mut update = available(&app)
        .await?
        .filter(|u| u.version == version)
        .ok_or("release changed")?;
    update.timeout = Some(Duration::from_secs(300));
    let mut downloaded = 0_u64;
    let mut last = 0;
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                if downloaded - last >= 64 * 1024 || total == Some(downloaded) {
                    last = downloaded;
                    let _ = app.emit(
                        "update-progress",
                        json!({"downloaded":downloaded, "total":total}),
                    );
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;

    // download() has verified the minisign signature and its trusted version.
    #[cfg(windows)]
    {
        launch_inno(&staging_dir(&app)?, &bytes).map_err(|e| e.to_string())?;
        app.exit(0); // Only the successful Inno [Run] step restarts the app.
    }
    #[cfg(not(windows))]
    {
        update.install(bytes).map_err(|e| e.to_string())?;
        app.request_restart();
    }
    Ok(())
}

#[cfg(windows)]
const INNO_ARGS: [&str; 4] = [
    "/VERYSILENT",
    "/SUPPRESSMSGBOXES",
    "/NORESTART",
    "/FITSIZEUPDATE=1",
];

#[cfg(windows)]
fn staging_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    use tauri::Manager;
    app.path()
        .app_cache_dir()
        .map(|p| p.join("updates"))
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
pub(crate) fn cleanup(app: &AppHandle) {
    let Ok(dir) = staging_dir(app) else { return };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("FitSize-update-")
            && name.ends_with(".exe")
            && entry.file_type().is_ok_and(|t| t.is_file())
        {
            let path = entry.path();
            std::thread::spawn(move || {
                // The installer may still be exiting as [Run] starts the app.
                for _ in 0..10 {
                    if std::fs::remove_file(&path).is_ok() {
                        break;
                    }
                    std::thread::sleep(Duration::from_secs(1));
                }
            });
        }
    }
}

#[cfg(windows)]
fn launch_inno(dir: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    use std::{io::Write, os::windows::fs::OpenOptionsExt, process::Command};
    // No shell, CLI paths or manifest-provided arguments. Lock the exact
    // verified executable against writes and replacement until CreateProcess.
    let mut file = tempfile::Builder::new()
        .prefix("FitSize-update-")
        .suffix(".exe")
        .tempfile_in(dir)?;
    file.write_all(bytes)?;
    file.flush()?;
    let path = file.into_temp_path();
    let _lock = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)?;
    if std::fs::read(&path)? != bytes {
        return Err(std::io::Error::other("installer changed"));
    }
    Command::new(&path).args(INNO_ARGS).spawn()?;
    // Inno needs its source until extraction finishes.
    let _ = path.keep();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tauri_plugin_updater::RemoteRelease;

    const VERSION: &str = env!("CARGO_PKG_VERSION");
    fn config() -> Value {
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap()
    }

    #[test]
    fn config_matches_app_and_trusts_signed_versions_only() {
        let c = config();
        let package: Value = serde_json::from_str(include_str!("../../package.json")).unwrap();
        assert_eq!(package["version"], VERSION);
        assert_eq!(c["version"], VERSION);
        let updater: tauri_plugin_updater::Config =
            serde_json::from_value(c["plugins"]["updater"].clone()).unwrap();
        assert!(updater.require_signed_version);
        assert_eq!(updater.endpoints.len(), 1);
        assert_eq!(
            updater.endpoints[0].as_str(),
            "https://github.com/stack1245/FitSize/releases/latest/download/latest.json"
        );
        assert!(decode(&updater.pubkey).starts_with("untrusted comment: minisign public key:"));
    }

    #[test]
    fn only_newer_stable_versions() {
        let current = Version::parse("1.0.0").unwrap();
        for v in ["0.1.0", "1.0.0", "1.0.0+other", "2.0.0-beta.1"] {
            assert!(!newer(&current, &Version::parse(v).unwrap()));
        }
        assert!(newer(&current, &Version::parse("1.0.1").unwrap()));
    }

    fn validate(json: &[u8]) -> RemoteRelease {
        let remote: RemoteRelease = serde_json::from_slice(json).unwrap();
        assert_eq!(remote.version.to_string(), VERSION);
        assert!(remote.pub_date.is_some());
        assert!(!remote.notes.as_deref().unwrap().is_empty());
        for (os, target) in [("windows", "windows"), ("macos", "darwin")] {
            for arch in ["x86_64", "aarch64"] {
                let key = format!("{target}-{arch}");
                let name = asset(os, arch).unwrap();
                assert_eq!(
                    remote.download_url(&key).unwrap().as_str(),
                    format!(
                        "https://github.com/stack1245/FitSize/releases/download/v{VERSION}/{name}"
                    )
                );
                assert!(!remote.signature(&key).unwrap().is_empty());
            }
        }
        remote
    }

    #[test]
    fn latest_schema_generated_by_release_script() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "FitSize-windows-x64-setup.exe",
            "FitSize-windows-arm64-setup.exe",
            "FitSize-macos-universal.app.tar.gz",
        ] {
            fs::write(dir.path().join(format!("{name}.sig")), "signature").unwrap();
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        assert!(std::process::Command::new("node")
            .current_dir(root)
            .args([
                "scripts/generate-latest.mjs",
                &format!("v{VERSION}"),
                "stack1245/FitSize",
                ".github/release-notes.md"
            ])
            .arg(dir.path())
            .status()
            .unwrap()
            .success());
        validate(&fs::read(dir.path().join("latest.json")).unwrap());
    }

    fn decode(input: &str) -> String {
        use base64::Engine;
        String::from_utf8(
            base64::engine::general_purpose::STANDARD
                .decode(input.trim())
                .unwrap(),
        )
        .unwrap()
    }

    #[test]
    #[ignore = "requires the downloaded release in FITSIZE_RELEASE_DIR"]
    fn verify_published_signatures() {
        use minisign_verify::{PublicKey, Signature};
        let dir = std::path::PathBuf::from(std::env::var_os("FITSIZE_RELEASE_DIR").unwrap());
        let remote = validate(&fs::read(dir.join("latest.json")).unwrap());
        let key = PublicKey::decode(&decode(
            config()["plugins"]["updater"]["pubkey"].as_str().unwrap(),
        ))
        .unwrap();
        for target in [
            "windows-x86_64",
            "windows-aarch64",
            "darwin-x86_64",
            "darwin-aarch64",
        ] {
            let name = remote
                .download_url(target)
                .unwrap()
                .path_segments()
                .unwrap()
                .next_back()
                .unwrap();
            let text = fs::read_to_string(dir.join(format!("{name}.sig"))).unwrap();
            assert_eq!(remote.signature(target).unwrap(), text.trim());
            let sig = Signature::decode(&decode(&text)).unwrap();
            let mut bytes = fs::read(dir.join(name)).unwrap();
            key.verify(&bytes, &sig, true).unwrap();
            assert!(sig
                .trusted_comment()
                .split('\t')
                .any(|v| v == format!("version:{VERSION}")));
            bytes[0] ^= 1;
            assert!(key.verify(&bytes, &sig, true).is_err());
            println!("{target} signed version {VERSION} OK");
        }
    }
}
