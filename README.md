# DeepSeek Chat

A lightweight, native-feeling desktop app for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation; close it to the tray, and a global shortcut brings it back from anywhere.

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

## Preview

| Main window | Settings |
| :---: | :---: |
| ![DeepSeek Chat main window](assets/main-window-light.webp) | ![Settings popover over the main window](assets/settings-popover-light.webp) |

## Features

- **Native-feeling window** — compact custom title bar with pin, settings, and window controls; on macOS, native-style traffic lights and native window dragging.
- **Tray & startup** — closing hides to the tray; single-instance reopen, always on top, and silent launch at login.
- **Global shortcut** — optional, recorded in Settings; recording pauses the current shortcut so it can be captured cleanly.
- **Twelve languages** — Simplified Chinese, Traditional Chinese (Taiwan), Traditional Chinese (Hong Kong), English, Spanish, Japanese, Korean, French, German, Russian, Portuguese, and Italian.
- **Real web behavior** — sign-in, uploads, browser-style zoom, and external links opening in your default browser.
- **Flexible downloads** — Downloads folder by default or a folder chosen in Settings, with duplicate-name handling and in-page notices.

## Get started

Download the latest build from [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

To build from source on Windows 11 or macOS 13.2+, install Node.js and Rust (Windows: MSVC toolchain; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

Maintainer commands and automation → [package.json](package.json) and [CI workflows](.github/workflows/ci.yml). Design tradeoffs → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

Released under the [MIT License](LICENSE). © 2026 zlzayn
