# src/ — 前端手册

- 职责：本地设置页与注入到目标网页的顶栏、链接处理脚本。
- 架构契约见 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)，维护索引见 [../AGENTS.md](../AGENTS.md)。

## 目录索引
- `settings/`：设置窗页面、dsh 风格令牌、样式与交互脚本；文案由 `get_settings` 的 `labels` 下发。
- `inject/`：顶栏、DSH 图标、外链拦截、输入框聚焦与主题上报脚本；由 `src-tauri/src/injected.rs` 内联注入。
- `assets/logo.svg`：品牌鲸鱼标，供安装包图标与顶栏路径提取共用。

## 变更路由
- 改设置页文案 → 改 `src-tauri/src/i18n.rs`，不改本地字典。
- 改顶栏动作或文案 → 同步 `src-tauri/src/constants.rs`、`navigation.rs` 与 `injected.rs`。
- 改主题或聚焦脚本 → 同步 `src-tauri/src/navigation.rs`、`window.rs`、`settings_window.rs` 与 `settings/tokens.css`。
- 改注入脚本 → 跑 `node --check` + `cargo test-core` + 实机检查页面加载。
- 改设置页布局 → 实机检查 `fit_settings_window` 自适应高度。
