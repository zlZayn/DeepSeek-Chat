# src/ — 前端手册

- 职责：本地顶栏页面、本地设置 popover 页面，以及注入到目标网页的链接、聚焦、下载提示、页面缩放与主题上报脚本。
- 架构契约见 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)，维护索引见 [../AGENTS.md](../AGENTS.md)。

## 目录索引
- `titlebar/`：本地顶栏页面（`index.html`、`titlebar.css`、`titlebar.js`、`icons.js`）。启动数据 `__dscBoot` 含 `lang`/`platform`；状态与语言经 `__dscShell.update` 同步；动作走哨兵，macOS 拖拽调用应用命令 `start_window_drag`。配色由站点 token 映射为 `--dsc-*` 变量，缺失时回退 `titlebar.css` 内置深浅色（`--dsc-brand` 对应 deepseek-500/400）。
- `settings/`：设置 popover 页面、设计令牌（`tokens.css`）、样式与交互脚本。设置项含快捷键、开机自启、界面语言、目标网址、下载位置与恢复默认；下载位置支持文本输入、系统文件夹选择按钮与重置。语言触发器沿用本机 DSH 的 LanguageRow 规格，菜单为自绘下拉（10 种原生语言名、键盘导航）。页面正文与语言菜单的滚动条均模仿 chat.deepseek.com 的 DS scroll-area（隐藏原生滚动条、改用自绘 overlay：圆角胶囊、悬停加粗、延迟淡出、可拖动；正文用 l1 令牌与 2px 内缩，菜单用 l2 令牌与上下 8px 内缩）。文案、`htmlLang`、`platform` 由 `get_settings` 的 DTO 下发，`platform` 决定 Command/Option 录制与 ⌘⌃⌥⇧ 显示；HTML 仅作启动首帧中文回退。
- `inject/`：注入 `site` webview 的脚本，由 `src-tauri/src/injected.rs` 内联注入，启动数据含 `platform` 与缩放动作名：
  - `links.js`：外链与 `_blank` 拦截。
  - `focus.js`：聚焦最靠下的可见输入框。
  - `download.js`：右下角下载完成/失败提示（入口 `window.__dscDownloadNotice`）。
  - `zoom.js`：`Cmd/Ctrl` + `+`/`-`/`0`、`Ctrl`+滚轮与触控板捏合手势触发 `zoom-in` / `zoom-out` / `zoom-reset` 哨兵。
  - `theme.js`：读取 `--dsw-alias-*`，`bg` 缺失时回退 `body` 背景色，上报深浅色与配色。
- `assets/logo.svg`：品牌鲸鱼标，仅作顶栏 logo 的 path 来源（`injected.rs` 提取）；打包图标在 `src-tauri/icons/`。

## 变更路由
- 改界面文案 → 改 `src-tauri/src/i18n.rs`（10 套语言；快捷键提示按 macOS / 非 macOS 区分）。
- 改支持的语言或语言下拉 → 同步 `src-tauri/src/settings.rs`（`Language`、仅测试用的 `ALL`、`parse`、`html_lang`）、`i18n.rs`（`Labels` 与下载提示模板）、`commands.rs`（`htmlLang`）、`settings/index.html` 选项与滚动条结构、`settings/settings.js`（下拉交互、`createOverlayScrollbar` 同步/拖动、`htmlLang`、失败回退）、`settings/settings.css` 与 `settings/tokens.css` 的滚动条令牌。
- 改设置页布局或滚动容器 → 保持 `.content-wrap.scroll-host` 包裹 `.content`、菜单保持 `.lang-menu.scroll-host > .lang-menu__viewport`，并同步 `settings.js` 的 `createOverlayScrollbar` 实例、`fitWindow`/ResizeObserver 更新与 `settings.css` 的 `.scroll-gutter` / `.scroll-thumb`；小窗口下检查页面滚动条显隐、拖动与延迟淡出。
- 改顶栏动作或平台布局 → 同步 `src-tauri/src/constants.rs`、`navigation.rs`、`injected.rs`、`window.rs`、`window_drag.rs`、`titlebar/titlebar.js` 与 `titlebar/titlebar.css`；macOS 重点检查交通灯按钮布局、拖拽与双击最大化。
- 改主题或配色 → 改 `inject/theme.js` 时同步 `src-tauri/src/navigation.rs`、`window.rs`、`settings_window.rs`、`injected.rs`、`titlebar/titlebar.js` 与 `titlebar/titlebar.css`；只改回退色值同步 `titlebar/titlebar.css` 与 `settings/tokens.css`。
- 改下载行为、位置选择或提示 → 同步 `src-tauri/src/window.rs`、`downloads.rs`、`commands.rs`、`i18n.rs`、`inject/download.js`、`settings/index.html` 与 `settings/settings.js`；系统文件夹对话框的 Rust 侧沿用 `commands::pick_download_dir` 与 `settings_window::DialogGuard`。
- 改页面缩放或快捷键 → 同步 `src-tauri/src/window.rs`、`navigation.rs`、`injected.rs`、`i18n.rs`、`hotkey.rs`、`inject/zoom.js` 与 `settings/settings.js`；缩放规则以 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) 为准。

## 改后验证
- 脚本或布局改动：运行 `node scripts/build.mjs check-js`；实机检查 `fit_settings_window` 自适应高度、popover 居中与工作区收缩、主题跟随、交通灯按钮、拖拽与双击最大化。
- 语言、快捷键、下载或缩放改动：运行 `node scripts/build.mjs test`；按变更项检查 10 种语言切换、页面与语言菜单滚动条悬停/拖动/键盘滚动与淡出、Command/Option 录制与显示、目录校验/默认回退/同名去重与右下角提示（含 macOS `path=None` 回退）、文件夹对话框选择/取消/不可写目录与弹窗期间 popover 不隐藏、自定义 URL 缩放与页面加载后保持。
