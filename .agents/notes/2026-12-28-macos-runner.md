# 决策：macOS 通用包改在 Intel 池构建（2026-12-28）

状态：生效

## 问题
- GitHub 托管 macOS arm64 runner 长期容量不足：`macOS Bundle` workflow 的 `bundle-macos` job 在 `macos-latest` 上排队 15 分钟后被取消（`The job was not acquired by Runner of type hosted even after multiple attempts`），连续两次无法产出 DMG；同一时段 `ci.yml` 的 macOS 测试任务能拿到 runner。
- 没有 Mac 设备，无法本地构建或自建 runner。

## 决策
- `macOS Bundle` 的 `runs-on` 改为 `macos-15-intel`，使用独立的 x86_64 池；在 Intel runner 上 `rustup target add aarch64-apple-darwin x86_64-apple-darwin` 后以 `node scripts/build.mjs bundle --target universal-apple-darwin` 构建通用包，同时包含 Apple Silicon 与 Intel。
- `build.mjs bundle` 新增可选 `--target <triple>`：透传 Tauri CLI `--target`，并按 `<target_directory>/<triple>/release/bundle/<平台目录>` 归档；未指定时行为不变。
- workflow 仍手动触发、上传 `macos-dmg` artifact；DMG 由发布者补传到对应 Release。

## 替代方案
- 继续重试 `macos-latest`：容量问题高发（多次 15 分钟取消），不采用。
- 只构建 x86_64 DMG（不设 universal）：Apple Silicon 需经 Rosetta 2 运行，不采用。
- 付费 GitHub larger runner / 第三方 macOS CI：需付费或额外账号，暂不采用；容量再恶化时可评估。
- 自建 Mac runner：没有 Mac 设备且维护成本高，不采用。

## 影响
- macOS 产物为 universal DMG；构建时间为单架构的两倍左右（Rust 双目标 + LTO）。
- 依赖 `macos-15-intel` 池的可用性；GitHub 计划 2027-08-02 起弃用、2027-11-29 完全退役 x86_64 镜像，届时需迁移到 arm64 池或其它构建环境。
- 本地 macOS 构建仍可用 `node scripts/build.mjs bundle`（单架构）；`--target` 可显式指定目标。
