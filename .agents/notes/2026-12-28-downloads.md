# 决策：下载目录可配置并由外壳接管下载（2026-12-28）

状态：生效

## 问题
- 点击下载后页面无反馈，wry 在 WebView2 / WKWebView 下默认静默落盘到系统 Downloads。
- 默认下载路径不可配置，无法按用户习惯或磁盘规划保存。
- 各 WebView 对同名文件的默认处理不一致（WKWebView 自动加序号，其余平台未核实），无法保证统一、可预期的命名。

## 决策
- 站点 webview 通过 Tauri `on_download` 接管下载：`Requested` 阶段按配置目录或目标目录改写 `destination` 并记录 URL→目标路径，`Finished` 阶段在 macOS `path=None` 时回退记录路径，发送页面提示并写 stderr 日志。
- 新增 `Settings.download_dir: Option<String>`：保存时校验为绝对路径、可创建且可写；未配置、相对路径或目录不可用时保留 WebView2 / WKWebView 默认下载位置（系统 Downloads）。
- 目标目录（配置目录或默认 Downloads）内同名文件按 `name (1).ext`、`name (2).ext` 递增到 `name (9999).ext`；超过上限回退时间戳，不覆盖已有文件。
- 下载完成/失败时，Rust 通过 `window.__dscDownloadNotice` 在站点页面右下角显示自动消失的提示；文案由 `i18n.rs` 的 `download_done` / `download_failed` 生成，`inject/download.js` 仅负责展示。
- 设置页「高级」提供下载位置文本输入、「选择文件夹」按钮（经 `pick_download_dir` 打开系统文件夹对话框，选择后走 `set_download_dir` 校验保存）与「恢复默认下载位置」重置；无效路径返回 `download_dir_invalid`。对话框期间由 `DialogGuard` 保持设置 popover 可见并延后隐藏请求。

## 替代方案
- 保持 wry 默认静默落盘：点击下载无反馈、路径不可配，未采用。
- 改用系统浏览器下载：离开应用，登录态与下载管理割裂，未采用。
- 仅保留文本输入、不做文件夹选择：路径难记且容易输错，原生对话框可直接定位目录，未采用。

## 影响
- 新增 `rfd` 依赖（仅桌面文件夹对话框）；复用 Tauri `DownloadEvent`、现有设置持久化与 `i18n.rs` 文案。
- WebView2 / WKWebView 原生下载 UI 不显示；完成/失败由页面右下角自动消失提示与 stderr 日志反馈，暂无下载进度、取消或打开文件夹入口。系统文件夹对话框直接使用 `rfd::AsyncFileDialog`（不注册 Tauri 插件，避免注入脚本覆盖页面 `alert` / `confirm`）；对话框父窗口为设置 popover，选择结果仍需通过 `validate_dir` 校验。
- 同名去重先检查后落盘，极端并发下载同名文件仍可能竞争；不做跨进程锁。
