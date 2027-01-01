# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · **繁體中文（中國香港）** · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#開始使用)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

一款輕巧、操作手感貼近原生的 [DeepSeek Chat](https://chat.deepseek.com) 桌面應用程式。開啟後直接進入對話，關閉時會隱藏至系統匣，之後在任何地方按下你自訂的快捷鍵，即可重新顯示視窗。

> 非官方個人項目，與 DeepSeek 並無關聯。所有商標均歸各自擁有人所有。

## 預覽

| 主視窗 | 設定 |
| :---: | :---: |
| ![DeepSeek Chat 主視窗](assets/main-window-light.webp) | ![主視窗上的設定彈出面板](assets/settings-popover-light.webp) |

## 功能

- **貼近原生體驗的視窗** — 小巧的自訂標題列，包含置頂、設定及視窗控制按鈕；在 macOS 上則具備原生風格的交通燈按鈕及原生視窗拖曳功能。
- **主題跟隨網站** — 淺色/深色模式及標題列配色均來自網站本身；並無獨立的主題設定。
- **系統匣與啟動** — 關閉視窗時會將其隱藏至系統匣，再次啟動應用程式便會重新顯示視窗。最上層顯示與登入時自動啟動（不顯示視窗）均為選用功能。
- **全域快捷鍵** — 屬選用功能，可在設定中指定；按下後即可從任何地方重新顯示視窗。
- **十二種介面語言** — 簡體中文、繁體中文（中國台灣）、繁體中文（中國香港）、英文、西班牙文、日文、韓文、法文、德文、俄文、葡萄牙文及意大利文。
- **完整的網站功能** — 登入、上載檔案、像瀏覽器般縮放，並以預設瀏覽器開啟外部連結。
- **靈活的下載方式** — 可儲存至「下載」資料夾或在設定中選取的資料夾；檔案名稱重複時會加上編號，下載狀態亦會在應用程式內通知你。

## 開始使用

請到 [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest) 下載最新版本。

如要在 Windows 11 或 macOS 13.2+ 上從原始碼建構，請先安裝 Node.js 及 Rust（Windows：MSVC 工具鏈；macOS：Xcode Command Line Tools）：

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## 授權條款

本軟件以 [MIT 授權條款](LICENSE) 發佈。© 2026 zlzayn
