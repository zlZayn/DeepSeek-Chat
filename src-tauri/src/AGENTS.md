# src-tauri/src/ — 规则层

继承根规则，见 [../../AGENTS.md](../../AGENTS.md)。

- 中英文案只在 `i18n.rs` 维护；新增文案键需同时更新 `Labels` 与 `ZH` / `EN`。
- 顶栏动作只通过 `constants::action` 与 `ACTION_PREFIX` 暴露，不给网页开放 IPC。
- 主窗口状态变更必须调用 `window::sync_shell_state`，保持顶栏与配置一致。
- 不在回调主线程内创建 webview；新增窗口沿用 `settings_window.rs` 的线程处理方式。
- 本目录改动后必跑 `cargo test --lib` 与 `npm run build` 回归。
