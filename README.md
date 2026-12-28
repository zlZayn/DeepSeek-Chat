# DeepSeek Chat

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

A quiet, native-feeling desktop window for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation, stays lightweight, and gets out of the way.

## Features

- **Custom title bar** — pin, settings, and window controls in a single 38px bar; on macOS, traffic-light-style close, minimize, and zoom buttons sit on the left with pin and settings on the right
- **Tray, single instance & autostart** — closing hides to the tray; reopening brings the existing window forward; always on top is available from the tray; launch at login starts silently in the tray. On macOS, left-clicking opens the tray menu; on Windows, it toggles the window
- **Optional global shortcut** — record your own in Settings; none is bound by default. Recording suspends the current shortcut so keystrokes reach Settings; pressing it hides the window and Settings together when the window is in front or Settings is open, otherwise brings the window back. macOS records `Command`/`Option` and displays `⌘⌃⌥⇧`; Windows records `Ctrl`/`Alt`
- **Multilingual interface** — Simplified Chinese, Traditional Chinese (Taiwan), Traditional Chinese (Hong Kong), English, Spanish, Japanese, Korean, French, German, Russian, Portuguese, and Italian; follows your system language by default (Traditional Chinese locales pick the Taiwan or Hong Kong variant) and can be changed in Settings
- **Native web behavior** — login, uploads, and zoom (`Cmd/Ctrl` + `+` / `-` / `0`, `Ctrl` + wheel, or a trackpad pinch) work as in a browser; external links open in your default browser
- **Configurable downloads** — files are saved to your Downloads folder by default, or to a folder chosen in Settings (with a system folder picker); duplicate names get a numeric suffix, and an in-page notice reports when a download finishes or fails

On macOS, drag the custom title bar like a native window. The menu bar provides standard editing commands (`Cmd+C/V/X/A`), `Cmd+Q` to quit, `Cmd+,` for Settings, and `Cmd+W` to hide the window to the tray; clicking the Dock icon reopens it.

## Build

Supported platforms: Windows 11 (WebView2) and macOS 13.2+ (WKWebView). Both require Node.js and Rust; Windows needs the MSVC toolchain and macOS needs the Xcode Command Line Tools.

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

Skip the `cargo fetch` line when dependencies are already cached. `scripts/build.mjs` handles `check`, `test`, `dev`, `exe`, `bundle`, and `check-js`; the npm scripts wrap the common tasks, with `npm run build` mapping to `bundle`, and `npm run tauri` exposing the raw Tauri CLI.

`bundle` builds with LTO, copies the current version's installer (or DMG on macOS) to `dist/`, and prints its SHA-256. On macOS, packages are ad-hoc signed unless `APPLE_SIGNING_IDENTITY` is set, so Gatekeeper may block the first launch: allow it under System Settings → Privacy & Security (right-click → Open works on older macOS versions). For distribution, sign with a Developer ID and notarize.

## Stack

Tauri 2 · Rust · WebView2 / WKWebView · Vanilla HTML/CSS/JS

Maintainer and release guide → [AGENTS.md](AGENTS.md).

## License

Released under the [MIT License](LICENSE). © 2026 zlzayn
