# DeepSeek Chat — 架构说明

本文记录不变的设计、契约与边界；文件职责与变更路由见各目录 README。

## 平台
| 平台 | WebView | 打包 | 说明 |
| --- | --- | --- | --- |
| Windows 11 | WebView2 | NSIS | `bundle` 归档 `dist/…-setup.exe`。 |
| macOS 13.2+ | WKWebView | app + dmg | `tauri.macos.conf.json` 设置 category 与 `minimumSystemVersion` 13.2；未设 `APPLE_SIGNING_IDENTITY` 时 ad-hoc 签名。 |
| Linux | WebKitGTK | AppImage | 仅保留构建脚本分支，托盘点击等尚未适配，支持待评估。 |

- 同一套 Tauri 2 外壳与前端资源；平台差异集中在菜单、顶栏、设置 popover 创建线程、页面缩放、下载与打包。

## 形态
- Tauri 2 桌面壳；主窗口直接加载外部网页，不托管前端路由。
- 主窗口是同窗三子 webview：38px 本地顶栏（label `titlebar`）、下方站点视图（label `site`），以及承载下载通知栈的本地透明覆盖层（label `downloads`）；位置与尺寸随窗口尺寸和 DPI 变化重算。
- 顶栏是本地页面，不改站点 DOM 与布局；对站点仅注入链接、聚焦、页面缩放、主题与活动上报脚本。
- macOS 顶栏左侧为交通灯风格按钮（关闭、最小化、缩放），右侧为图钉/设置；其他平台沿用右侧窗口按钮。macOS 拖拽调用应用命令 `start_window_drag`（实现见 `window_drag.rs`），其他平台走 `drag` 哨兵；双击最大化统一走 `maximize` 哨兵。

## 契约
- Rust 通过 `window.__dscBoot` 向顶栏下发标题、语言、平台、动作前缀、动作名、logo 路径数据（SVG `d`）、文案与状态（置顶、最大化、深浅色、配色 token）。
- 站点收到 `platform`、动作前缀、缩放信号前缀与 `openExternal` / `theme` / `activity` / `zoomIn` / `zoomOut` / `zoomReset` 动作名。
- 除页面缩放外，顶栏与站点动作都触发 `/__dsc_action__/<name>` 哨兵导航，由各自的 `on_navigation` 拦截执行；动作名见 `constants::action`。页面缩放经站点文档标题信号（前缀 `constants::ZOOM_SIGNAL_PREFIX`）交给 `window.rs`，不触发导航，避免旧版 WebView2 取消导航时可能出现的瞬时缩放闪帧。哨兵导航不进入网络；顶栏挂载后经 `shell-ready` 触发一次状态同步；唯一例外是 macOS 顶栏拖拽的应用命令。
- 设置页是本地页面，通过 IPC 命令读写配置、调整尺寸与收起自身；除页面缩放外，主窗口动作只经哨兵分发。`pick_download_dir` 打开系统文件夹对话框。
- `window.__dscShell.update` 向顶栏同步置顶、最大化、文案、语言、深浅色与配色 token。
- 界面语言支持 12 种，顺序与代码以 `language.rs` 的 `Language::ALL` 为准，显示名与文案以 `i18n.rs` 语言包为准；默认取系统 locale 的主语言，繁体按地区与文字区分台湾/香港（`zh-Hant` 无地区时回退台湾），不支持时回退 `en`。
- `SettingsDto` 下发 `htmlLang`（`zh-CN`、`zh-TW`、`zh-HK`、`pt-BR`，其余为语言代码）、`languages`（按顺序的 `code` / `htmlLang` / 原生名称）与 `platform`；设置页用 `htmlLang` 设置 `documentElement.lang`，用 `languages` 渲染下拉选项，按 `platform` 切换快捷键录制与显示（macOS：`Command`/`Option` 与 `⌘⌃⌥⇧`）。
- 站点脚本读取 `--dsw-alias-*` 变量，经哨兵 `theme` 上报深浅色与配色；`navigation::parse_theme` 只接受严格颜色字面量（hex / `rgb()` / `rgba()` / `hsl()` / `hsla()` / 纯字母命名色，拒绝 `url(`、`var(` 等任意 CSS），通过后才缓存并推给顶栏；下载覆盖层**不采用站点 token**，只用内置亮/暗高对比配色，仅由 Rust 同步深浅色模式（防止恶意页面用同色 token 把卡片伪装隐形）。
- 站点 `activity.js` 根据 DOM 变化经哨兵 `activity` 上报忙碌/空闲，供主窗空闲回收避让仍在生成的内容。
- 页面缩放由站点 `zoom.js` 捕获 `Cmd/Ctrl` + `+`/`-`/`0`、`Ctrl`+滚轮与触控板捏合手势，经文档标题信号交付 `zoom-in` / `zoom-out` / `zoom-reset`（不触发导航）给 Rust；级别 0.5–3.0、步进 0.1，页面加载完成后重新应用，任意目标 URL 均可用。
- macOS 原生菜单提供标准编辑快捷键（`Cmd+C/V/X/A`）、`Cmd+Q`、`Cmd+M` 最小化、`Cmd+W` 隐藏到托盘、`Cmd+,` 切换设置 popover（已打开则收起）；录制快捷键时临时移除菜单，结束后重建，切换语言也会重建。Dock 点击（`RunEvent::Reopen`）唤起主窗。
- 唤起主窗口或站点加载完成且主窗聚焦时，显式聚焦站点 webview，并重试聚焦页面最靠下的可见输入框。
- 设置 popover 是主窗口的 owned 子窗口，承载本地设置页：相对主窗内容区居中，按目标显示器工作区收缩宽高并限制在工作区内；失焦约 160ms 后自动收起，主窗隐藏或最小化时一并收起。popover 收起即销毁窗口与其 WebView，下次打开重新创建并加载设置页。高度由内容驱动，避免高 DPI 或小工作区下滚动、裁切。

