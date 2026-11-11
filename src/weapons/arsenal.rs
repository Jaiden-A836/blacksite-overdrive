//! Player weapon inventory and Ultrakill-style family selection.
//! Variants in a family share one ammo pool.

use bevy::prelude::*;

use super::defs::{WeaponFamily, WeaponKind};
use crate::audio::Sfx;
use crate::core::{PlaySfx, PlayerInput};

#[derive(Clone, Copy, Default)]
pub struct Slot {
    pub owned: bool,
}

#[derive(Resource)]
pub struct Arsenal {
    pub slots: [Slot; 15],
    /// Shared ammo per weapon family (variants draw from the same pool).
    pub family_ammo: [u32; 5],
    pub current: usize,
    pub cooldown: f32,
    pub swap_t: f32,
    pub spin: f32,
    pub kick: f32,
    pub melee_t: f32,
    pub finisher_t: f32,
    /// Secondary fire cooldown.
    pub alt_cd: f32,
    /// Charge for ChargePierce secondaries (0..1).
    pub charge: f32,
    /// Overdrive timer — faster primary while active.
    pub overdrive_t: f32,
}

impl Default for Arsenal {
    fn default() -> Self {
        let mut a = Self {
            slots: [Slot::default(); 15],
            family_ammo: [0; 5],
            current: 0,
            cooldown: 0.0,
            swap_t: 0.0,
            spin: 0.0,
            kick: 0.0,
            melee_t: 0.0,
            finisher_t: 0.0,
            alt_cd: 0.0,
            charge: 0.0,
            overdrive_t: 0.0,
        };
        let def = WeaponKind::Pistol.def();
        a.slots[WeaponKind::Pistol.index()] = Slot { owned: true };
        a.family_ammo[WeaponFamily::Sidearm.key()] = def.start_reserve;
        a.current = WeaponKind::Pistol.index();
        a
    }
}

impl Arsenal {
    pub fn kind(&self) -> WeaponKind {
        WeaponKind::ALL[self.current]
    }

    pub fn ammo(&self) -> u32 {
        self.family_ammo[self.kind().family().key()]
    }

    pub fn ammo_mut(&mut self) -> &mut u32 {
        let i = self.kind().family().key();
        &mut self.family_ammo[i]
    }

    pub fn cap(kind: WeaponKind, mult: f32) -> u32 {
        (kind.def().max_reserve as f32 * mult) as u32
    }

    /// Cap for a family's shared pool: highest max among owned variants.
    pub fn family_cap(&self, family: WeaponFamily, mult: f32) -> u32 {
        family
            .variants()
            .iter()
            .filter(|k| self.slots[k.index()].owned)
            .map(|k| Self::cap(*k, mult))
            .max()
            .unwrap_or(0)
    }

    pub fn give(&mut self, kind: WeaponKind, mult: f32) {
        let i = kind.index();
        let def = kind.def();
        let fam = kind.family().key();
        if self.slots[i].owned {
            let cap = self.family_cap(kind.family(), mult).max(Self::cap(kind, mult));
            let add = def.start_reserve / 2 + 8;
            self.family_ammo[fam] = (self.family_ammo[fam] + add).min(cap);
        } else {
            self.slots[i] = Slot { owned: true };
            let cap = self.family_cap(kind.family(), mult);
            if self.family_ammo[fam] == 0 {
                self.family_ammo[fam] = def.start_reserve.min(cap);
            } else {
                self.family_ammo[fam] = self.family_ammo[fam].min(cap);
            }
            self.current = i;
            self.swap_t = 0.3;
            self.charge = 0.0;
        }
    }

    pub fn add_ammo_all(&mut self, fraction: f32, mult: f32) {
        for family in WeaponFamily::ALL {
            let owned = family.variants().iter().any(|k| self.slots[k.index()].owned);
            if !owned {
                continue;
            }
            let cap = self.family_cap(family, mult);
            let add = (cap as f32 * fraction).ceil() as u32;
            let i = family.key();
            self.family_ammo[i] = (self.family_ammo[i] + add).min(cap);
        }
    }

