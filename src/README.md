# src/ — 前端手册

- 职责：本地顶栏页面、本地设置 popover 页面、本地下载通知覆盖层，以及注入到目标网页的链接、聚焦、页面缩放、主题与活动上报脚本。
- 架构契约见 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)，维护索引见 [../AGENTS.md](../AGENTS.md)。

## 目录索引
- `titlebar/`：本地顶栏页面（`index.html`、`titlebar.css`、`titlebar.js`、`icons.js`）。启动数据 `__dscBoot` 含 `lang`/`platform`、`openDownloadFolder` 动作、`downloadDir` 与已本地化的 `downloadAria`（`下载位置：路径`，同时用于按钮悬浮提示与 `aria-label`）；状态/语言/下载目录经 `__dscShell.update` 同步，换语言时悬浮文案随之刷新；动作走哨兵（固定文件夹按钮打开下载目录），macOS 拖拽调用应用命令 `start_window_drag`。配色由站点 token 映射为 `--dsc-*` 变量，缺失时回退 `titlebar.css` 内置深浅色（`--dsc-brand` 对应 deepseek-500/400）。
- `downloads/`：本地透明子 webview 覆盖层（`index.html`、`theme.js`、`downloads.js`、`overlay.js`），仅承载右上角下载通知栈，不注入站点 DOM。固定 360px 宽（阴影留白 26px，原生 bounds 412px）、按 Rust 推入的主视口高度动态最多 2 张（矮于 560px 仅 1 张），新卡插顶下推/旧卡淡出，悬停/聚焦暂停，reduced-motion 降级；状态只以图标右下角徽标（下载中环/完成勾/失败 !）表达，副行仅展示目录尾部路径，原生图标失败回退扩展名 SVG；完成态整卡点击发一次性 token 的 `open-download` 哨兵；`overlay.js` 通过 `__TAURI__.core.invoke('resize_download_overlay', {height, dpr})` 上报含退出动画高度的内容高度与 DPR 供 Rust 按物理像素调整透明覆盖层 bounds/隐藏，`theme.js` 只接收 Rust 推送的亮/暗模式（配色内置高对比，不使用站点 token）；`__dscDownloadsBoot` 提供初始 `dark`、`viewportHeight` 与 `copy`，`__dscDownloadsCopy` 接收换语言后的整包文案并原地刷新现有卡片的完成按钮悬浮提示、状态文本与无障碍标签（不重建卡片、不改顺序）；通知 payload 只含语义字段（`id`/`state`/`name`/`folder`/`ext`/`announce`/一次性 token），不再随事件重复下发翻译后的标签。closed shadow DOM + 初始化捕获原语。
- `settings/`：设置 popover 页面、设计令牌（`tokens.css`）、样式与交互脚本。设置项含快捷键、开机自启、界面语言、目标网址、下载位置与恢复默认；下载位置支持文本输入、系统文件夹选择按钮与重置。语言触发器沿用本机 DSH 的 LanguageRow 规格，菜单为自绘下拉（选项由 `get_settings` 的 `languages` 动态渲染：12 种原生名称、顺序与 `lang`，键盘导航）；正文与菜单滚动条使用隐藏原生条的 overlay（正文 l1、菜单 l2）。`get_settings` 的 DTO 下发文案、`htmlLang`、`languages` 与 `platform`；`platform` 决定 `Command`/`Option` 录制与 `⌘⌃⌥⇧` 显示，HTML 仅保留语言模板与启动首帧中文回退。popover 收起/失焦即销毁，重开为全新实例；窗口失焦时提交仍在编辑的 URL / 下载位置输入，页面不再提供隐藏态刷新钩子。
- `inject/`：注入 `site` webview 的脚本，由 `src-tauri/src/injected.rs` 内联注入，启动数据含 `platform`、缩放信号前缀与缩放/活动动作名：
  - `links.js`：外链与 `_blank` 拦截。
  - `focus.js`：聚焦最靠下的可用输入框（过滤 disabled/inert/视口外/隐藏元素，保留 `readOnly`），聚焦后复核 `activeElement`。
  - 注入脚本不再包含下载通知（原 `download.js` 已迁至 `downloads/` 本地页）；`links.js` 拦外链、`focus.js` 聚焦、`zoom.js` 缩放、`theme.js` 主题上报、`activity.js` 忙碌上报。
  - `zoom.js`：`Cmd/Ctrl` + `+`/`-`/`0`、`Ctrl`+滚轮与触控板捏合手势经文档标题信号触发 `zoom-in` / `zoom-out` / `zoom-reset`（不经导航）。
  - `theme.js`：读取 `--dsw-alias-*`，`bg` 缺失时回退 `body` 背景色，上报深浅色与配色；Rust `ThemeTokens` 是字段白名单，顶栏按 `--dsc-<key>` 应用且只接受 CSS 颜色值。
  - `activity.js`：监听页面 DOM 变化，每 1.5s 检查（`QUIET_MS` 静默窗口内或本轮有 DOM 变动即忙碌），经 `activity?busy=1|0` 哨兵上报，供 Rust 空闲回收避让仍在生成的内容。
