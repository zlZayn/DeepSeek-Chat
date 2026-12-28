# 决策：界面扩展为 12 种语言并改用下拉选择（2026-12-28）

状态：生效

## 问题
- 仅中英双语覆盖有限；语言选择原为横向分段按钮，扩充到十余项会拥挤。
- 系统语言只识别中英两档，其他 locale 都落到 English；设置页 html lang 只按中英切换。

## 决策
- `language.rs` 管理 `Language` 元数据与顺序（`Language::ALL` 驱动 `languages` DTO 与设置页选项）、`code` / `html_lang`、系统 locale 与存储代码解析；支持 `zh`（简体）、`zh-tw`（繁體中文·中國台灣）、`zh-hk`（繁體中文·中國香港）、`en` / `es` / `ja` / `ko` / `fr` / `de` / `ru` / `pt` / `it` 共 12 种，默认取系统 locale 的主语言，繁体按地区与文字区分台湾/香港（`zh-Hant` 无地区时回退台湾），不支持时回退 `en`。
- `i18n.rs` 用 `LanguagePack` 按语言聚合 `Labels` 与下载模板（空文件名用 `file_fallback`）；台湾与香港分别使用当地用语，不做简繁机械转换；`SettingsDto` 下发 `languages`（code / htmlLang / 原生名称）与 `htmlLang`，设置页动态渲染下拉选项并以 `htmlLang` 设置 `documentElement.lang`。
- 设置页语言触发器沿用本机 DSH 样式库的 LanguageRow 规范；下拉为自绘浮层菜单，支持方向键/Home/End/Enter/Esc/Tab 与外部点击/滚动/失焦关闭，不会让设置 popover 因失焦而隐藏；保存期间以 `aria-disabled` 拦截重开并保留键盘焦点，失败时保留原选择并提示保存失败。
- 设置页整页与语言菜单的滚动条均采用 chat.deepseek.com（DS）线上 scroll-area 规格的自定义 overlay：隐藏原生滚动条，thumb 圆角胶囊、6px 宽并在悬停/拖动时加粗到 8px、最小高 24px、右侧内缩 2px；正文（base 表面）使用 l1 令牌、上下 2px 内缩，菜单（elevated 表面）使用 l2 令牌、上下 8px 内缩；悬停、滚动、键盘聚焦或拖动时显现，离开后延迟 1s 淡出；支持拖动 thumb（无轨道点击）。

## 替代方案
- 保留分段按钮并横向扩展 10 项：占宽且小窗拥挤，未采用。
- 原生 `<select>`：在桌面 WebView（WebView2 / WKWebView）中打开原生下拉可能触发窗口失焦，被设置 popover 的失焦隐藏关闭；弹出面板也无法沿用页面设计令牌，未采用。
- 仅保留中英并继续硬编码：覆盖不足，`htmlLang` 也无法随语言统一，未采用。

## 影响
- 12 种语言共用同一 `LanguagePack` 结构；新增语言需同步 `Language` 枚举与 `ALL`、`parse` / `html_lang`、`i18n.rs` 语言包与标签常量；设置页选项由 `languages` DTO 下发，HTML 不维护语言列表。
- 自绘下拉需要在 JS 中维护动态选项渲染、键盘导航、焦点归还、外部点击/滚动/窗口缩放关闭、视口内翻转/收缩与 overlay 滚动条同步/拖动；菜单外观沿用 DSH 菜单的圆角与材质令牌，正文与菜单滚动条分别按 chat.deepseek.com 的 l1/l2 令牌与延迟淡出节奏，弹出层不再依赖原生控件。
- 设置页 HTML 仍只有首帧中文回退，运行时由 `labels` 覆盖。
