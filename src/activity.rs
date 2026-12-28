use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default, Serialize, Clone, PartialEq, Debug)]
pub struct Status {
    pub active: Vec<String>,
    pub unavailable: Vec<String>,
    pub attention: String,
}

impl Status {
    pub fn display_status(&self) -> serde_json::Value {
        serde_json::json!({"count": self.active.len(), "attention": self.attention, "unavailable": self.unavailable})
    }
}

pub fn write_signal(base: &Path, id: &str, mode: &str) -> std::io::Result<()> {
    use std::io::Write;
    let dir = base.join("signals");
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(&dir)?;
    if !dir.symlink_metadata()?.is_dir() {
        return Err(std::io::Error::other("Invalid signals directory"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    }
    let mut file = tempfile::NamedTempFile::new_in(&dir)?;
    file.write_all(mode.as_bytes())?;
    file.persist(dir.join(id))?;
    Ok(())
}

#[derive(Default)]
struct Log {
    pos: u64,
    busy: bool,
    waiting: bool,
    model_since: Option<std::time::Instant>,
}
impl Log {
    fn event(&mut self, header: &str) {
        let Some((_, payload)) = header.split_once(r#""payload":{"type":""#) else {
            return;
        };
        let kind = payload.split('"').next().unwrap_or("");
        match kind {
            "task_started" => {
                self.busy = true;
                self.waiting = false;
                self.model_since = Some(std::time::Instant::now())
            }
            "task_complete" | "turn_aborted" | "task_aborted" => {
                self.busy = false;
                self.waiting = false;
                self.model_since = None
            }
            "function_call" | "custom_tool_call" => {
                let name = payload
                    .split_once(r#""name":""#)
                    .and_then(|(_, v)| v.split('"').next());
                if matches!(
                    name,
                    Some("request_user_input_async" | "request_user_input")
                ) {
                    self.waiting = true;
                }
                self.model_since = None;
            }
            "item_completed" if payload.contains(r#""type":"UserMessage""#) => self.waiting = false,
            "function_call_output" | "custom_tool_call_output" => {
                self.model_since = Some(std::time::Instant::now())
            }
            "message" | "reasoning" => self.model_since = None,
            _ => {}
        }
    }

    fn read(&mut self, path: &Path) -> std::io::Result<bool> {
        let mut file = fs::File::open(path)?;
        if file.metadata()?.len() < self.pos {
            *self = Self::default();
        }
        file.seek(SeekFrom::Start(self.pos))?;
        let mut reader = BufReader::new(file);
        // Only interpret the event envelope. Skip long payloads without allocating them.
        loop {
            let prefix = reader.fill_buf()?;
            if prefix.is_empty() {
                break;
            }
            let mut header = Vec::with_capacity(160);
            let mut bytes = 0;
            let mut limit = 160;
            loop {
                let block = reader.fill_buf()?;
                if block.is_empty() {
                    return Ok(self.busy);
                }
                let end = block.iter().position(|b| *b == b'\n');
                let n = end.map_or(block.len(), |i| i + 1);
                if header.len() < limit {
                    let initial = n.min(limit - header.len());
                    header.extend_from_slice(&block[..initial]);
                    // A function name may follow encrypted metadata.
                    if limit == 160
                        && String::from_utf8_lossy(&header).contains(r#""type":"function_call""#)
                    {
                        limit = 16384;
                        header.extend_from_slice(
                            &block[initial..initial + (n - initial).min(limit - header.len())],
                        );
                    }
                    // Keep arguments out of event parsing, including split field names.
                    let marker = br#""arguments":"#;
                    if let Some(i) = header.windows(marker.len()).position(|w| w == marker) {
                        header.truncate(i);
                        limit = i;
                    }
                }
                reader.consume(n);
                bytes += n;
                if end.is_some() {
                    break;
                }
            }
            self.pos += bytes as u64;
            self.event(&String::from_utf8_lossy(&header));
        }
        Ok(self.busy)
    }
}
#[derive(Default)]
pub struct Scanner {
    logs: HashMap<PathBuf, Log>,
}
fn recent(path: &Path, ttl: u64) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age.as_secs() < ttl)
}
fn count(path: &Path, sql: &str) -> Option<usize> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    db.busy_timeout(Duration::from_millis(80)).ok()?;
    let count = db.query_row(sql, [], |r| r.get::<_, i64>(0)).ok()?;
    usize::try_from(count).ok()
}
const T3:&str="SELECT count(*) FROM orchestration_v2_projection_provider_turns WHERE completed_at IS NULL AND status IN ('running','started','in_progress','active','streaming') AND unixepoch(started_at)>unixepoch()-7200";
const T3_OLD:&str="SELECT count(*) FROM projection_thread_sessions WHERE active_turn_id IS NOT NULL AND unixepoch(updated_at)>unixepoch()-7200";
const HERMES: &str = "SELECT count(*) FROM session_turn_leases WHERE expires_at>unixepoch()";
const OPEN:&str="SELECT count(*) FROM session_v2 WHERE time_busy>coalesce(time_idle,0) AND time_busy>1000*(unixepoch()-7200) AND time_archived IS NULL";
impl Scanner {
    fn codex(&mut self, root: PathBuf) -> Option<usize> {
        if !root.is_dir() {
            return None;
        }
        let today = time::OffsetDateTime::now_utc().date();
        let mut n = 0;
        self.logs.retain(|p, _| recent(p, 3600));
        for day in [today.previous_day()?, today, today.next_day()?] {
            let dir = root.join(format!(
                "{}/{:02}/{:02}",
                day.year(),
                day.month() as u8,
                day.day()
            ));
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if entry.file_type().is_ok_and(|t| t.is_file())
                    && path.extension().is_some_and(|s| s == "jsonl")
                    && recent(&path, 3600)
                    && self
                        .logs
                        .entry(path.clone())
                        .or_default()
                        .read(&path)
                        .unwrap_or(false)
                {
                    n += 1;
                }
            }
        }
        Some(n)
    }
    pub fn scan(&mut self, config: &super::Config, base: &Path) -> Status {
        let home = dirs::home_dir().unwrap_or_default();
        let envpath = |key: &str, default: &str| {
            std::env::var_os(key)
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(default))
        };
        let mut s = Status::default();
        if !config.tools.iter().any(|t| t == "codex") {
            self.logs.clear();
        }
        for tool in &config.tools {
            let n = match tool.as_str() {
                "codex" => self.codex(envpath("CODEX_HOME", ".codex").join("sessions")),
                "hermes" => count(&envpath("HERMES_HOME", ".hermes").join("state.db"), HERMES),
                "t3" => {
                    let db = envpath("PIP_T3_DB", ".t3/userdata/statev2.sqlite");
                    count(&db, T3).max(count(&db, T3_OLD))
                }
                "opencode" => count(
                    &envpath("PIP_OPENCODE_DB", ".local/share/opencode/opencode.db"),
                    OPEN,
                ),
                _ => continue,
            };
            if let Some(n) = n {
                s.active
                    .extend(std::iter::repeat_n(tool.clone(), n.min(100)))
            } else {
                s.unavailable.push(tool.clone())
            }
        }
        if config.tools.iter().any(|t| t == "codex") && s.active.iter().any(|t| t == "codex") {
            if self.logs.values().any(|l| l.busy && l.waiting) {
                s.attention = "wait".into()
            } else if self.logs.values().any(|l| {
                l.busy
                    && l.model_since
                        .is_some_and(|t| t.elapsed() >= Duration::from_secs(5))
            }) {
                s.attention = "thinking".into()
            }
        }
        let dir = base.join("signals");
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            s.active.sort();
            return s;
        }
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = e.path();
            let id = e.file_name().to_string_lossy().to_string();
            if id.len() > 63
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                continue;
            }
            let Ok(meta) = e.metadata() else { continue };
            if !meta.is_file() || meta.len() > 8 {
                continue;
            }
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let Ok(age) = modified.elapsed() else {
                continue;
            };
            if age >= Duration::from_secs(1800) {
                // Only remove recognized signals. Leave unrelated files alone.
                if matches!(
                    fs::read_to_string(&path).as_deref(),
                    Ok("busy" | "idle" | "wait" | "error" | "thinking")
                ) && path.symlink_metadata().and_then(|m| m.modified()).ok() == Some(modified)
                {
                    let _ = fs::remove_file(&path);
                }
                continue;
            }
            // Integration signals are opt-in per tool, independent of generic signals.
            if let Some((tool, _)) = id.split_once('-') {
                if matches!(tool, "pi" | "claude" | "copilot")
                    && !config.tools.iter().any(|t| t == tool)
                {
                    continue;
                }
            }
            match fs::read_to_string(&path).as_deref() {
                Ok("busy") => s.active.push(id),
                Ok("thinking") => {
                    s.active.push(id);
                    if s.attention.is_empty() {
                        s.attention = "thinking".into()
                    }
                }
                Ok("wait") => s.attention = "wait".into(),
                Ok("error") if age < Duration::from_secs(5) && s.attention != "wait" => {
                    s.attention = "error".into()
                }
                _ => {}
            }
        }
        s.active.sort();
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn events() {
        let p = std::env::temp_dir().join(format!("pip-test-{}", std::process::id()));
        let mut log = Log::default();
        let event =
            |name: &str| format!("{{\"type\":\"event_msg\",\"payload\":{{\"type\":\"{name}\"}}}}");
        let first = event("task_started");
        fs::write(&p, &first).unwrap();
        assert!(!log.read(&p).unwrap());
        fs::write(&p, format!("{first}\n")).unwrap();
        assert!(log.read(&p).unwrap());
        fs::write(&p, format!("{first}\n{}\n", event("task_complete"))).unwrap();
        assert!(!log.read(&p).unwrap());
        fs::remove_file(p).unwrap();
    }
}

