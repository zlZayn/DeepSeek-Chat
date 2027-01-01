# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · **Português** · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#primeiros-passos)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Um aplicativo de desktop leve, com aparência nativa, para o [DeepSeek Chat](https://chat.deepseek.com). Ele abre direto na conversa, ao fechar fica na bandeja do sistema e pode ser trazido de volta de qualquer lugar com o atalho que você escolher.

> Projeto pessoal não oficial, sem vínculo com a DeepSeek. Todas as marcas registradas pertencem aos seus respectivos proprietários.

## Prévia

| Janela principal | Configurações |
| :---: | :---: |
| ![Janela principal do DeepSeek Chat](assets/main-window-light.webp) | ![Painel de configurações sobre a janela principal](assets/settings-popover-light.webp) |

## Recursos

- **Janela com aparência nativa** — barra de título personalizada e compacta, com o botão de fixar, o botão de configurações e os controles da janela; no macOS, os botões de controle no estilo nativo (traffic lights) e o arraste nativo da janela.
- **Tema acompanha o site** — o modo claro/escuro e as cores da barra de título vêm do próprio site; não há ajuste de tema separado.
- **Bandeja e inicialização** — fechar oculta a janela na bandeja do sistema; abrir o aplicativo novamente traz a janela de volta. Opcionalmente, é possível manter a janela sempre no topo e ativar o início silencioso ao entrar no sistema.
- **Atalho global** — opcional e definido em Configurações; pressione-o para trazer a janela de volta de qualquer lugar.
- **Doze idiomas na interface** — chinês simplificado, chinês tradicional (Taiwan), chinês tradicional (Hong Kong), inglês, espanhol, japonês, coreano, francês, alemão, russo, português e italiano.
- **O site por inteiro** — faça login, envie arquivos, use o zoom como em um navegador e abra links externos no seu navegador padrão.
- **Downloads flexíveis** — salve em Downloads ou em uma pasta escolhida em Configurações; nomes duplicados são numerados e o status do download é informado no próprio aplicativo.

## Primeiros passos

Baixe a versão mais recente em [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

Para compilar a partir do código-fonte no Windows 11 ou no macOS 13.2+, instale o Node.js e o Rust (Windows: toolchain MSVC; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Licença

Distribuído sob a [Licença MIT](LICENSE). © 2026 zlzayn
