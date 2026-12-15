pub mod cat;
pub mod dog;
pub mod fish;
pub mod plugin;

use serde::{Deserialize, Serialize};
use std::time::Duration;

// ─── Pet kind (serialisable for config) ──────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PetKind {
    Cat,
    Dog,
    Fish,
    /// Community plugin — name matches manifest.pet.name (lowercase)
    Plugin(String),
}

impl PetKind {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "cat" => PetKind::Cat,
            "dog" => PetKind::Dog,
            "fish" => PetKind::Fish,
            other => PetKind::Plugin(other.to_owned()),
        }
    }
}

// ─── Pet state ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PetState {
    Idle,
    Walk,
    Sleep,
    /// Triggered by left-click — plays once then returns to Idle
    Interact,
    /// Triggered when CPU stays above threshold
    Alert,
}

// ─── RGBA frame (one decoded GIF frame) ──────────────────────────────────────

#[derive(Clone)]
pub struct RgbaFrame {
    pub pixels: Vec<u8>, // raw RGBA bytes
    pub width: u32,
    pub height: u32,
    /// How long to show this frame (from GIF metadata)
    pub delay: Duration,
}

// ─── Pet trait ────────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub trait Pet: Send {
    fn name(&self) -> &str;
    fn kind(&self) -> PetKind;

    /// Frames for a given state. Falls back to Idle frames if the state
    /// has no dedicated sprite (e.g. Fish has no Walk sprite).
    fn frames(&self, state: PetState) -> &[RgbaFrame];

    /// Called every tick with the elapsed time. Returns the new state if
    /// the pet itself wants to transition (e.g. walk completes).
    /// The caller (state machine) is responsible for external triggers
    /// like CPU alerts and user clicks.
    fn tick(&mut self, dt: Duration, state: PetState) -> Option<PetState>;

    /// Walk direction: +1.0 = right, -1.0 = left
    fn walk_direction(&self) -> f32 {
        1.0
    }
    fn set_walk_direction(&mut self, dir: f32);

    /// Current horizontal offset from anchor (used by fish sine drift)
    fn drift_offset(&self) -> f32 {
        0.0
    }
}

// ─── State machine ────────────────────────────────────────────────────────────

/// Drives state transitions and frame advancement for any Pet.
pub struct StateMachine {
    pub state: PetState,
    pub frame_index: usize,
    frame_elapsed: Duration,
    animation_loops: u32,

    /// How long we have been in the current state
    state_elapsed: Duration,

    /// Cumulative idle time (resets on any non-idle state)
    idle_elapsed: Duration,

    /// Alert: how long CPU has been above threshold
    alert_elapsed: Duration,
    /// Alert: how long CPU has been below threshold (for recovery)
    recovery_elapsed: Duration,

    /// Config mirrors
    pub sleep_after_secs: u64,
    pub alert_sustain_secs: u64,
    pub alert_recovery_secs: u64,
    pub walk_chance_per_sec: f32,
}

impl StateMachine {
    pub fn new(sleep_after_secs: u64, alert_sustain_secs: u64) -> Self {
        Self {
            state: PetState::Idle,
            frame_index: 0,
            frame_elapsed: Duration::ZERO,
            animation_loops: 0,
            state_elapsed: Duration::ZERO,
            idle_elapsed: Duration::ZERO,
            alert_elapsed: Duration::ZERO,
            recovery_elapsed: Duration::ZERO,
            sleep_after_secs,
            alert_sustain_secs,
            alert_recovery_secs: 5,
            walk_chance_per_sec: 0.05,
        }
    }

