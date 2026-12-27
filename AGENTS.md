# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 界面文案只维护在 `src-tauri/src/i18n.rs`，覆盖 10 种语言，托盘、顶栏、设置页由后端下发；`htmlLang` 来自后端；设置页 HTML 仅作启动首帧中文回退。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer；其余配置继承。
- 深浅色以目标网站为唯一来源；顶栏与设置窗自动跟随，不新增主题设置项。
- 主窗口动作只经哨兵导航协议；capability 只声明设置页范围且未授予权限，站点不授予 Tauri 权限。
- 下载经 Tauri `on_download` 接管：`download_dir` 可用时保存到该目录，否则保留 WebView2 默认下载位置；保存目标目录内的同名文件加 ` (n)`。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- 模块索引与变更路由见 [src-tauri/src/README.md](src-tauri/src/README.md)。

## 常用命令
- `.\scripts\build.ps1 check|test|dev|exe|bundle`：统一构建入口，固定从仓库根执行并检查 cargo / Tauri CLI；`bundle` 启用 LTO、打 NSIS 安装包、自动将当前版本归档到 `dist/` 并打印 SHA256（旧安装包只提示不删）。
- `npm run build` 等价于 `.\scripts\build.ps1 bundle`；`npm run dev` 等同 `build.ps1 dev`，`npm run tauri` 仅作逃生口。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：改 `src-tauri/Cargo.toml` 版本 → 提交并推送（含 `Cargo.lock`）→ `.\scripts\build.ps1 bundle` → `git tag vX.Y.Z` 并 `git push origin vX.Y.Z` → `gh release create vX.Y.Z "dist/DeepSeek Chat_X.Y.Z_x64-setup.exe" --title "vX.Y.Z" --notes "..."`。
- `node --check <file>`：校验顶栏、注入与设置页脚本语法。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 24 项通过；脚本语法检查通过。

## 待办
- [ ] 实机回归：双 webview、设置 popover 居中/工作区收缩、下载（右下角提示/回退/同名去重）、托盘置顶与最小化状态、语言下拉框/10 语言。
- [ ] 评估 macOS / Linux 适配范围与打包目标。

## 活跃坑
- Windows 上在命令或事件回调内创建 webview 会死锁；主窗子 webview 仅在 setup 创建，设置 popover 走独立线程。
- Cargo 缓存（target 目录）是增量编译的关键，勿在构建后删除；默认位于 `src-tauri/target`，设置 `CARGO_TARGET_DIR` 时以其为准，均不进版本库。
- `exe` 与 `bundle` 使用的 release profile 不同，来回切换会触发重编；日常迭代用 `check` / `test` / `dev`，发版才跑 `bundle`。
- 主窗口多 webview 依赖 `tauri` 的 `unstable` 特性；升级时复核 `Window::add_child`、子 webview 布局与导航守卫。
- `.cargo/config.toml` 默认离线；拉取新依赖时执行 `cargo fetch --config 'net.offline=false' --manifest-path src-tauri/Cargo.toml`。
- 设置 popover 高度由页面计算并调用 `fit_settings_window`；位置相对主窗内容区居中，按目标显示器工作区收缩并夹取。改布局后实机检查自适应、居中与夹取。
- 下载由 `on_download` 接管；wry 不显示原生下载 UI，完成/失败经页面右下角提示与 stderr 日志反馈；`unique_path` 先查后用，并发同名仍有竞争。

## 文档地图
- 架构设计 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
