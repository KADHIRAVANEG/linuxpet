use super::{Pet, PetKind, PetState, RgbaFrame};
use crate::plugin::LoadedPlugin;
use std::time::Duration;

/// An active plugin pet shares decoded frames with the plugin registry.
pub struct PluginPet {
    name: String,
    kind: PetKind,
    frames: [std::sync::Arc<[RgbaFrame]>; 5],
    direction: f32,
}

impl PluginPet {
    pub fn new(plugin: &LoadedPlugin) -> Self {
        Self {
            name: plugin.name.clone(),
            kind: plugin.kind.clone(),
            frames: [
                plugin.idle_frames.clone(),
                plugin.walk_frames.clone(),
                plugin.sleep_frames.clone(),
                plugin.interact_frames.clone(),
                plugin.alert_frames.clone(),
            ],
            direction: 1.0,
        }
    }
}

impl Pet for PluginPet {
    fn name(&self) -> &str {
        &self.name
    }
    fn kind(&self) -> PetKind {
        self.kind.clone()
    }
    fn frames(&self, state: PetState) -> &[RgbaFrame] {
        let index = match state {
            PetState::Idle => 0,
            PetState::Walk => 1,
            PetState::Sleep => 2,
            PetState::Interact => 3,
            PetState::Alert => 4,
        };
        if self.frames[index].is_empty() {
            &self.frames[0]
        } else {
            &self.frames[index]
        }
    }
    fn tick(&mut self, _dt: Duration, _state: PetState) -> Option<PetState> {
        None
    }
    fn walk_direction(&self) -> f32 {
        self.direction
    }
    fn set_walk_direction(&mut self, dir: f32) {
        self.direction = dir;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_identity_and_fallback_share_registry_frames() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("manifest.toml"), "[pet]\nname='Custom Pet'\nauthor='test'\nversion='1'\n[sprites]\nidle='idle.gif'\nwalk='walk.gif'\n").unwrap();
        std::fs::write(
            dir.path().join("idle.gif"),
            include_bytes!("../../assets/fish/idle.gif"),
        )
        .unwrap();
        std::fs::write(
            dir.path().join("walk.gif"),
            include_bytes!("../../assets/dog/walk.gif"),
        )
        .unwrap();
        let loaded = crate::plugin::load_one(dir.path()).unwrap();
        let mut pet = PluginPet::new(&loaded);
        assert_eq!(pet.name(), "Custom Pet");
        assert_eq!(pet.kind(), PetKind::Plugin("custom_pet".into()));
        assert!(std::ptr::eq(
            pet.frames(PetState::Walk),
            loaded.walk_frames.as_ref()
        ));
        for state in [
            PetState::Idle,
            PetState::Sleep,
            PetState::Interact,
            PetState::Alert,
        ] {
            assert!(std::ptr::eq(pet.frames(state), loaded.idle_frames.as_ref()));
        }
        pet.set_walk_direction(-1.0);
        assert_eq!(pet.walk_direction(), -1.0);
        // Active sprites remain valid after the registry entry is dropped.
        drop(loaded);
        assert!(!pet.frames(PetState::Idle).is_empty());
    }
}
