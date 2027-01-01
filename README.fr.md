# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Français** · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#prise-en-main)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Une application de bureau légère, au rendu natif, pour [DeepSeek Chat](https://chat.deepseek.com). Elle s’ouvre directement sur la conversation, se masque dans la zone de notification à la fermeture et revient depuis n’importe où grâce au raccourci de votre choix.

> Projet personnel non officiel, non affilié à DeepSeek. Toutes les marques appartiennent à leurs propriétaires respectifs.

## Aperçu

| Fenêtre principale | Paramètres |
| :---: | :---: |
| ![Fenêtre principale de DeepSeek Chat](assets/main-window-light.webp) | ![Panneau des paramètres superposé à la fenêtre principale](assets/settings-popover-light.webp) |

## Fonctionnalités

- **Fenêtre au rendu natif** — barre de titre personnalisée et compacte avec épinglage, paramètres et boutons de contrôle de la fenêtre ; sur macOS, boutons colorés au style natif et déplacement natif de la fenêtre.
- **Thème assorti au site** — le mode clair/sombre et les couleurs de la barre de titre proviennent du site lui-même ; il n’existe aucun paramètre de thème distinct.
- **Zone de notification et démarrage** — à la fermeture, la fenêtre est masquée dans la zone de notification ; un nouveau lancement la fait réapparaître. En option : toujours au premier plan et démarrage silencieux à l’ouverture de session.
- **Raccourci global** — facultatif et défini dans les Paramètres ; appuyez dessus pour faire revenir la fenêtre depuis n’importe où.
- **Douze langues d’interface** — chinois simplifié, chinois traditionnel (Taïwan), chinois traditionnel (Hong Kong), anglais, espagnol, japonais, coréen, français, allemand, russe, portugais et italien.
- **Le site dans son intégralité** — connectez-vous, téléversez des fichiers, zoomez comme dans un navigateur et ouvrez les liens externes dans votre navigateur par défaut.
- **Téléchargements flexibles** — enregistrez vos fichiers dans le dossier Téléchargements ou dans un dossier choisi dans les Paramètres ; les noms en double sont numérotés et l’état des téléchargements est annoncé dans l’application.

## Prise en main

Téléchargez la dernière version depuis [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

Pour compiler depuis les sources sous Windows 11 ou macOS 13.2+, installez Node.js et Rust (Windows : chaîne d’outils MSVC ; macOS : Xcode Command Line Tools) :

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Licence

Publié sous la [licence MIT](LICENSE). © 2026 zlzayn
