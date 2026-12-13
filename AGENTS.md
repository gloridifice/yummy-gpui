# yummy-gpui

Reusable Rust 2024 editor components for GPUI Kit. Start with [the library skill](.agents/skills/yummy-gpui/SKILL.md), [public exports](src/lib.rs) and the closest [example](examples/). Resolve API questions against the GPUI Kit version in `Cargo.lock`.

- Prefer existing Kit controls and theme tokens. Keep document state, commands, domain assets, storage locations and persistence policy in the host application.
- Keep both fixed and tabbed workspaces usable. Construct retained entities outside `render`, avoid strong owner cycles and preserve pane identities when changing layouts.
- Keep examples runnable from a standalone clone. Do not reference a parent repository, private assets or a developer's local paths.
- Cover changed behavior at the public API or rendered interaction boundary. Check focus, scaling and reduced motion where relevant. Keep all four README languages in sync when changing setup or examples.

Run from this repository's root:

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --features ui-tests
cargo build --locked --examples
```

Run the affected example interactively as well. If a consumer tracks this library as a submodule, publish the library commit before updating its gitlink.
