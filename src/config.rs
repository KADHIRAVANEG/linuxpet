use anyhow::{Context, Result};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;

use crate::pet::PetKind;

// ─── Top-level config ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub window: WindowConfig,
    pub pet: PetConfig,
    pub stats: StatsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    /// Connector name of the monitor the pet lives on (e.g. "DP-1")
    pub monitor: Option<String>,
    /// X position — relative to monitor top-left
    pub x: i32,
    /// Y position — relative to monitor top-left
    pub y: i32,
    /// Sprite scale factor (0.5 – 3.0)
    pub scale: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PetConfig {
    /// Built-in type or plugin name
    pub kind: PetKind,
    /// Seconds to hold the first frame before animating
    pub wait_secs: u32,
    /// Walk speed in pixels per second
    pub walk_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StatsConfig {
    /// Whether the stats HUD is shown
    pub enabled: bool,
    /// CPU % that triggers the alert animation (sustained for alert_sustain_secs)
    pub alert_cpu_pct: f32,
    /// Seconds CPU must stay above threshold before triggering alert
    pub alert_sustain_secs: u32,
}

// ─── Defaults ────────────────────────────────────────────────────────────────

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            monitor: None,
            x: 100,
            y: 100,
            scale: 1.0,
        }
    }
}

impl Default for PetConfig {
    fn default() -> Self {
        Self {
            kind: PetKind::Cat,
            wait_secs: 5,
            walk_speed: 60.0,
        }
    }
}

impl Default for StatsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            alert_cpu_pct: 85.0,
            alert_sustain_secs: 3,
        }
    }
}

// ─── Load / Save ─────────────────────────────────────────────────────────────

impl Config {
    /// Path: ~/.config/linuxpet/config.toml
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("linuxpet")
            .join("config.toml")
    }

    /// Load from disk, creating defaults if the file doesn't exist.
    pub fn load() -> Result<Self> {
        let path = Self::path();

        if !path.exists() {
            info!("Config not found — writing defaults to {}", path.display());
            let default = Config::default();
            default.save()?;
            return Ok(default);
        }

        let file =
            fs::File::open(&path).with_context(|| format!("Reading config: {}", path.display()))?;
        anyhow::ensure!(file.metadata()?.is_file(), "Config must be a regular file");
        let mut raw = String::new();
        file.take(65_537).read_to_string(&mut raw)?;
        anyhow::ensure!(raw.len() <= 65_536, "Config exceeds 64 KiB");

        let mut config: Config = toml::from_str(&raw).unwrap_or_else(|e| {
            warn!(
                "Config parse error ({}), using defaults: {}",
                path.display(),
                e
            );
            Config::default()
        });

        if let Err(e) = config.validate() {
            warn!("Invalid config values, using defaults: {e}");
            config = Config::default();
        }
        Ok(config)
    }

    /// Write atomically: write to .tmp then rename — safe on crash.
    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::path())
    }

    fn save_to(&self, path: &std::path::Path) -> Result<()> {
        self.validate()?;
        let dir = path.parent().context("Config path has no parent")?;
        fs::create_dir_all(dir)?;
        let toml_str = toml::to_string_pretty(self).context("Serialising config to TOML")?;
        // Exclusive, unpredictable temp file in the same directory. Never follow
        // a pre-existing config.toml.tmp symlink or share a temp name with another instance.
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(toml_str.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(path).context("Replacing config")?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            self.window.scale.is_finite() && (0.5..=3.0).contains(&self.window.scale),
            "scale must be finite and between 0.5 and 3.0"
        );
        anyhow::ensure!(
            self.pet.walk_speed.is_finite() && self.pet.walk_speed >= 0.0,
            "walk_speed must be finite and nonnegative"
        );
        anyhow::ensure!(
            self.stats.alert_cpu_pct.is_finite()
                && (0.0..=100.0).contains(&self.stats.alert_cpu_pct),
            "alert_cpu_pct must be finite and between 0 and 100"
        );
        anyhow::ensure!(
            self.stats.alert_sustain_secs > 0,
            "alert_sustain_secs must be positive"
        );
        Ok(())
    }

    /// Update window position and save.
    pub fn set_position(&mut self, x: i32, y: i32) -> Result<()> {
        self.window.x = x;
        self.window.y = y;
        self.save()
    }

    /// Update pet kind and save.
    pub fn set_pet_kind(&mut self, kind: PetKind) -> Result<()> {
        self.pet.kind = kind;
        self.save()
    }

    /// Update stats visibility and save.
    pub fn set_stats_enabled(&mut self, enabled: bool) -> Result<()> {
        self.stats.enabled = enabled;
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonfinite_and_out_of_range_config() {
        for scale in [f32::NAN, f32::INFINITY, -1.0, 0.0, 3.1] {
            let mut config = Config::default();
            config.window.scale = scale;
            assert!(config.validate().is_err());
        }
        let mut config = Config::default();
        config.stats.alert_cpu_pct = f32::NAN;
        assert!(config.validate().is_err());
        config.stats.alert_cpu_pct = 85.0;
        config.stats.alert_sustain_secs = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn partial_config_keeps_defaults_and_roundtrips() {
        let config: Config = toml::from_str("[window]\nscale = 2.0").unwrap();
        assert_eq!(config.window.scale, 2.0);
        assert_eq!(config.stats.alert_sustain_secs, 3);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        config.save_to(&path).unwrap();
        let loaded: Config = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(loaded.window.scale, 2.0);
    }

    #[cfg(unix)]
    #[test]
    fn save_does_not_follow_predictable_temp_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let victim = dir.path().join("victim");
        fs::write(&victim, "unchanged").unwrap();
        let path = dir.path().join("config.toml");
        std::os::unix::fs::symlink(&victim, path.with_extension("toml.tmp")).unwrap();
        Config::default().save_to(&path).unwrap();
        assert_eq!(fs::read_to_string(victim).unwrap(), "unchanged");
        assert!(path.is_file());
    }
}
