# src-tauri/src/ — 规则层

继承根规则，见 [../../AGENTS.md](../../AGENTS.md)。

- 界面文案只在 `i18n.rs` 维护（10 套 `Labels`、下载提示模板与按平台区分的快捷键提示）；新增文案键或语言需同步全部语言常量、`settings.rs` 的 `Language` 与设置页语言选项；`htmlLang` 由后端下发；设置页 HTML 仅保留启动首帧中文回退。
- 顶栏动作只通过 `constants::action` 与 `ACTION_PREFIX` 暴露；例外：macOS 顶栏拖拽调用应用命令 `start_window_drag`（`window_drag.rs` 在主线程用当前或合成的左键按下事件启动 AppKit 拖动；远程站点无法调用应用命令）；`settings` capability 权限为空；站点（远程页面）不开放 IPC。
- 页面缩放只经哨兵 `zoom-in` / `zoom-out` / `zoom-reset` 交给 `window.rs`（0.5–3.0、步进 0.1，页面加载后重新应用），不启用 `zoom_hotkeys_enabled`，不给站点授予缩放权限。
- 主窗口状态变更必须调用 `window::sync_shell_state`；涉及置顶、显隐或最小化的变更还要调用 `tray::refresh`，保持托盘菜单与状态一致；切换语言时同步重建 macOS 菜单。
- 创建 webview 按平台处理线程：Windows 不在命令或事件回调主线程创建（设置 popover 走后台线程），macOS 窗口必须经 `run_on_main_thread` 在主线程创建；主窗子 webview 仅在 setup 创建；新增窗口沿用 `settings_window.rs` 的平台分支。
- macOS 录制快捷键时必须调用 `set_shortcut_recording` 临时移除原生菜单，结束后重建，避免菜单 key equivalent 吞掉 `Cmd+W` / `Cmd+Q`；快捷键文案与修饰键提示需按平台区分（macOS 支持 Command/Option）。
- 本目录改动后在仓库根跑 `node scripts/build.mjs check` 与 `node scripts/build.mjs test`（或 `cargo test-core`）回归。
