# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 中英文案只维护在 `src-tauri/src/i18n.rs`，三端 UI 由后端下发。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer；其余配置继承。
- 深浅色以目标网站为唯一来源；顶栏与设置窗自动跟随，不新增主题设置项。
- 窗口动作只经哨兵导航协议；站点不授予 Tauri 权限。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- 模块索引与变更路由见 [src-tauri/src/README.md](src-tauri/src/README.md)。

## 常用命令
- `.\scripts\build.ps1 check|test|dev|exe|bundle`：按用途分层构建；`bundle` 启用 LTO 并打 NSIS 安装包。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：改 `src-tauri/Cargo.toml` 版本 → `.\scripts\build.ps1 bundle` → `git tag vX.Y.Z` → `gh release create vX.Y.Z "dist/DeepSeek Chat_X.Y.Z_x64-setup.exe" --title "vX.Y.Z" --notes "..."`。
- `node --check <file>`：校验顶栏、注入与设置页脚本语法。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 10 项通过；脚本语法检查通过。
- 双 webview 重构后待实机回归：顶栏、配色跟随、设置 popover、唤起聚焦、多屏/高 DPI。

## 待办
- [ ] 评估 macOS / Linux 适配范围与打包目标。

## 活跃坑
- Windows 上在命令或事件回调内创建 webview 会死锁；主窗子 webview 仅在 setup 创建，设置 popover 走独立线程。
- Cargo 缓存（target 目录）是增量编译的关键，勿在构建后删除；默认位于 `src-tauri/target`，设置 `CARGO_TARGET_DIR` 时以其为准，均不进版本库。
- `exe` 与 `bundle` 使用的 release profile 不同，来回切换会触发重编；日常迭代用 `check` / `test` / `dev`，发版才跑 `bundle`。
- 主窗口多 webview 依赖 `tauri` 的 `unstable` 特性；升级时复核 `Window::add_child`、子 webview 布局与导航守卫。
- `.cargo/config.toml` 默认离线；拉取新依赖时临时加 `--config 'net.offline=false'` 执行 `cargo fetch`。
- 设置 popover 高度由页面计算并调用 `fit_settings_window`，改布局后实机检查自适应与贴边夹取。

## 文档地图
- 架构设计 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
