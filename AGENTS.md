# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)；支持 Windows 11（WebView2）与 macOS 13.2+（WKWebView）；Linux 仅保留构建脚本分支，尚未适配。
- 界面文案只在 `src-tauri/src/i18n.rs` 维护（12 种语言、按平台区分的提示）；语言元数据、顺序与 locale 解析归 `src-tauri/src/language.rs`，设置页选项由后端 `languages` DTO 下发；`htmlLang` 来自后端；设置页 HTML 仅保留语言模板与启动首帧中文回退；快捷键提示按平台区分 `Command`/`Option` 或 `Ctrl`/`Alt`。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer。
- 深浅色以目标网站为唯一来源；顶栏与设置 popover 自动跟随，不新增主题设置项。
- 站点不授予任何 Tauri 权限；`settings` capability 权限为空。主窗口动作只经哨兵导航，唯一例外是 macOS 顶栏拖拽的本地应用命令 `start_window_drag` 与页面缩放文档标题信号。
- 页面缩放只经站点文档标题信号 `zoom-in` / `zoom-out` / `zoom-reset`（不经导航，避免旧版 WebView2 取消导航的瞬时缩放闪帧），不启用 `zoom_hotkeys_enabled`，不向站点授予缩放权限。
- 下载经 Tauri `on_download` 接管，设置页可用系统文件夹对话框选择下载目录；规则与边界见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- PR 标题按 `type(scope): summary`：`type` 与唯一 `type:` 标签同词，`scope` 对应至少一个 `area:` 标签（可用 area 名或更细的模块词）；待 Windows/macOS 实机验证时加 `needs: manual-qa`。

## 常用命令
- `node scripts/build.mjs check|test|dev|exe|bundle|check-js`：跨平台构建入口，固定从仓库根执行并检查 cargo / Tauri CLI；`npm run check|test|dev|build|check:js` 是快捷包装（`build` = `bundle`），`npm run tauri` 仅作逃生口。
- `bundle`：启用 LTO，按平台生成 Windows NSIS、macOS app+dmg（Linux 分支为 appimage，未适配）；可选 `--target <triple>`（如 macOS 通用包 `universal-apple-darwin`）透传 Tauri CLI 并归档自 `<triple>/release/bundle/…`；产物位于 Cargo target 的 `release/bundle/nsis|macos|dmg`（设置 `CARGO_TARGET_DIR` 时以该目录为准），当前版本的安装包或 DMG 会归档到 `dist/` 并打印 SHA-256，旧产物只列出、不删除；macOS 未设 `APPLE_SIGNING_IDENTITY` 时使用 ad-hoc `-`。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：
  1. 更新 `src-tauri/Cargo.toml` 版本（同步 `Cargo.lock`），提交并推送。
  2. Windows 本地运行 `node scripts/build.mjs bundle`；macOS 构建用 `gh workflow run macos-bundle.yml --ref main` 触发 `macOS Bundle` workflow（`macos-15-intel` runner 上以 `--target universal-apple-darwin` 构建通用包），或本地运行 `bundle` 并按需设置 Developer ID 签名与公证环境变量。
  3. 打 tag 并推送：`git tag vX.Y.Z && git push origin vX.Y.Z`。
  4. 创建 Release 并附上各平台产物与 SHA-256；`dist/` 中的文件名含空格（如 `DeepSeek Chat_X.Y.Z_x64-setup.exe`、`DeepSeek Chat_X.Y.Z_<arch>.dmg`），在命令中需要加引号。
- `node scripts/build.mjs check-js`：校验 `src/` 下 JS 与 `scripts/` 下 JS/MJS 语法；单文件可用 `node --check <file>`。构建脚本纯函数测试用 `node --test scripts/build.test.mjs`。
- CI：push 到 `main` 与 PR 在 `windows-latest` 和 `macos-15-intel` 跑 `check-js`、构建脚本 node:test、`cargo fmt --check`、`cargo clippy --all-targets -D warnings` 与完整 `cargo test`（仅文档改动跳过；新推送取消同 ref 的旧运行）；macOS DMG 由独立的 `macOS Bundle` workflow 手动触发（`gh workflow run macos-bundle.yml --ref main`；`macos-15-intel` 上构建 universal 包）并上传 `macos-dmg` artifact。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 格式检查、Clippy 与 79 项单元测试通过；脚本语法与构建脚本单测通过。

## 待办
- [ ] 实机回归（Windows）：三个子 webview、设置 popover 居中/工作区收缩、下载通知栈（右上角、图标、整卡打开文件、动态 1–2 张、顶栏文件夹按钮与悬浮「下载位置：路径」、换语言后悬浮文案即时刷新、回退/同名去重/文件夹选择）、托盘置顶与最小化状态、语言菜单与滚动条、主窗空闲回收后托盘/快捷键重建。
- [ ] 实机回归（macOS）：菜单与 `Cmd+W`/`Cmd+,`、交通灯顶栏与拖拽、Dock Reopen、托盘左键菜单、`Command`/`Option` 热键与 `⌘⌃⌥⇧` 显示、缩放、下载通知栈与文件夹选择对话框、主窗空闲回收后托盘/快捷键重建；正式分发需 Developer ID 签名与公证。
- [ ] 评估 Linux 适配范围与打包目标。

## 活跃坑
- Cargo 默认离线（`.cargo/config.toml`）；拉取依赖用 `cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml`。target 缓存是增量编译的关键，勿删；`exe` 与 `bundle` 使用不同 release profile，日常用 `check` / `test` / `dev`，发版才跑 `bundle`。
- 旧版 WebView2 取消导航可能造成瞬时缩放闪帧（当前会经 NavigationCompleted/Finished 重放缩放，不是持久重置）；页面缩放仍走文档标题信号，勿改回哨兵导航。
- 设置 popover 的位置与高度由页面测量和主窗几何共同决定，改布局后按前端与后端手册的验证项实机检查自适应、居中与工作区收缩。
- 设置 popover 隐藏即销毁窗口与 WebView，下次打开重建（`settings_window.rs`）；改其生命周期需保留失焦齿轮保护、异步销毁重开等待与 `DialogGuard` 延后隐藏语义，并按手册实机检查收起/重开、录制中关闭与设置保留。
- 主窗隐藏/最小化满 `IDLE_EVICT_AFTER` 且空闲时销毁窗口与三个子 webview（`window.rs`），托盘与快捷键保留；唤起入口按需重建，空闲回收销毁最后一个窗口触发的无退出码 `ExitRequested` 经 `keep_alive_on_reclaim` 拦截，回收避让下载、对话框、录制与站点活动（`activity.js` 哨兵）。实机验证可临时缩短阈值。

## 文档地图
- 架构说明 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
