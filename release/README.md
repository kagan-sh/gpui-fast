# Published GPUI Fast crates

These are the `0.1.22` crates from crates.io, as published, for the eight packages kagan patches: `gpui-fast`, `gpui-fast-apple`, `gpui-fast-macos`, `gpui-fast-platform`, `gpui-fast-linux`, `gpui-fast-wgpu`, `gpui-fast-web`, `gpui-fast-macros`.

Kagan's `[patch.crates-io]` points those names here, so every gpui-fast crate comes from this one commit, next to `crates/gpui_windows` (already `gpui-fast-windows 0.1.22`). They are excluded from the workspace because they are not members of it.

Two carried changes on top of the published sources, both so these crates build on the
stable toolchain kagan pins:

- `gpui-fast` carries the `offscreen` feature, which compiles the window's scene-to-image
  path that 0.1.22 keeps behind `test-support`.
- 0.1.22 uses two APIs that are nightly-only there, `std::mem::DropGuard` (`src/app.rs`)
  and `Option::map_or_default` (`gpui-fast-macos/src/window.rs`); both are spelled out in
  stable Rust instead.
