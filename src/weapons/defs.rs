//! Weapon kind enum, families (Ultrakill-style slots), and static definitions.

use crate::audio::Sfx;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum WeaponKind {
    Pistol,
    Revolver,
    HandCannon,
    Smg,
    Rifle,
    Shotgun,
    SuperShotgun,
    Plasma,
    Flamethrower,
    Sniper,
    Launcher,
    Minigun,
    Bfg,
    Nailgun,
    ArcCaster,
}

/// Five Ultrakill-style weapon families selected with keys 1-5 (three guns each).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponFamily {
    Sidearm = 0,
    Scatter = 1,
    Assault = 2,
    Special = 3,
    Heavy = 4,
}

impl WeaponFamily {
    pub const ALL: [WeaponFamily; 5] = [
        WeaponFamily::Sidearm,
        WeaponFamily::Scatter,
        WeaponFamily::Assault,
        WeaponFamily::Special,
        WeaponFamily::Heavy,
    ];

    pub fn key(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Sidearm => "SIDEARM",
            Self::Scatter => "SCATTER",
            Self::Assault => "ASSAULT",
            Self::Special => "SPECIAL",
            Self::Heavy => "HEAVY",
        }
    }

    pub fn variants(self) -> &'static [WeaponKind] {
        match self {
            Self::Sidearm => &[
                WeaponKind::Pistol,
                WeaponKind::Revolver,
                WeaponKind::HandCannon,
            ],
            Self::Scatter => &[
                WeaponKind::Shotgun,
                WeaponKind::SuperShotgun,
                WeaponKind::Flamethrower,
            ],
            Self::Assault => &[WeaponKind::Smg, WeaponKind::Rifle, WeaponKind::Plasma],
            Self::Special => &[
                WeaponKind::Minigun,
                WeaponKind::Nailgun,
                WeaponKind::ArcCaster,
            ],
            Self::Heavy => &[WeaponKind::Sniper, WeaponKind::Launcher, WeaponKind::Bfg],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FireMode {
    Hitscan,
    Rocket,
    Flame,
    Bfg,
}

/// Right-mouse / alt-fire behaviour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SecondaryKind {
    /// Hold to zoom (sniper).
    Aim,
    /// Spend ammo for a rapid multi-tap burst.
    Burst,
    /// Hold to charge a piercing high-damage shot.
    ChargePierce,
    /// Fire an explosive tip hitscan.
    ExplosiveShot,
    /// Lob a grenade / micro-rocket.
    CoreEject,
    /// Short overdrive spray that drains the mag.
    Overdrive,
    /// Wide cone heat blast.
    HeatBlast,
    /// Fire a cluster of micro-rockets.
    Cluster,
}

pub struct SecondaryDef {
    pub kind: SecondaryKind,
    pub label: &'static str,
    /// Mag ammo consumed (0 = uses charge only / free zoom).
    pub ammo: u32,
    pub cooldown: f32,
    /// Extra damage multiplier vs primary for one-shot secondaries.
    pub power: f32,
}

pub struct WeaponDef {
    pub name: &'static str,
    pub damage: f32,
    pub pellets: u32,
    pub spread: f32,
    pub interval: f32,
    pub recoil: f32,
    pub auto: bool,
    pub knock: f32,
    pub range: f32,
    pub pierce: u32,
    pub mode: FireMode,
    pub start_reserve: u32,
    pub max_reserve: u32,
    pub sfx: Sfx,
    pub shake: f32,
    pub secondary: SecondaryDef,
}

