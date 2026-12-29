# Build TaskbarPets

Install [stable Rust](https://rustup.rs/) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform.

- **Windows** — MSVC Build Tools, Windows SDK and WebView2.
- **Linux** — GTK3, WebKitGTK 4.1, Ayatana AppIndicator and librsvg development packages, plus the [runtime dependencies](../README.md#install).
- **macOS** — Xcode Command Line Tools. The transparent window uses Tauri's private macOS API option.

## Cargo install

```sh
cargo install --locked --git https://github.com/matdv/taskbar-pets.git
taskbar-pets setup
```

Append `--tag v0.1.1` to the install command to select that release.

## Development

```sh
cargo test --locked
cargo build --release --locked
./target/release/taskbar-pets setup
```

On Windows, run `.\target\release\taskbar-pets.exe setup`. On Linux with systemd, `./run-linux.sh` builds and restarts a development copy. Checkout builds use the repository's ignored `config.toml`.

## Release

From a clean, up-to-date `main` on Linux with Python 3.11+, run `./release.sh X.Y.Z` with the next stable version. It updates Cargo, runs tests and pushes the commit and tag together.

A pushed `vX.Y.Z` tag must match the Cargo version and point to a commit on `main`. After Windows and Linux tests and builds pass, GitHub Actions publishes both binaries and SHA-256 checksums, verifies the downloads and updates the Scoop manifest on `main`. Pull that commit before the next release.
