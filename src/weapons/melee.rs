//! Ultrakill-style melee arm variants (cycle with G, swing with F).

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::core::PlayerInput;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum MeleeKind {
    Fist = 0,
    Knuckles = 1,
    Knife = 2,
    Shock = 3,
}

impl MeleeKind {
    pub const ALL: [MeleeKind; 4] = [
        MeleeKind::Fist,
        MeleeKind::Knuckles,
        MeleeKind::Knife,
        MeleeKind::Shock,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fist => "FIST",
            Self::Knuckles => "KNUCKLES",
            Self::Knife => "KNIFE",
            Self::Shock => "SHOCK ARM",
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            Self::Fist => 85.0,
            Self::Knuckles => 120.0,
            Self::Knife => 95.0,
            Self::Shock => 110.0,
        }
    }

    pub fn range(self) -> f32 {
        match self {
            Self::Fist => 3.6,
            Self::Knuckles => 3.4,
            Self::Knife => 4.1,
            Self::Shock => 3.9,
        }
    }

    pub fn cone(self) -> f32 {
        match self {
            Self::Fist => 0.3,
            Self::Knuckles => 0.22,
            Self::Knife => 0.35,
            Self::Shock => 0.28,
        }
    }

    pub fn cooldown(self) -> f32 {
        match self {
            Self::Fist => 0.4,
            Self::Knuckles => 0.48,
            Self::Knife => 0.32,
            Self::Shock => 0.42,
        }
    }

    pub fn anim_t(self) -> f32 {
        match self {
            Self::Fist => 0.28,
            Self::Knuckles => 0.34,
            Self::Knife => 0.22,
            Self::Shock => 0.3,
        }
    }

    pub fn knockback(self) -> f32 {
        match self {
            Self::Fist => 22.0,
            Self::Knuckles => 30.0,
            Self::Knife => 14.0,
            Self::Shock => 26.0,
        }
    }

    /// Extra hits for sweeping weapons (shock/knuckles).
    pub fn multi_hit(self) -> bool {
        matches!(self, Self::Knuckles | Self::Shock)
    }
}

#[derive(Resource)]
pub struct MeleeLoadout {
    pub owned: [bool; 4],
    pub current: MeleeKind,
}

impl Default for MeleeLoadout {
    fn default() -> Self {
        Self {
            owned: [true, false, false, false],
            current: MeleeKind::Fist,
        }
    }
}

impl MeleeLoadout {
    pub fn give(&mut self, kind: MeleeKind) {
        self.owned[kind.index()] = true;
        self.current = kind;
    }

    pub fn cycle(&mut self, dir: i32) -> bool {
        let start = self.current.index() as i32;
        for step in 1..=4 {
            let i = (start + dir * step).rem_euclid(4) as usize;
            if self.owned[i] {
                let next = MeleeKind::ALL[i];
                if next != self.current {
                    self.current = next;
                    return true;
                }
            }
        }
        false
    }
}

pub(super) fn melee_cycle(
    input: Res<PlayerInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut melee: ResMut<MeleeLoadout>,
    mut sfx: EventWriter<crate::core::PlaySfx>,
) {
    let cycle =
        keys.just_pressed(KeyCode::KeyG) || (input.scroll != 0 && keys.pressed(KeyCode::AltLeft));
    if !cycle {
        return;
    }
    let dir = if input.scroll != 0 {
        input.scroll.signum()
    } else {
        1
    };
    if melee.cycle(dir) {
        sfx.write(crate::core::PlaySfx::ui(Sfx::Switch));
    }
}
