# LinuxPet TODO

Remaining tasks from the repository review. The completed bug fixes are covered by 18 regression tests.

- [ ] **High:** Test the app on X11 and Wayland, including dragging, menus, scaling, and multiple monitors.
- [ ] **High:** Verify transparency against softbuffer's supported pixel format and fix compositor-specific rendering issues.
- [ ] **High:** Address the two remaining `ttf-parser` maintenance warnings through compatible dependency replacements.
- [ ] **High:** Add CI checks for tests, strict Clippy, formatting, and dependency security audits.
- [ ] Add fuzz tests for malformed GIFs, plugin manifests, and configuration files.
- [ ] Add regression tests for dragging, display scaling, redraw scheduling, and stats-thread shutdown.
- [ ] Check plugin-path handling against concurrent symlink replacement.
- [ ] Make plugin selection display the selected plugin instead of falling back to Cat.
- [ ] Connect the existing plugin watcher to the application so hot reload works.
- [ ] Implement or remove unused configuration options, including monitor selection, startup wait, and walking speed.
- [ ] Complete walking movement and screen-edge handling.
- [ ] Correct README CLI examples and configuration syntax to match the implementation.
- [ ] Correct installation and feature claims that are not backed by working packaging or code.
- [ ] Add the referenced missing files: license, contribution guide, plugin specification, and packaging definitions.
- [ ] Provide checksums or signatures for downloadable release binaries.
- [ ] Add a security policy with a vulnerability-reporting process.
