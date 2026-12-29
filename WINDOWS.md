# TaskbarPets on Windows

[Download taskbar-pets.exe (x64)](https://github.com/matdv/taskbar-pets/releases/latest/download/taskbar-pets.exe) · [Install with Scoop](README.md#install)

Save the unsigned EXE in a permanent folder and run it. If needed, install the [WebView2 Evergreen Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).

## Troubleshooting

- **No Settings window** — Right-click the tray icon and choose **TaskbarPets Settings**. If the app is closed, run `.\taskbar-pets.exe setup` from its folder in PowerShell.
- **Pip is hidden** — Choose **Show Pip** in the tray. Check the monitor and try a 60 px bottom offset.
- **Start at login** — Check the box and click **Apply** to register the current path. Verify that TaskbarPets is enabled in **Task Manager → Startup apps**. Windows may delay launch.
- **Startup errors** — Check the log below for `Started at login`, window errors or Rust panic locations. For native crashes, check **Event Viewer → Windows Logs → Application**.

```powershell
Get-Content "$env:LOCALAPPDATA\TaskbarPets\startup.log" -Tail 30
```

Remove private paths before sharing logs. Settings live in `%APPDATA%\pip-penguin`.
