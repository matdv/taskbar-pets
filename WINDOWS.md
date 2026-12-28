# Install TaskbarPets on Windows

Windows support is experimental. The builds are unsigned. On a work PC, check whether your organization allows this app and its access to local agent activity before installing it.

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
5. Move `taskbar-pets.exe` into **TaskbarPets** and double-click it. If Windows or your company blocks the app, stop and ask IT to review it. If WebView2 is missing, install the Evergreen Runtime from Microsoft or your company software portal.

## Position Pip

1. Open **TaskbarPets Settings**. If it is hidden, click the arrow by the clock and right-click the penguin icon.
2. Choose your **Monitor** and set **Edge** to **Bottom**. Use **Start** and **End** to pick an empty stretch of the taskbar. The preview always walks.
3. Under **Track activity**, check only the tools you want Pip to read. Leave **Start at login** unchecked unless you want automatic startup. Click **Apply**.
4. Pip sleeps until a selected agent starts work. If the taskbar covers Pip, increase **Offset** by the height of the taskbar and click **Apply** again.

Closing Settings leaves Pip running. To stop it, choose **Quit** from the tray menu. To start again, press **Win + R** and enter `%LOCALAPPDATA%\\Programs\\TaskbarPets\\taskbar-pets.exe`.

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

## Cargo reports an SSL connection error at work

The first build downloads packages. A company proxy, an untrusted certificate or an unreachable certificate revocation service can interrupt that step. The text after **Caused by** matters.

1. Check the Windows clock and connect to the company network or VPN as your IT team requires. In the same PowerShell window, run:

```powershell
cargo --version --verbose
cargo fetch --locked --target x86_64-pc-windows-msvc
```

The example targets 64-bit Intel or AMD Windows. For another target, use the host shown by `rustc -vV`. Fetching packages separately helps identify a download failure before compilation.

2. Record the failing hostname and exact error. Remove credentials, tokens and personal paths before sharing logs. Ask IT for the approved Cargo configuration.

| Error mentions | Ask IT to check |
| --- | --- |
| Proxy authentication or HTTP 407 | Proxy address and authentication for command-line programs |
| Unknown issuer, untrusted root or certificate chain | Company root certificates and TLS inspection |
| Revocation or CRL | Access to certificate status services from your network |
| Timeout, reset or generic SSL connect error | Access to the reported host, usually `index.crates.io` or `static.crates.io`, or the approved internal registry |

3. Use your organization's approved mirror, proxy or CA bundle. Cargo supports [HTTP and certificate settings](https://doc.rust-lang.org/cargo/reference/config.html#http). Keep certificate and revocation checks enabled. Keep company settings and credentials out of this repository.
4. Once the dependencies are cached for your target, you can build with `cargo build --release --locked --offline`. Offline mode cannot download missing packages.
