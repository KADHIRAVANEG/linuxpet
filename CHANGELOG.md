# Changelog

## Unreleased

- Render selected custom plugins with their own animations and idle fallbacks.
- Share decoded sprite buffers between the registry and active pet.

## 0.1.1 — 2026-12-15

- Replace placeholder built-in sprites with generated cat, dog and fish artwork.
- Preserve transparent pixels in the renderer buffer.
- Include configuration and plugin input validation, bounded GIF decoding and regression tests from the preceding fixes.
- Correct CLI, configuration and feature documentation to match the implementation.
- Add contributor, plugin and release documentation and automated CI/release builds.

Known limitations: custom plugin rendering, live reload, desktop walking and native Wayland layer-shell remain unfinished. Desktop transparency needs compositor testing.
