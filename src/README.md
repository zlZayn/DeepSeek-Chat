# src/ — 前端手册

- 职责：本地顶栏页面、本地设置 popover 页面，以及注入到目标网页的链接、聚焦与主题上报脚本。
- 架构契约见 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)，维护索引见 [../AGENTS.md](../AGENTS.md)。

## 目录索引
- `titlebar/`：本地顶栏页面（`index.html`、`titlebar.css`、`titlebar.js`、`icons.js`）；启动数据由 `__dscBoot` 下发，状态经 `__dscShell.update` 同步，动作走哨兵导航。
- 顶栏配色：站点 token 映射为 `--dsc-*` 变量，缺失时回退官方基色（同 `settings/tokens.css`）。
- `settings/`：设置 popover 页面、dsh 风格令牌、样式与交互脚本；文案由 `get_settings` 的 `labels` 下发。
- `inject/`：站点脚本 `links.js`（外链与 `_blank` 拦截）、`focus.js`（聚焦最靠下的可见输入框）、`theme.js`（读取 `--dsw-alias-*`，`bg` 缺失时回退 `body` 背景色，上报深浅色与配色）；由 `src-tauri/src/injected.rs` 内联注入 `site` webview。
- `assets/logo.svg`：品牌鲸鱼标，供安装包图标与顶栏路径提取共用。

## 变更路由
- 改设置页文案 → 改 `src-tauri/src/i18n.rs`，不改本地字典。
- 改顶栏动作或文案 → 同步 `src-tauri/src/constants.rs`、`navigation.rs`、`injected.rs` 与 `titlebar/titlebar.js`。
- 改主题脚本或配色 → 同步 `src-tauri/src/navigation.rs`、`window.rs`、`settings_window.rs`、`titlebar/titlebar.css` 与 `settings/tokens.css`。
- 改顶栏或注入脚本 → 跑 `node --check`（`titlebar/*.js`、`inject/*.js`）+ `cargo test-core` + 实机检查页面加载、主题上报与唤起聚焦。
- 改设置页布局 → 实机检查 `fit_settings_window` 自适应高度与 popover 贴边夹取。
