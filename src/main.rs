#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]
mod activity;
mod copilot;
mod diagnostics;
#[cfg(any(windows, test))]
mod login;
#[cfg(windows)]
mod taskbar;
use diagnostics::log;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod desktop;
#[cfg(not(target_os = "linux"))]
mod desktop;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex,
    },
    time::Duration,
};
use tauri::{menu::MenuBuilder, tray::TrayIconBuilder, Manager};
use tauri_plugin_autostart::ManagerExt;
#[derive(Clone, Serialize, Deserialize, Debug)]
struct Config {
    start: f64,
    end: f64,
    height: u32,
    monitor: usize,
    bottom: bool,
    offset: u32,
    tools: Vec<String>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            start: 10.,
            end: 50.,
            height: 34,
            monitor: 0,
            bottom: cfg!(windows),
            offset: 0,
            tools: Vec::new(),
        }
    }
}
impl Config {
    fn valid(&self) -> bool {
        self.start >= 0.
            && self.end <= 100.
            // Decimal slider endpoints can subtract to just under four.
            && self.end - self.start >= 4. - 100. * f64::EPSILON
            && (20..=96).contains(&self.height)
            && self.offset <= 2000
            && self.monitor < 64
    }
}
fn base() -> PathBuf {
    dirs::config_dir()
        .expect("config directory")
        .join("pip-penguin")
}
fn checkout(exe: &std::path::Path) -> Option<PathBuf> {
    let target = exe.parent()?.parent()?;
    let root = target.parent()?;
    (target.ends_with("target")
        && root.join("Cargo.toml").is_file()
        && root.join("config.example.toml").is_file())
    .then(|| root.to_path_buf())
}
fn settings_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(checkout)
        .unwrap_or_else(base)
        .join("config.toml")
}
fn seed(path: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let data = fs::read(path.with_file_name("config.example.toml"))?;
    match fs::File::create_new(path) {
        Ok(mut f) => f.write_all(&data),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}
fn load() -> Option<Config> {
    toml::from_str::<Config>(&fs::read_to_string(settings_path()).ok()?)
        .ok()
        .filter(Config::valid)
}
#[derive(Default)]
struct State {
    config: Mutex<Config>,
    status: Mutex<activity::Status>,
    preview: Mutex<Option<Config>>,
    overlay_enabled: AtomicBool,
}
#[tauri::command]
async fn settings(app: tauri::AppHandle) -> serde_json::Value {
    let state = app.state::<State>();
    let config = state.config.lock().unwrap().clone();
    let monitors = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            format!(
                "{} · {} × {}",
                m.name().map(String::as_str).unwrap_or("Display"),
                m.size().width,
                m.size().height
            )
        })
        .collect::<Vec<_>>();
    let autostart = app.autolaunch().is_enabled().map_err(|e| {
        let message = format!("Cannot read Start at login: {e}");
        log(&message);
        message
    });
    serde_json::json!({"config":config,"monitors":monitors,"autostart":autostart.as_ref().ok(),"loginError":autostart.err()})
}
#[tauri::command]
fn status(state: tauri::State<'_, State>) -> serde_json::Value {
    state.status.lock().unwrap().display_status()
}
fn paint(app: &tauri::AppHandle) {
    let state = app.state::<State>();
    let draft = state.preview.lock().unwrap();
    let saved = state.config.lock().unwrap();
    let mut status = state.status.lock().unwrap().display_status();
    status["guide"] = draft.is_some().into();
    let js = serde_json::json!([draft.as_ref().unwrap_or(&saved), status]).to_string();
    drop(saved);
    drop(draft);
    desktop::update(app, &js);
}

fn end_preview(app: &tauri::AppHandle) {
    let state = app.state::<State>();
    if state.preview.lock().unwrap().take().is_some() {
        let saved = state.config.lock().unwrap().clone();
        if state.overlay_enabled.load(Relaxed) && desktop::show(app, &saved).is_ok() {
            paint(app);
        } else {
            desktop::hide(app);
        }
    }
}

