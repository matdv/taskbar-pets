# Install TaskbarPets on Windows

Windows support is experimental. The builds are unsigned.

## What you need

| How you want to install | Requirements |
| --- | --- |
| Download the app | Windows, [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/), and a GitHub account to download the ZIP. No Rust, Cargo, terminal or AI assistant required. |
| Build from source | WebView2, Rust with Cargo, Microsoft C++ Build Tools, a Windows SDK and access to a Rust package registry. See [Build from source](#build-from-source). |

You can try the Settings preview without any coding agents. The optional Claude Code and Pi adapters also need Node.js and the corresponding agent. See [Connect your agents](README.md#connect-your-agents).

## Download and start the app

1. Sign in to GitHub. Open [Desktop builds](https://github.com/matdv/taskbar-pets/actions/workflows/desktop.yml) and choose a successful run with a green check on the **main** branch.
2. Scroll down to **Artifacts**. Click **taskbar-pets-windows-latest**. If the download has expired, try a newer successful run.
3. In **Downloads**, right-click the ZIP and choose **Extract All**. Open the extracted folder.
4. In a second File Explorer window, enter `%LOCALAPPDATA%\\Programs` in the address bar. Create the **Programs** folder under `%LOCALAPPDATA%` if needed. Create a **TaskbarPets** folder inside **Programs**.
5. Move `taskbar-pets.exe` into **TaskbarPets** and double-click it. If WebView2 is missing, install the Evergreen Runtime from Microsoft.

## Position Pip

1. Open **TaskbarPets Settings**. If it is hidden, click the arrow by the clock and right-click the penguin icon.
2. Choose your **Monitor** and set **Edge** to **Bottom**. Use **Start** and **End** to pick an empty stretch of the taskbar. Turn on **Show on taskbar** to see the actual range while Pip sleeps. Moving a slider also shows the guide.
3. Under **Track activity**, check only the tools you want Pip to read. For GitHub Copilot, [install the shared VS Code and CLI hooks](README.md#github-copilot-in-vs-code-and-cli). Leave **Start at login** unchecked unless you want automatic startup. Click **Apply**.
4. Pip sleeps until a selected agent starts work. If the taskbar covers Pip, increase **Offset** by the height of the taskbar and click **Apply** again.

Closing Settings leaves Pip running. To stop it, choose **Quit** from the tray menu. To start again, press **Win + R** and enter `%LOCALAPPDATA%\\Programs\\TaskbarPets\\taskbar-pets.exe`.

## Start at login

Keep the EXE in a permanent folder. Check **Start at login** and click **Apply**. Repeat after moving the EXE, even if the box is already checked. TaskbarPets verifies the command for your Windows account. If Windows has disabled it, open **Task Manager → Startup apps** and enable TaskbarPets.

Sign out and back in. Windows can delay startup. A login launch writes `Started at login` to the log below. With saved settings, look for Pip and the tray icon. The Settings window normally stays hidden.

## Pip disappears or Settings does not open

Pip lets clicks pass through to the taskbar. When the foreground window changes, TaskbarPets checks whether the Windows taskbar is covering Pip and raises Pip without taking focus. A one-second check covers missed events. If the process is still running, right-click the tray icon and choose **Show Pip**. If the taskbar covers Pip again, try **Bottom** with an **Offset** of 60 px and click **Apply**. Adjust the offset for your display.

If the process has exited, open PowerShell in the folder containing the EXE and run `.\taskbar-pets.exe setup` to request Settings at launch. To read recent diagnostics, run

```powershell
Get-Content "$env:LOCALAPPDATA\TaskbarPets\startup.log" -Tail 30
```

The local log records startup steps, window errors and Rust panic locations. It resets after exceeding 256 KiB. A successful window request cannot confirm that Pip is visible above other windows. Failures before logging starts and native crashes may only appear in **Event Viewer → Windows Logs → Application**. When reporting a bug, include the Windows version, the last few log lines and whether the process stayed running. Remove private paths before sharing.

## Build from source

Skip this section if you downloaded the EXE.

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/). Select **Desktop development with C++** and include a Windows SDK. Install the WebView2 Runtime if needed. See [Tauri's Windows prerequisites](https://v2.tauri.app/start/prerequisites/).
2. Install [Rust using rustup](https://rustup.rs/) with the default stable MSVC toolchain. This includes Cargo, the tool that downloads dependencies and builds the app.
3. Open the [repository](https://github.com/matdv/taskbar-pets), select **Code → Download ZIP** and extract it. Open the folder containing `Cargo.toml`. Type `powershell` in the File Explorer address bar and press Enter.
4. Run each command separately. Stop if a command fails. The first two commands should print version numbers.

```powershell
rustc --version
cargo --version
cargo test --locked
cargo build --release --locked
```

5. Quit any running copy from the tray. Open `target\\release` and follow steps 4 and 5 of [Download and start the app](#download-and-start-the-app) with your new EXE.

## Cargo reports an SSL connection error

The first build downloads packages. A proxy, an untrusted certificate or an unreachable certificate revocation service can interrupt that step. The text after **Caused by** matters.

1. Check the Windows clock and your network connection. In the same PowerShell window, run:

```powershell
cargo --version --verbose
cargo fetch --locked --target x86_64-pc-windows-msvc
```

The example targets 64-bit Intel or AMD Windows. For another target, use the host shown by `rustc -vV`. Fetching packages separately helps identify a download failure before compilation.

2. Record the failing hostname and exact error. Remove credentials, tokens and personal paths before sharing logs.

| Error mentions | What to check |
| --- | --- |
| Proxy authentication or HTTP 407 | Proxy address and authentication for command-line programs |
| Unknown issuer, untrusted root or certificate chain | Trusted root certificates and TLS inspection |
| Revocation or CRL | Access to certificate status services from your network |
| Timeout, reset or generic SSL connect error | Access to the reported host, usually `index.crates.io` or `static.crates.io`, or the approved internal registry |

3. Use a trusted mirror, proxy or CA bundle. Cargo supports [HTTP and certificate settings](https://doc.rust-lang.org/cargo/reference/config.html#http). Keep certificate and revocation checks enabled. Keep local settings and credentials out of this repository.
4. Once the dependencies are cached for your target, you can build with `cargo build --release --locked --offline`. Offline mode cannot download missing packages.