## 边界
- 站点导航只放行配置域名的同根域，以及 `about` / `blob` / `data`；顶栏导航只放行本地页面与哨兵动作。
- 外链、新窗口、`mailto` / `tel` 交系统默认浏览器。
- 登录态、文件上传由站点 WebView 原生能力承担；页面缩放不授予站点权限，也不启用原生缩放热键。
- 下载经 Tauri `on_download` 接管。`Requested` 阶段优先使用可用的 `Settings.download_dir`（设置页文本输入或系统文件夹对话框选择；否则目标路径所在目录），改写文件名，给同名文件加 ` (n)`，登记待完成下载并通过 `window.__dscDownloadNotice` 显示下载中卡片；未配置或目录不可用时保留 WebView2 / WKWebView 默认下载位置（系统 Downloads）。
- 完成/失败优先由 `Finished` 判定：优先使用系统回传路径；Windows 上 WebView2 可能不触发 `Finished` / `StateChanged`，另以目标文件稳定落盘或 `.crdownload` 消失作兜底。watcher 给 `Finished` 500ms 宽限，watcher 先通知时保留 30 秒 TTL tombstone 吸收迟到的 `Finished`；有系统 `path` 的 `Finished` 按路径匹配待完成/已通知条目，路径缺失时按请求顺序 FIFO 匹配（同 URL 并发乱序且无路径时的既有顺序假设）。通知栈由主窗口内的本地透明子 webview `downloads`（`src/downloads/`，closed shadow DOM）承载，不注入站点 DOM、站点脚本无法触摸其宿主；固定右上角、Rust 把站点区可用高度经 boot/`__dscDownloadsViewport` 推给覆盖层，按该高度动态最多 2 张（矮于 560px 仅 1 张）；覆盖层用 `resize_download_overlay` 上报内容高度与 `devicePixelRatio`，Rust 按覆盖层实际 DPR 以物理像素设置 bounds（412 CSS 宽含阴影留白，空栈隐藏）；主题只同步明暗模式，配色内置；状态只以图标右下角徽标表达，副行只显示展示用目录（短路径原样，长路径仅尾部 3 段），完整路径只用于 Rust 账本、日志与图标请求；文案来自 `i18n.rs` 的下载模板与 `DownloadCopy`；事件 payload 只含语义字段，切换语言时 Rust 推送新的 `DownloadCopy`，覆盖层原地刷新已有卡片的悬浮/无障碍文案（不重建卡片、不改顺序）。成功卡片整卡点击用系统默认应用打开文件：本地覆盖层只向 Rust 发送带一次性 hex token 的 `open-download` 哨兵（仅 `handle_downloads` 处理，站点 webview 不处理），URL 不含路径；Rust 在最近完成下载账本（16 条、10 分钟 TTL、单次消费）中查真实路径并在后台线程打开。打开下载文件夹由顶栏固定按钮触发（仅本地顶栏 `handle_chrome` 响应 `open-download-folder`，站点 webview 不处理；按钮悬浮提示显示「下载位置：路径」并随语言切换刷新）。原生文件图标由 `file_icon.rs` 在后台线程按扩展名/路径缓存提取 64px PNG data URL，失败时前端按扩展名 SVG 兜底；不显示 WebView2 / WKWebView 原生下载 UI。
- 界面文案单一来源为 `src-tauri/src/i18n.rs`；设置页 HTML 仅作启动首帧中文回退。
- Capability 仅声明 `settings` 窗口且权限为空；站点不授予 Tauri 权限。macOS 拖拽使用应用命令 `start_window_drag`，不增加 core 权限；Tauri 对非本地来源强制 ACL，远程站点无法调用应用命令。

