# Releasing

Update Cargo.toml, Cargo.lock and CHANGELOG.md together. Run formatting, strict Clippy and tests, then build with `cargo build --release --locked`. Manually verify the desktop behavior before publishing.

Merge reviewed feature branches into `develop`, then merge the validated release through a pull request from `develop` into `main`. On `main`, create a version tag matching Cargo.toml (for example `v0.1.1`) and push the commit and tag. The release workflow builds on Ubuntu 24.04 and creates a GitHub draft containing `linuxpet-x86_64` and `SHA256SUMS`. Review the draft and its changelog before publishing. The binary uses Linux system libraries; compatibility with older distributions is not guaranteed.

Users should download both files and run `sha256sum -c SHA256SUMS` before installing the executable into `~/.local/bin`.
