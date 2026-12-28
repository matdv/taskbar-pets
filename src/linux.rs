use std::{
    io::Write,
    process::{Child, Command, Stdio},
    sync::Mutex,
};
struct Overlay {
    child: Child,
    retried: bool,
}
static OVERLAY: Mutex<Option<Overlay>> = Mutex::new(None);

fn spawn() -> Result<Child, String> {
    let mut proc = Command::new("python3")
        .args([
            "-u",
            "-c",
            concat!(
                include_str!("skins/penguin.py"),
                "\n",
                include_str!("overlay.py")
            ),
        ])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    std::thread::sleep(std::time::Duration::from_millis(180));
    if let Ok(Some(_)) = proc.try_wait() {
        return Err("Check that GTK4, PyGObject, Cairo and gtk4-layer-shell are installed".into());
    }
    Ok(proc)
}

pub fn show(_: &tauri::AppHandle, _: &super::Config) -> Result<(), String> {
    let mut slot = OVERLAY.lock().unwrap();
    if let Some(overlay) = slot.as_mut() {
        if overlay
            .child
            .try_wait()
            .map_err(|e| e.to_string())?
            .is_none()
        {
            overlay.retried = false;
            return Ok(());
        }
    }
    *slot = Some(Overlay {
        child: spawn()?,
        retried: false,
    });
    Ok(())
}

pub fn update(app: &tauri::AppHandle, js: &str) {
    let mut slot = OVERLAY.lock().unwrap();
    let Some(overlay) = slot.as_mut() else { return };
    if overlay
        .child
        .stdin
        .as_mut()
        .is_some_and(|pipe| writeln!(pipe, "{js}").is_ok())
    {
        return;
    }
    let _ = overlay.child.kill();
    let _ = overlay.child.wait();
    // A broken environment must not cause an endless process restart loop.
    if !overlay.retried {
        match spawn() {
            Ok(child) => {
                *overlay = Overlay {
                    child,
                    retried: true,
                };
                return;
            }
            Err(e) => eprintln!("{e}"),
        }
    }
    *slot = None;
    drop(slot);
    eprintln!("TaskbarPets overlay stopped. Click Apply to retry.");
    super::open(app);
}

pub fn hide(_: &tauri::AppHandle) {
    if let Some(mut overlay) = OVERLAY.lock().unwrap().take() {
        drop(overlay.child.stdin.take());
        std::thread::spawn(move || {
            let _ = overlay.child.wait();
        });
    }
}
