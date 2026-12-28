// Both GitHub Copilot CLI and the Copilot agent in VS Code load user hooks.
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

fn hooks(exe: &Path) -> Value {
    let mut hooks = json!({});
    for (event, mode) in [
        ("userPromptSubmitted", "busy"),
        ("postToolUse", "busy"),
        ("agentStop", "idle"),
        ("sessionEnd", "idle"),
        ("errorOccurred", "error"),
    ] {
        hooks[event] =
            json!([{"type":"command","exec":exe,"args":["copilot-hook",mode],"timeoutSec":3}]);
    }
    json!({"version":1,"hooks":hooks})
}

fn install(dir: &Path, exe: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(serde_json::to_string_pretty(&hooks(exe))?.as_bytes())?;
    file.persist_noclobber(dir.join("taskbar-pets.json"))?;
    Ok(())
}

#[tauri::command]
pub fn install_copilot() -> Result<(), String> {
    let home = std::env::var_os("COPILOT_HOME")
        .filter(|p| !p.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|p| p.join(".copilot")))
        .filter(|p| p.is_absolute())
        .ok_or("Cannot find Copilot home")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    install(&home.join("hooks"), &exe).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => {
            "taskbar-pets.json already exists. Review it in your Copilot hooks folder.".into()
        }
        _ => e.to_string(),
    })
}

#[derive(Deserialize)]
struct Event {
    #[serde(alias = "sessionId")]
    session_id: String,
    #[serde(default, alias = "parentAgentId")]
    parent_agent_id: Option<String>,
    #[serde(default)]
    recoverable: bool,
}

pub fn receive(input: impl Read, mode: &str, base: &Path) {
    if !matches!(mode, "busy" | "idle" | "error") {
        return;
    }
    // Ignore prompt/tool fields. A malformed notification must never block Copilot.
    let Ok(event) =
        serde_json::from_reader::<_, Event>(io::BufReader::new(input.take(4 * 1024 * 1024)))
    else {
        return;
    };
    let id = event.session_id;
    if (mode == "error" && event.recoverable)
        || event.parent_agent_id.is_some()
        || id.is_empty()
        || id.len() > 55
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return;
    }
    let _ = crate::activity::write_signal(base, &format!("copilot-{id}"), mode);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_hooks_are_opt_in_and_session_scoped() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        let mut cfg = crate::Config::default();
        let mut scanner = crate::activity::Scanner::default();
        receive(
            br#"{"sessionId":"a","prompt":"private"}"#.as_slice(),
            "busy",
            base,
        );
        receive(br#"{"session_id":"b"}"#.as_slice(), "busy", base);
        receive(br#"{"sessionId":"../bad"}"#.as_slice(), "busy", base);
        assert!(scanner.scan(&cfg, base).active.is_empty());
        receive(
            br#"{"sessionId":"a","recoverable":true}"#.as_slice(),
            "error",
            base,
        );
        cfg.tools.push("copilot".into());
        assert_eq!(scanner.scan(&cfg, base).active, ["copilot-a", "copilot-b"]);
        assert_eq!(
            fs::read_to_string(base.join("signals/copilot-a")).unwrap(),
            "busy"
        );
        receive(br#"{"sessionId":"a"}"#.as_slice(), "idle", base);
        assert_eq!(scanner.scan(&cfg, base).active, ["copilot-b"]);
    }
    #[test]
    fn hook_file_preserves_existing_settings() {
        let root = tempfile::tempdir().unwrap();
        let exe = Path::new("Program Files/taskbar-pets.exe");
        install(root.path(), exe).unwrap();
        assert_eq!(
            install(root.path(), exe).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let file: Value =
            serde_json::from_slice(&fs::read(root.path().join("taskbar-pets.json")).unwrap())
                .unwrap();
        assert_eq!(
            file["hooks"]["agentStop"][0]["args"],
            json!(["copilot-hook", "idle"])
        );
        assert_eq!(file["hooks"]["userPromptSubmitted"][0]["exec"], json!(exe));
    }
}
