# DeepSeek Chat

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

A quiet, native-feeling desktop window for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation, stays light, and gets out of the way.

## Features

- **Instant launch** — opens `chat.deepseek.com` directly, with no browser chrome or address bar
- **Custom title bar** — pin, settings, and window controls in a single 38px bar
- **Tray & single instance** — closing hides to the tray; reopening brings the existing window forward; Always on top is also available from the tray
- **Optional global shortcut** — record your own in Settings; none is bound by default
- **Launch at login** — starts silently in the tray when enabled
- **Multilingual settings** — 10 interface languages (Chinese, English, Japanese, Korean, Spanish, French, German, Russian, Portuguese, Italian) chosen from a DSH-style dropdown; follows the system language by default
- **Native web behavior** — login, uploads, and zoom (`Ctrl` + wheel / `+` / `-`) work as in a browser; external links open in your default browser
- **Configurable downloads** — saved to the system Downloads folder by default or to a folder set in Settings; duplicate names in that folder get a numeric suffix and an in-page notice reports completion or failure

## Build

Requires Windows 11, Node.js, and Rust with the MSVC toolchain. WebView2 Runtime ships with Windows 11.

The build entry point is `scripts/build.ps1`; `npm run build` wraps its `bundle` task, and `npm install` installs the Tauri CLI. Cargo runs offline by default (`.cargo/config.toml`); on a fresh machine fetch dependencies once:

```powershell
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

Skip the `cargo fetch` line when dependencies are already cached. Use `.\scripts\build.ps1 check|test|dev|exe|bundle` for the other tasks; `npm run tauri` exposes the raw Tauri CLI as an escape hatch.

GitHub Actions runs JavaScript syntax checks and Rust unit tests on pushes to `main`, pull requests, and manual dispatch (`.github/workflows/ci.yml`).

`bundle` builds with LTO and creates the NSIS installer under Cargo's target directory, at `release/bundle/nsis/` (by default `src-tauri/target/`; if `CARGO_TARGET_DIR` is set, under that directory). It copies the installer for the current version to `dist/` in the repository root and prints its SHA-256; older installers already in `dist/` are listed but left untouched.

## Stack

Tauri 2 · Rust · WebView2 · Vanilla HTML/CSS/JS

Maintainer guide → [AGENTS.md](AGENTS.md).
