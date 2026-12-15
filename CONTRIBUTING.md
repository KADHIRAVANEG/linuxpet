# Contributing

Use a current stable Rust toolchain on Linux. Build with `cargo build --locked`. Before submitting changes run:

```sh
cargo fmt --check
cargo clippy --locked -- -D warnings
cargo test --locked
```

Describe the problem, change and validation in pull requests. Test desktop changes manually on X11 and Wayland where available, including dragging, scaling, menus and the stats HUD. Document compositor limitations. Sprite generation requires Python and Pillow; runtime builds embed GIFs and do not require Python.

## Branch workflow

- `main` holds release-ready code and is the default branch.
- `develop` integrates completed features for the next release.
- Each feature gets a separate `feature/<short-description>` branch created from `develop`.

```sh
git switch develop
git pull --ff-only origin develop
git switch -c feature/my-feature
# Make and validate changes, then commit.
git push -u origin feature/my-feature
```

Open feature pull requests against `develop`. After integration and release validation, open a release pull request from `develop` into `main`. Create release tags from `main` after merging. Keep feature branches focused and avoid direct feature commits to `main` or `develop`. Use `fix/<short-description>` for fixes, also targeting `develop`.

The historical `master` and `Updates` branches are retained for reference; new work uses this workflow.
