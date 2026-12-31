# src-tauri/src/ — 模块手册

- 职责：窗口生命周期、双 webview 布局、托盘、macOS 菜单、界面语言、快捷键、配置持久化、下载落盘、导航守护、注入脚本与 IPC 命令。
- 工作约束见 [AGENTS.md](AGENTS.md)，设计约束见 [../../docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md)。

## 模块索引
- `lib.rs`：模块与插件装配、启动流程（`--autostart` 不预建主窗）、macOS 菜单安装与菜单事件（切换设置 popover、隐藏、最小化）、Dock Reopen 唤起主窗、退出请求与 `RunEvent::Exit` 保存几何，并在空闲回收销毁最后一个窗口时拦截退出（`keep_alive_on_reclaim`，带退出码的显式退出照常放行）；改插件或启动参数时复核 `window.rs`、`tray.rs`、`macos_menu.rs` 的启动与显隐路径。
- `main.rs`：release 构建在 Windows 隐藏控制台（`windows_subsystem`），其他平台不设置。
- `diag.rs`：轻量日志初始化（`app_log_dir` 下 `deepseek-chat.log`，超过 1 MiB 轮转到 `.old`，并保留 stderr 输出）；生命周期与持久化等关键失败经 `diag::error` 记录，下载成功经 `diag::info` 记录。
- `language.rs`：界面语言元数据与顺序（`Language`、`Language::ALL`）、稳定代码（`code`）、`html_lang`、系统 locale / 存储代码解析（`parse`）与 Serde；新增语言先在此加变体、顺序、代码与 locale 映射，再补 `i18n.rs` 语言包；`ALL` 同时驱动设置页选项。
- `constants.rs`：应用名、默认网址、窗口尺寸、webview label 与页面、动作名与前缀、缩放信号前缀、macOS 菜单 ID；改尺寸同步 `window.rs`、`geometry.rs`、`settings_window.rs`；改 label/页面同步 `window.rs`、`settings_window.rs`；改动作（含 `zoom-in` / `zoom-out` / `zoom-reset`）同步 `injected.rs`、`navigation.rs`、`../../src/inject/` 与 `../../src/titlebar/`，缩放动作名与信号前缀同步 `window.rs`；改菜单 ID 同步 `macos_menu.rs`、`lib.rs`。
- `settings.rs`：配置结构（含 `download_dir`）、校验与原子落盘；`AppState::update` 先写盘成功再提交内存，失败返回 `save_failed`；`Language` 来自 `language.rs`，反序列化时未知语言回退默认；改字段同步 `commands.rs`、`downloads.rs` 与 `../../src/settings/settings.js`。
- `downloads.rs`：`on_download` 事件处理；`Requested` 按配置目录或目标目录改写文件名、按请求顺序记录每 URL 目标路径并计入进行中下载；`Finished` 递减，优先采用系统 `path`，`path` 缺失时按 URL 回退最早记录的路径（常见于 macOS），随后发送提示/写 stderr；`has_active()` 供空闲回收避让，`reset_state()` 在新主窗建立时清计数与待处理路径；目录校验与同名 ` (n)` 去重（超限回退时间戳）；改规则同步 `window.rs`、`settings.rs`、`commands.rs` 与 `../../src/settings/settings.js`。
- `i18n.rs`：界面文案与语言选项名的唯一来源；`LanguagePack` 按语言聚合 `Labels`（12 套）、原生名称、`file_fallback` 与下载完成/失败模板，按平台区分的快捷键修饰键提示也在 `Labels`（macOS：`Command`/`Option`；其他：`Ctrl`/`Alt`）；新增语言或键同步 `language.rs`、`commands.rs`（`languages` / `htmlLang`）与 `../../src/settings/`，以及 `tray.rs`、`injected.rs`、`macos_menu.rs`、`../../src/titlebar/titlebar.js` 的键名。
- `geometry.rs`：初始定位与多屏防越界；改尺寸策略同步 `constants.rs`。
- `window.rs`：主窗口与双 webview 生命周期（布局、显隐、置顶、最大化/最小化、拖动、聚焦、主题缓存、顶栏状态同步、下载交给 `downloads::handle_event`、页面缩放）；隐藏/最小化开始计时（`Resized`/`Moved` 缓存最后一次正常几何，`save_geometry` 在最小化/最大化或无主窗时回退缓存；`hide`/`minimize` 保存几何，`Focused(true)`、取消最小化与 `Destroyed` 清计时；轮询捕捉系统级最小化），空闲满 `IDLE_EVICT_AFTER`（硬编码阈值唯一来源）且实际不可见/最小化并通过 `eviction_safe`（无对话框、录制、下载或站点忙碌）时销毁主窗与两个子 webview，托盘与快捷键常驻；`show`/`ensure_visible` 按需重建（`wait_until_visible` 等旧窗销毁后经 `create_window_on_platform_thread` 按平台线程创建，创建中请求合并聚焦，失败清理半成品）；缩放级别与步进以架构文档为准，站点文档标题信号经 `zoom_signal_action` 分发，`apply_zoom` 在页面加载完成后重放；`start_drag` 仅在非 macOS 平台后台调用 `start_dragging`（macOS 为空操作）；macOS 最小化后延迟刷新托盘；全局快捷键在主窗可见、未最小化且（聚焦或设置 popover 打开）时隐藏主窗与设置 popover，否则唤起主窗（`hotkey_hides`）；改布局、动作、缩放或快捷键语义同步 `navigation.rs`、`injected.rs`、`downloads.rs`、`hotkey.rs`、`../../src/titlebar/` 与 `../../src/inject/`。
- `window_drag.rs`：应用命令 `start_window_drag`（仅 macOS 生效，其他平台空操作）。主线程读取 `NSApp.currentEvent` 与左键状态：本窗口左键按下/拖动直接使用，否则在窗口内指针位置合成 `LeftMouseDown` 后调用 `performWindowDragWithEvent:`，避免 tao `start_dragging` 在 IPC 到达时事件缺失或陈旧导致拖不动/跳位；改 macOS 拖拽同步 `lib.rs`、`../../src/titlebar/titlebar.js` 与 `../Cargo.toml` 的 macOS 依赖。
- `settings_window.rs`：设置 popover 生命周期与创建线程分平台（Windows 后台线程；macOS 及其他非 Windows 平台经 `run_on_main_thread` 在主线程创建），创建前等主窗可见（≤5s，主窗懒重建时）；macOS 上 `monitor_from_point` 使用逻辑点（按窗口缩放换算中心坐标）；定位、高度自适应、主题同步；收起（失焦约 160ms、`hide_settings`、主窗隐藏/最小化或重新展示）即 `destroy` 窗口与子 webview，下次打开重建——入口 `toggle`（菜单/托盘）与 `toggle_from_gear`（齿轮）经 `open_action` 纯函数决定忽略/收起/等待重开/创建；销毁异步生效，重开等旧窗口消失（≤1s）再创建，重开超时或主窗不可见时清意图，创建中到达的重开请求由 `OPEN_GATE`（`OpenGate.retry`）串行挂起后补建，创建失败保留意图供下次打开重试，创建期间被关闭则建完即销毁；`is_open` 取 `WANTED && PRESENTED`；`BLUR_HIDDEN` 齿轮保护在查窗口前判断；`DialogGuard` 在原生对话框期间暂停失焦隐藏、延后隐藏并忽略主窗的隐藏/最小化请求；`close_popover`/`hide_now` 与失焦隐藏经 `clear_recording_on_main` 在主线程兜底调用 `hotkey::set_recording(false)`（macOS 同时恢复菜单）；改布局同步 `../../src/settings/settings.js`。
- `navigation.rs`：哨兵动作分发（含齿轮切换设置 popover、`activity` 忙碌/空闲上报）、站点与顶栏导航守护、外链跳转与主题上报解析；改动作同步 `constants.rs`、`../../src/titlebar/` 与 `../../src/inject/`。
- `injected.rs`：生成站点注入脚本（`download.js` / `zoom.js` / `activity.js` 等，注入 `platform`、缩放信号前缀与 `zoomIn`/`zoomOut`/`zoomReset`/`activity` 动作）与顶栏 `__dscBoot`（含 `lang`/`platform`）/状态更新脚本，从 `../../src/assets/logo.svg` 中带 `id="dsc-logo-path"` 标记的 `<path>` 提取 logo 路径数据（SVG `d`，`logoPath`）；改契约或标记同步 `../../src/assets/logo.svg`、`../../src/inject/` 与 `../../src/titlebar/`。
- `hotkey.rs`：快捷键校验（支持 `Command`/`Option` 修饰键）、注册、替换与失败回滚；维护 `recording` / `desired` / `registered` 状态，`set_recording(true)` 临时注销当前键让按键进入设置页、`false` 恢复 `desired`，录制中的替换与失败回滚保持一致，`is_recording()` 供 `lib.rs` 忽略 Pressed、`window.rs` 空闲回收避让；状态变更在主线程串行（setup、同步命令与 `run_on_main_thread` 清理）；改错误码或状态语义同步 `commands.rs`、`settings_window.rs` 与 `../../src/settings/settings.js`。
- `tray.rs`：托盘图标与菜单构建（显隐切换、设置、始终置顶、开机自启、退出）、点击分发；macOS 左键打开菜单，Windows 左键切换主窗（Linux 未适配）；最小化状态与菜单文案一致；托盘「设置」先唤出主窗再切换 popover（已打开则收起）；改文案同步 `i18n.rs`。
- `commands.rs`：设置 IPC 命令与 DTO（`language` / `languages`（按 `Language::ALL` 顺序的 code、htmlLang、原生名称）/ `htmlLang`、`platform`、`download_dir` / `default_download_dir`、`download_dir_invalid`）；写盘失败返回 `save_failed`，快捷键/自启/URL 的后续步骤失败时做 best-effort 回滚，`reset_settings` 先落盘再执行副作用；`set_language` 通过 `Language::parse` 校验并刷新托盘、顶栏与 macOS 菜单；`set_shortcut_recording` 调用 `hotkey::set_recording` 暂停/恢复全局快捷键，并在 macOS 临时移除/恢复菜单；`pick_download_dir` 经 `DialogGuard` 与 `rfd::AsyncFileDialog`（父窗口为设置 popover）打开系统文件夹对话框（标题取当前语言的 `download_dir_choose`），取消返回 `None`；改 DTO 同步 `../../src/settings/settings.js`。
- `macos_menu.rs`（`cfg(target_os = "macos")`）：原生 App / Edit / View / Window 菜单，含 `Cmd+,` 切换设置 popover、`Cmd+W` 隐藏与自定义 `Cmd+M` 最小化（经 `window::minimize` 以启动空闲计时）；`set_recording` 在录制快捷键时临时 `remove_menu`，结束后重建；`ensure_installed` 在设置 popover 隐藏时兜底恢复菜单；改菜单项或快捷键同步 `constants.rs`、`lib.rs`、`commands.rs` 与 `i18n.rs`。

