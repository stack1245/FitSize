use crate::commands::shutdown;
use tauri::{menu::MenuBuilder, tray::TrayIconBuilder, Manager};
pub(crate) fn show(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
pub(crate) fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    crate::updates::cleanup(app.handle());
    let menu = MenuBuilder::new(app)
        .text("open", "FitSize 열기")
        .text("exit", "종료")
        .build()?;
    let mut tray = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show(app),
            "exit" => shutdown(app),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
