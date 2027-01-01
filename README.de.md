# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · **Deutsch** · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#erste-schritte)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Eine schlanke Desktop-App mit nativem Bediengefühl für [DeepSeek Chat](https://chat.deepseek.com). Sie öffnet sich direkt im Chat, wird beim Schließen in den Systemtray ausgeblendet und lässt sich von überall mit einem selbst gewählten Tastenkürzel zurückholen.

> Inoffizielles Privatprojekt, nicht mit DeepSeek verbunden. Alle Marken sind Eigentum ihrer jeweiligen Inhaber.

## Vorschau

| Hauptfenster | Einstellungen |
| :---: | :---: |
| ![Hauptfenster von DeepSeek Chat](assets/main-window-light.webp) | ![Einstellungs-Popover über dem Hauptfenster](assets/settings-popover-light.webp) |

## Funktionen

- **Fenster mit nativem Bediengefühl** — kompakte, benutzerdefinierte Titelleiste mit Anheften, Einstellungen und Fenstersteuerung; unter macOS Ampelknöpfe im nativen Stil und natives Verschieben des Fensters.
- **Design folgt der Website** — Hell-/Dunkelmodus und die Farben der Titelleiste stammen von der Website selbst; eine separate Design-Einstellung gibt es nicht.
- **Systemtray & Autostart** — Schließen blendet das Fenster in den Systemtray aus; ein erneuter Start holt es zurück. Optional: immer im Vordergrund und stiller Start bei der Anmeldung.
- **Globales Tastenkürzel** — optional und in den Einstellungen festlegbar; ein Druck darauf holt das Fenster von überall zurück.
- **Zwölf Sprachen der Benutzeroberfläche** — Chinesisch (vereinfacht), Chinesisch (traditionell, Taiwan), Chinesisch (traditionell, Hongkong), Englisch, Spanisch, Japanisch, Koreanisch, Französisch, Deutsch, Russisch, Portugiesisch und Italienisch.
- **Die komplette Website** — anmelden, Dateien hochladen, wie im Browser zoomen und externe Links im Standardbrowser öffnen.
- **Flexible Downloads** — in den Downloads-Ordner oder in einen in den Einstellungen gewählten Ordner speichern; doppelte Namen werden nummeriert und der Downloadstatus wird in der App gemeldet.

## Erste Schritte

Laden Sie die neueste Version von [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest) herunter.

Um die App unter Windows 11 oder macOS 13.2+ aus dem Quellcode zu erstellen, installieren Sie Node.js und Rust (Windows: MSVC-Toolchain; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Lizenz

Veröffentlicht unter der [MIT-Lizenz](LICENSE). © 2026 zlzayn
