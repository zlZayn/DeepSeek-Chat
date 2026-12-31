# 决策：页面缩放改用文档标题信号（2026-12-31）

状态：生效

## 问题
缩放若经哨兵导航，取消导航在旧版 WebView2 上可能造成页面缩放瞬时闪回 100%（WebView2Feedback #2349，旧运行时报告，后续标记为不再复现）。当前依赖链中取消导航仍会触发 NavigationCompleted，`on_page_load` 的 Finished 分支会重放 `apply_zoom`；这是瞬时闪帧风险而非持久重置，但导航通道与缩放状态仍相互耦合。

## 决策
`zoom.js` 经 `document.title` 发送 `__dsc_zoom__:<action>:<seq>`（协议值 `zoom-in` / `zoom-out` / `zoom-reset`，对应 `window.rs` 的处理函数 `zoom_in` / `zoom_out` / `zoom_reset`）并短暂恢复原标题；`window.rs` 的 `on_document_title_changed` 分发处理。不经导航，不新增 Tauri 权限，窗口标题不绑定文档标题。

## 替代方案
- 节流或合并哨兵导航：仍依赖取消导航，在旧版 WebView2 上可能闪帧。
- Tauri IPC 或原生缩放热键：违反站点零权限约束。

## 影响
- 标题会在 16ms 内短暂改写并恢复；连续手势节拍、站点标题更新与旧运行时表现仍需实机确认。
- 缩放不增加站点权限，原生菜单与快捷键行为不变。