    /// Main tick — call every frame with elapsed time and current CPU %.
    /// Returns the state to render (may have changed).
    pub fn tick(
        &mut self,
        dt: Duration,
        pet: &mut dyn Pet,
        cpu_pct: f32,
        alert_threshold: f32,
    ) -> PetState {
        self.state_elapsed += dt;
        self.advance_animation(dt, pet.frames(self.state));

        // ── CPU alert tracking ────────────────────────────────────────────
        if cpu_pct >= alert_threshold {
            self.alert_elapsed += dt;
            self.recovery_elapsed = Duration::ZERO;
        } else {
            self.recovery_elapsed += dt;
            self.alert_elapsed = Duration::ZERO;
        }

        let should_alert = self.alert_elapsed.as_secs() >= self.alert_sustain_secs
            && self.state != PetState::Interact;

        let should_recover = self.state == PetState::Alert
            && self.recovery_elapsed.as_secs() >= self.alert_recovery_secs;

        // ── State transitions ─────────────────────────────────────────────
        let next = match self.state {
            PetState::Idle => {
                self.idle_elapsed += dt;

                if should_alert {
                    Some(PetState::Alert)
                } else if self.idle_elapsed.as_secs() >= self.sleep_after_secs {
                    Some(PetState::Sleep)
                } else {
                    // Random walk: check per-second probability
                    let walk_prob = self.walk_chance_per_sec * dt.as_secs_f32();
                    if rand_bool(walk_prob) {
                        // Randomise walk direction
                        let dir = if rand_bool(0.5) { 1.0_f32 } else { -1.0_f32 };
                        pet.set_walk_direction(dir);
                        Some(PetState::Walk)
                    } else {
                        None
                    }
                }
            }

            PetState::Walk => {
                if should_alert {
                    Some(PetState::Alert)
                } else {
                    // Let the pet decide when walk finishes (after N loops)
                    if self.animation_loops >= 3 {
                        Some(PetState::Idle)
                    } else {
                        pet.tick(dt, PetState::Walk)
                    }
                }
            }

            PetState::Sleep => {
                if should_alert {
                    Some(PetState::Alert)
                } else {
                    pet.tick(dt, PetState::Sleep)
                }
            }

            PetState::Interact => {
                // Play once then return to Idle
                if self.animation_loops >= 1 {
                    Some(PetState::Idle)
                } else {
                    pet.tick(dt, PetState::Interact)
                }
            }

            PetState::Alert => {
                if should_recover {
                    Some(PetState::Idle)
                } else {
                    None
                }
            }
        };

        if let Some(new_state) = next {
            self.transition(new_state);
        }

        self.state
    }

    fn advance_animation(&mut self, dt: Duration, frames: &[RgbaFrame]) {
        if frames.is_empty() {
            return;
        }
        let cycle: Duration = frames
            .iter()
            .map(|frame| frame.delay.max(Duration::from_millis(16)))
            .sum();
        let elapsed = self.frame_elapsed.saturating_add(dt);
        let loops = elapsed.as_nanos() / cycle.as_nanos();
        self.animation_loops = self
            .animation_loops
            .saturating_add(loops.min(u32::MAX as u128) as u32);
        let remainder = elapsed.as_nanos() % cycle.as_nanos();
        self.frame_elapsed = Duration::new(
            (remainder / 1_000_000_000) as u64,
            (remainder % 1_000_000_000) as u32,
        );
        // After skipping complete cycles, at most one cycle remains to inspect.
        while self.frame_elapsed
            >= frames[self.frame_index % frames.len()]
                .delay
                .max(Duration::from_millis(16))
        {
            self.frame_elapsed -= frames[self.frame_index % frames.len()]
                .delay
                .max(Duration::from_millis(16));
            self.frame_index = (self.frame_index + 1) % frames.len();
            if self.frame_index == 0 {
                self.animation_loops = self.animation_loops.saturating_add(1);
            }
        }
    }

    /// Handle left-click from the user.
    pub fn on_click(&mut self) {
        match self.state {
            // Wake from sleep or cancel walk on click
            PetState::Sleep | PetState::Walk => self.transition(PetState::Interact),
            PetState::Idle => self.transition(PetState::Interact),
            // Double-click during interact: re-trigger
            PetState::Interact => {
                self.frame_index = 0;
                self.state_elapsed = Duration::ZERO;
                self.frame_elapsed = Duration::ZERO;
                self.animation_loops = 0;
            }
            _ => {}
        }
    }

