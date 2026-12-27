# src/ — 前端手册

- 职责：本地顶栏页面、本地设置 popover 页面，以及注入到目标网页的链接、聚焦、下载提示与主题上报脚本。
- 架构契约见 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)，维护索引见 [../AGENTS.md](../AGENTS.md)。

## 目录索引
- `titlebar/`：本地顶栏页面（`index.html`、`titlebar.css`、`titlebar.js`、`icons.js`）；启动数据由 `__dscBoot` 下发（含 `lang`），状态与语言经 `__dscShell.update` 同步，动作走哨兵导航；顶栏配色由站点 token 映射为 `--dsc-*` 变量，缺失时回退 `titlebar.css` 内置深浅色（`--dsc-brand` 对应 deepseek-500/400）。
- `settings/`：设置 popover 页面、dsh 风格令牌、样式与交互脚本；设置项含快捷键、开机自启、界面语言、目标网址、下载位置与恢复默认；语言为 DSH 风格自绘下拉（10 种原生语言名、36px selector pill + 浮层菜单、选中勾与键盘导航），运行时文案由 `get_settings` 的 `labels` 下发，`htmlLang` 随 DTO 下发用于 `documentElement.lang`，HTML 仅作启动首帧中文回退。
- `inject/`：站点脚本 `links.js`（外链与 `_blank` 拦截）、`focus.js`（聚焦最靠下的可见输入框）、`download.js`（右下角下载完成/失败提示，入口 `window.__dscDownloadNotice`）、`theme.js`（读取 `--dsw-alias-*`，`bg` 缺失时回退 `body` 背景色，上报深浅色与配色）；由 `src-tauri/src/injected.rs` 内联注入 `site` webview。
- `assets/logo.svg`：品牌鲸鱼标，仅作顶栏 logo 的 path 来源（`injected.rs` 提取）；打包图标在 `src-tauri/icons/`。

## 变更路由
- 改界面文案 → 改 `src-tauri/src/i18n.rs`（10 套语言；HTML 静态文案仅作启动首帧中文回退）。
- 改支持的语言或语言下拉框 → 同步 `src-tauri/src/settings.rs`（`Language`、`ALL`、`parse`、`html_lang`）、`i18n.rs`（`Labels` 与下载提示模板）、`commands.rs`（`htmlLang`）、`settings/index.html` 的选项、`settings/settings.js` 的下拉交互/`htmlLang`/失败回退与 `settings/settings.css` 的菜单样式。
- 改设置页脚本或布局 → 跑 `node --check settings/settings.js`，实机检查 `fit_settings_window` 自适应高度、popover 居中/工作区收缩与下载位置交互。
- 改顶栏动作 → 同步 `src-tauri/src/constants.rs`、`navigation.rs`、`injected.rs` 与 `titlebar/titlebar.js`。
- 改主题或配色 → 改 `inject/theme.js` 时同步 `src-tauri/src/navigation.rs`、`window.rs`、`settings_window.rs`、`injected.rs`、`titlebar/titlebar.js` 与 `titlebar/titlebar.css`；只改回退色值同步 `titlebar/titlebar.css` 与 `settings/tokens.css`。
- 改下载行为或提示 → 同步 `src-tauri/src/window.rs`、`downloads.rs`、`commands.rs`、`i18n.rs`、`inject/download.js`、`settings/index.html` 与 `settings/settings.js`；实机检查目录校验/回退、同名去重与右下角提示。
- 改顶栏或注入脚本 → 跑 `node --check`（`titlebar/*.js`、`inject/*.js`）+ `cargo test-core` + 实机检查页面加载、主题上报、下载提示与唤起聚焦。
