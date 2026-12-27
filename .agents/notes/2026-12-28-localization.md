# 决策：界面扩展为 10 种语言并改用下拉选择（2026-12-28）

状态：生效

## 问题
- 仅中英双语覆盖有限；语言选择原为横向分段按钮，扩到 10 项会拥挤。
- 系统语言只识别中英两档，其他 locale 都落到 English；设置页 html lang 只按中英切换。

## 决策
- `Language` 扩展为 `zh` / `en` / `ja` / `ko` / `es` / `fr` / `de` / `ru` / `pt` / `it` 共 10 种；默认取系统 locale 的主语言，不支持时回退 `en`；`html_lang` 输出 `zh-CN`、`pt-BR` 与其余语言代码。
- `i18n.rs` 维护 10 套 `Labels` 与按语言生成的下载提示模板（空文件名用 `file_fallback`）；`SettingsDto` 新增 `htmlLang`，设置页用它设置 `documentElement.lang`，缺失时按选项 `lang` 回退。
- 设置页语言选择改为 DSH 风格自绘下拉：36px selector pill（12px 圆角、`bg-module-platform`、chevron、2px focus-visible）加浮层菜单（4px 内边距、16px 圆角、34px 行、选中勾、hover/focus），支持方向键/Home/End/Enter/Esc/Tab 与外部点击/滚动/缩放/失焦关闭，菜单在设置窗内不触发失焦隐藏；保存期间以 `aria-disabled` 标记并拦截重开（保留键盘焦点），失败时保留原选择并提示保存失败。

## 替代方案
- 保留分段按钮并横向扩展 10 项：占宽且小窗拥挤，未采用。
- 原生 `<select>`：在桌面 WebView（WebView2 / WKWebView）中打开原生下拉可能触发窗口失焦，被设置 popover 的 160ms 失焦隐藏关闭；弹出面板也无法跟随 DSH 主题，未采用。
- 仅保留中英并继续硬编码：覆盖不足，`htmlLang` 也无法随语言统一，未采用。

## 影响
- 10 种语言共用同一 `Labels` 结构与下载提示模板；新增语言需同步 `Language` 枚举 / `ALL` / `parse` / `html_lang`、`i18n.rs` 全部语言常量、下拉选项与测试。
- 自绘下拉需要在 JS 中维护键盘导航、焦点归还、外部点击/滚动/缩放关闭与视口内翻转/收缩；菜单材质与圆角沿用 DSH 的 menu tokens，弹出层不再依赖原生控件。
- 设置页 HTML 仍只有首帧中文回退，运行时由 `labels` 覆盖。
