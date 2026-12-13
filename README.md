# yummy-gpui

<div align="center">

English | [简体中文](readme/zh-CN.md) | [日本語](readme/ja-JP.md) | [Français](readme/fr-FR.md)

</div>

Rust components for desktop editors built on GPUI Kit 0.11.0. The host owns documents, commands and saved layouts.

## Quick start

Add this dependency to a sibling crate:

```toml
[dependencies]
yummy-gpui = { path = "../yummy-gpui" }
```

Import `yummy_gpui::kit::*`. After `kit::init`, call `yummy_gpui::theme::install(cx)` for the dark editor palette or keep your own theme. See [window setup](examples/support/mod.rs).

## Examples

Run from this directory with a Rust 2024 toolchain and GPUI Kit's native dependencies. No game assets are required.

- `cargo run --locked --example controls` — [counter](examples/controls.rs) with animated commands, segmented steps and theme switching.
- `cargo run --locked --example inspector` — [rectangle inspector](examples/inspector.rs) with drag editing, immediate commits and an explicit Apply button.
- `cargo run --locked --example workspace` — [icon browser](examples/workspace.rs) with resizable panes sharing one selection.
- `cargo run --locked --example dock_playground` — [tabbed docks](examples/dock_playground.rs). Compare styles without losing the layout, drag tabs to reorder or split, and reopen panes from View. The example saves the layout automatically.

## Development

[Public API](src/lib.rs) · Run `cargo test --locked --all-targets --features ui-tests` to include headless interaction tests.