## 约束
- 关闭按钮与 macOS 的 `Cmd+W` 隐藏到托盘；仅托盘「退出」或 macOS `Cmd+Q` 结束进程。
- 主窗隐藏或最小化后开始计时，空闲满 `window.rs` 的 `IDLE_EVICT_AFTER`（且无进行中的下载、原生对话框、快捷键录制或站点忙碌）时销毁主窗窗口与三个子 webview，托盘与全局快捷键保留；再由快捷键、托盘、单实例、Dock 或设置入口唤起时按需重建并加载设置 URL。登录态与站点存储保留，页面内未提交草稿、滚动位置与当前会话等瞬时状态不保留。
- 全局快捷键在主窗可见、未最小化且（主窗聚焦或设置 popover 已打开）时隐藏主窗与设置 popover，否则唤起主窗；录制期间暂停当前快捷键并忽略其触发，录制结束、主窗隐藏或设置 popover 收起/失焦隐藏时恢复。
- 单实例运行，重启拉起已有窗口；自启参数 `--autostart` 下静默驻留，不预建主窗，首次唤起时重建。
- 置顶状态同步到顶栏与托盘；主窗最小化时托盘显示打开窗口项；托盘左键在 macOS 打开菜单，在 Windows 切换主窗显隐。
- 深浅色以目标网站为唯一来源，外壳不提供独立主题开关；站点未上报前顶栏跟随系统偏好。
- 设置 popover 创建线程分平台：Windows 用后台线程（避免回调主线程创建 webview 死锁），macOS 及其他非 Windows 平台经 `run_on_main_thread` 在主线程创建；创建前等主窗可见（懒重建）；macOS 的 `monitor_from_point` 使用逻辑点（按窗口缩放换算），窗口尺寸与位置用物理像素。关闭经 `Window::destroy` 销毁窗口与子 webview，销毁在事件循环中异步生效；重开需等旧窗口从窗口管理器移除后再创建。
- 原生文件夹对话框打开期间设置 popover 保持可见并延后其隐藏请求，主窗隐藏与最小化请求直接忽略；对话框关闭后再处理积压的隐藏（此时销毁 popover）。
- 多 webview 依赖 tauri 的 `unstable` 特性，升级 Tauri 时须复核 child webview API 与布局。
