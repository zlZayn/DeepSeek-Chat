# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 中英文案只维护在 `src-tauri/src/i18n.rs`，三端 UI 由后端下发。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer；其余配置继承。
- 深浅色以目标网站为唯一来源；顶栏与设置窗自动跟随，不新增主题设置项。
- 窗口动作只经哨兵导航协议，不向网页开放 Tauri IPC。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- 模块索引与变更路由见 [src-tauri/src/README.md](src-tauri/src/README.md)。

## 常用命令
- `.\scripts\build.ps1 check|test|dev|exe|bundle`：按用途分层构建；`bundle` 启用 LTO 并打 NSIS 安装包。
- `cargo check-core` / `cargo test-core`：仓库根执行的 Cargo 别名。
- 发版：改 `src-tauri/Cargo.toml` 版本 → `.\scripts\build.ps1 bundle` → `git tag vX.Y.Z` → `gh release create vX.Y.Z "dist/DeepSeek Chat_X.Y.Z_x64-setup.exe" --title "vX.Y.Z" --notes "..."`。
- `node --check <file>`：校验注入脚本与设置页脚本语法。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 7 项通过；脚本语法检查通过。
- 1.1.0 实机回归通过：顶栏、图钉置顶、最大化、最小化、托盘、单实例、设置窗、热键录制、中英切换、唤起聚焦、主题跟随、蓝色开关。

## 待办
- [ ] 评估 macOS / Linux 适配范围与打包目标。

## 活跃坑
- Windows 上在回调主线程内创建 webview 会死锁，设置窗在独立线程创建。
- Cargo 缓存（target 目录）是增量编译的关键，勿在构建后删除；默认位于 `src-tauri/target`，设置 `CARGO_TARGET_DIR` 时以其为准，均不进版本库。
- `exe` 与 `bundle` 使用的 release profile 不同，来回切换会触发重编；日常迭代用 `check` / `test` / `dev`，发版才跑 `bundle`。
- `.cargo/config.toml` 默认离线；拉取新依赖时临时加 `--config 'net.offline=false'` 执行 `cargo fetch`。
- 设置窗高度由页面计算并调用 `fit_settings_window`，修改布局后需实机检查自适应。

## 文档地图
- 架构设计 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
