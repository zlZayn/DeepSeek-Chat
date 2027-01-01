# DeepSeek Chat 架构说明

面向维护者的设计约束与站点契约。用户用法见 [README](../README.md)。

## 分层

- 应用是 Tauri 外壳：主窗口内嵌 `titlebar`、`site`、`downloads` 三个 webview。
- `site` 只承载站点页面；登录、对话、上传都留在站点内。
- `titlebar`、`downloads` 是主窗口内的本地页面，`settings` 是独立弹窗；三者只负责本地界面与桌面能力。
- 浅色/深色由站点决定；`titlebar` 取站点配色，`settings` 与 `downloads` 使用本地固定配色，只跟随深浅色切换。
- `downloads` 不接收站点颜色，避免站点隐藏卡片或制造点击劫持。

## 站点契约

站点改版时按这张表定位。未列出的能力不依赖站点的具体选择器或主题变量。

| 站点变化 | 涉及位置 | 说明 |
| --- | --- | --- |
| 换地址 | `src-tauri/src/constants.rs` 的 `DEFAULT_URL` | 新建窗口、坏配置兜底、恢复默认设置与导航基址共用这个常量；已保存的 `settings.json` 不自动迁移 |
| 主题变量名或深浅色标记变化 | `src/inject/theme.js` | 从 `body` 计算样式读 7 个 `--dsw-alias-*`（bg/fg/icon/border/hover/accent/brand），按 `dark`/`light` 与 `data-ds-dark-theme` 判深浅，标记缺失时跟随 `prefers-color-scheme`；键名受 `src-tauri/src/injected.rs` 的结构测试约束 |
| 新增主题颜色 token | `src/inject/theme.js`、`src-tauri/src/window.rs` 的 `ThemeTokens`、`src/titlebar/titlebar.css` | `src/titlebar/titlebar.js` 按 token 键自动注入 `--dsc-{key}`；`titlebar.css` 补兜底值 |
| 站点不再提供变量 | `src/titlebar/titlebar.css` | 兜底配色；取不到变量时外壳仍可用 |
| 站点整体换色 | `src/settings/tokens.css`、`src/downloads/downloads.js` | 本地固定配色需手动对齐；`downloads` 的 `--dsc-dl-*` 不接收站点颜色 |
| 输入框结构或位置变化 | `src/inject/focus.js` | 选择器覆盖 textarea、contenteditable、role=textbox；按“最靠下”挑选聊天输入框 |
| 换 Logo | `src/assets/logo.svg` | 保留 path 的 `id="dsc-logo-path"`；`injected.rs` 按这个 id 提取路径 |

## 导航与权限

- 站点导航拦截在 `src-tauri/src/navigation.rs`：`/__dsc_action__/` 哨兵路径只交给本地动作，不发起网络请求。
- 配置 URL 的主机名取末两段（去掉 `www.`）及其子域留在应用内，IP 精确匹配；其余 http/https 交给系统浏览器，mailto/tel 交给系统默认程序，about/blob/data 留在站点内。
- `src-tauri/capabilities/default.json` 的 `windows` 只有 `settings`，`permissions` 为空；`site` 不在授权窗口内。