## 配置索引
- `../tauri.macos.conf.json`：macOS bundle `app` + `dmg`、`category`、`minimumSystemVersion` 13.2。
- `../capabilities/default.json`：只声明 `settings` 窗口，权限为空。
- `../Cargo.toml`：依赖 `rfd`（系统文件夹对话框；不注册 Tauri 插件）与 macOS 目标专用 `objc2` / `objc2-app-kit` / `objc2-foundation`（供 `window_drag.rs` 调用 AppKit）。

## 改后验证
- 改配置、语言、文案或托盘 → `cargo test-core`；实机检查 12 种语言切换、设置 popover 高度自适应，以及托盘置顶/最小化状态（macOS 左键菜单，Windows 左键切换）。
- 改顶栏、站点注入、导航或缩放 → `cargo test-core` + `node scripts/build.mjs check-js`；实机检查顶栏按钮/拖拽、置顶、外链、主题跟随、语言切换、自定义 URL 缩放与页面重载后保持、唤起聚焦。
- 改快捷键或录制流程 → `cargo test-core`；实机检查录制时旧快捷键不触发、新键保存与失败回滚、主窗聚焦或设置 popover 打开时快捷键收起主窗与设置、结束/失焦/隐藏后恢复；Windows 与 macOS 各验一遍。
- 改下载、设置 popover 定位或窗口几何 → `cargo test-core`；实机检查下载目录校验/默认回退/同名去重与右下角提示（含 macOS `path=None` 回退）、文件夹对话框取消/选择/不可写目录与弹窗期间 popover 不隐藏、popover 居中与工作区收缩、多屏与高 DPI（macOS 逻辑点换算与 sheet 归属）。
- 改 macOS 菜单或签名 → 在 macOS 实机检查 `Cmd+C/V/X/A/Q/W`、`Cmd+,`、Dock Reopen、菜单文案刷新与录制时菜单移除/恢复；`node scripts/build.mjs bundle` 的 ad-hoc/Developer ID 产物与 Gatekeeper 提示。
- 改主窗生命周期或空闲回收 → `cargo test-core`；实机检查隐藏/最小化满 `IDLE_EVICT_AFTER` 后进程、托盘与快捷键仍在，唤起按需重建，下载/对话框/录制/流式期间不回收，`--autostart` 启动不预建主窗（可临时缩短阈值验证）。
- 回索引 → [../../AGENTS.md](../../AGENTS.md)。
