# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · **English** · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#get-started)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

A lightweight, native-feeling desktop app for [DeepSeek Chat](https://chat.deepseek.com). It opens straight to the conversation, closes to the tray, and comes back from anywhere at a shortcut you choose.

> Unofficial personal project, not affiliated with DeepSeek. All trademarks belong to their respective owners.

## Preview

| Main window | Settings |
| :---: | :---: |
| ![DeepSeek Chat main window](assets/main-window-light.webp) | ![Settings popover over the main window](assets/settings-popover-light.webp) |

## Features

- **Native-feeling window** — compact custom title bar with pin, settings, and window controls; on macOS, native-style traffic lights and native window dragging.
- **Theme follows the site** — light/dark mode and the title bar's colors come from the site itself; there is no separate theme setting.
- **Tray & startup** — closing hides the window to the tray; launching again brings it back. Optional always on top and silent start at login.
- **Global shortcut** — optional and set in Settings; press it to bring the window back from anywhere.
- **Twelve interface languages** — Simplified Chinese, Traditional Chinese (Taiwan), Traditional Chinese (Hong Kong), English, Spanish, Japanese, Korean, French, German, Russian, Portuguese, and Italian.
- **The full site** — sign in, upload files, zoom like a browser, and open external links in your default browser.
- **Flexible downloads** — save to Downloads or a folder chosen in Settings; duplicate names are numbered, and download status is announced in-app.

## Get started

Download the latest build from [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

To build from source on Windows 11 or macOS 13.2+, install Node.js and Rust (Windows: MSVC toolchain; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## License

Released under the [MIT License](LICENSE). © 2026 zlzayn
