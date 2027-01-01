# DeepSeek Chat — 维护规则

这里只放自动检查无法判断的事。命令、契约与配置门禁由 `package.json`、测试和 `.github/workflows/` 执行，不在此复述。

- 产品边界：目标网站是主题的唯一来源，不增加独立主题设置；站点 Tauri 权限保持为零，不为功能便利扩大。
- 支持与验收：Windows 11 与 macOS 13.2+ 是受支持平台。macOS 的原生菜单、交通灯、托盘、权限提示和真实下载只能在 macOS 实机确认；CI 通过不等于可以发布。需要实机验收的 PR 加 `needs: manual-qa`；正式分发需要 Developer ID 签名与公证，ad-hoc 包只供本地/测试。
- 设计取舍见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。
