use std::{
    fs,
    io::{self, Write},
    path::Path,
};

fn append(path: &Path, message: impl std::fmt::Display) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    if file.metadata()?.len() > 256 * 1024 {
        fs::File::create(path)?;
    }
    writeln!(
        file,
        "{} [{}] {message}",
        time::OffsetDateTime::now_utc(),
        std::process::id()
    )
}

pub fn log(message: impl std::fmt::Display) {
    if !cfg!(windows) {
        eprintln!("{message}");
        return;
    }
    if let Some(dir) = dirs::data_local_dir().map(|p| p.join("TaskbarPets")) {
        if fs::create_dir_all(&dir).is_ok() {
            let _ = append(&dir.join("startup.log"), message);
        }
    }
}

pub fn start() {
    if cfg!(windows) {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // Panic payloads can contain private data from monitored tools.
            if let Some(at) = info.location() {
                log(format_args!("Rust panic at {at}"));
            } else {
                log("Rust panic");
            }
            previous(info);
        }));
        log(concat!("Starting TaskbarPets ", env!("CARGO_PKG_VERSION")));
    }
}

#[test]
fn log_appends_and_limits_size() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("startup.log");
    append(&path, "first").unwrap();
    append(&path, "second").unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("first") && text.contains("second"));
    fs::write(&path, vec![0; 256 * 1024 + 1]).unwrap();
    append(&path, "third").unwrap();
    assert!(fs::read_to_string(path).unwrap().len() < 256);
}
