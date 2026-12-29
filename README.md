# TaskbarPets

Pip walks along your taskbar while your coding agents work, waves when they need input and sleeps when they finish. Clicks pass through to the taskbar.

![Pip sleeping, walking, thinking and waving](docs/pip.gif)

**[Download for Windows x64](https://github.com/matdv/taskbar-pets/releases/latest/download/taskbar-pets.exe)** · **[Download for Linux x86-64](https://github.com/matdv/taskbar-pets/releases/latest/download/taskbar-pets-linux-x86_64)** · [Releases and checksums](https://github.com/matdv/taskbar-pets/releases)

## Install

**Windows** — Save `taskbar-pets.exe` in a permanent folder and double-click it. The EXE is unsigned and requires [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). [Windows troubleshooting](WINDOWS.md)

**Scoop** — Run in PowerShell. Use `scoop update taskbar-pets` for updates.

```powershell
scoop bucket add matdv https://github.com/matdv/taskbar-pets.git
scoop install matdv/taskbar-pets
taskbar-pets setup
```

**Linux** — Requires Wayland with Layer Shell, a system tray, WebKitGTK 4.1, GTK3, GTK4, gtk4-layer-shell, Python 3, PyGObject and PyCairo. From the download directory, run

```sh
install -Dm755 taskbar-pets-linux-x86_64 ~/.local/bin/taskbar-pets
~/.local/bin/taskbar-pets setup
```

**Cargo and macOS** — See [Build from source](docs/build.md). macOS support is experimental.

## Set up Pip

1. Open **TaskbarPets Settings** from the tray.
2. Select your monitor and edge. Use **Show on taskbar** to fit the walking range between icons.
3. Choose your agents and click **Apply**. Closing Settings leaves Pip running.

Codex, Hermes, T3 Code and OpenCode work with local session data. For GitHub Copilot, select **Install GitHub Copilot hooks** and start a new session. Claude Code and Pi use [adapters](docs/agents.md).

Tracking is off by default. Pip reads activity locally and does not store prompts or responses. See [agent setup, custom signals and privacy](docs/agents.md).