- `assets/logo.svg`：品牌鲸鱼标，仅作顶栏 logo 的 path 来源，路径带 `id="dsc-logo-path"` 标记，由 `injected.rs` 按标记提取（改标记同步 `injected.rs`）；打包图标在 `src-tauri/icons/`。

## 变更路由
- 改界面文案 → 改 `src-tauri/src/i18n.rs`（12 套语言；快捷键提示按 macOS / 非 macOS 区分）。
- 改支持的语言或语言下拉 → 同步 `src-tauri/src/language.rs`（`Language`、顺序 `ALL`、`code` / `html_lang` / locale `parse`）、`i18n.rs`（`LanguagePack` 语言包与原生名称）、`commands.rs`（`languages` DTO）、`settings/settings.js`（动态选项、下拉交互、`htmlLang`、失败回退）与 `settings/settings.css`；HTML 只需保留模板与首帧回退，滚动结构见下一行。
- 改设置页布局或滚动容器 → 保持 `.content-wrap.scroll-host` 包裹 `.content`、菜单保持 `.lang-menu.scroll-host > .lang-menu__viewport`，并同步 `settings.js` 的 `createOverlayScrollbar` 实例、`fitWindow`/ResizeObserver 更新、`settings.css` 的 `.scroll-gutter` / `.scroll-thumb` 与 `settings/tokens.css` 的滚动条令牌；小窗口下检查页面滚动条显隐、拖动与延迟淡出。
- 改顶栏动作或平台布局 → 同步 `src-tauri/src/constants.rs`、`navigation.rs`、`injected.rs`、`window.rs`、`window_drag.rs`、`titlebar/titlebar.js` 与 `titlebar/titlebar.css`；macOS 重点检查交通灯按钮布局、拖拽与双击最大化。
- 改主题 token 字段 → 同步 `window.rs` 的 `ThemeTokens` 与 `inject/theme.js` 的 `SITE_THEME_VARS`；顶栏按 key 动态应用并校验颜色，仅改回退色同步 `titlebar/titlebar.css` 与 `settings/tokens.css`；改主题上报路径再同步 `navigation.rs`、`injected.rs`、`settings_window.rs`。
- 改下载行为、位置选择或提示 → 同步 `src-tauri/src/window.rs`、`downloads.rs`、`commands.rs`、`i18n.rs`、`downloads/`、`settings/index.html` 与 `settings/settings.js`；系统文件夹对话框的 Rust 侧沿用 `commands::pick_download_dir` 与 `settings_window::DialogGuard`。
- 改页面缩放或快捷键 → 同步 `src-tauri/src/window.rs`、`constants.rs`、`injected.rs`、`i18n.rs`、`hotkey.rs`、`inject/zoom.js` 与 `settings/settings.js`；缩放规则以 [../docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) 为准。

## 改后验证
- 脚本或布局改动：运行 `node scripts/build.mjs check-js`；实机检查 `fit_settings_window` 自适应高度、popover 居中与工作区收缩、主题跟随、交通灯按钮、拖拽与双击最大化。
- 语言、快捷键、下载或缩放改动：运行 `node scripts/build.mjs test`；按变更项检查 12 种语言切换、页面与语言菜单滚动条悬停/拖动/键盘滚动与淡出、`Command`/`Option` 录制与显示、目录校验/默认回退/同名去重与右上角通知栈（开始/完成/失败、原生图标、连续下载推挤、动画高度阈值、整卡打开文件、状态角标、暗亮主题、覆盖层透明/位置/resize 隐藏、含 macOS `path=None` 回退与 Windows `Finished` 缺失时的落盘兜底）、顶栏固定文件夹按钮（悬浮显示下载路径）、文件夹对话框选择/取消/不可写目录与弹窗期间 popover 不隐藏、自定义 URL 缩放与页面加载后保持。