pub const DEFS: [WeaponDef; 15] = [
    WeaponDef {
        name: "M9 SIDEARM",
        damage: 52.0,
        pellets: 1,
        spread: 0.22,
        interval: 0.14,
        recoil: 1.6,
        auto: false,
        knock: 7.5,
        range: 120.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 120,
        max_reserve: 180,
        sfx: Sfx::Pistol,
        shake: 0.09,
        secondary: SecondaryDef {
            kind: SecondaryKind::Burst,
            label: "TRIPLE TAP",
            ammo: 3,
            cooldown: 0.55,
            power: 0.95,
        },
    },
    WeaponDef {
        name: "JUDGE REVOLVER",
        damage: 95.0,
        pellets: 1,
        spread: 0.15,
        interval: 0.42,
        recoil: 4.8,
        auto: false,
        knock: 14.0,
        range: 140.0,
        pierce: 1,
        mode: FireMode::Hitscan,
        start_reserve: 42,
        max_reserve: 72,
        sfx: Sfx::Pistol,
        shake: 0.2,
        secondary: SecondaryDef {
            kind: SecondaryKind::ChargePierce,
            label: "PIERCER",
            ammo: 1,
            cooldown: 0.9,
            power: 2.35,
        },
    },
    WeaponDef {
        name: "HAND CANNON",
        damage: 125.0,
        pellets: 1,
        spread: 0.45,
        interval: 0.38,
        recoil: 5.6,
        auto: false,
        knock: 17.0,
        range: 100.0,
        pierce: 1,
        mode: FireMode::Hitscan,
        start_reserve: 36,
        max_reserve: 60,
        sfx: Sfx::Pistol,
        shake: 0.26,
        secondary: SecondaryDef {
            kind: SecondaryKind::ExplosiveShot,
            label: "HELL TIP",
            ammo: 1,
            cooldown: 0.85,
            power: 1.15,
        },
    },
    WeaponDef {
        name: "MP7 SMG",
        damage: 19.0,
        pellets: 1,
        spread: 1.85,
        interval: 0.052,
        recoil: 0.75,
        auto: true,
        knock: 1.8,
        range: 90.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 220,
        max_reserve: 400,
        sfx: Sfx::Smg,
        shake: 0.04,
        secondary: SecondaryDef {
            kind: SecondaryKind::Overdrive,
            label: "DIVERT",
            ammo: 12,
            cooldown: 2.4,
            power: 1.1,
        },
    },
    WeaponDef {
        name: "AR-15 RIFLE",
        damage: 40.0,
        pellets: 1,
        spread: 0.8,
        interval: 0.085,
        recoil: 1.35,
        auto: true,
        knock: 3.0,
        range: 150.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 180,
        max_reserve: 320,
        sfx: Sfx::Rifle,
        shake: 0.07,
        secondary: SecondaryDef {
            kind: SecondaryKind::CoreEject,
            label: "UGL",
            ammo: 4,
            cooldown: 1.6,
            power: 1.4,
        },
    },
    WeaponDef {
        name: "SPAS-12 SHOTGUN",
        damage: 21.0,
        pellets: 12,
        spread: 5.2,
        interval: 0.55,
        recoil: 7.4,
        auto: false,
        knock: 8.5,
        range: 50.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 48,
        max_reserve: 80,
        sfx: Sfx::Shotgun,
        shake: 0.36,
        secondary: SecondaryDef {
            kind: SecondaryKind::CoreEject,
            label: "CORE EJECT",
            ammo: 1,
            cooldown: 1.1,
            power: 1.55,
        },
    },
    WeaponDef {
        name: "SUPER SHOTGUN",
        damage: 30.0,
        pellets: 20,
        spread: 7.2,
        interval: 0.85,
        recoil: 9.5,
        auto: false,
        knock: 9.0,
        range: 40.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 24,
        max_reserve: 40,
        sfx: Sfx::Shotgun,
        shake: 0.5,
        secondary: SecondaryDef {
            kind: SecondaryKind::HeatBlast,
            label: "MEAT HOOK",
            ammo: 0,
            cooldown: 0.7,
            power: 1.2,
        },
    },
    WeaponDef {
        name: "PLASMA RIFLE",
        damage: 30.0,
        pellets: 1,
        spread: 0.55,
        interval: 0.075,
        recoil: 0.85,
        auto: true,
        knock: 2.4,
        range: 110.0,
        pierce: 1,
        mode: FireMode::Hitscan,
        start_reserve: 200,
        max_reserve: 350,
        sfx: Sfx::Rifle,
        shake: 0.05,
        secondary: SecondaryDef {
            kind: SecondaryKind::ChargePierce,
            label: "PLASMA BALL",
            ammo: 8,
            cooldown: 1.2,
            power: 2.0,
        },
    },
    WeaponDef {
        name: "FLAMETHROWER",
        damage: 10.0,
        pellets: 4,
        spread: 9.5,
        interval: 0.038,
        recoil: 0.35,
        auto: true,
        knock: 0.7,
        range: 18.0,
        pierce: 0,
        mode: FireMode::Flame,
        start_reserve: 200,
        max_reserve: 400,
        sfx: Sfx::Minigun,
        shake: 0.035,
        secondary: SecondaryDef {
            kind: SecondaryKind::HeatBlast,
            label: "NAPALM BURST",
            ammo: 15,
            cooldown: 1.8,
            power: 1.35,
        },
    },
    WeaponDef {
        name: "RAILGUN SNIPER",
        damage: 230.0,
        pellets: 1,
        spread: 0.0,
        interval: 0.8,
        recoil: 4.2,
        auto: false,
        knock: 19.0,
        range: 320.0,
        pierce: 4,
        mode: FireMode::Hitscan,
        start_reserve: 28,
        max_reserve: 48,
        sfx: Sfx::Sniper,
        shake: 0.32,
        secondary: SecondaryDef {
            kind: SecondaryKind::Aim,
            label: "SCOPE",
            ammo: 0,
            cooldown: 0.0,
            power: 1.0,
        },
    },
    WeaponDef {
        name: "HELLFIRE LAUNCHER",
        damage: 195.0,
        pellets: 1,
        spread: 0.0,
        interval: 0.62,
        recoil: 6.2,
        auto: false,
        knock: 0.0,
        range: 200.0,
        pierce: 0,
        mode: FireMode::Rocket,
        start_reserve: 16,
        max_reserve: 32,
        sfx: Sfx::Launcher,
        shake: 0.32,
        secondary: SecondaryDef {
            kind: SecondaryKind::Cluster,
            label: "CLUSTER",
            ammo: 1,
            cooldown: 1.4,
            power: 0.55,
        },
    },
    WeaponDef {
        name: "M134 MINIGUN",
        damage: 17.0,
        pellets: 1,
        spread: 2.6,
        interval: 0.032,
        recoil: 0.6,
        auto: true,
        knock: 1.5,
        range: 110.0,
        pierce: 0,
        mode: FireMode::Hitscan,
        start_reserve: 400,
        max_reserve: 600,
        sfx: Sfx::Minigun,
        shake: 0.05,
        secondary: SecondaryDef {
            kind: SecondaryKind::Overdrive,
            label: "SPIN DUMP",
            ammo: 40,
            cooldown: 3.0,
            power: 1.15,
        },
    },
    WeaponDef {
        name: "BFG HELLCANNON",
        damage: 400.0,
        pellets: 1,
        spread: 0.0,
        interval: 1.2,
        recoil: 9.5,
        auto: false,
        knock: 0.0,
        range: 220.0,
        pierce: 0,
        mode: FireMode::Bfg,
        start_reserve: 6,
        max_reserve: 12,
        sfx: Sfx::Launcher,
        shake: 0.55,
        secondary: SecondaryDef {
            kind: SecondaryKind::ExplosiveShot,
            label: "PULSE",
            ammo: 1,
            cooldown: 1.5,
            power: 0.45,
        },
    },
    WeaponDef {
        name: "NAILGUN",
        damage: 14.0,
        pellets: 1,
        spread: 1.1,
        interval: 0.045,
        recoil: 0.55,
        auto: true,
        knock: 1.2,
        range: 100.0,
        pierce: 1,
        mode: FireMode::Hitscan,
        start_reserve: 280,
        max_reserve: 480,
        sfx: Sfx::Smg,
        shake: 0.035,
        secondary: SecondaryDef {
            kind: SecondaryKind::Burst,
            label: "NAIL STORM",
            ammo: 8,
            cooldown: 1.8,
            power: 1.05,
        },
    },
    WeaponDef {
        name: "ARC CASTER",
        damage: 48.0,
        pellets: 1,
        spread: 0.35,
        interval: 0.16,
        recoil: 1.8,
        auto: true,
        knock: 4.5,
        range: 130.0,
        pierce: 2,
        mode: FireMode::Hitscan,
        start_reserve: 140,
        max_reserve: 240,
        sfx: Sfx::Rifle,
        shake: 0.09,
        secondary: SecondaryDef {
            kind: SecondaryKind::ExplosiveShot,
            label: "ARC BURST",
            ammo: 3,
            cooldown: 1.35,
            power: 1.25,
        },
    },
];

