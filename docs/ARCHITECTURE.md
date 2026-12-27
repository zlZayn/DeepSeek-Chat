# 架构设计

## 平台
| 平台 | WebView | 打包 | 说明 |
| --- | --- | --- | --- |
| Windows 11 | WebView2 | NSIS | `bundle` 归档 `dist/…-setup.exe`。 |
| macOS 13.2+ | WKWebView | app + dmg | `tauri.macos.conf.json` 设置 category 与 `minimumSystemVersion` 13.2；未设 `APPLE_SIGNING_IDENTITY` 时 ad-hoc 签名。 |
| Linux | WebKitGTK | AppImage | 构建脚本有 appimage 分支，适配与验证待评估。 |

- 同一套 Tauri 2 外壳与前端资源；平台差异集中在菜单、顶栏、设置 popover 创建线程、缩放、下载与打包。

## 形态
- Tauri 2 桌面壳；主窗口直接加载外部网页，不托管前端路由。
- 主窗口是同窗双 webview：38px 本地顶栏（label `titlebar`）与下方站点视图（label `site`），位置与尺寸随窗口缩放和 DPI 变化重算。
- 顶栏是本地页面，不改站点 DOM 与布局；站点只注入链接、聚焦、下载提示、缩放与主题上报脚本。
- macOS 顶栏左侧为交通灯风格关闭/最小化/缩放，右侧为图钉/设置；其他平台沿用右侧窗口按钮。拖拽在 macOS 调本地应用命令 `start_window_drag`（主线程检查当前事件，必要时在指针位置合成左键按下后调用 AppKit 原生拖动），其余平台走 `drag` 哨兵；双击最大化仍走 `maximize` 哨兵。

## 契约
- Rust 通过 `window.__dscBoot` 向顶栏下发标题、语言、平台、动作前缀、动作名、logo 路径、文案与状态（置顶、最大化、深浅色、配色 token）。
- 站点收到 `platform`、动作前缀与 `openExternal` / `theme` / `zoomIn` / `zoomOut` / `zoomReset` 动作名。
- 顶栏与站点动作都触发 `/__dsc_action__/<name>` 哨兵导航，由各自的 `on_navigation` 拦截执行；动作名见 `constants::action`。哨兵导航不进入网络；顶栏挂载后经 `shell-ready` 触发一次状态同步；例外是 macOS 顶栏拖拽的本地 IPC 命令。
- 设置页是本地页面，通过 IPC 命令读写配置、调整尺寸与收起自身；主窗口动作只经哨兵分发。
- `window.__dscShell.update` 向顶栏同步置顶、最大化、文案、语言、深浅色与配色 token。
- 界面语言支持 10 种：`zh` / `en` / `ja` / `ko` / `es` / `fr` / `de` / `ru` / `pt` / `it`；默认取系统 locale 的主语言，不支持时回退 `en`。
- `SettingsDto` 下发 `htmlLang`（`zh-CN`、`pt-BR`，其余为语言代码）与 `platform`；设置页用 `htmlLang` 设置 `document.documentElement.lang`，按 `platform` 切换快捷键录制/显示（macOS：Command/Option 与 ⌘⌃⌥⇧）。语言选择为 DSH 风格自绘下拉，选项使用各语言原生名称，菜单在设置窗内不触发失焦隐藏。
- 站点脚本读取 `--dsw-alias-*` 变量，经哨兵 `theme` 上报深浅色与配色；Rust 缓存后推给顶栏，顶栏无 token 时用官方回退色。
- 缩放由站点 `zoom.js` 捕获 `Cmd/Ctrl` + `+`/`-`/`0`、`Ctrl`+滚轮与触控板捏合手势，经哨兵 `zoom-in` / `zoom-out` / `zoom-reset` 交给 Rust；级别 0.5–3.0、步进 0.1，页面加载完成后重新应用。
- macOS 原生菜单提供 `Cmd+C/V/X/A`、`Cmd+Q`、`Cmd+W` 隐藏到托盘与 `Cmd+,` 设置；录制快捷键时临时 `remove_menu`，结束后重建，切换语言也会重建菜单。Dock 点击（`RunEvent::Reopen`）唤起主窗。
- 唤起主窗口或站点加载完成且主窗聚焦时，显式聚焦站点 webview，并重试聚焦页面最靠下的可见输入框。
- 设置页是主窗口的 owned popover：相对主窗内容区居中，按目标显示器工作区收缩宽高并夹取位置；失焦约 160ms 后自动隐藏，主窗隐藏或最小化时一并隐藏。

## 边界
- 站点导航只放行配置域名的同根域，以及 `about` / `blob` / `data`；顶栏导航只放行本地页面与哨兵动作。
- 外链、新窗口、`mailto` / `tel` 交系统默认浏览器。
- 登录态、文件上传由站点 WebView 原生能力承担；页面缩放由哨兵驱动 `site.set_zoom`，不授予站点缩放权限，任意目标 URL 均可用。
- 下载经 Tauri `on_download` 接管：`Requested` 阶段优先用可用的 `Settings.download_dir`（否则目标路径所在目录）改写文件名并记录 URL→目标路径；未配置或不可用时保留 WebView2 / WKWebView 默认下载位置（系统 Downloads）；目标目录内同名文件加 ` (n)` 避免覆盖。`Finished` 阶段优先用系统回传路径，macOS 未回传（`path=None`）时回退记录路径。
- 下载完成或失败时，Rust 通过 `window.__dscDownloadNotice` 在站点页面右下角显示自动消失的提示，文案来自 `i18n.rs` 的 `download_done` / `download_failed`；不显示 WebView2 / WKWebView 原生下载 UI。
- 界面文案单一来源为 `src-tauri/src/i18n.rs`（10 套 `Labels`、按平台区分的快捷键提示与下载提示模板），托盘、顶栏、设置页与下载提示共用；设置页 HTML 仅作启动首帧中文回退。
- Capability：仅 `settings` 窗口声明、权限为空；站点不授予 Tauri 权限。macOS 拖拽使用应用命令 `start_window_drag`，不增加 core 权限；Tauri 对非本地来源强制 ACL，远程站点无法调用应用命令。

## 约束
- 关闭按钮与 macOS 的 `Cmd+W` 隐藏到托盘；仅托盘「退出」或 macOS `Cmd+Q` 结束进程。
- 单实例运行，重启拉起已有窗口；自启参数 `--autostart` 下静默驻留。
- 置顶状态同步到顶栏与托盘；主窗最小化时托盘显示打开窗口项；托盘左键在 macOS 打开菜单，在 Windows/Linux 切换主窗显隐。
- 深浅色以目标网站为唯一来源，外壳不提供独立主题开关；站点未上报前顶栏跟随系统偏好。
- 设置页高度按内容自适应，窗口相对主窗内容区居中并按工作区收缩/夹取，避免高 DPI 或小工作区下滚动或裁切。
- 设置 popover 创建线程分平台：Windows 用后台线程，macOS 经 `run_on_main_thread` 在主线程创建；macOS 的 `monitor_from_point` 使用逻辑点（按窗口缩放换算），窗口尺寸与位置用物理像素。
- 多 webview 依赖 tauri 的 `unstable` 特性，升级 Tauri 时须复核 child webview API 与布局。
