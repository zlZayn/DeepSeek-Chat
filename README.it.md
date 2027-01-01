# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · **Italiano**

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#per-iniziare)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Un'applicazione desktop leggera, dall'aspetto nativo, per [DeepSeek Chat](https://chat.deepseek.com). Si apre direttamente sulla conversazione, alla chiusura si nasconde nell'area di notifica e si può richiamare da qualsiasi punto con la scorciatoia che scegli.

> Progetto personale non ufficiale, non affiliato a DeepSeek. Tutti i marchi appartengono ai rispettivi proprietari.

## Anteprima

| Finestra principale | Impostazioni |
| :---: | :---: |
| ![Finestra principale di DeepSeek Chat](assets/main-window-light.webp) | ![Pannello delle impostazioni sovrapposto alla finestra principale](assets/settings-popover-light.webp) |

## Funzionalità

- **Finestra dall'aspetto nativo** — barra del titolo personalizzata e compatta con il pulsante Sempre in primo piano, quello delle Impostazioni e i controlli della finestra; su macOS, pulsanti semaforo in stile nativo e trascinamento nativo della finestra.
- **Il tema segue il sito** — la modalità chiaro/scuro e i colori della barra del titolo provengono dal sito stesso; non esiste un'impostazione separata per il tema.
- **Area di notifica e avvio** — alla chiusura la finestra viene nascosta nell'area di notifica; avviando di nuovo l'app, la finestra ricompare. Sempre in primo piano e avvio silenzioso all'accesso sono facoltativi.
- **Scorciatoia globale** — facoltativa e impostata nelle Impostazioni; premendola, la finestra viene richiamata da qualsiasi punto.
- **Dodici lingue dell'interfaccia** — cinese semplificato, cinese tradizionale (Taiwan), cinese tradizionale (Hong Kong), inglese, spagnolo, giapponese, coreano, francese, tedesco, russo, portoghese e italiano.
- **Il sito completo** — accedi, carica i file, usa lo zoom come in un browser e apri i link esterni nel browser predefinito.
- **Download flessibili** — salva nella cartella Download o in una cartella scelta nelle Impostazioni; i nomi duplicati vengono numerati e lo stato dei download viene notificato all'interno dell'app.

## Per iniziare

Scarica l'ultima build da [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

Per compilare dai sorgenti su Windows 11 o macOS 13.2+, installa Node.js e Rust (Windows: toolchain MSVC; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Licenza

Rilasciato con la [licenza MIT](LICENSE). © 2026 zlzayn
