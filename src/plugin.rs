use anyhow::{Context, Result};
use log::{debug, info, warn};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use crate::pet::cat::try_decode_gif;
use crate::pet::{PetKind, PetState, RgbaFrame};
use std::io::Read;

const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
const MAX_MANIFEST_BYTES: usize = 64 * 1024;
const MAX_PLUGIN_BYTES: usize = 64 * 1024 * 1024;
const MAX_ALL_PLUGIN_BYTES: usize = 128 * 1024 * 1024;
const MAX_PLUGINS: usize = 32;

// ─── Manifest ────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct PluginManifest {
    pub pet: ManifestPet,
    pub sprites: ManifestSprites,
    #[allow(dead_code)]
    pub behaviour: Option<ManifestBehaviour>,
}

#[derive(Debug, Deserialize)]
pub struct ManifestPet {
    pub name: String,
    pub author: String,
    pub version: String,
}

#[derive(Debug, Deserialize)]
pub struct ManifestSprites {
    pub idle: String,
    pub walk: Option<String>,
    pub sleep: Option<String>,
    pub interact: Option<String>,
    pub alert: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct ManifestBehaviour {
    pub walk_chance: Option<f32>,
    pub sleep_after: Option<u64>,
    pub walk_speed: Option<f32>,
}

// ─── Loaded plugin ────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub struct LoadedPlugin {
    pub name: String,
    pub kind: PetKind,
    pub manifest: PluginManifest,
    pub idle_frames: std::sync::Arc<[RgbaFrame]>,
    pub walk_frames: std::sync::Arc<[RgbaFrame]>,
    pub sleep_frames: std::sync::Arc<[RgbaFrame]>,
    pub interact_frames: std::sync::Arc<[RgbaFrame]>,
    pub alert_frames: std::sync::Arc<[RgbaFrame]>,
}

impl LoadedPlugin {
    #[allow(dead_code)]
    pub fn frames(&self, state: PetState) -> &[RgbaFrame] {
        match state {
            PetState::Idle => &self.idle_frames,
            PetState::Walk => {
                if self.walk_frames.is_empty() {
                    &self.idle_frames
                } else {
                    &self.walk_frames
                }
            }
            PetState::Sleep => {
                if self.sleep_frames.is_empty() {
                    &self.idle_frames
                } else {
                    &self.sleep_frames
                }
            }
            PetState::Interact => {
                if self.interact_frames.is_empty() {
                    &self.idle_frames
                } else {
                    &self.interact_frames
                }
            }
            PetState::Alert => {
                if self.alert_frames.is_empty() {
                    &self.idle_frames
                } else {
                    &self.alert_frames
                }
            }
        }
    }
}

// ─── Paths ───────────────────────────────────────────────────────────────────

pub fn plugins_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("linuxpet")
        .join("plugins")
}

// ─── Load all ────────────────────────────────────────────────────────────────

pub fn load_all() -> Result<Vec<LoadedPlugin>> {
    let base = plugins_dir();
    if !base.exists() {
        std::fs::create_dir_all(&base)
            .with_context(|| format!("Creating plugins dir: {}", base.display()))?;
        return Ok(vec![]);
    }

    let mut plugins = Vec::new();
    let mut total_bytes = 0usize;
    for entry in std::fs::read_dir(&base)
        .with_context(|| format!("Reading plugins dir: {}", base.display()))?
    {
        if plugins.len() >= MAX_PLUGINS {
            warn!("Plugin count limit reached");
            break;
        }
        let path = entry?.path();
        if !path.is_dir() {
            continue;
        }
        match load_one(&path) {
            Ok(p) => {
                let bytes = plugin_bytes(&p);
                if total_bytes + bytes > MAX_ALL_PLUGIN_BYTES {
                    warn!("Skipping plugin: total memory limit reached");
                    continue;
                }
                total_bytes += bytes;
                info!(
                    "Loaded plugin: {} v{} by {}",
                    p.name, p.manifest.pet.version, p.manifest.pet.author
                );
                plugins.push(p);
            }
            Err(e) => warn!("Skipping plugin at {}: {}", path.display(), e),
        }
    }
    Ok(plugins)
}

