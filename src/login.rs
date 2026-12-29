fn command(exe: &str) -> Result<String, String> {
    let value = format!(r#""{exe}" --login"#);
    if value.encode_utf16().count() > 260 {
        return Err("Move TaskbarPets to a shorter path and click Apply again.".into());
    }
    Ok(value)
}

#[cfg(windows)]
pub fn register(name: &str, enabled: bool) -> Result<(), String> {
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    write_entry(RUN, name, enabled)
}

#[cfg(windows)]
fn write_entry(path: &str, name: &str, enabled: bool) -> Result<(), String> {
    use windows_registry::CURRENT_USER;
    const FILE_NOT_FOUND: i32 = 0x80070002_u32 as i32;
    // Only change this user's entry, even when running elevated.
    if !enabled {
        return match CURRENT_USER
            .options()
            .write()
            .open(path)
            .and_then(|k| k.remove_value(name))
        {
            Ok(()) => Ok(()),
            Err(e) if e.code().0 == FILE_NOT_FOUND => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let value = command(exe.to_str().ok_or("Unsupported executable path")?)?;
    let key = CURRENT_USER.create(path).map_err(|e| e.to_string())?;
    // Checking only the value's existence misses portable EXEs moved after installation.
    let saved = key
        .set_string(name, &value)
        .and_then(|_| key.get_string(name))
        .map_err(|e| e.to_string())?;
    if saved != value {
        return Err("Windows did not keep the current executable path.".into());
    }
    Ok(())
}

#[test]
fn login_command_quotes_the_current_exe_and_obeys_windows_limit() {
    assert_eq!(
        command(r"C:\My Apps\Pip.exe").unwrap(),
        r#""C:\My Apps\Pip.exe" --login"#
    );
    assert!(command(&"x".repeat(250)).is_ok());
    assert!(command(&"x".repeat(251)).is_err());
}

#[cfg(all(test, windows))]
#[test]
fn repairs_moved_exe_and_removes_only_our_entry() {
    use windows_registry::CURRENT_USER;
    let path = format!(
        r"Software\TaskbarPetsTest-{}-{}",
        std::process::id(),
        time::OffsetDateTime::now_utc().unix_timestamp_nanos()
    );
    let key = CURRENT_USER.create(&path).unwrap();
    key.set_string("Pip", "old.exe").unwrap();
    key.set_string("Other", "untouched").unwrap();
    write_entry(&path, "Pip", true).unwrap();
    assert_eq!(
        key.get_string("Pip").unwrap(),
        command(std::env::current_exe().unwrap().to_str().unwrap()).unwrap()
    );
    write_entry(&path, "Pip", false).unwrap();
    write_entry(&path, "Pip", false).unwrap();
    assert!(key.get_string("Pip").is_err());
    assert_eq!(key.get_string("Other").unwrap(), "untouched");
    drop(key);
    CURRENT_USER.remove_tree(&path).unwrap();
}