#[cfg(test)]
mod fixtures {
    use super::*;
    #[test]
    fn active_and_expired() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE session_turn_leases(expires_at); INSERT INTO session_turn_leases VALUES(unixepoch()+30),(unixepoch()-1);
 CREATE TABLE session_v2(time_busy,time_idle,time_archived); INSERT INTO session_v2 VALUES(unixepoch()*1000,NULL,NULL),(unixepoch()*1000,unixepoch()*1000+5,NULL);
 CREATE TABLE orchestration_v2_projection_provider_turns(completed_at,status,started_at); INSERT INTO orchestration_v2_projection_provider_turns VALUES(NULL,'running',datetime('now')),(NULL,'running',datetime('now','-1 day'));
 CREATE TABLE projection_thread_sessions(active_turn_id,updated_at);INSERT INTO projection_thread_sessions VALUES('a',datetime('now')),(NULL,datetime('now'));").unwrap();
        for sql in [T3, T3_OLD, OPEN, HERMES] {
            assert_eq!(db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap(), 1)
        }
    }
    #[test]
    fn simultaneous_signals() {
        let base = std::env::temp_dir().join(format!("pip-signals-{}", std::process::id()));
        let dir = base.join("signals");
        fs::create_dir_all(&dir).unwrap();
        let mut cfg = crate::Config::default();
        cfg.tools.clear();
        let scan = || Scanner::default().scan(&cfg, &base);
        assert!(scan().active.is_empty());
        for id in ["one", "two"] {
            fs::write(dir.join(id), "busy").unwrap()
        }
        assert_eq!(scan().active, ["one", "two"]);
        fs::write(dir.join("one"), "wait").unwrap();
        assert_eq!(scan().attention, "wait");
        fs::write(dir.join("one"), "error").unwrap();
        assert_eq!(scan().attention, "error");
        for id in ["one", "two"] {
            fs::write(dir.join(id), "idle").unwrap()
        }
        assert_eq!(scan(), Status::default());
        fs::remove_dir_all(base).unwrap()
    }
}

