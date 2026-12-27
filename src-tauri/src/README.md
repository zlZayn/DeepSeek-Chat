# src-tauri/src/ — 模块手册

- 职责：窗口生命周期、双 webview 布局、托盘、快捷键、配置持久化、下载落盘、导航守护、注入脚本与 IPC 命令。
- 工作约束见 [AGENTS.md](AGENTS.md)，设计约束见 [../../docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md)。

## 模块索引
- `lib.rs`：模块与插件装配、启动流程、退出时保存几何；改插件或启动参数时复核 `window.rs`、`tray.rs` 的启动与显隐路径。
- `main.rs`：Windows release 下隐藏控制台；无需改动。
- `constants.rs`：应用名、默认网址、窗口尺寸、webview label 与页面、动作名与前缀；改尺寸同步 `window.rs`、`geometry.rs`、`settings_window.rs`，改 label/页面同步 `window.rs`、`settings_window.rs`，改动作名/前缀同步 `injected.rs`、`navigation.rs` 与 `../../src/titlebar/`、`../../src/inject/`。
- `settings.rs`：配置结构（含 `download_dir`）、校验、语言与原子落盘；`Language` 支持 10 种语言（`ALL` / `parse` / `html_lang`），默认取系统 locale 主语言，不支持时回退 `en`；改字段同步 `commands.rs`、`downloads.rs` 与 `../../src/settings/settings.js`。
- `downloads.rs`：下载事件处理（改写目标路径、完成/失败提示与日志）、目录校验（绝对路径、可创建、可写探针）、可用目录判定与同名文件 ` (n)` 去重；改规则同步 `window.rs`、`settings.rs`、`commands.rs` 与 `../../src/settings/settings.js`。
- `i18n.rs`：界面文案单一来源：10 套 `Labels` 与按语言生成的下载提示模板（`download_done` / `download_failed`，空文件名用 `file_fallback`）；新增语言或键同步 `settings.rs`（`Language`）、`commands.rs`（`htmlLang`）、`../../src/settings/index.html` 选项，以及 `tray.rs`、`injected.rs`、`../../src/settings/settings.js`、`../../src/titlebar/titlebar.js` 的键名。
- `geometry.rs`：初始定位与多屏防越界；改尺寸策略同步 `constants.rs`。
- `window.rs`：主窗口与双 webview 生命周期（布局、显隐、置顶、最大化/最小化、拖动、聚焦、主题缓存、顶栏状态同步，并把站点下载事件交给 `downloads::handle_event`）；改布局或动作同步 `navigation.rs`、`injected.rs`、`downloads.rs` 与 `../../src/titlebar/`。
- `settings_window.rs`：设置 popover 的独立线程创建（规避 Windows 主线程回调死锁）、相对主窗内容区居中、按目标显示器工作区收缩宽高并夹取、失焦与主窗隐藏/最小化时收起、高度自适应与主题同步；改布局同步 `../../src/settings/settings.js`。
- `navigation.rs`：哨兵动作分发（含齿轮切换设置 popover）、站点与顶栏的导航守护、外链跳转与主题上报解析；改动作同步 `constants.rs`、`../../src/titlebar/` 与 `../../src/inject/`。
- `injected.rs`：生成站点注入脚本（含 `download.js`，暴露 `window.__dscDownloadNotice`）与顶栏 `__dscBoot`（含 `lang`）/ 状态更新脚本，提取 logo 路径；改契约同步 `../../src/inject/` 与 `../../src/titlebar/`。
- `hotkey.rs`：快捷键校验、注册、替换与失败回滚；改错误码同步 `commands.rs` 与 `../../src/settings/settings.js`。
- `tray.rs`：托盘图标与菜单构建（显隐切换、设置、始终置顶、开机自启、退出）、点击分发；最小化状态与菜单文案一致；托盘「设置」先唤出主窗再开 popover；改文案同步 `i18n.rs`。
- `commands.rs`：设置 IPC 命令与 DTO（含 `htmlLang`、`download_dir` / `default_download_dir`、`download_dir_invalid`）；`htmlLang` 由 `Language::html_lang()` 生成；capability 只声明 `settings` 范围且未授予权限；改 DTO 同步 `../../src/settings/settings.js`。

## 变更路由
- 改配置、语言、文案或托盘 → 跑 `cargo test-core` + 实机检查设置 popover 多语言切换（10 语言语言下拉框）、高度自适应与托盘置顶/最小化状态。
- 改顶栏、站点注入或导航 → 跑 `cargo test-core` + 实机检查顶栏按钮、置顶、外链、主题跟随、语言切换与唤起聚焦。
- 改下载、设置 popover 定位或窗口几何 → 跑 `cargo test-core`；实机检查下载目录校验/默认回退/同名去重与右下角提示、popover 居中与工作区收缩/夹取、多屏与高 DPI。
- 回索引 → [../../AGENTS.md](../../AGENTS.md)。
