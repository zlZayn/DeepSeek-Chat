# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · **日本語** · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#はじめに)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

[DeepSeek Chat](https://chat.deepseek.com) のための、軽量でネイティブ感のあるデスクトップアプリです。起動するとすぐに会話画面が開き、閉じるとトレイに隠れ、自分で設定したショートカットでどこからでも呼び戻せます。

> 個人的な非公式プロジェクトであり、DeepSeek とは提携していません。すべての商標はそれぞれの所有者に帰属します。

## プレビュー

| メインウィンドウ | 設定 |
| :---: | :---: |
| ![DeepSeek Chat のメインウィンドウ](assets/main-window-light.webp) | ![メインウィンドウの上に表示された設定ポップオーバー](assets/settings-popover-light.webp) |

## 機能

- **ネイティブ感のあるウィンドウ** — 最前面固定、設定、ウィンドウコントロールを備えたコンパクトなカスタムタイトルバー。macOS では、ネイティブ風のトラフィックライトとネイティブなウィンドウドラッグに対応しています。
- **テーマはサイトに追従** — ライト/ダークモードとタイトルバーの配色はサイト自体に由来します。独立したテーマ設定はありません。
- **トレイと起動** — 閉じるとウィンドウはトレイに隠れ、もう一度起動すると再表示されます。「常に最前面に表示」と、ウィンドウを表示せずにログイン時に自動起動する機能はオプションです。
- **グローバルショートカット** — 任意で、設定画面から登録できます。押すと、どこからでもウィンドウを呼び戻せます。
- **12 種類の表示言語** — 簡体字中国語、繁体字中国語（台湾）、繁体字中国語（香港）、英語、スペイン語、日本語、韓国語、フランス語、ドイツ語、ロシア語、ポルトガル語、イタリア語。
- **サイトのすべての機能** — サインイン、ファイルのアップロード、ブラウザーのようなズーム、外部リンクをデフォルトのブラウザーで開く機能を利用できます。
- **柔軟なダウンロード** — 「ダウンロード」フォルダー、または設定で選んだフォルダーに保存できます。名前が重複する場合は連番が付けられ、ダウンロードの状態はアプリ内で通知されます。

## はじめに

最新のビルドは [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest) からダウンロードしてください。

Windows 11 または macOS 13.2 以降でソースからビルドするには、Node.js と Rust をインストールしてください（Windows：MSVC ツールチェーン、macOS：Xcode Command Line Tools）。

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## ライセンス

[MIT License](LICENSE) の下で公開されています。© 2026 zlzayn
