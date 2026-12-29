use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};
pub fn show(app: &tauri::AppHandle, c: &super::Config) -> Result<(), String> {
    let m = app
        .available_monitors()
        .map_err(|e| e.to_string())?
        .into_iter()
        .nth(c.monitor)
        .ok_or("Monitor unavailable")?;
    let h = (c.height as f64 * m.scale_factor()).round() as u32;
    let offset = (c.offset as f64 * m.scale_factor()).round() as i32;
    let pos = m.position();
    let y = if c.bottom {
        pos.y + m.size().height as i32 - h as i32 - offset
    } else {
        pos.y + offset
    };
    let w = match app.get_webview_window("pip") {
        Some(w) => {
            if cfg!(windows) && w.is_minimized().unwrap_or(false) {
                w.unminimize().map_err(|e| e.to_string())?;
            }
            w
        }
        None => WebviewWindowBuilder::new(app, "pip", WebviewUrl::App("overlay.html".into()))
            .visible(false)
            .focused(false)
            .focusable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .build()
            .map_err(|e| e.to_string())?,
    };
    w.set_ignore_cursor_events(true)
        .and_then(|_| w.set_size(PhysicalSize::new(m.size().width, h)))
        .and_then(|_| w.set_position(PhysicalPosition::new(pos.x, y)))
        .and_then(|_| w.show())
        .map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        if let Err(e) = crate::taskbar::watch(hwnd.0) {
            crate::log(format_args!("Using periodic taskbar checks only: {e}"));
        }
    }
    Ok(())
}
pub fn update(app: &tauri::AppHandle, js: &str) {
    if let Some(w) = app.get_webview_window("pip") {
        #[cfg(windows)]
        if let Ok(hwnd) = w.hwnd() {
            if let Err(e) = crate::taskbar::restore(hwnd.0) {
                crate::log(format_args!("Cannot raise Pip: {e}"));
            }
        }
        let _ = w.eval(format!("window.pipUpdate?.(...{js})"));
    }
}

pub fn hide(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("pip") {
        #[cfg(windows)]
        crate::taskbar::stop();
        let _ = w.hide();
    }
}
