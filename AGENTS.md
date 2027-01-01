# DeepSeek Chat — 维护规则

这里只放自动检查无法判断的事。命令、契约与配置门禁由 `package.json`、测试和 `.github/workflows/` 执行，不在此复述。

- 产品边界：浅色/深色外观以目标网站为准，不增加独立主题设置；站点 Tauri 权限保持为零，不为功能便利扩大。
- 支持与验收：Windows 11 与 macOS 13.2+ 是受支持平台。macOS 的原生菜单、交通灯、托盘、权限提示和真实下载只能在 macOS 实机确认；CI 通过不等于可以发布。需要实机验收的 PR 加 `needs: manual-qa`；正式分发需要 Developer ID 签名与公证，ad-hoc 包只供本地/测试。
- 文档地图：架构与站点契约 → [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。README 多语言：根 README.md 是英文基准；修改用户可见内容或结构时同步更新 11 个 `README.<locale>.md`，保持语言切换条完整、当前语言不加链接、各版结构一致与 Platform 徽章使用各自页内锚点。
