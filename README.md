# DeepSeek Chat

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

A quiet, native-feeling desktop window for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation, stays light, and gets out of the way.

## Features

- **Instant launch** — opens `chat.deepseek.com` directly, with no browser chrome or address bar
- **Custom title bar** — pin, settings, and window controls in a single 38px bar; on macOS, traffic-light-style close, minimize, and zoom buttons sit on the left with pin and settings on the right
- **Tray & single instance** — closing hides to the tray; reopening brings the existing window forward; Always on top is also available from the tray (left-click opens the tray menu on macOS and toggles the window on Windows/Linux)
- **Optional global shortcut** — record your own in Settings; none is bound by default; Command/Option are supported on macOS and displayed as ⌘⌃⌥⇧, with Ctrl/Alt used on Windows/Linux
- **Launch at login** — starts silently in the tray when enabled
- **Multilingual settings** — 10 interface languages (Chinese, English, Japanese, Korean, Spanish, French, German, Russian, Portuguese, Italian) chosen from a DSH-style dropdown; follows the system language by default
- **Native web behavior** — login, uploads, and zoom (`Cmd/Ctrl` + `+` / `-` / `0`, `Ctrl` + wheel, or a trackpad pinch) work as in a browser; external links open in your default browser
- **Configurable downloads** — saved to the system Downloads folder by default or to a folder set in Settings on Windows and macOS; duplicate names in that folder get a numeric suffix and an in-page notice reports completion or failure

On macOS, the custom title bar can be dragged with the app's native window-drag command, the native menu provides standard editing shortcuts (including `Cmd+C`/`V`/`X`/`A`/`Q`), `Cmd+,` opens Settings, `Cmd+W` hides the window to the tray, and clicking the Dock icon reopens the window.

## Build

Supported platforms: Windows 11 (WebView2 included) and macOS 13.2+ (WKWebView). Both need Node.js and Rust; Windows needs the MSVC toolchain and macOS needs the Xcode Command Line Tools.

`scripts/build.mjs` is the cross-platform build entry point. `npm install` installs the Tauri CLI, and the npm scripts wrap its tasks (`npm run check`, `test`, `dev`, `build`, `check:js`; `npm run build` equals `bundle`). Cargo runs offline by default (`.cargo/config.toml`); on a fresh machine fetch dependencies once:

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

Skip the `cargo fetch` line when dependencies are already cached. All tasks can be run directly with `node scripts/build.mjs check|test|dev|exe|bundle|check-js`; `npm run tauri` exposes the raw Tauri CLI as an escape hatch.

`bundle` builds with LTO and produces the platform packages under Cargo's target directory (`release/bundle/`; under `CARGO_TARGET_DIR` if set), then archives the current version's installer to `dist/` and prints its SHA-256; older artifacts in `dist/` are listed but left untouched:

- Windows: NSIS installer at `release/bundle/nsis/` (`…-setup.exe`).
- macOS: `.app` and DMG at `release/bundle/macos/` and `release/bundle/dmg/`; the DMG is archived to `dist/`. Without `APPLE_SIGNING_IDENTITY`, macOS builds are ad-hoc signed (`-`) and Gatekeeper may block the first launch (use right-click → Open or allow it in Privacy & Security). For distribution, set a Developer ID `APPLE_SIGNING_IDENTITY` and the notarization environment variables.
- Linux: the script maps `bundle` to `appimage`; Linux support is not yet evaluated.

GitHub Actions runs JavaScript syntax checks and Rust unit tests on Windows and macOS for pushes to `main`, pull requests, and manual dispatch (`.github/workflows/ci.yml`). A manual dispatch also runs a macOS bundle job that uploads the DMG as an artifact.

## Stack

Tauri 2 · Rust · WebView2 / WKWebView · Vanilla HTML/CSS/JS

Maintainer guide → [AGENTS.md](AGENTS.md).
