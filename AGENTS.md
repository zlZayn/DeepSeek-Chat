# DeepSeek Chat — 维护索引

## 全局规则
- 架构与不变约束见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
- 中英文案只维护在 `src-tauri/src/i18n.rs`，三端 UI 由后端下发。
- 版本号只维护在 `src-tauri/Cargo.toml`，遵循 SemVer；其余配置继承。
- 窗口动作只经哨兵导航协议，不向网页开放 Tauri IPC。
- 提交信息按 `type(scope): summary`，例如 `docs(readme): add disclaimer`。
- 模块索引与变更路由见 [src-tauri/src/README.md](src-tauri/src/README.md)。

## 常用命令
- `npm run build`：构建 Release 与 NSIS 安装包。
- `cargo test --lib`：运行 Rust 单元测试（在 `src-tauri/` 下）。
- 发版：改 `src-tauri/Cargo.toml` 版本 → `npm run build` → `git tag vX.Y.Z` → `gh release create vX.Y.Z "dist/DeepSeek Chat_X.Y.Z_x64-setup.exe" --generate-notes`。
- `node --check <file>`：校验注入脚本与设置页脚本语法。
- 文档改动后跑 skill 的 `check-markdown-links.py` 与 `check-line-endings.py`。

## 验证快照
- Rust 单元测试 7 项通过；脚本语法检查通过。
- 1.0.1 实机回归通过：顶栏、图钉置顶、最大化、最小化、托盘、单实例、设置窗、热键录制、中英切换。

## 待办
- [ ] 评估 macOS / Linux 适配范围与打包目标。

## 活跃坑
- Windows 上在回调主线程内创建 webview 会死锁，设置窗在独立线程创建。
- 构建缓存体积较大；用临时 `CARGO_TARGET_DIR` 控制位置，构建后清理。
- 设置窗高度由页面计算并调用 `fit_settings_window`，修改布局后需实机检查自适应。

## 文档地图
- 架构设计 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Rust 模块手册 → [src-tauri/src/README.md](src-tauri/src/README.md)
- 前端手册 → [src/README.md](src/README.md)
- 决策与依据 → [.agents/notes/README.md](.agents/notes/README.md)
