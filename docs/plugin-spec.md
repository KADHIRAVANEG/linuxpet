# Plugin format

Create a subdirectory under `$XDG_DATA_HOME/linuxpet/plugins` (normally `~/.local/share/linuxpet/plugins`). ZIP archives must be extracted manually.

```toml
[pet]
name = "My Pet"
author = "Your name"
version = "1.0.0"

[sprites]
idle = "idle.gif"
# Optional: walk, sleep, interact, alert
```

Only idle is required. All listed sprites must decode as GIFs. Paths must remain inside the plugin directory; absolute paths, parent traversal and escaping symlinks are rejected. Names must contain 1–128 bytes and cannot be blank. The identifier is the lowercase display name with spaces replaced by underscores.

Limits: 64 KiB manifest, 4 MiB per sprite file, 1024 pixels per dimension, 256 frames and 32 MiB decoded per GIF, 64 MiB decoded per plugin, 128 MiB across plugins and 32 plugins.

The optional behaviour table accepts walk_chance, sleep_after and walk_speed, but these settings are not applied. Plugins are validated at startup; selected plugins render their own sprites, with idle fallback for missing optional animations. Live reload is pending implementation.
