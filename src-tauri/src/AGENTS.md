# src-tauri/src/ — 规则层

继承根规则，见 [../../AGENTS.md](../../AGENTS.md)。

- 界面文案只在 `i18n.rs` 维护；新增文案键或语言需同步 `language.rs` 的语言元数据与 locale 映射、`i18n.rs` 的 `LanguagePack` / 标签常量，以及 `commands.rs` 的 `languages` DTO；设置页选项由后端下发，不在 HTML 硬编码语言列表；`htmlLang` 由后端下发；设置页 HTML 仅保留启动首帧中文回退。
- 顶栏动作只经 `constants::action` 与哨兵导航暴露；唯一例外是 macOS 顶栏拖拽的应用命令 `start_window_drag`。`settings` capability 权限为空，站点（远程页面）不开放 IPC。
- 页面缩放只经站点文档标题信号 `zoom-in` / `zoom-out` / `zoom-reset` 交给 `window.rs`（不经导航，避免旧版 WebView2 取消导航的瞬时缩放闪帧）；不启用 `zoom_hotkeys_enabled`，不向站点授予缩放权限（机制见 [README.md](README.md) 与 [../../docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md)）。
- 主窗口状态变更必须调用 `window::sync_shell_state`；涉及置顶、显隐或最小化的变更还要调用 `tray::refresh`；切换语言时同步重建 macOS 菜单。
- 创建 webview 按平台处理线程：Windows 主窗重建/设置 popover 走后台线程，macOS 及其他非 Windows 平台经 `run_on_main_thread` 在主线程创建；主窗启动可见时在 setup 创建，空闲回收后由 `window.rs` 重建线程先等旧窗销毁再按平台创建；新增窗口沿用这些线程分支。设置 popover 隐藏即销毁窗口与子 webview（`Window::destroy` 异步生效），下次打开重建；重开等旧窗口消失、创建中的重开请求由 `OPEN_GATE` 串行挂起补建、创建失败保留意图供下次打开重试、重开超时或主窗不可见清意图、失焦齿轮保护前置、创建中被关闭即销毁，改动生命周期需保留这些语义。
- 主窗隐藏或最小化后由 `window.rs` 计时，空闲满 `IDLE_EVICT_AFTER` 且无对话框、录制、下载或站点活动（`activity.js` 哨兵）时销毁主窗与三个子 webview；托盘与快捷键保持在 Rust 壳中，所有唤起入口（含设置）必须按需重建主窗并等主窗可见再建 popover。空闲回收销毁最后一个窗口触发的无退出码 `ExitRequested` 须经 `keep_alive_on_reclaim` 拦截，带退出码的显式退出放行。
- 主窗口多 webview 依赖 `tauri` 的 `unstable` 特性；升级 Tauri 时复核 `Window::add_child`、子 webview 布局与导航守卫。
- 录制快捷键必须调用 `set_shortcut_recording`：暂停全局快捷键（注销当前键并让 `lib.rs` 快捷键回调忽略 Pressed），macOS 同时临时移除原生菜单；结束录制、主窗隐藏或设置 popover 收起/失焦隐藏（销毁）时恢复保存的快捷键与菜单。快捷键状态变更在主线程串行，后台隐藏/失焦路径经 `run_on_main_thread` 清理。快捷键文案与修饰键提示需按平台区分（macOS 支持 `Command`/`Option`）。
- 原生文件对话框必须经 `settings_window::DialogGuard` 获取会话：它防止并发弹窗、暂停设置 popover 的失焦隐藏、忽略主窗隐藏/最小化，并在结束后补执行期间积压的隐藏请求（销毁 popover）。
- 下载同名去重先检查后落盘，并发同名仍有竞争；改下载规则时复核 macOS `Finished.path=None` 的回退。Windows WebView2 可能不触发 `Finished` / `StateChanged`，下载提示与进行中计数不得只依赖该事件（`Requested` 登记 + 落盘观察兜底）。下载通知栈必须留在本地 `downloads` 覆盖层 webview（不得重新注入站点 DOM，避免宿主被远程页面重排造成点击劫持）；`open-download` 只由本地覆盖层 `handle_downloads` 处理并按一次性 token 查最近完成下载账本，URL 不得携带路径；打开下载文件夹只由本地顶栏 `handle_chrome` 处理，顶栏悬浮提示显示「下载位置：路径」（文案来自 `i18n.rs`，随语言切换刷新）；通知页使用 closed shadow DOM、初始化时捕获原语与非可写全局。
- 本目录改动后在仓库根跑 `node scripts/build.mjs check` 与 `node scripts/build.mjs test`（或 `cargo test-core`）回归。
