# LinuxPet

Animated Linux desktop companions written in Rust, with built-in cat, dog and fish sprites and an optional system statistics HUD.

## Build and run

```sh
cargo build --release --locked
./target/release/linuxpet --pet cat
```

A Rust toolchain and Linux desktop session are required. X11/Wayland support depends on the window system and compositor; transparency and window placement need desktop testing. Native Wayland layer-shell is not implemented. AUR and Flatpak packages are not provided by this repository.

## Usage

```sh
linuxpet --pet dog --x 100 --y 100 --scale 1.5
linuxpet --no-stats
RUST_LOG=debug linuxpet
linuxpet --help
```

Left-click interacts with the pet; drag to move it. Right-click opens the pet selection, stats toggle and quit menu. The HUD is disabled by default. CPU alerts use a configurable sustained threshold.

Configuration is created at `$XDG_CONFIG_HOME/linuxpet/config.toml` (normally `~/.config/linuxpet/config.toml`):

```toml
[window]
x = 100
y = 100
scale = 1.0

[pet]
kind = "cat"
wait_secs = 5
walk_speed = 60.0

[stats]
enabled = false
alert_cpu_pct = 85.0
alert_sustain_secs = 3
```

Scale must be between 0.5 and 3.0. Monitor selection, startup wait and walking speed settings are reserved and are not fully implemented. Pet animations include walking, but desktop walking movement is unfinished.

## Plugins

Plugin manifests and GIFs are discovered and validated at startup. Selected plugins render their own GIF animations; missing optional animations fall back to idle. Live reload remains unfinished. Start a plugin with `--pet my_pet` for a manifest named `My Pet`. See [the plugin specification](docs/plugin-spec.md).

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md), [TODO.md](TODO.md), [CHANGELOG.md](CHANGELOG.md) and [release instructions](docs/releasing.md).

`src/` contains the renderer, configuration, stats sampler, plugin loader and pet state machines. `assets/` contains embedded GIFs and the font. `draw.py` regenerates the built-in sprites with Python and Pillow (`python3 draw.py`); review generated assets before committing.
