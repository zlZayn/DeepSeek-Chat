# DeepSeek Chat

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

A quiet, native-feeling desktop window for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation, stays light, and gets out of the way.

## Features

- **Instant launch** — opens `chat.deepseek.com` directly, with no browser chrome or address bar
- **Custom title bar** — pin, settings, and window controls in a single 38px bar
- **Tray & single instance** — closing hides to the tray; reopening brings the existing window forward
- **Optional global shortcut** — record your own in Settings; none is bound by default
- **Launch at login** — starts silently in the tray when enabled
- **Bilingual settings** — Chinese and English, styled after DSH
- **Native web behavior** — login, uploads, downloads, and zoom (`Ctrl` + wheel / `+` / `-`) work as in a browser; external links open in your default browser

## Build

Requires Windows 11, Node.js, and Rust with the MSVC toolchain. WebView2 Runtime ships with Windows 11.

```bash
npm install
npm run build
```

The NSIS installer is produced under Cargo's target directory, at `release/bundle/nsis/`
(by default `src-tauri/target/`; if `CARGO_TARGET_DIR` is set, under that directory).

## Stack

Tauri 2 · Rust · WebView2 · Vanilla HTML/CSS/JS

Maintainer guide → [AGENTS.md](AGENTS.md).