fn on_main_thread(
    app: &tauri::AppHandle,
    action: impl FnOnce(&tauri::AppHandle) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let a = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(action(&a));
    })
    .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(8))
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn preview_range(app: tauri::AppHandle, config: Option<Config>) -> Result<(), String> {
    on_main_thread(&app, move |a| {
        let Some(c) = config else {
            end_preview(a);
            return Ok(());
        };
        if !c.valid() {
            return Err("Invalid walking range or display settings".to_string());
        }
        if !a
            .get_webview_window("main")
            .is_some_and(|w| w.is_visible().unwrap_or(false))
        {
            return Ok(());
        }
        let state = a.state::<State>();
        let mut draft = state.preview.lock().unwrap();
        if draft.as_ref().is_none_or(|old| {
            (old.monitor, old.height, old.offset, old.bottom)
                != (c.monitor, c.height, c.offset, c.bottom)
        }) {
            desktop::show(a, &c)?;
        }
        *draft = Some(c);
        drop(draft);
        paint(a);
        Ok(())
    })
}

#[tauri::command]
async fn save(
    app: tauri::AppHandle,
    config: Config,
    autostart: Option<bool>,
) -> Result<(), String> {
    if !config.valid() {
        return Err("Invalid walking range or display settings".into());
    }
    let c = config.clone();
    on_main_thread(&app, move |a| desktop::show(a, &c))?;
    let path = settings_path();
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| fs::write(path, toml::to_string(&config).unwrap()))
        .map_err(|e| e.to_string())?;
    *app.state::<State>().config.lock().unwrap() = config;
    app.state::<State>().overlay_enabled.store(true, Relaxed);
    app.state::<State>().preview.lock().unwrap().take();
    if let Some(enabled) = autostart {
        set_login(&app, enabled).map_err(|e| {
            let message = format!("Settings saved, but Start at login failed: {e}");
            log(&message);
            message
        })?;
    }
    Ok(())
}

