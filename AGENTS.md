# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)；支持 Windows 11（WebView2）与 macOS 13.2+（WKWebView）；Linux 仅保留构建脚本分支，尚未适配。
- 界面文案只在 `src-tauri/src/i18n.rs` 维护（10 种语言、按平台区分的提示），托盘、顶栏、设置页由后端下发；`htmlLang` 来自后端；设置页 HTML 仅作启动首帧中文回退；快捷键提示按平台区分 Command/Option 或 Ctrl/Alt。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer。
- 深浅色以目标网站为唯一来源；顶栏与设置 popover 自动跟随，不新增主题设置项。
- 站点不授予任何 Tauri 权限；`settings` capability 权限为空。主窗口动作只经哨兵导航，唯一例外是 macOS 顶栏拖拽的本地应用命令 `start_window_drag`（远程站点无法调用应用命令）。
- 页面缩放只经哨兵 `zoom-in` / `zoom-out` / `zoom-reset`，不启用 `zoom_hotkeys_enabled`，不向站点授予缩放权限。
- 下载经 Tauri `on_download` 接管：目标目录同名文件加 ` (n)`，`Requested` 阶段记录目标路径，供 macOS `Finished.path=None` 时回退；设置页可用系统文件夹对话框选择下载目录。规则与边界见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。

## 常用命令
- `node scripts/build.mjs check|test|dev|exe|bundle|check-js`：跨平台构建入口，固定从仓库根执行并检查 cargo / Tauri CLI；`npm run check|test|dev|build|check:js` 是快捷包装（`build` = `bundle`），`npm run tauri` 仅作逃生口。
- `bundle`：启用 LTO，按平台生成 Windows NSIS、macOS app+dmg（Linux 分支为 appimage，未适配）；产物位于 Cargo target 的 `release/bundle/nsis|macos|dmg`（设置 `CARGO_TARGET_DIR` 时以该目录为准），当前版本的安装包或 DMG 会归档到 `dist/` 并打印 SHA-256，旧产物只列出、不删除；macOS 未设 `APPLE_SIGNING_IDENTITY` 时使用 ad-hoc `-`。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：
  1. 更新 `src-tauri/Cargo.toml` 版本（同步 `Cargo.lock`），提交并推送。
  2. Windows 本地运行 `node scripts/build.mjs bundle`；macOS 构建用 `gh workflow run macos-bundle.yml --ref main` 触发 `macOS Bundle` workflow，或本地运行 `bundle` 并按需设置 Developer ID 签名与公证环境变量。
  3. 打 tag 并推送：`git tag vX.Y.Z && git push origin vX.Y.Z`。
  4. 创建 Release 并附上各平台产物与 SHA-256；`dist/` 中的文件名含空格（如 `DeepSeek Chat_X.Y.Z_x64-setup.exe`、`DeepSeek Chat_X.Y.Z_<arch>.dmg`），在命令中需要加引号。
- `node scripts/build.mjs check-js`：校验 `src/` 下全部 JavaScript 语法；单文件可用 `node --check <file>`。
- CI：push 到 `main` 与 PR 在 `windows-latest` 和 `macos-latest` 跑 `check-js` 与 Rust 单测（仅文档改动跳过；新推送取消同 ref 的旧运行）；macOS DMG 由独立的 `macOS Bundle` workflow 手动触发（`gh workflow run macos-bundle.yml --ref main`）并上传 `macos-dmg` artifact。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 28 项通过；脚本语法检查通过。

## 待办
- [ ] 实机回归（Windows）：双 webview、设置 popover 居中/工作区收缩、下载（右下角提示/回退/同名去重/文件夹选择）、托盘置顶与最小化状态、语言菜单与滚动条。
- [ ] 实机回归（macOS）：菜单与 `Cmd+W`/`Cmd+,`、交通灯顶栏与拖拽、Dock Reopen、托盘左键菜单、Command/Option 热键与 ⌘⌃⌥⇧ 显示、缩放、下载提示与文件夹选择对话框；正式分发需 Developer ID 签名与公证。
- [ ] 评估 Linux 适配范围与打包目标。

## 活跃坑
- 创建 webview 的线程约束：Windows 在命令或事件回调主线程创建会死锁，设置 popover 走后端线程；macOS 及其他非 Windows 平台必须经 `run_on_main_thread` 在主线程创建（见 `settings_window.rs`）。主窗子 webview 只在 setup 创建。
- Cargo 默认离线（`.cargo/config.toml`）；拉取依赖用 `cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml`。target 缓存是增量编译的关键，勿删；`exe` 与 `bundle` 使用不同 release profile，日常用 `check` / `test` / `dev`，发版才跑 `bundle`。
- 主窗口多 webview 依赖 `tauri` 的 `unstable` 特性；升级时复核 `Window::add_child`、子 webview 布局与导航守卫。
- 设置 popover 的位置与高度由页面测量和主窗几何共同决定，改布局后实机检查自适应、居中与工作区收缩；macOS 的 `monitor_from_point` 用逻辑点（见 `settings_window.rs`）。
- macOS 录制快捷键时必须临时移除原生菜单，并在结束、失焦、隐藏或切换语言后重建；`settings_window::hide` 会兜底恢复（见 `macos_menu.rs`）。
- 缩放不依赖 WebView 原生热键或权限；改缩放后回归自定义目标 URL 与页面重载后的保持。
- 下载完成没有原生下载 UI，只有页面右下角提示；同名去重先检查后落盘，并发同名仍有竞争；改下载规则时复核 macOS `Finished.path=None` 的回退。
- 原生文件夹对话框打开期间：`settings_window::DialogGuard` 暂停设置 popover 的失焦隐藏并延后其 `hide` 请求，`window::hide` / `minimize` 直接忽略；新增其他原生对话框时沿用该守卫。
- 设置页正文与语言菜单的滚动条共用 `createOverlayScrollbar` + `.scroll-host` / `.scroll-gutter` / `.scroll-thumb`：正文用 l1 令牌、菜单用 l2 令牌，原生滚动条已隐藏；改滚动容器或菜单结构时同步 DOM、CSS 与 JS，不要重新露出原生滚动条。

## 文档地图
- 架构说明 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
