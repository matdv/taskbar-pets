use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    UI::WindowsAndMessaging::*,
};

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
