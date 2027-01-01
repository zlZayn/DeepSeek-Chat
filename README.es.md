# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · **Español** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#primeros-pasos)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Una aplicación de escritorio ligera y con aspecto nativo para [DeepSeek Chat](https://chat.deepseek.com). Se abre directamente en la conversación, se oculta en la bandeja del sistema al cerrar la aplicación y se puede recuperar desde cualquier lugar con el atajo que elijas.

> Proyecto personal no oficial, no afiliado a DeepSeek. Todas las marcas comerciales pertenecen a sus respectivos propietarios.

## Vista previa

| Ventana principal | Configuración |
| :---: | :---: |
| ![Ventana principal de DeepSeek Chat](assets/main-window-light.webp) | ![Panel de configuración superpuesto a la ventana principal](assets/settings-popover-light.webp) |

## Funciones

- **Ventana con aspecto nativo** — barra de título personalizada y compacta con botón para fijar, botón de configuración y controles de ventana; en macOS, botones de semáforo de estilo nativo y arrastre nativo de la ventana.
- **El tema sigue al sitio** — el modo claro/oscuro y los colores de la barra de título provienen del propio sitio; no existe un ajuste de tema independiente.
- **Bandeja y arranque** — al cerrar, la ventana se oculta en la bandeja del sistema; al volver a abrir la aplicación, reaparece. Siempre visible y arranque silencioso al iniciar sesión son opcionales.
- **Atajo de teclado global** — opcional y se configura en Configuración; presiónalo para recuperar la ventana desde cualquier lugar.
- **Doce idiomas de interfaz** — chino simplificado, chino tradicional (Taiwán), chino tradicional (Hong Kong), inglés, español, japonés, coreano, francés, alemán, ruso, portugués e italiano.
- **El sitio al completo** — inicia sesión, sube archivos, haz zoom como en un navegador y abre los enlaces externos en tu navegador predeterminado.
- **Descargas flexibles** — guarda en Descargas o en la carpeta que elijas en Configuración; los nombres duplicados se numeran y el estado de las descargas se notifica dentro de la aplicación.

## Primeros pasos

Descarga la última versión desde [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

Para compilar desde el código fuente en Windows 11 o macOS 13.2+, instala Node.js y Rust (Windows: cadena de herramientas MSVC; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Licencia

Publicado bajo la [licencia MIT](LICENSE). © 2026 zlzayn
