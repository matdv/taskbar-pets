use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    UI::{
        Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK},
        WindowsAndMessaging::*,
    },
};

// Out-of-context events run on the registering UI thread.
thread_local! {
    static WATCH: std::cell::Cell<Option<(HWND, HWINEVENTHOOK)>> = const { std::cell::Cell::new(None) };
}

unsafe extern "system" fn foreground(
    hook: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if let Ok(Some((pip, current))) = WATCH.try_with(|watch| watch.get()) {
        if current == hook {
            let _ = restore(pip);
        }
    }
}

pub fn stop() {
    if let Some((_, hook)) = WATCH.take() {
        if !hook.is_null() {
            unsafe {
                UnhookWinEvent(hook);
            }
        }
    }
}

pub fn watch(pip: HWND) -> std::io::Result<()> {
    if WATCH.get().is_some_and(|(current, _)| current == pip) {
        return Ok(());
    }
    stop();
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    WATCH.set(Some((pip, hook)));
    if hook.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn covers(pip: RECT, bar: RECT, class: &[u8]) -> bool {
    matches!(class, b"Shell_TrayWnd" | b"Shell_SecondaryTrayWnd")
        && pip.left < bar.right
        && bar.left < pip.right
        && pip.top < bar.bottom
        && bar.top < pip.bottom
}

pub fn restore(pip: HWND) -> std::io::Result<()> {
    // All handles are borrowed. A window may disappear between Win32 calls.
    unsafe {
        let mut bounds = RECT::default();
        if IsWindowVisible(pip) == 0 || IsIconic(pip) != 0 || GetWindowRect(pip, &mut bounds) == 0 {
            return Ok(());
        }
        let mut above = pip;
        // Bound the walk in case windows reorder while we inspect the topmost group.
        for _ in 0..128 {
            above = GetWindow(above, GW_HWNDPREV);
            if above.is_null() {
                break;
            }
            let mut class = [0; 64];
            let mut bar = RECT::default();
            let len = GetClassNameA(above, class.as_mut_ptr(), class.len() as i32);
            if len > 0
                && IsWindowVisible(above) != 0
                && GetWindowRect(above, &mut bar) != 0
                && covers(bounds, bar, &class[..len as usize])
            {
                if SetWindowPos(
                    pip,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                ) == 0
                {
                    return Err(std::io::Error::last_os_error());
                }
                break;
            }
        }
    }
    Ok(())
}

#[test]
fn only_overlapping_taskbars_trigger_recovery() {
    let pip = RECT {
        left: -1920,
        top: 1046,
        right: 0,
        bottom: 1080,
    };
    assert!(covers(pip, pip, b"Shell_TrayWnd"));
    assert!(covers(pip, pip, b"Shell_SecondaryTrayWnd"));
    assert!(!covers(pip, pip, b"Other"));
    assert!(!covers(
        pip,
        RECT {
            left: 0,
            right: 1920,
            ..pip
        },
        b"Shell_TrayWnd"
    ));
    assert!(!covers(
        pip,
        RECT {
            top: 1080,
            bottom: 1120,
            ..pip
        },
        b"Shell_TrayWnd"
    ));
}