    /// Hard-set the pet to a specific state (e.g. from right-click menu).
    pub fn transition(&mut self, new_state: PetState) {
        if self.state != new_state {
            self.state = new_state;
            self.frame_index = 0;
            self.state_elapsed = Duration::ZERO;
            self.frame_elapsed = Duration::ZERO;
            self.animation_loops = 0;

            // Reset idle accumulator when leaving idle
            if new_state != PetState::Idle {
                self.idle_elapsed = Duration::ZERO;
            }
        }
    }
}

// ─── Minimal LCG-based float rand (no rand crate dependency) ─────────────────
//
// We only need a simple probability check — no need to pull in the rand crate.

use std::cell::Cell;
use std::time::SystemTime;

thread_local! {
    static RNG_STATE: Cell<u64> = Cell::new({
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345)
    });
}

/// Returns true with probability `p` (0.0 – 1.0).
fn rand_bool(p: f32) -> bool {
    if p <= 0.0 {
        return false;
    }
    if p >= 1.0 {
        return true;
    }

    let x = RNG_STATE.with(|s| {
        // Xorshift64
        let mut v = s.get();
        v ^= v << 13;
        v ^= v >> 7;
        v ^= v << 17;
        s.set(v);
        v
    });

    // Map to [0, 1)
    let f = (x >> 11) as f32 / (1u64 << 53) as f32;
    f < p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{cat::Cat, dog::Dog, fish::Fish};

    #[test]
    fn interactions_last_one_full_animation() {
        let pets: Vec<Box<dyn Pet>> = vec![
            Box::new(Cat::new()),
            Box::new(Dog::new()),
            Box::new(Fish::new()),
        ];
        for mut pet in pets {
            let mut sm = StateMachine::new(300, 3);
            sm.on_click();
            let duration: Duration = pet.frames(PetState::Interact).iter().map(|f| f.delay).sum();
            sm.tick(Duration::from_millis(1), pet.as_mut(), 0.0, 85.0);
            assert_eq!(sm.state, PetState::Interact);
            sm.tick(duration, pet.as_mut(), 0.0, 85.0);
            assert_eq!(sm.state, PetState::Idle);
        }
    }

    #[test]
    fn walking_finishes_after_three_loops() {
        let mut pet = Cat::new();
        let mut sm = StateMachine::new(300, 3);
        sm.transition(PetState::Walk);
        let duration: Duration = pet.frames(PetState::Walk).iter().map(|f| f.delay).sum();
        sm.tick(duration * 2, &mut pet, 0.0, 85.0);
        assert_eq!(sm.state, PetState::Walk);
        sm.tick(duration, &mut pet, 0.0, 85.0);
        assert_eq!(sm.state, PetState::Idle);
    }

    #[test]
    fn alerts_sustain_and_recover() {
        let mut pet = Cat::new();
        let mut sm = StateMachine::new(300, 3);
        sm.walk_chance_per_sec = 0.0;
        sm.tick(Duration::from_secs(2), &mut pet, 90.0, 85.0);
        assert_eq!(sm.state, PetState::Idle);
        sm.tick(Duration::from_secs(1), &mut pet, 90.0, 85.0);
        assert_eq!(sm.state, PetState::Alert);
        sm.tick(Duration::from_secs(5), &mut pet, 0.0, 85.0);
        assert_eq!(sm.state, PetState::Idle);
    }

    #[test]
    fn fish_does_not_get_stuck_asleep() {
        let mut pet = Fish::new();
        let mut sm = StateMachine::new(300, 3);
        sm.transition(PetState::Sleep);
        sm.tick(Duration::from_millis(16), &mut pet, 0.0, 85.0);
        assert_eq!(sm.state, PetState::Idle);
    }
}