pub fn load_one(dir: &Path) -> Result<LoadedPlugin> {
    let dir = dir.canonicalize()?;
    let manifest_bytes = read_plugin_file(&dir, "manifest.toml", MAX_MANIFEST_BYTES)?;
    let manifest: PluginManifest = toml::from_str(std::str::from_utf8(&manifest_bytes)?)?;
    anyhow::ensure!(
        !manifest.pet.name.trim().is_empty() && manifest.pet.name.len() <= 128,
        "Plugin name must be between 1 and 128 bytes"
    );
    let mut decoded_bytes = 0usize;
    let mut load = |name: &str| -> Result<Vec<RgbaFrame>> {
        let bytes = read_plugin_file(&dir, name, MAX_FILE_BYTES)?;
        let frames = try_decode_gif(&bytes)?;
        decoded_bytes += frames.iter().map(|f| f.pixels.len()).sum::<usize>();
        anyhow::ensure!(
            decoded_bytes <= MAX_PLUGIN_BYTES,
            "Plugin exceeds decoded memory limit"
        );
        Ok(frames)
    };
    let idle_frames = load(&manifest.sprites.idle)?;
    let mut load_opt = |name: &Option<String>| -> Result<Vec<RgbaFrame>> {
        name.as_deref()
            .map(&mut load)
            .transpose()
            .map(Option::unwrap_or_default)
    };
    let walk_frames = load_opt(&manifest.sprites.walk)?;
    let sleep_frames = load_opt(&manifest.sprites.sleep)?;
    let interact_frames = load_opt(&manifest.sprites.interact)?;
    let alert_frames = load_opt(&manifest.sprites.alert)?;
    let name = manifest.pet.name.clone();
    let kind = PetKind::Plugin(name.to_lowercase().replace(' ', "_"));
    Ok(LoadedPlugin {
        name,
        kind,
        manifest,
        idle_frames: idle_frames.into(),
        walk_frames: walk_frames.into(),
        sleep_frames: sleep_frames.into(),
        interact_frames: interact_frames.into(),
        alert_frames: alert_frames.into(),
    })
}

fn plugin_bytes(plugin: &LoadedPlugin) -> usize {
    [
        &plugin.idle_frames,
        &plugin.walk_frames,
        &plugin.sleep_frames,
        &plugin.interact_frames,
        &plugin.alert_frames,
    ]
    .iter()
    .flat_map(|frames| frames.iter())
    .map(|frame| frame.pixels.len())
    .sum()
}

fn read_plugin_file(dir: &Path, name: &str, limit: usize) -> Result<Vec<u8>> {
    use std::path::Component;
    let relative = Path::new(name);
    anyhow::ensure!(
        !relative.as_os_str().is_empty()
            && relative
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
        "Plugin paths must be relative without parent traversal"
    );
    let path = dir.join(relative).canonicalize()?;
    anyhow::ensure!(path.starts_with(dir), "Plugin path escapes its directory");
    anyhow::ensure!(
        std::fs::metadata(&path)?.is_file(),
        "Plugin input must be a regular file"
    );
    let file = std::fs::File::open(&path)?;
    anyhow::ensure!(
        file.metadata()?.is_file(),
        "Plugin input must be a regular file"
    );
    anyhow::ensure!(
        file.metadata()?.len() <= limit as u64,
        "Plugin file exceeds size limit"
    );
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(bytes.len() <= limit, "Plugin file exceeds size limit");
    Ok(bytes)
}

// ─── Hot-reload watcher ───────────────────────────────────────────────────────