#[cfg(test)]
mod tool_switches {
    use super::*;
    #[test]
    fn disabled_hooks_do_not_suppress_custom_signals() {
        let base = std::env::temp_dir().join(format!("pip-switch-{}", std::process::id()));
        let dir = base.join("signals");
        fs::create_dir_all(&dir).unwrap();
        for id in ["pi-1", "claude-1", "custom-1"] {
            fs::write(dir.join(id), "busy").unwrap();
        }
        let mut cfg = crate::Config {
            tools: vec!["pi".into()],
            ..Default::default()
        };
        let mut scanner = Scanner::default();
        assert_eq!(scanner.scan(&cfg, &base).active, ["custom-1", "pi-1"]);
        cfg.tools = vec!["claude".into()];
        assert_eq!(scanner.scan(&cfg, &base).active, ["claude-1", "custom-1"]);
        fs::remove_dir_all(base).unwrap()
    }
}

#[test]
fn question_survives_async_ack_until_reply() {
    let mut l = Log::default();
    l.event(r#"{"payload":{"type":"task_started"}}"#);
    assert!(l.busy && l.model_since.is_some());
    l.event(r#"{"payload":{"type":"function_call","name":"request_user_input_async"}}"#);
    l.event(r#"{"payload":{"type":"function_call_output"}}"#);
    assert!(l.waiting);
    l.event(r#"{"payload":{"type":"item_completed","item":{"type":"UserMessage"}}}"#);
    assert!(!l.waiting);
    l.event(r#"{"payload":{"type":"task_complete"}}"#);
    assert!(!l.busy && l.model_since.is_none());
}

#[test]
fn signals_are_private_and_expire() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path();
    let cfg = crate::Config::default();
    let mut scanner = Scanner::default();
    write_signal(base, "private-job", "idle").unwrap();
    write_signal(base, "private-job", "busy").unwrap();
    let path = base.join("signals/private-job");
    let s = scanner.scan(&cfg, base);
    assert_eq!(s.active, ["private-job"]);
    assert_eq!(s.display_status()["count"], 1);
    assert!(!s.display_status().to_string().contains("private-job"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for p in [path.as_path(), path.parent().unwrap()] {
            assert_eq!(p.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
    }
    let old = std::time::SystemTime::now() - Duration::from_secs(1801);
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(old)
        .unwrap();
    assert_eq!(scanner.scan(&cfg, base), Status::default());
    assert!(!path.exists());
}

#[cfg(unix)]
#[test]
fn signals_ignore_links() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path();
    let target = base.join("other");
    fs::write(&target, "busy").unwrap();
    fs::create_dir(base.join("signals")).unwrap();
    std::os::unix::fs::symlink(&target, base.join("signals/link")).unwrap();
    assert_eq!(
        Scanner::default().scan(&crate::Config::default(), base),
        Status::default()
    );
    write_signal(base, "link", "idle").unwrap();
    assert_eq!(fs::read_to_string(target).unwrap(), "busy");
}

#[test]
fn long_tool_calls_retain_the_name_and_skip_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("log");
    let mut log = Log::default();
    let call = format!(
        r#"{{"payload":{{"type":"function_call","metadata":"{}","name":"request_user_input","arguments":"{}"}}}}"#,
        "x".repeat(9000),
        "y".repeat(30000)
    );
    fs::write(&path, format!("{call}\n")).unwrap();
    log.read(&path).unwrap();
    assert!(log.waiting);
    assert_eq!(log.pos, path.metadata().unwrap().len());
}
