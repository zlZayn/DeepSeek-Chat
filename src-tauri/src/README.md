# src-tauri/src/ — 模块手册

- 职责：窗口生命周期、托盘、快捷键、配置持久化、导航守护、注入脚本与 IPC 命令。
- 工作约束见 [AGENTS.md](AGENTS.md)，设计约束见 [../../docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md)。

## 模块索引
- `lib.rs`：插件装配、启动流程、退出时保存几何；改插件或启动参数时同步 `geometry.rs`。
- `main.rs`：Windows release 下隐藏控制台；无需改动。
- `constants.rs`：应用名、默认网址、窗口尺寸、动作名与前缀；改动同步 `injected.rs` 与 `../../src/inject/shell.js`。
- `settings.rs`：配置结构、校验、语言与原子落盘；改字段同步 `commands.rs` 与 `../../src/settings/settings.js`。
- `i18n.rs`：中英文案单一来源；改文案同步 `tray.rs`、`injected.rs` 与 `../../src/settings/settings.js` 的键名。
- `geometry.rs`：初始定位与多屏防越界；改尺寸策略同步 `constants.rs`。
- `window.rs`：主窗口创建、显隐、置顶、最大化、拖动、唤起聚焦与当前主题；改动作同步 `navigation.rs` 与 `injected.rs`。
- `settings_window.rs`：设置窗创建、线程规避、自适应高度与主题同步；改布局同步 `../../src/settings/settings.js`。
- `navigation.rs`：哨兵动作分发、域名守护、外链跳转与主题上报；改动作同步 `constants.rs` 与 `../../src/inject/`。
- `injected.rs`：生成 `__dscBoot` 与状态更新脚本，提取 logo 路径；改契约同步 `../../src/inject/`。
- `hotkey.rs`：快捷键校验、注册、替换与失败回滚；改错误码同步 `commands.rs` 与 `../../src/settings/settings.js`。
- `tray.rs`：托盘图标与菜单构建、点击分发；改文案同步 `i18n.rs`。
- `commands.rs`：设置 IPC 命令与 DTO；改 DTO 同步 `../../src/settings/settings.js`。

## 变更路由
- 改配置或文案 → 跑 `cargo test --lib` + 实机检查设置窗中英切换。
- 改顶栏或导航 → 跑 `cargo test --lib` + 实机检查顶栏按钮、置顶与外链。
- 改窗口几何 → 实机检查首次居中、多屏与高 DPI。
- 回索引 → [../../AGENTS.md](../../AGENTS.md)。
