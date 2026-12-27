# src-tauri/src/ — 模块手册

- 职责：窗口生命周期、双 webview 布局、托盘、快捷键、配置持久化、导航守护、注入脚本与 IPC 命令。
- 工作约束见 [AGENTS.md](AGENTS.md)，设计约束见 [../../docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md)。

## 模块索引
- `lib.rs`：插件装配、启动流程、退出时保存几何；改插件或启动参数时同步 `geometry.rs`。
- `main.rs`：Windows release 下隐藏控制台；无需改动。
- `constants.rs`：应用名、默认网址、窗口尺寸、webview label 与页面、动作名与前缀；改动同步 `window.rs`、`injected.rs`、`../../src/titlebar/` 与 `../../src/inject/`。
- `settings.rs`：配置结构、校验、语言与原子落盘；改字段同步 `commands.rs` 与 `../../src/settings/settings.js`。
- `i18n.rs`：中英文案单一来源；改文案同步 `tray.rs`、`injected.rs` 与 `../../src/settings/settings.js`、`../../src/titlebar/titlebar.js` 的键名。
- `geometry.rs`：初始定位与多屏防越界；改尺寸策略同步 `constants.rs`。
- `window.rs`：主窗口与双 webview 生命周期（布局、显隐、置顶、最大化、拖动、聚焦、主题缓存与顶栏同步）；改布局或动作同步 `navigation.rs`、`injected.rs` 与 `../../src/titlebar/`。
- `settings_window.rs`：设置 popover 的独立线程创建（规避 Windows 主线程回调死锁）、贴主窗右上角定位与工作区夹取、失焦与主窗隐藏时收起、自适应高度与主题同步；改布局同步 `../../src/settings/settings.js`。
- `navigation.rs`：哨兵动作分发、站点与顶栏的导航守护、外链跳转与主题上报解析；改动作同步 `constants.rs`、`../../src/titlebar/` 与 `../../src/inject/`。
- `injected.rs`：生成站点注入脚本与顶栏 `__dscBoot` / 状态更新脚本，提取 logo 路径；改契约同步 `../../src/inject/` 与 `../../src/titlebar/`。
- `hotkey.rs`：快捷键校验、注册、替换与失败回滚；改错误码同步 `commands.rs` 与 `../../src/settings/settings.js`。
- `tray.rs`：托盘图标与菜单构建、点击分发；托盘「设置」先唤出主窗再开 popover；改文案同步 `i18n.rs`。
- `commands.rs`：设置 IPC 命令与 DTO；改 DTO 同步 `../../src/settings/settings.js`。

## 变更路由
- 改配置或文案 → 跑 `cargo test --lib` + 实机检查设置 popover 中英切换与高度自适应。
- 改顶栏、站点注入或导航 → 跑 `cargo test --lib` + 实机检查顶栏按钮、置顶、外链、主题跟随与唤起聚焦。
- 改窗口几何或 popover 定位 → 实机检查主窗首次定位、多屏、高 DPI 与工作区夹取。
- 回索引 → [../../AGENTS.md](../../AGENTS.md)。
