# Contributing

Use a current stable Rust toolchain on Linux. Build with `cargo build --locked`. Before submitting changes run:

```sh
cargo fmt --check
cargo clippy --locked -- -D warnings
cargo test --locked
```

Describe the problem, change and validation in pull requests. Test desktop changes manually on X11 and Wayland where available, including dragging, scaling, menus and the stats HUD. Document compositor limitations. Sprite generation requires Python and Pillow; runtime builds embed GIFs and do not require Python.