fn set_login(app: &tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    #[cfg(windows)]
    {
        login::register(&app.package_info().name, enabled)?;
        if auto.is_enabled().map_err(|e| e.to_string())? != enabled {
            return Err("Check TaskbarPets in Task Manager → Startup apps and any system-wide installation.".into());
        }
        log(format_args!("Start at login verified: {enabled}"));
    }
    #[cfg(not(windows))]
    if auto.is_enabled().map_err(|e| e.to_string())? != enabled {
        if enabled {
            auto.enable()
        } else {
            auto.disable()
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn open(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        match w
            .unminimize()
            .and_then(|_| w.show())
            .and_then(|_| w.set_focus())
        {
            Ok(()) => log("Settings opened"),
            Err(e) => log(format_args!("Cannot open Settings: {e}")),
        }
    } else {
        log("Settings window missing");
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "copilot-hook") {
        if let Some(mode) = args.get(1) {
            copilot::receive(std::io::stdin().lock(), mode, &base());
        }
        return;
    }
    if !matches!(args.first().map(String::as_str), Some("signal" | "status")) {
        diagnostics::start();
        if args.first().is_some_and(|s| s == "--login") {
            log("Started at login");
        }
    }
    let path = settings_path();
    let first = !path.exists() && path != base().join("config.toml");
    if first && !matches!(args.first().map(String::as_str), Some("signal" | "status")) {
        if let Err(e) = seed(&path) {
            log(format_args!("config.toml: {e}"))
        }
    }
    let cfg = load();
    if let [cmd, id, mode] = args.as_slice() {
        if cmd == "signal"
            && !id.is_empty()
            && id.len() < 64
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && matches!(
                mode.as_str(),
                "busy" | "idle" | "wait" | "error" | "thinking"
            )
        {
            if let Err(e) = activity::write_signal(&base(), id, mode) {
                eprintln!("Cannot write signal: {e}");
                std::process::exit(1);
            }
            return;
        }
    }
    if args.first().is_some_and(|s| s == "status") {
        println!(
            "{}",
            serde_json::to_string(
                &activity::Scanner::default().scan(&cfg.unwrap_or_default(), &base())
            )
            .unwrap()
        );
        return;
    }
    log(if cfg.is_some() {
        "Loaded configuration, starting Tauri"
    } else {
        "Missing or invalid configuration, starting Tauri with defaults"
    });
    if let Err(e) = tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(State {
            config: Mutex::new(cfg.clone().unwrap_or_default()),
            ..Default::default()
        })
        .invoke_handler(tauri::generate_handler![
            settings,
            status,
            save,
            preview_range,
            copilot::install_copilot
        ])
        .on_window_event(|w, e| {
            if w.label() == "pip" && matches!(e, tauri::WindowEvent::Destroyed) {
                #[cfg(windows)]
                taskbar::stop();
                log("Overlay window destroyed");
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if w.label() == "main" {
                    api.prevent_close();
                    let _ = w.hide();
                    end_preview(w.app_handle());
                    let _ = w
                        .app_handle()
                        .get_webview_window("main")
                        .map(|v| v.eval("window.stopGuide?.()"));
                }
            }
        })
        .setup(move |app| {
            log("Creating tray menu");
            let menu = MenuBuilder::new(app)
                .text("show", "Show Pip")
                .text("settings", "TaskbarPets Settings")
                .text("quit", "Quit")
                .build()?;
            TrayIconBuilder::new()
                .icon(tauri::include_image!("icons/icon.png"))
                .menu(&menu)
                .on_menu_event(move |a, e| match e.id().as_ref() {
                    "show" => {
                        let state = a.state::<State>();
                        let draft = state.preview.lock().unwrap().clone();
                        if draft.is_none() && !state.overlay_enabled.load(Relaxed) {
                            open(a);
                            return;
                        }
                        let config = draft.unwrap_or_else(|| state.config.lock().unwrap().clone());
                        match desktop::show(a, &config) {
                            Ok(()) => {
                                paint(a);
                                log("Show Pip succeeded");
                            }
                            Err(e) => {
                                log(format_args!("Show Pip failed: {e}"));
                                open(a);
                            }
                        }
                    }
                    "settings" => open(a),
                    "quit" => a.exit(0),
                    _ => {}
                })
                .build(app)?;
            log("Tray ready");
            let handle = app.handle().clone();
            let enabled = !first
                && cfg.as_ref().is_some_and(|c| {
                    desktop::show(&handle, c)
                        .map_err(|e| log(format_args!("Overlay failed: {e}")))
                        .is_ok()
                });
            handle
                .state::<State>()
                .overlay_enabled
                .store(enabled, Relaxed);
            if enabled {
                log("Overlay shown");
            }
            if !enabled || args.iter().any(|a| a == "setup") {
                open(&handle)
            }
            std::thread::spawn(move || {
                let mut scanner = activity::Scanner::default();
                loop {
                    let state = handle.state::<State>();
                    let config = state.config.lock().unwrap().clone();
                    let s = scanner.scan(&config, &base());
                    *state.status.lock().unwrap() = s;
                    let h = handle.clone();
                    if handle.run_on_main_thread(move || paint(&h)).is_err() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(1000));
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
    {
        log(format_args!("Tauri failed: {e}"));
        std::process::exit(1);
    }
    log("Application exited");
}

#[cfg(all(test, target_os = "linux"))]
#[allow(dead_code)]
#[path = "desktop.rs"]
mod check_desktop;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_settings_are_opt_in() {
        let example: Config = toml::from_str(include_str!("../config.example.toml")).unwrap();
        assert!(example.valid() && example.tools.is_empty());
        assert!(Config::default().tools.is_empty());
    }
    #[test]
    fn bounds() {
        let mut c = Config::default();
        assert!(c.valid());
        c.start = -1.;
        assert!(!c.valid());
        c.start = 4.03;
        c.end = 8.03;
        assert!(c.valid());
        c.end = 8.02;
        assert!(!c.valid());
        c.end = 2.;
        assert!(!c.valid());
        c.end = c.start;
        assert!(!c.valid());
        c.end = 101.;
        assert!(!c.valid());
        c.end = 90.;
        c.height = 0;
        assert!(!c.valid());
    }
}

#[test]
fn checkout_config_is_seeded_once() {
    let root = std::env::temp_dir().join(format!("pip-config-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("Cargo.toml"), "").unwrap();
    fs::write(root.join("config.example.toml"), "example").unwrap();
    assert_eq!(
        checkout(&root.join("target/debug/taskbar-pets")),
        Some(root.clone())
    );
    assert_eq!(checkout(&root.join("installed/taskbar-pets")), None);
    let path = root.join("config.toml");
    seed(&path).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "example");
    fs::write(&path, "mine").unwrap();
    seed(&path).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "mine");
    fs::remove_dir_all(root).unwrap();
}
