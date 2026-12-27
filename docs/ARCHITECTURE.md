# 架构设计

## 形态
- Tauri 2 桌面壳；主窗口直接加载外部网页，不托管前端路由。
- 主窗口是同窗双 webview：38px 本地顶栏（label `titlebar`）与下方站点视图（label `site`），位置与尺寸随窗口缩放和 DPI 变化重算。
- 顶栏是本地页面，不改站点 DOM 与布局；站点只注入链接、聚焦、下载提示与主题上报脚本。

## 契约
- Rust 通过 `window.__dscBoot` 向顶栏下发标题、语言、动作前缀、动作名、logo 路径、文案与状态（置顶、最大化、深浅色、配色 token）。
- 站点只收到动作前缀与 `openExternal` / `theme` 动作名。
- 顶栏与站点动作都触发 `/__dsc_action__/<name>` 哨兵导航，由各自的 `on_navigation` 拦截执行；动作名见 `constants::action`。哨兵导航不进入网络；顶栏挂载后经 `shell-ready` 触发一次状态同步。
- 设置页是本地页面，通过 IPC 命令读写配置、调整尺寸与收起自身；主窗口动作只经哨兵分发。
- `window.__dscShell.update` 向顶栏同步置顶、最大化、文案、语言、深浅色与配色 token。
- 界面语言支持 10 种：`zh` / `en` / `ja` / `ko` / `es` / `fr` / `de` / `ru` / `pt` / `it`；默认取系统 locale 的主语言，不支持时回退 `en`。
- `SettingsDto` 下发 `htmlLang`（`zh-CN`、`pt-BR`，其余为语言代码），设置页用它设置 `document.documentElement.lang`；语言选择为 DSH 风格自绘下拉（36px selector pill + 浮层菜单、选中勾、键盘可达），选项使用各语言原生名称，菜单在设置窗内不触发失焦隐藏。
- 站点脚本读取 `--dsw-alias-*` 变量，经哨兵 `theme` 上报深浅色与配色；Rust 缓存后推给顶栏，顶栏无 token 时用官方回退色。
- 唤起主窗口或站点加载完成且主窗聚焦时，显式聚焦站点 webview，并重试聚焦页面最靠下的可见输入框。
- 设置页是主窗口的 owned popover：相对主窗内容区居中，按目标显示器工作区收缩宽高并夹取位置；失焦约 160ms 后自动隐藏，主窗隐藏或最小化时一并隐藏。

## 边界
- 站点导航只放行配置域名的同根域，以及 `about` / `blob` / `data`；顶栏导航只放行本地页面与哨兵动作。
- 外链、新窗口、`mailto` / `tel` 交系统默认浏览器。
- 登录态、文件上传与页面缩放由站点 WebView 原生能力承担。
- 下载经 Tauri `on_download` 接管：配置了 `Settings.download_dir` 且目录可用时保存到该目录，未配置或不可用时保留 WebView2 默认下载位置（系统 Downloads）；目标目录内同名文件加 ` (n)` 避免覆盖。
- 下载完成或失败时，Rust 通过 `window.__dscDownloadNotice` 在站点页面右下角显示自动消失的提示，文案来自 `i18n.rs` 的 `download_done` / `download_failed`；不显示 WebView2 原生下载 UI。
- 界面文案单一来源为 `src-tauri/src/i18n.rs`（10 套 `Labels` 与下载提示模板），托盘、顶栏、设置页与下载提示共用；设置页 HTML 仅作启动首帧中文回退。
- Tauri capability 只声明设置页范围（窗口与 webview label 均为 `settings`），未授予权限；站点不授予 Tauri 权限。

## 约束
- 关闭按钮隐藏到托盘，仅托盘「退出」结束进程。
- 单实例运行，重启拉起已有窗口；自启参数 `--autostart` 下静默驻留。
- 置顶状态同步到顶栏与托盘；主窗最小化时托盘显示打开窗口项。
- 深浅色以目标网站为唯一来源，外壳不提供独立主题开关；站点未上报前顶栏跟随系统偏好。
- 设置页高度按内容自适应，窗口相对主窗内容区居中并按工作区收缩/夹取，避免高 DPI 或小工作区下滚动或裁切。
- 多 webview 依赖 tauri 的 `unstable` 特性，升级 Tauri 时须复核 child webview API 与布局。
- 缩放热键在 macOS / Linux 需补 `core:webview:allow-set-webview-zoom` 权限。