#[allow(dead_code)]
pub fn spawn_watcher() -> Result<(RecommendedWatcher, Receiver<PathBuf>)> {
    let base = plugins_dir();
    std::fs::create_dir_all(&base)?;

    let (tx, rx) = mpsc::channel::<PathBuf>();

    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if let Ok(event) = res {
            if matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
                for path in &event.paths {
                    if path
                        .file_name()
                        .map(|n| n == "manifest.toml")
                        .unwrap_or(false)
                    {
                        if let Some(plugin_dir) = path.parent() {
                            debug!("Hot-reload: {}", plugin_dir.display());
                            let _ = tx.send(plugin_dir.to_path_buf());
                        }
                    }
                }
            }
        }
    })?;

    watcher.watch(&base, RecursiveMode::Recursive)?;
    info!("Plugin hot-reload watching: {}", base.display());
    Ok((watcher, rx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn manifest(dir: &Path, idle: &str) {
        fs::write(
            dir.join("manifest.toml"),
            format!("[pet]\nname='Test'\nauthor='test'\nversion='1'\n[sprites]\nidle='{idle}'\n"),
        )
        .unwrap();
    }

    #[test]
    fn rejects_absolute_and_parent_paths() {
        let root = tempfile::tempdir().unwrap();
        let plugin = root.path().join("plugin");
        fs::create_dir(&plugin).unwrap();
        let outside = root.path().join("outside.gif");
        fs::write(&outside, include_bytes!("../assets/cat/idle.gif")).unwrap();
        for name in ["../outside.gif".to_string(), outside.display().to_string()] {
            manifest(&plugin, &name);
            assert!(load_one(&plugin).is_err(), "accepted {name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn rejects_escaping_symlinks_and_special_files() {
        let root = tempfile::tempdir().unwrap();
        let plugin = root.path().join("plugin");
        fs::create_dir(&plugin).unwrap();
        let outside = root.path().join("outside.gif");
        fs::write(&outside, include_bytes!("../assets/cat/idle.gif")).unwrap();
        std::os::unix::fs::symlink(&outside, plugin.join("idle.gif")).unwrap();
        manifest(&plugin, "idle.gif");
        assert!(load_one(&plugin).is_err());
        assert!(read_plugin_file(Path::new("/dev"), "zero", MAX_FILE_BYTES).is_err());
    }

    #[test]
    fn rejects_large_files_and_malformed_sprites() {
        let dir = tempfile::tempdir().unwrap();
        manifest(dir.path(), "idle.gif");
        fs::write(dir.path().join("idle.gif"), b"bad GIF").unwrap();
        assert!(load_one(dir.path()).is_err());
        let file = fs::File::create(dir.path().join("idle.gif")).unwrap();
        file.set_len(MAX_FILE_BYTES as u64 + 1).unwrap();
        assert!(load_one(dir.path()).is_err());
    }

    #[test]
    fn rejects_optional_sprite_traversal_and_oversized_manifest() {
        let dir = tempfile::tempdir().unwrap();
        manifest(dir.path(), "idle.gif");
        fs::write(
            dir.path().join("idle.gif"),
            include_bytes!("../assets/cat/idle.gif"),
        )
        .unwrap();
        let path = dir.path().join("manifest.toml");
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str("walk='../outside.gif'\n");
        fs::write(&path, text).unwrap();
        assert!(load_one(dir.path()).is_err());
        fs::write(&path, vec![b' '; MAX_MANIFEST_BYTES + 1]).unwrap();
        assert!(load_one(dir.path()).is_err());
    }

    #[test]
    fn loads_valid_plugin() {
        let dir = tempfile::tempdir().unwrap();
        manifest(dir.path(), "idle.gif");
        fs::write(
            dir.path().join("idle.gif"),
            include_bytes!("../assets/cat/idle.gif"),
        )
        .unwrap();
        assert!(!load_one(dir.path()).unwrap().idle_frames.is_empty());
    }
}
