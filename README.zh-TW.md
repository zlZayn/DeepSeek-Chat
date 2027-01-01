# DeepSeek Chat

[简体中文](README.zh-CN.md) · **繁體中文（中國台灣）** · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#開始使用)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

專為 [DeepSeek Chat](https://chat.deepseek.com) 打造的輕量桌面應用程式，操作手感宛如原生應用。開啟後直接進入對話，關閉時會隱藏到系統匣；在任何地方按下你設定的快速鍵，就能把視窗喚回。

> 非官方的個人專案，與 DeepSeek 並無關聯。所有商標均歸各自所有人所有。

## 預覽

| 主視窗 | 設定 |
| :---: | :---: |
| ![DeepSeek Chat 主視窗](assets/main-window-light.webp) | ![重疊於主視窗的設定彈出式視窗](assets/settings-popover-light.webp) |

## 功能

- **宛如原生的視窗** — 精巧的自訂標題列，包含置頂、設定與視窗控制按鈕；在 macOS 上則採用原生樣式的紅綠燈按鈕，並支援原生視窗拖曳。
- **主題跟隨網站** — 淺色/深色模式與標題列配色皆取自網站本身；沒有獨立的主題設定。
- **系統匣與啟動** — 關閉視窗時會將其隱藏到系統匣，再次啟動應用程式，視窗就會重新顯示。可選擇啟用最上層顯示與登入時自動啟動（不顯示視窗）。
- **全域快速鍵** — 為選用功能，可於「設定」中設定；按下後即可從任何地方喚回視窗。
- **十二種介面語言** — 簡體中文、繁體中文（中國台灣）、繁體中文（中國香港）、英文、西班牙文、日文、韓文、法文、德文、俄文、葡萄牙文與義大利文。
- **完整的網站功能** — 登入、上傳檔案、像瀏覽器一樣縮放頁面，並以預設瀏覽器開啟外部連結。
- **彈性的下載方式** — 可儲存到「下載」資料夾或「設定」中所選的資料夾；重複的檔名會加上編號，下載狀態則會在應用程式內通知。

## 開始使用

從 [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest) 下載最新版本。

若要在 Windows 11 或 macOS 13.2 以上版本從原始碼建置，請先安裝 Node.js 與 Rust（Windows：MSVC 工具鏈；macOS：Xcode Command Line Tools）：

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## 授權條款

本專案以 [MIT 授權條款](LICENSE) 發布。© 2026 zlzayn
