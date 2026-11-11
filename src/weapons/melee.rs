//! Fist combat: F stuns / glory-kills; hold F for a slow wide shotgun blast.

use bevy::prelude::*;

use crate::core::PlayerInput;

/// Charge threshold (seconds) before a held punch becomes the heavy blast.
pub const HEAVY_HOLD: f32 = 0.85;
/// Extra hold after full charge before auto-fire (once per press).
pub const HEAVY_AUTO_EXTRA: f32 = 0.35;
const PARRY_WINDOW: f32 = 0.26;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PunchKind {
    #[default]
    Quick,
    Heavy,
}

#[derive(Resource, Default)]
pub struct MeleeState {
    /// Seconds F has been held this press.
    pub hold_t: f32,
    pub holding: bool,
    /// After a heavy blast, F must be released before charging again.
    pub needs_release: bool,
    /// Active window where incoming parryable projectiles can be deflected.
    pub parry_t: f32,
    /// Last punch flavor (drives viewmodel).
    pub last: PunchKind,
    /// Seconds remaining on the punch animation timer mirror.
    pub anim_heavy: bool,
}

impl MeleeState {
    pub fn tick(&mut self, dt: f32, input: &PlayerInput) {
        self.parry_t = (self.parry_t - dt).max(0.0);
        if self.needs_release {
            self.holding = false;
            self.hold_t = 0.0;
            if !input.melee_held {
                self.needs_release = false;
            }
            return;
        }
        if input.melee_held {
            if !self.holding {
                self.holding = true;
                self.hold_t = 0.0;
            }
            self.hold_t += dt;
        } else if self.holding {
            self.holding = false;
        } else {
            self.hold_t = 0.0;
        }
    }

    pub fn open_parry(&mut self) {
        self.parry_t = PARRY_WINDOW;
    }

    pub fn parrying(&self) -> bool {
        self.parry_t > 0.0
    }

    pub fn charge_ratio(&self) -> f32 {
        if !self.holding {
            0.0
        } else {
            (self.hold_t / HEAVY_HOLD).clamp(0.0, 1.0)
        }
    }
}
