# DeepSeek Chat

[简体中文](README.zh-CN.md) · [繁體中文（中國台灣）](README.zh-TW.md) · [繁體中文（中國香港）](README.zh-HK.md) · [English](README.md) · [Español](README.es.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Русский** · [Português](README.pt-BR.md) · [Italiano](README.it.md)

[![CI](https://img.shields.io/github/actions/workflow/status/zlZayn/DeepSeek-Chat/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zlZayn/DeepSeek-Chat?label=release&style=flat-square)](https://github.com/zlZayn/DeepSeek-Chat/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS%2013.2%2B-0078D4?style=flat-square)](#начало-работы)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)

Лёгкое настольное приложение для [DeepSeek Chat](https://chat.deepseek.com), которое ощущается как нативное. Оно сразу открывает чат, при закрытии скрывается в трей, а по нажатию выбранного вами сочетания клавиш возвращается откуда угодно.

> Неофициальный личный проект, не связанный с DeepSeek. Все товарные знаки принадлежат соответствующим владельцам.

## Предпросмотр

| Главное окно | Настройки |
| :---: | :---: |
| ![Главное окно DeepSeek Chat](assets/main-window-light.webp) | ![Всплывающая панель настроек над главным окном](assets/settings-popover-light.webp) |

## Возможности

- **Окно, как в нативном приложении** — компактная собственная строка заголовка с закреплением, настройками и кнопками управления окном; в macOS — кнопки-«светофор» в нативном стиле и нативное перетаскивание окна.
- **Тема следует за сайтом** — светлый или тёмный режим и цвета строки заголовка задаются самим сайтом; отдельной настройки темы нет.
- **Трей и автозапуск** — при закрытии окно скрывается в трей; повторный запуск возвращает его. Опционально доступны режим «поверх всех окон» и тихий запуск при входе в систему.
- **Глобальное сочетание клавиш** — необязательное, задаётся в настройках; нажмите его, чтобы вернуть окно откуда угодно.
- **Двенадцать языков интерфейса** — упрощённый китайский, традиционный китайский (Тайвань), традиционный китайский (Гонконг), английский, испанский, японский, корейский, французский, немецкий, русский, португальский и итальянский.
- **Весь сайт целиком** — вход в аккаунт, загрузка файлов на сайт, масштабирование как в браузере и открытие внешних ссылок в браузере по умолчанию.
- **Гибкие загрузки** — сохранение в папку загрузок или в папку, выбранную в настройках; одинаковые имена нумеруются, а о статусе загрузки сообщается в приложении.

## Начало работы

Скачайте последнюю сборку со страницы [Releases](https://github.com/zlZayn/DeepSeek-Chat/releases/latest).

Для сборки из исходников в Windows 11 или macOS 13.2+ установите Node.js и Rust (Windows: набор инструментов MSVC; macOS: Xcode Command Line Tools):

```bash
npm install
cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml
npm run build
```

## Лицензия

Распространяется по [лицензии MIT](LICENSE). © 2026 zlzayn
