# Connect your agents

New configurations start with all agent integrations off. Select tools in Settings and click **Apply**. Existing configurations retain their selections. Custom signals work independently. Pip checks local activity once a second. Multiple active tasks make Pip walk faster. Short tasks may finish between checks.

| Agent | Local source | Limits |
| --- | --- | --- |
| Codex | Session events under `CODEX_HOME` or `~/.codex` | Files modified in the last hour in yesterday's, today's or tomorrow's UTC folder. Older resumed sessions may be missed. |
| Hermes | `state.db` under `HERMES_HOME` or `~/.hermes` | Unexpired turn leases |
| T3 Code | `~/.t3/userdata/statev2.sqlite` or `PIP_T3_DB` | Active turns up to two hours old |
| OpenCode | `~/.local/share/opencode/opencode.db` or `PIP_OPENCODE_DB` | Busy sessions in `session_v2` up to two hours old |
| GitHub Copilot in VS Code and CLI | Shared [user hooks](#github-copilot-in-vs-code-and-cli) | Requires local agent sessions with hook support |
| Claude Code | [Session hooks](../adapters/claude.mjs) | Launch with the wrapper below |
| Pi | [Pi extension](../adapters/pi.ts) | Requires the `agent_settled` event |

For Claude Code or Pi, install Node.js and the relevant CLI. Launch the session with the matching command. Use absolute adapter paths when working outside this repository.

```sh
node adapters/claude.mjs
pi -e ./adapters/pi.ts
```

The adapters apply only to sessions started this way. They leave global agent settings alone. Run `node --test adapters/test.mjs` with Node.js 24 or later to exercise both adapters.

Pip waves for recognized Codex input requests and Claude Code questions or permission requests. The bouncing dots indicate an estimated thinking pause of at least five seconds after a Codex task starts or a tool returns. Pip does not interpret questions in ordinary response text. Other integrations can send these states explicitly.

## GitHub Copilot in VS Code and CLI

1. Put the executable in its permanent location. Open **Settings** and select **GitHub Copilot (VS Code + CLI)**.
2. Click **Install GitHub Copilot hooks**, then **Apply**. The button creates `taskbar-pets.json` in your Copilot hooks folder. It never replaces an existing file.
3. Start a new [VS Code agent](https://code.visualstudio.com/docs/agent-customization/hooks) or [GitHub Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks) session. Send a prompt. Pip walks when the prompt is submitted and rests when the agent stops. Inline completions, web chat and remote agents are outside this integration.

The hooks run the local TaskbarPets executable. Copilot passes event data that can include prompts and tool output. Pip extracts session metadata and stores a short status per session. A session without a stop event can remain active for up to 30 minutes after its last signal.

Unchecking the box stops displaying activity. To stop the hooks themselves, delete only `taskbar-pets.json` from `~/.copilot/hooks/` (Windows: `%USERPROFILE%\.copilot\hooks`) or the `hooks` folder under `COPILOT_HOME`, then start a new session. If you move the executable, remove that file and install the hooks again.

## Custom integrations

Run `taskbar-pets status` for JSON output when the executable is on your PATH. Console output is limited in Windows GUI builds. Give each concurrent job a unique ID of up to 63 letters, digits, hyphens or underscores.

```sh
taskbar-pets signal build-1 busy
taskbar-pets signal build-1 thinking
taskbar-pets signal build-1 wait
taskbar-pets signal build-1 idle
```

Send `error` to show a failure for five seconds. Refresh long-running signals before they expire after 30 minutes. Pip removes expired signal files from its signals directory while running. The prefixes `pi-`, `claude-` and `copilot-` follow their respective settings switches.

## Configuration and privacy

When launched from the project's `target/debug` or `target/release` directory, TaskbarPets creates a local `config.toml` from [config.example.toml](../config.example.toml) on first launch. Git ignores the local file. Restart after manual edits.

Installed builds and adapter signals retain the original user directory for compatibility.

- Linux — `~/.config/pip-penguin`
- macOS — `~/Library/Application Support/pip-penguin`
- Windows — `%APPDATA%\pip-penguin`

When enabled, Codex tracking reads local session files sequentially to locate event headers. Database integrations use read-only queries. Adapter sessions write local status files even when their display switch is off. The status command can include active signal IDs, so avoid sensitive job names. Codex logs and Claude hook input can contain conversation text. Pip uses event metadata and does not save prompts or responses or send them to an AI service. Internal agent formats may change. Stale sessions or duplicate reports can cause incorrect activity counts.
