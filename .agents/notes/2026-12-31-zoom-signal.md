# 决策：页面缩放改用文档标题信号（2026-12-31）

状态：生效

## 问题
缩放经哨兵导航时，取消导航会让 WebView2 把页面缩放重置为 100%，异步 `set_zoom` 恢复前闪一帧（WebView2Feedback #2349）。

## 决策
`zoom.js` 经 `document.title` 发送 `__dsc_zoom__:<action>:<seq>` 并短暂恢复原标题，`window.rs` 的 `on_document_title_changed` 分发 `zoom_in` / `zoom_out` / `zoom_reset`；不经导航，不新增 Tauri 权限，窗口标题不绑定文档标题。

## 备选
节流或合并哨兵仍会每段手势闪一帧；Tauri IPC 或原生缩放热键违反站点零权限约束。
