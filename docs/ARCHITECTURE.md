# 架构设计

## 形态
- Tauri 2 桌面壳，主窗口直接加载外部网页，不托管前端路由。
- 主窗口无原生标题栏，顶栏由注入脚本挂载在 `document.documentElement`。
- 目标网页结构零依赖，仅修改 `html` / `body` 布局并插入固定顶栏。

## 契约
- Rust 通过 `window.__dscBoot` 下发顶栏高度、动作前缀、动作名、logo 路径、文案与状态。
- 顶栏触发动作时导航到 `/__dsc_action__/<name>`，由 `on_navigation` 拦截执行。
- 哨兵导航不进入网络，也不向网页暴露 Tauri IPC 接口。
- `window.__dscShell.update` 同步置顶、最大化、文案与深浅色状态。
- 页面深浅色变化经哨兵 `theme` 上报，顶栏与设置窗同步跟随。
- 窗口重新显示后延迟聚焦页面最靠下的可见输入框。

## 边界
- 导航守护只放行配置域名的同根域，以及 `about` / `blob` / `data`。
- 外链、新窗口、`mailto` / `tel` 交系统默认浏览器。
- 登录态、文件上传、下载与页面缩放由 WebView 原生能力承担。
- 文案单一来源为 `src-tauri/src/i18n.rs`，托盘、顶栏、设置页共用。

## 约束
- 关闭按钮隐藏到托盘，仅托盘「退出」结束进程。
- 单实例运行，重启拉起已有窗口；自启参数 `--autostart` 下静默驻留。
- 深浅色以目标网站为唯一来源，外壳不提供独立主题开关。
- 设置页高度按内容自适应，避免高 DPI 下滚动或裁切。
- 缩放热键在 macOS / Linux 需补 `core:webview:allow-set-webview-zoom` 权限。
