# DeepSeek Chat

**简体中文** · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#开始使用)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

一款轻量、贴近原生体验的 [DeepSeek Chat](https://chat.deepseek.com) 桌面应用。打开后直接进入对话，关闭时收进托盘，按下你设置的快捷键即可从任意位置唤回窗口。

> 非官方个人项目，与 DeepSeek 并无关联。所有商标均归各自权利人所有。

## 预览

| 主窗口 | 设置 |
| :---: | :---: |
| ![DeepSeek Chat 主窗口](assets/main-window-light.webp) | ![主窗口上方的设置弹出面板](assets/settings-popover-light.webp) |

## 功能特性

- **原生质感窗口** — 紧凑的自定义标题栏，带置顶、设置和窗口控制按钮；macOS 上采用原生风格的交通灯按钮，并支持原生窗口拖动。
- **深浅色跟随站点** — 浅色/深色模式与标题栏配色均取自站点本身，没有单独的主题设置。
- **托盘与开机自启** — 关闭窗口时将其隐藏到托盘，再次启动时会重新显示窗口。可选始终置顶与开机自启（自启时不显示窗口）。
- **全局快捷键** — 可选功能，在设置中配置；按下即可从任何位置唤回窗口。
- **十二种界面语言** — 简体中文、繁體中文（中國台灣）、繁體中文（中國香港）、English、Español、日本語、한국어、Français、Deutsch、Русский、Português、Italiano。
- **完整的站点体验** — 登录、上传文件、像浏览器一样缩放页面，外部链接由默认浏览器打开。
- **灵活的下载方式** — 可保存到“下载”文件夹，或在设置中另选下载位置；重名文件会自动编号，并在应用内给出下载状态提示。

## 开始使用

从 [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest) 下载最新版本。

如需在 Windows 11 或 macOS 13.2+ 上从源码构建，请先安装 Node.js 与 Rust（Windows：MSVC 工具链；macOS：Xcode Command Line Tools）：

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## 许可证

本项目基于 [MIT License](LICENSE) 发布。© 2026 zlzayn
