# 架构设计

## 形态
- Tauri 2 桌面壳；主窗口直接加载外部网页，不托管前端路由。
- 主窗口是同窗双 webview：38px 本地顶栏（label `titlebar`）与下方站点视图（label `site`），位置与尺寸随窗口缩放和 DPI 变化重算。
- 顶栏是本地页面，不改站点 DOM 与布局；站点只注入链接、聚焦与主题上报脚本。

## 契约
- Rust 通过 `window.__dscBoot` 向顶栏下发标题、动作前缀、动作名、logo 路径、文案与状态（置顶、最大化、深浅色、配色 token）。
- 站点只收到动作前缀与 `openExternal` / `theme` 动作名。
- 顶栏与站点动作都触发 `/__dsc_action__/<name>` 哨兵导航，由各自的 `on_navigation` 拦截执行；动作名见 `constants::action`。哨兵导航不进入网络。
- 站点不授予 Tauri 权限，窗口动作只经哨兵分发。
- `window.__dscShell.update` 向顶栏同步置顶、最大化、文案、深浅色与配色 token。
- 站点脚本读取 `--dsw-alias-*` 变量，经哨兵 `theme` 上报深浅色与配色；Rust 缓存后推给顶栏，顶栏无 token 时用官方回退色。
- 唤起主窗口后显式聚焦站点 webview，并重试聚焦页面最靠下的可见输入框。
- 设置页是主窗口的 owned popover：贴主窗右上角、顶栏下方并夹取当前显示器工作区，失焦约 160ms 后自动隐藏，主窗隐藏或最小化时一并隐藏。

## 边界
- 站点导航只放行配置域名的同根域，以及 `about` / `blob` / `data`；顶栏导航只放行本地页面与哨兵动作。
- 外链、新窗口、`mailto` / `tel` 交系统默认浏览器。
- 登录态、文件上传、下载与页面缩放由站点 WebView 原生能力承担。
- 文案单一来源为 `src-tauri/src/i18n.rs`，托盘、顶栏、设置页共用。
- Tauri capability 只覆盖设置页（窗口与 webview label 均为 `settings`）；站点不授予 Tauri 权限。

## 约束
- 关闭按钮隐藏到托盘，仅托盘「退出」结束进程。
- 单实例运行，重启拉起已有窗口；自启参数 `--autostart` 下静默驻留。
- 深浅色以目标网站为唯一来源，外壳不提供独立主题开关；站点未上报前顶栏跟随系统偏好。
- 设置页高度按内容自适应，避免高 DPI 下滚动或裁切。
- 多 webview 依赖 tauri 的 `unstable` 特性，升级 Tauri 时须复核 child webview API 与布局。
- 缩放热键在 macOS / Linux 需补 `core:webview:allow-set-webview-zoom` 权限。
