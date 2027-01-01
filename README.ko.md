# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · **한국어** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Русский](README.ru.md) · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#시작하기)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

가볍고 네이티브 느낌의 [DeepSeek Chat](https://chat.deepseek.com) 데스크톱 앱입니다. 실행하면 곧바로 대화 화면이 열리고, 창을 닫으면 트레이로 숨겨지며, 직접 정한 단축키를 누르면 어디서든 창이 다시 나타납니다.

> 비공식 개인 프로젝트이며 DeepSeek과 제휴 관계가 없습니다. 모든 상표는 각 소유자에게 귀속됩니다.

## 미리보기

| 메인 창 | 설정 |
| :---: | :---: |
| ![DeepSeek Chat 메인 창](assets/main-window-light.webp) | ![메인 창 위에 열린 설정 팝오버](assets/settings-popover-light.webp) |

## 주요 기능

- **네이티브 느낌의 창** — 항상 위에 표시, 설정, 창 제어 버튼을 갖춘 간결한 사용자 지정 타이틀 바를 제공합니다. macOS에서는 네이티브 스타일의 신호등 버튼과 네이티브 창 드래그를 지원합니다.
- **테마는 사이트를 따릅니다** — 라이트/다크 모드와 타이틀 바 색상은 사이트 자체에서 가져오며, 별도의 테마 설정은 없습니다.
- **트레이 및 자동 실행** — 창을 닫으면 트레이로 숨겨지고, 다시 실행하면 창이 나타납니다. ‘항상 위에 표시’와 ‘로그인 시 자동 실행’은 선택 사항이며, 자동 실행 시에는 창을 띄우지 않습니다.
- **전역 단축키** — 선택 사항이며 설정에서 지정합니다. 어디서든 이 단축키를 누르면 창이 다시 나타납니다.
- **12개 인터페이스 언어** — 简体中文, 繁體中文（中國台灣）, 繁體中文（中國香港）, English, Español, 日本語, 한국어, Français, Deutsch, Русский, Português, Italiano.
- **사이트 전체 기능** — 로그인, 파일 업로드, 브라우저처럼 확대/축소, 외부 링크를 기본 브라우저에서 열기를 모두 지원합니다.
- **유연한 다운로드** — ‘다운로드’ 폴더나 설정에서 선택한 폴더에 저장합니다. 이름이 겹치면 번호가 붙으며, 다운로드 상태는 앱 안에서 알려 줍니다.

## 시작하기

최신 빌드는 [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)에서 내려받을 수 있습니다.

Windows 11 또는 macOS 13.2 이상에서 소스 코드로 빌드하려면 Node.js와 Rust를 설치하세요(Windows: MSVC 툴체인, macOS: Xcode Command Line Tools).

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## 라이선스

[MIT 라이선스](LICENSE)로 배포됩니다. © 2026 zlzayn