    pub fn select_kind(&mut self, kind: WeaponKind) -> bool {
        let i = kind.index();
        if i == self.current || !self.slots[i].owned {
            return false;
        }
        self.current = i;
        self.swap_t = 0.28;
        self.spin = 0.0;
        self.charge = 0.0;
        true
    }

    /// Ultrakill-style: press family key to select / cycle owned variants in that family.
    pub fn select_family(&mut self, family: WeaponFamily) -> bool {
        let variants = family.variants();
        let owned: Vec<WeaponKind> = variants
            .iter()
            .copied()
            .filter(|k| self.slots[k.index()].owned)
            .collect();
        if owned.is_empty() {
            return false;
        }
        let cur = self.kind();
        if cur.family() == family {
            let pos = owned.iter().position(|k| *k == cur).unwrap_or(0);
            let next = owned[(pos + 1) % owned.len()];
            if next == cur {
                return false;
            }
            return self.select_kind(next);
        }
        self.select_kind(owned[0])
    }

    pub fn cycle_in_family(&mut self, dir: i32) -> bool {
        let family = self.kind().family();
        let owned: Vec<WeaponKind> = family
            .variants()
            .iter()
            .copied()
            .filter(|k| self.slots[k.index()].owned)
            .collect();
        if owned.len() < 2 {
            let all: Vec<WeaponKind> = WeaponKind::ALL
                .iter()
                .copied()
                .filter(|k| self.slots[k.index()].owned)
                .collect();
            if all.len() < 2 {
                return false;
            }
            let pos = all.iter().position(|k| *k == self.kind()).unwrap_or(0);
            let n = all.len() as i32;
            let next = all[((pos as i32 + dir).rem_euclid(n)) as usize];
            return self.select_kind(next);
        }
        let pos = owned.iter().position(|k| *k == self.kind()).unwrap_or(0);
        let n = owned.len() as i32;
        let next = owned[((pos as i32 + dir).rem_euclid(n)) as usize];
        self.select_kind(next)
    }
}

pub(super) fn weapon_handling(
    time: Res<Time>,
    input: Res<PlayerInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut arsenal: ResMut<Arsenal>,
    mut sfx: EventWriter<PlaySfx>,
) {
    let dt = time.delta_secs();
    arsenal.cooldown = (arsenal.cooldown - dt).max(0.0);
    arsenal.alt_cd = (arsenal.alt_cd - dt).max(0.0);
    arsenal.swap_t = (arsenal.swap_t - dt).max(0.0);
    arsenal.kick = (arsenal.kick - dt * 10.0).max(0.0);
    arsenal.melee_t = (arsenal.melee_t - dt).max(0.0);
    arsenal.finisher_t = (arsenal.finisher_t - dt).max(0.0);
    arsenal.overdrive_t = (arsenal.overdrive_t - dt).max(0.0);

    if let Some(i) = input.select {
        if let Some(family) = WeaponFamily::ALL.get(i).copied() {
            if arsenal.select_family(family) {
                sfx.write(PlaySfx::ui(Sfx::Switch));
            }
        }
    }
    let scroll_mods = keys.pressed(KeyCode::AltLeft);
    if input.scroll != 0 && !scroll_mods && arsenal.cycle_in_family(input.scroll.signum()) {
        sfx.write(PlaySfx::ui(Sfx::Switch));
    }

    let kind = arsenal.kind();
    if kind == WeaponKind::Minigun || kind == WeaponKind::Flamethrower {
        if input.fire_held || arsenal.overdrive_t > 0.0 {
            arsenal.spin = (arsenal.spin + dt * 2.4).min(1.0);
        } else {
            arsenal.spin = (arsenal.spin - dt * 3.0).max(0.0);
        }
    }
}
