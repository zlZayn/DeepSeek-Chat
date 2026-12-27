# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)；支持 Windows 11（WebView2）与 macOS 13.2+（WKWebView）。
- 界面文案只维护在 `src-tauri/src/i18n.rs`，覆盖 10 种语言，托盘、顶栏、设置页由后端下发；`htmlLang` 来自后端；设置页 HTML 仅作启动首帧中文回退；快捷键修饰键提示按平台区分 Command/Option 或 Ctrl/Alt。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer；其余配置继承。
- 深浅色以目标网站为唯一来源；顶栏与设置窗自动跟随，不新增主题设置项。
- 主窗口动作只经哨兵导航协议；例外是 macOS 顶栏拖拽调用应用命令 `start_window_drag`（`window_drag.rs` 在主线程用当前或合成的左键按下事件启动 AppKit 拖动，远程站点无法调用应用命令）；capability 只声明 `settings` 窗口且权限为空，站点不授予 Tauri 权限。
- 页面缩放只经哨兵 `zoom-in` / `zoom-out` / `zoom-reset`（0.5–3.0、步进 0.1，页面加载后重新应用），不给站点授予缩放权限。
- 下载经 Tauri `on_download` 接管：`download_dir` 可用时保存到该目录，否则保留 WebView2 / WKWebView 默认下载位置；保存目标目录内同名文件加 ` (n)`；`Requested` 阶段记录目标路径，`Finished` 阶段在 macOS 无 `path` 时回退用它生成提示。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- 模块索引与变更路由见 [src-tauri/src/README.md](src-tauri/src/README.md)。

## 常用命令
- `node scripts/build.mjs check|test|dev|exe|bundle|check-js`：跨平台构建入口，固定从仓库根执行并检查 cargo / Tauri CLI；`bundle` 启用 LTO，按平台打 Windows NSIS、macOS app+dmg、Linux appimage，自动将当前版本归档到 `dist/` 并打印 SHA256（旧产物只提示不删）；macOS 未设 `APPLE_SIGNING_IDENTITY` 时使用 ad-hoc `-`。
- `npm run check|test|dev|build|check:js` 是上述任务的快捷包装（`build` = `bundle`）；`npm run tauri` 仅作逃生口。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：改 `src-tauri/Cargo.toml` 版本 → 提交并推送（含 `Cargo.lock`）→ 在 Windows 与 macOS 各跑 `node scripts/build.mjs bundle`（正式 macOS 包设置签名/公证环境变量）→ `git tag vX.Y.Z` 并 `git push origin vX.Y.Z` → `gh release create vX.Y.Z dist/DeepSeek Chat_X.Y.Z_x64-setup.exe "dist/DeepSeek Chat_X.Y.Z_<arch>.dmg" --title "vX.Y.Z" --notes "..."`（按平台实际产物名附上）。
- `node scripts/build.mjs check-js`：校验 `src/` 下全部 JavaScript 语法；单文件可用 `node --check <file>`。
- CI：GitHub Actions 在 `windows-latest` 与 `macos-latest` 跑 `check-js` 与 Rust 单测；手动 dispatch 另有 macOS DMG 构建并上传 `macos-dmg` artifact。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 28 项通过；脚本语法检查通过。

## 待办
- [ ] 实机回归（Windows）：双 webview、设置 popover 居中/工作区收缩、下载（右下角提示/回退/同名去重）、托盘置顶与最小化状态、语言菜单。
- [ ] 实机回归（macOS）：菜单与 `Cmd+W`/`Cmd+,`、交通灯顶栏与拖拽、Dock Reopen、托盘左键菜单、Command/Option 热键与 ⌘⌃⌥⇧ 显示、缩放与下载提示；正式分发需 Developer ID 签名与公证。
- [ ] 评估 Linux 适配范围与打包目标。

## 活跃坑
- Windows 上在命令或事件回调内创建 webview 会死锁（设置 popover 走后台线程）；macOS 窗口只能在主线程创建（设置 popover 用 `run_on_main_thread`）；主窗子 webview 仅在 setup 创建。
- Cargo 缓存（target 目录）是增量编译的关键，勿在构建后删除；默认位于 `src-tauri/target`，设置 `CARGO_TARGET_DIR` 时以其为准，均不进版本库。
- `exe` 与 `bundle` 使用的 release profile 不同，来回切换会触发重编；日常迭代用 `check` / `test` / `dev`，发版才跑 `bundle`。
- 主窗口多 webview 依赖 `tauri` 的 `unstable` 特性；升级时复核 `Window::add_child`、子 webview 布局与导航守卫。
- `.cargo/config.toml` 默认离线；拉取新依赖时执行 `cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml`。
- 设置 popover 高度由页面计算并调用 `fit_settings_window`；位置相对主窗内容区居中，按目标显示器工作区收缩并夹取；macOS 的 `monitor_from_point` 用逻辑点，传入前需按窗口缩放换算。改布局后实机检查自适应、居中与夹取。
- 缩放不走 `zoom_hotkeys_enabled` / `core:webview:allow-set-webview-zoom`；站点 `zoom.js` 捕获 Cmd/Ctrl +/-/0、Ctrl+滚轮与触控板捏合手势后走哨兵，`window.rs` 维护 0.5–3.0、0.1 步进并在页面加载后重新应用；改缩放需回归自定义目标 URL。
- macOS 录制快捷键会临时移除原生菜单（`set_shortcut_recording`），避免菜单 key equivalent 吞掉 `Cmd+W` / `Cmd+Q` 等按键；结束后重建，切换语言也会重建菜单。
- 下载由 `on_download` 接管；`Requested` 阶段记录 URL→目标路径，macOS WKWebView 的 `Finished` 可能 `path=None`，回退记录路径显示文件名/目录；wry 不显示原生下载 UI，完成/失败经页面右下角提示与 stderr 日志反馈；`unique_path` 先查后用，并发同名仍有竞争。

## 文档地图
- 架构设计 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
