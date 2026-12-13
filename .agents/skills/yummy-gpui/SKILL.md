---
name: yummy-gpui
description: 在 Rust 桌面工具中使用或扩展 yummy-gpui。涉及编辑器外壳、固定或多标签工作区、工具栏、属性检查器、数值编辑、分段选择、图标动效时使用。
---

# yummy-gpui

以下路径相对 yummy-gpui 仓库根。先看 `src/lib.rs` 的导出，再查对应示例和 `Cargo.lock` 锁定的 GPUI Kit API。如果环境提供 `gpui-kit` 和 `gpui-kit-design-guides`，先读对应指南。

## 接入

- 同级工具使用 `yummy-gpui = { path = "../yummy-gpui" }`。新项目可直接 `use yummy_gpui::kit::*;`，已有项目可以继续 `use gpui_kit::*;`，保持同一个版本。
- 参考 `examples/support/mod.rs`：加载 assets，初始化 Kit 一次，在打开窗口前选语言和主题。默认编辑器配色通过 `yummy_gpui::theme::install(cx)` 显式安装；可在之后用 `Theme::update` 改语义色。画布数据颜色由业务维护。
- 不在库中读取项目路径、图标文件、配置、地图或全局编辑器实体。可通用的交互留在库；命令、快捷键、焦点回归、校验和持久化策略留在工具。

## 选择范式

- 短命令见 `examples/controls.rs`。用 `IconButton` 接收 `IconName` 或应用的 `Icon`，始终传可访问名称。用外层 `Disableable`、`Selectable`，用 `map_button` 设置 Kit 变体和提示。动效只作用于图标，遵守减少动效偏好。固定顺序的短选项用 `Segments`；长列表用 `scrolling_segments`。选择值由调用方持有，回调更新后 `cx.notify()`。
- 属性编辑见 `examples/inspector.rs`。`chrome::inspector` 放标题和固定页脚，`inspector_body` 是唯一滚动区，`block` 和 `property_row` 负责分组与对齐。即时编辑用 `NumberEdit`，ID 包含对象和字段，提交成功才修改模型，拒绝时返回 `false`。需要整表应用时在构造函数创建 `Entity<NumericField>`，提交前统一读取 `draft`。
- 工作区见 `examples/workspace.rs`。在视图构造时创建 `Pane::observe` 和 `Workspace::build`，保留返回的 `Entity<DockArea>`。不要在 `render` 重建 Dock、订阅或输入实体。`Pane::observe` 弱引用宿主；不要在渲染闭包另捕获宿主强引用。窗口尺寸与用户偏好分开，拖拽结束后从 `DockEvent::LayoutChanged` 读取尺寸，文件路径由工具选择。
- 自由布局见 `examples/dock_playground.rs`。用唯一且稳定的 `Pane` 名作为存储键，显示名传给 `DockTab::new`。每个 `DockTab::group` 共享一个圆角外框，组合为 `DockLayout` 后创建并保留 `Entity<TabbedWorkspace>`。默认使用 `DockStyle::Folder`，通过 `set_style` 原地切换 `Inset`、`Underline`、`Folder` 或 `Classic`，不要重建布局。应用订阅 `DockEvent::LayoutChanged` 防抖保存 `snapshot`，用 `restore` 验证并恢复，`tabs` 和 `show` 接入视图菜单。
- Dock 以叶面板为单位拼接。`Pane::new` 和 `Pane::observe` 默认提供圆角边框和半份间隙，不要在内部再套 `dock_surface` 或添加分隔线。嵌套 Dock 的父容器、工具栏和画布缓存层用 `.unframed()`；普通静态分栏或绕过 Pane 的自定义渲染用 `chrome::dock_frame(content, cx)`。分段选中底板与点击区域共用轨道内距，绝对定位不重复加边框。
- 高频画布更新时，对独立区域使用 `.cached(...)`，平移只通知画布，拖拽时按需通知检查器。避免用根视图刷新驱动动效。优先组合已有 Kit 组件；仅在有独立状态或复用约定时新增类型。

## 验证

在组件库根目录运行 `cargo fmt --check`、`cargo clippy --locked --all-targets --all-features -- -D warnings`、`cargo test --locked --all-targets --features ui-tests`。运行受影响示例，检查键盘、焦点、禁用态、主题和拖动。运行 `cargo build --locked --examples`，确保独立克隆即可构建。有宿主工程时也检查真实消费端，不为了示例引入工具专属逻辑。
