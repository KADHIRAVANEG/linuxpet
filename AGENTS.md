# Repository workflow

Use `main` for release-ready code and `develop` for integration. Start every feature on a new `feature/<short-description>` branch from `develop`; use `fix/<short-description>` for fixes. Feature and fix pull requests target `develop`. Release pull requests target `main` from `develop`; tag releases on `main`. Do not commit feature work directly to integration or release branches. Preserve historical branches unless explicitly asked to remove them.

Before submitting Rust changes run `cargo fmt --check`, `cargo clippy --locked -- -D warnings`, and `cargo test --locked`.
