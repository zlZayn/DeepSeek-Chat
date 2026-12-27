# src-tauri/src/ — 规则层

继承根规则，见 [../../AGENTS.md](../../AGENTS.md)。

- 界面文案只在 `i18n.rs` 维护（10 套 `Labels` 与下载提示模板）；新增文案键或语言需同步全部语言常量、`settings.rs` 的 `Language` 与设置页语言选项；`htmlLang` 由后端下发；设置页 HTML 仅保留启动首帧中文回退。
- 顶栏动作只通过 `constants::action` 与 `ACTION_PREFIX` 暴露；站点（远程页面）不开放 IPC；capability 只声明设置页范围、未授予权限。
- 主窗口状态变更必须调用 `window::sync_shell_state`；涉及置顶、显隐或最小化的变更还要调用 `tray::refresh`，保持托盘菜单与状态一致。
- 不在回调主线程内创建 webview；新增窗口沿用 `settings_window.rs` 的线程处理方式。
- 本目录改动后在仓库根跑 `cargo test-core` 与 `.\scripts\build.ps1 check` 回归。
