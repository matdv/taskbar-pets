# TaskbarPets

Pip is a tiny penguin that lives on your taskbar. He waddles while your AI coding agents work, waves when they need input, then jumps twice and falls asleep. The overlay lets clicks pass through.

![Pip sleeping, walking, looking up at bouncing dots and waving next to a question mark](docs/pip.gif)

## Install TaskbarPets

- **Windows** — [Install with Scoop, download the ZIP or build with Cargo](WINDOWS.md). You need the WebView2 Runtime. The prebuilt app works without Rust or Cargo. Windows support is experimental.
- **Linux** — Follow the quick start below. The overlay needs a Wayland desktop with Layer Shell support.
- **macOS** — Follow [Build from source](#build-from-source). Support is experimental.

You can install TaskbarPets and try the walking preview without a coding assistant. Only enable the integrations you want to use.

## Linux quick start

For x86-64, use the [release binary](https://github.com/matdv/taskbar-pets/releases/tag/v0.1.0) with the runtime libraries listed [below](#build-from-source). Quit any running copy before installing. This installs only for your user and leaves your saved settings in place.

```sh
(
  set -eu
  tmp=$(mktemp)
  trap 'rm -f "$tmp"' EXIT
  curl -fL https://github.com/matdv/taskbar-pets/releases/download/v0.1.0/taskbar-pets-linux-x86_64 -o "$tmp"
  echo "2e1802d814117b87527094525b311f5b89f8585ab584799283eb78669a0c8097  $tmp" | sha256sum -c -
  install -Dm755 "$tmp" "$HOME/.local/bin/taskbar-pets"
) && "$HOME/.local/bin/taskbar-pets" setup
```

If you previously ran the app from a checkout, that copy uses the checkout's `config.toml`. Installed copies use `~/.config/pip-penguin/config.toml` by default. Review both before moving settings. If you use login startup or GitHub Copilot hooks, update their executable paths after switching.

Alternatively, with the build requirements installed, run `cargo install --locked --git https://github.com/matdv/taskbar-pets.git --tag v0.1.0` and then `taskbar-pets setup`.

### Run a development checkout

Install Git, [stable Rust with Cargo](https://rustup.rs/) and the Linux packages in the [requirements table](#build-from-source). The helper script needs a systemd user session. If you do not use systemd, follow the manual build steps below.

Open a terminal and run each command in order. The first three should print version numbers.

```sh
git --version
rustc --version
cargo --version
git clone https://github.com/matdv/taskbar-pets.git
cd taskbar-pets
./run-linux.sh
```

Open **TaskbarPets Settings** from the tray and enable the agents you want to track. Choose a monitor, select the top or bottom edge and use the two sliders to mark an empty stretch of the bar. Click **Apply**. The preview always walks, even when your agents are idle.

**Find Pip on the taskbar.** Turn on **Show on taskbar** to outline the walking range in mint, even while Pip sleeps. Adjusting the sliders or position also shows the guide. Click **Apply** to keep the new placement. Turn the guide off or close Settings to restore the saved placement.

Run `./run-linux.sh` again to rebuild and restart after local edits. The walking range is a percentage of screen width. Check it again after changing the bar layout or rearranging displays. Pip cannot detect obstacles automatically.

## Build from source

Install [stable Rust with rustup](https://rustup.rs/). It includes Cargo. Check that `rustc --version` and `cargo --version` work in a new terminal. Install the tools for your platform below. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for platform-specific setup.


| Platform | Requirements |
| --- | --- |
| Linux | Build with a C compiler, pkg-config and development packages for GTK3, WebKitGTK 4.1, Ayatana AppIndicator and librsvg. Run with Wayland, Layer Shell, a system tray, Python 3, PyGObject, PyCairo, GTK4 and gtk4-layer-shell with introspection bindings. |
| Windows | MSVC Build Tools, Windows SDK and WebView2. See [WINDOWS.md](WINDOWS.md). |
| macOS | Xcode Command Line Tools. The transparent window uses Tauri's private macOS API option. |

Download and extract the [source ZIP](https://github.com/matdv/taskbar-pets/archive/refs/heads/main.zip) or use your Git checkout. Open a terminal in the folder containing `Cargo.toml`. The first build needs internet access to download dependencies.

```sh
cargo test --locked
cargo build --release --locked
./target/release/taskbar-pets setup
```

On Windows use `.\target\release\taskbar-pets.exe setup`. For installed use, move the executable to its permanent location before enabling startup at login. Windows and macOS use a transparent Canvas window. If the taskbar, Dock or menu bar covers Pip, adjust the vertical offset. Native window placement on those platforms still needs testing. Builds are unsigned.

## Connect your agents

New configurations start with all agent integrations off. Select tools in Settings and click **Apply**. Existing configurations retain their selections. Custom signals work independently. Pip checks local activity once a second. Multiple active tasks make Pip walk faster. Short tasks may finish between checks.

| Agent | Local source | Limits |
| --- | --- | --- |
| Codex | Session events under `CODEX_HOME` or `~/.codex` | Files modified in the last hour in yesterday's, today's or tomorrow's UTC folder. Older resumed sessions may be missed. |
| Hermes | `state.db` under `HERMES_HOME` or `~/.hermes` | Unexpired turn leases |
| T3 Code | `~/.t3/userdata/statev2.sqlite` or `PIP_T3_DB` | Active turns up to two hours old |
| OpenCode | `~/.local/share/opencode/opencode.db` or `PIP_OPENCODE_DB` | Busy sessions in `session_v2` up to two hours old |
| GitHub Copilot in VS Code and CLI | Shared [user hooks](#github-copilot-in-vs-code-and-cli) | Requires local agent sessions with hook support |
| Claude Code | [Session hooks](adapters/claude.mjs) | Launch with the wrapper below |
| Pi | [Pi extension](adapters/pi.ts) | Requires the `agent_settled` event |

For Claude Code or Pi, install Node.js and the relevant CLI. Launch the session with the matching command. Use absolute adapter paths when working outside this repository.

```sh
node adapters/claude.mjs
pi -e ./adapters/pi.ts
```

The adapters apply only to sessions started this way. They leave global agent settings alone. Run `node --test adapters/test.mjs` with Node.js 24 or later to exercise both adapters.

Pip waves for recognized Codex input requests and Claude Code questions or permission requests. The bouncing dots indicate an estimated thinking pause of at least five seconds after a Codex task starts or a tool returns. Pip does not interpret questions in ordinary response text. Other integrations can send these states explicitly.

### GitHub Copilot in VS Code and CLI

1. Put the executable in its permanent location. Open **Settings** and select **GitHub Copilot (VS Code + CLI)**.
2. Click **Install GitHub Copilot hooks**, then **Apply**. The button creates `taskbar-pets.json` in your Copilot hooks folder. It never replaces an existing file.
3. Start a new [VS Code agent](https://code.visualstudio.com/docs/agent-customization/hooks) or [GitHub Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks) session. Send a prompt. Pip walks when the prompt is submitted and rests when the agent stops. Inline completions, web chat and remote agents are outside this integration.

The hooks run the local TaskbarPets executable. Copilot passes event data that can include prompts and tool output. Pip extracts session metadata and stores a short status per session. A session without a stop event can remain active for up to 30 minutes after its last signal.

Unchecking the box stops displaying activity. To stop the hooks themselves, delete only `taskbar-pets.json` from `~/.copilot/hooks/` (Windows: `%USERPROFILE%\.copilot\hooks`) or the `hooks` folder under `COPILOT_HOME`, then start a new session. If you move the executable, remove that file and install the hooks again.

### Custom integrations

Run `taskbar-pets status` for JSON output when the executable is on your PATH. Console output is limited in Windows GUI builds. Give each concurrent job a unique ID of up to 63 letters, digits, hyphens or underscores.

```sh
taskbar-pets signal build-1 busy
taskbar-pets signal build-1 thinking
taskbar-pets signal build-1 wait
taskbar-pets signal build-1 idle
```

Send `error` to show a failure for five seconds. Refresh long-running signals before they expire after 30 minutes. Pip removes expired signal files from its signals directory while running. The prefixes `pi-`, `claude-` and `copilot-` follow their respective settings switches.

## Configuration and privacy

When launched from the project's `target/debug` or `target/release` directory, TaskbarPets creates a local `config.toml` from [config.example.toml](config.example.toml) on first launch. Git ignores the local file. Restart after manual edits.

Installed builds and adapter signals retain the original user directory for compatibility.

- Linux — `~/.config/pip-penguin`
- macOS — `~/Library/Application Support/pip-penguin`
- Windows — `%APPDATA%\pip-penguin`

When enabled, Codex tracking reads local session files sequentially to locate event headers. Database integrations use read-only queries. Adapter sessions write local status files even when their display switch is off. The status command can include active signal IDs, so avoid sensitive job names. Codex logs and Claude hook input can contain conversation text. Pip uses event metadata and does not save prompts or responses or send them to an AI service. Internal agent formats may change. Stale sessions or duplicate reports can cause incorrect activity counts.

## Artwork

Pip is the only bundled pet. The [Linux drawing code](src/skins/penguin.py) and [Canvas drawing code](ui/skins/penguin.js) are separate from motion and activity detection. Run `python3 docs/preview.py` with PyCairo and Pillow to regenerate the animated preview.
