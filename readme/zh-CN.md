# yummy-gpui

<div align="center">

[English](../README.md) | 简体中文 | [日本語](ja-JP.md) | [Français](fr-FR.md)

</div>

基于 GPUI Kit 0.11.0 的 Rust 桌面编辑器组件库。文档、命令和布局存储由应用管理。

## 快速接入

在同级项目的 `Cargo.toml` 中添加：

```toml
[dependencies]
yummy-gpui = { path = "../yummy-gpui" }
```

通过 `yummy_gpui::kit::*` 导入 GPUI Kit。初始化 Kit 后，调用 `yummy_gpui::theme::install(cx)` 使用编辑器深色主题，也可保留应用自己的主题。见[窗口初始化](../examples/support/mod.rs)。

## 示例

在库根目录执行以下命令。需要支持 Rust 2024 的工具链和 GPUI Kit 的平台依赖，无需游戏资源。

- `cargo run --locked --example controls` — [计数器](../examples/controls.rs)：切换主题和步长，观察图标动效与按钮禁用态。
- `cargo run --locked --example inspector` — [矩形属性检查器](../examples/inspector.rs)：拖动或输入宽高后直接生效，圆角需点击应用。
- `cargo run --locked --example workspace` — [图标工作区](../examples/workspace.rs)：拖动分栏，切换图标、预览尺寸和颜色。
- `cargo run --locked --example dock_playground` — [多标签工作区](../examples/dock_playground.rs)：在同一布局中切换外观，拖动标签排序、合并或分栏，从「视图」重新打开面板。示例自动保存布局。

## 开发

[公开接口](../src/lib.rs) · 运行 `cargo test --locked --all-targets --features ui-tests`，包含无头交互测试。