impl WeaponKind {
    pub const ALL: [WeaponKind; 15] = [
        WeaponKind::Pistol,
        WeaponKind::Revolver,
        WeaponKind::HandCannon,
        WeaponKind::Smg,
        WeaponKind::Rifle,
        WeaponKind::Shotgun,
        WeaponKind::SuperShotgun,
        WeaponKind::Plasma,
        WeaponKind::Flamethrower,
        WeaponKind::Sniper,
        WeaponKind::Launcher,
        WeaponKind::Minigun,
        WeaponKind::Bfg,
        WeaponKind::Nailgun,
        WeaponKind::ArcCaster,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn def(self) -> &'static WeaponDef {
        &DEFS[self as usize]
    }

    pub fn family(self) -> WeaponFamily {
        match self {
            Self::Pistol | Self::Revolver | Self::HandCannon => WeaponFamily::Sidearm,
            Self::Shotgun | Self::SuperShotgun | Self::Flamethrower => WeaponFamily::Scatter,
            Self::Smg | Self::Rifle | Self::Plasma => WeaponFamily::Assault,
            Self::Minigun | Self::Nailgun | Self::ArcCaster => WeaponFamily::Special,
            Self::Sniper | Self::Launcher | Self::Bfg => WeaponFamily::Heavy,
        }
    }
}
