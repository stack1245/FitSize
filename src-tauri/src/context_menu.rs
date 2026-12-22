use crate::models::*;
#[cfg(target_os = "windows")]
const KEY: &str = r"Software\Classes\*\shell\FitSize";

// The installer can register the menu before settings.json exists, or remove
// it between runs. Explorer's per-user registration is the source of truth.
#[cfg(target_os = "windows")]
pub fn enabled() -> Res<bool> {
    let root = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    match root.open_subkey(KEY) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn enabled() -> Res<bool> {
    Ok(false)
}

#[cfg(target_os = "windows")]
pub fn set(enabled: bool) -> Res<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let root = RegKey::predef(HKEY_CURRENT_USER);
    if !enabled {
        return match root.delete_subkey_all(KEY) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        };
    }
    let exe = std::env::current_exe()?.display().to_string();
    let (key, _) = root.create_subkey(KEY)?;
    key.set_value("MUIVerb", &"FitSize")?;
    key.set_value("Icon", &exe)?;
    key.set_value("SubCommands", &"")?;
    for (i, (label, preset)) in [
        ("10MB 이하", "discord_10mb"),
        ("25MB 이하", "email_25mb"),
        ("WebP", "image_format"),
        ("PDF 압축", "pdf_compress"),
    ]
    .iter()
    .enumerate()
    {
        let (menu, _) = key.create_subkey(format!(r"shell\{i}"))?;
        menu.set_value("", label)?;
        menu.create_subkey("command")?
            .0
            .set_value("", &format!(r#""{exe}" --preset {preset} "%1""#))?;
    }
    Ok(())
}
#[cfg(not(target_os = "windows"))]
pub fn set(_: bool) -> Res<()> {
    Ok(())
}
#[cfg(all(test, target_os = "windows"))]
#[test]
fn toggle() -> Res<()> {
    let root = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    if root.open_subkey(KEY).is_ok() {
        return Ok(());
    }
    assert!(!enabled()?);
    set(true)?;
    let registered = enabled();
    let result = root
        .open_subkey(format!(r"{KEY}\shell\3\command"))
        .and_then(|k| k.get_value::<String, _>(""));
    set(false)?;
    assert!(registered?);
    assert!(!enabled()?);
    assert!(result?.contains("pdf_compress"));
    assert!(root.open_subkey(KEY).is_err());
    Ok(())
}
