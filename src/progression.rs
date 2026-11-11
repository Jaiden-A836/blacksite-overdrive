//! XP, levelling, upgrades, score, combos and killstreaks.

use bevy::prelude::*;
use rand::seq::SliceRandom;

use crate::audio::Sfx;
use crate::core::{CameraFx, EnemyKind, HitKind, Kill, Phase, PlaySfx, RunStats, Sim, Vitals};
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, WeaponKind};

#[derive(Resource, Default)]
pub struct Wallet {
    pub coins: u32,
}

pub fn coin_value(kind: EnemyKind, elite: bool) -> u32 {
    let base = match kind {
        EnemyKind::Swarm => 1,
        EnemyKind::Grunt | EnemyKind::Rusher | EnemyKind::Leaper | EnemyKind::Crawler => 3,
        EnemyKind::Stalker | EnemyKind::Phantom | EnemyKind::Bomber => 4,
        EnemyKind::Spitter | EnemyKind::Drone | EnemyKind::Flayer => 5,
        EnemyKind::Marksman | EnemyKind::Berserker | EnemyKind::Sentry | EnemyKind::Virt => 7,
        EnemyKind::Shield | EnemyKind::Cannon => 9,
        EnemyKind::Bruiser => 11,
        EnemyKind::Heavy => 14,
        EnemyKind::Warden => 18,
        EnemyKind::Goliath => 28,
    };
    if elite {
        base * 3
    } else {
        base
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UpgradeId {
    Damage,
    Speed,
    Chainsaw,
    MaxHp,
    FireRate,
    Crit,
    Explosive,
    Melee,
    Ammo,
    DashCd,
    Xp,
    Vampire,
    Headshot,
    Shotgun,
    Slide,
    Armor,
    Suppressor,
    Secondary,
    Greed,
    Revolver,
    HeavyArms,
    SpecialOps,
    NadeSatchel,
    StickyNades,
    ClusterNades,
    ConcussNades,
    ShortFuse,
    Magnet,
    LastStand,
    MedBoost,
    Thorns,
    JumpJets,
}

pub const ALL_UPGRADES: [UpgradeId; 32] = [
    UpgradeId::Damage,
    UpgradeId::Speed,
    UpgradeId::Chainsaw,
    UpgradeId::MaxHp,
    UpgradeId::FireRate,
    UpgradeId::Crit,
    UpgradeId::Explosive,
    UpgradeId::Melee,
    UpgradeId::Ammo,
    UpgradeId::DashCd,
    UpgradeId::Xp,
    UpgradeId::Vampire,
    UpgradeId::Headshot,
    UpgradeId::Shotgun,
    UpgradeId::Slide,
    UpgradeId::Armor,
    UpgradeId::Suppressor,
    UpgradeId::Secondary,
    UpgradeId::Greed,
    UpgradeId::Revolver,
    UpgradeId::HeavyArms,
    UpgradeId::SpecialOps,
    UpgradeId::NadeSatchel,
    UpgradeId::StickyNades,
    UpgradeId::ClusterNades,
    UpgradeId::ConcussNades,
    UpgradeId::ShortFuse,
    UpgradeId::Magnet,
    UpgradeId::LastStand,
    UpgradeId::MedBoost,
    UpgradeId::Thorns,
    UpgradeId::JumpJets,
];

impl UpgradeId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Damage => "HOLLOW POINTS",
            Self::Speed => "ADRENAL PUMP",
            Self::Chainsaw => "CHAINSAW TANK",
            Self::MaxHp => "REINFORCED VEST",
            Self::FireRate => "HAIR TRIGGER",
            Self::Crit => "TARGETING CHIP",
            Self::Explosive => "HIGH EXPLOSIVES",
            Self::Melee => "KNUCKLE DUSTERS",
            Self::Ammo => "AMMO CACHE",
            Self::DashCd => "SERVO LEGS",
            Self::Xp => "DATA MINER",
            Self::Vampire => "BLOODLUST",
            Self::Headshot => "HEADHUNTER",
            Self::Shotgun => "SCATTER MASTER",
            Self::Slide => "SLIDE SHRED",
            Self::Armor => "NANO PLATING",
            Self::Suppressor => "SUPPRESSOR",
            Self::Secondary => "ALT-FIRE CORE",
            Self::Greed => "GOLD FEVER",
            Self::Revolver => "CYLINDER WORKS",
            Self::HeavyArms => "HEAVY ORDNANCE",
            Self::SpecialOps => "SPECIAL OPS",
            Self::NadeSatchel => "NADE SATCHEL",
            Self::StickyNades => "STICKY COMPOUND",
            Self::ClusterNades => "CLUSTER CORE",
            Self::ConcussNades => "CONCUSSION WAVE",
            Self::ShortFuse => "SHORT FUSE",
            Self::Magnet => "LOOT MAGNET",
            Self::LastStand => "LAST STAND",
            Self::MedBoost => "FIELD MEDIC",
            Self::Thorns => "RETALIATOR",
            Self::JumpJets => "JUMP JETS",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Self::Damage => "+15% damage with all weapons",
            Self::Speed => "+8% movement speed",
            Self::Chainsaw => "+1 saw fuel cap and +1 charge",
            Self::MaxHp => "+25 max HP and heal 25",
            Self::FireRate => "+12% fire rate",
            Self::Crit => "+8% crit chance (crits deal x2)",
            Self::Explosive => "+30% explosion damage and radius",
            Self::Melee => "+50% fist / boss-saw damage",
            Self::Ammo => "+25% ammo capacity, refill 30%",
            Self::DashCd => "-25% dash cooldown",
            Self::Xp => "+20% XP gain",
            Self::Vampire => "Kills heal 4 HP",
            Self::Headshot => "+40% headshot damage",
            Self::Shotgun => "Shotgun +25% damage, +2 pellets",
            Self::Slide => "Slides deal +80% damage and last longer",
            Self::Armor => "+30 max armor and refill it",
            Self::Suppressor => "SMG/Rifle/Plasma/Minigun/Flame +20% damage",
            Self::Secondary => "-25% secondary fire cooldown",
            Self::Greed => "+35% coins from kills, shop discount 10%",
            Self::Revolver => "Revolver / Hand Cannon +20% damage",
            Self::HeavyArms => "Heavy family +20% damage",
            Self::SpecialOps => "Special family +20% damage",
            Self::NadeSatchel => "+3 grenade capacity and restock 3",
            Self::StickyNades => "Grenades stick to surfaces and enemies",
            Self::ClusterNades => "Grenades split into bomblets",
            Self::ConcussNades => "Grenades gain heavy knockback",
            Self::ShortFuse => "Grenade fuse 20% faster",
            Self::Magnet => "Pickups pull from farther away",
            Self::LastStand => "+25% damage while under 35% HP",
            Self::MedBoost => "Health pickups and glory heals +30%",
            Self::Thorns => "Taking a hit damages nearby enemies",
            Self::JumpJets => "+18% jump height",
        }
    }
}

#[derive(Resource, Clone)]
pub struct Upgrades {
    pub damage: f32,
    pub speed: f32,
    pub fire_rate: f32,
    pub crit: f32,
    pub explosive: f32,
    pub melee: f32,
    pub ammo: f32,
    pub dash_cd: f32,
    pub xp: f32,
    pub vampire: f32,
    pub headshot: f32,
    pub shotgun: f32,
    pub shotgun_pellets: u32,
    pub slide: f32,
    pub suppressor: f32,
    pub secondary_cd: f32,
    pub coin_mult: f32,
    pub shop_discount: f32,
    pub sidearm: f32,
    pub heavy: f32,
    pub special: f32,
    pub nade_cap: u32,
    pub nade_sticky: bool,
    pub nade_cluster: bool,
    pub nade_force: f32,
    pub nade_fuse: f32,
    pub nade_damage: f32,
    pub magnet: f32,
    pub last_stand: bool,
    pub med_boost: f32,
    pub thorns: f32,
    pub jump: f32,
    pub taken: Vec<(UpgradeId, u32)>,
}

impl Default for Upgrades {
    fn default() -> Self {
        Self {
            damage: 1.0,
            speed: 1.0,
            fire_rate: 1.0,
            crit: 0.05,
            explosive: 1.0,
            melee: 1.0,
            ammo: 1.0,
            dash_cd: 1.0,
            xp: 1.0,
            vampire: 0.0,
            headshot: 1.0,
            shotgun: 1.0,
            shotgun_pellets: 0,
            slide: 1.0,
            suppressor: 1.0,
            secondary_cd: 1.0,
            coin_mult: 1.0,
            shop_discount: 1.0,
            sidearm: 1.0,
            heavy: 1.0,
            special: 1.0,
            nade_cap: 0,
            nade_sticky: false,
            nade_cluster: false,
            nade_force: 1.0,
            nade_fuse: 1.0,
            nade_damage: 1.0,
            magnet: 1.0,
            last_stand: false,
            med_boost: 1.0,
            thorns: 0.0,
            jump: 1.0,
            taken: Vec::new(),
        }
    }
}

impl Upgrades {
    pub fn stacks(&self, id: UpgradeId) -> u32 {
        self.taken
            .iter()
            .find(|(i, _)| *i == id)
            .map_or(0, |(_, n)| *n)
    }
}

pub fn apply_upgrade(
    id: UpgradeId,
    up: &mut Upgrades,
    vitals: &mut Vitals,
    arsenal: &mut Arsenal,
    saw: &mut Chainsaw,
    nades: &mut GrenadeLoadout,
) {
    match id {
        UpgradeId::Damage => up.damage += 0.15,
        UpgradeId::Speed => up.speed += 0.08,
        UpgradeId::Chainsaw => saw.grow_max(1, 1),
        UpgradeId::MaxHp => {
            vitals.max_hp += 25.0;
            vitals.hp = (vitals.hp + 25.0).min(vitals.max_hp);
        }
        UpgradeId::FireRate => up.fire_rate += 0.12,
        UpgradeId::Crit => up.crit += 0.08,
        UpgradeId::Explosive => up.explosive += 0.3,
        UpgradeId::Melee => up.melee += 0.5,
        UpgradeId::Ammo => {
            up.ammo += 0.25;
            arsenal.add_ammo_all(0.3, up.ammo);
        }
        UpgradeId::DashCd => up.dash_cd *= 0.75,
        UpgradeId::Xp => up.xp += 0.2,
        UpgradeId::Vampire => up.vampire += 4.0,
        UpgradeId::Headshot => up.headshot += 0.4,
        UpgradeId::Shotgun => {
            up.shotgun += 0.25;
            up.shotgun_pellets += 2;
        }
        UpgradeId::Slide => up.slide += 0.8,
        UpgradeId::Armor => {
            vitals.max_armor += 30.0;
            vitals.armor = vitals.max_armor;
        }
        UpgradeId::Suppressor => up.suppressor += 0.2,
        UpgradeId::Secondary => up.secondary_cd *= 0.75,
        UpgradeId::Greed => {
            up.coin_mult += 0.35;
            up.shop_discount *= 0.9;
        }
        UpgradeId::Revolver => up.sidearm += 0.2,
        UpgradeId::HeavyArms => up.heavy += 0.2,
        UpgradeId::SpecialOps => up.special += 0.2,
        UpgradeId::NadeSatchel => {
            up.nade_cap += 3;
            nades.count = (nades.count + 3).min(GrenadeLoadout::max_count(up));
        }
        UpgradeId::StickyNades => up.nade_sticky = true,
        UpgradeId::ClusterNades => up.nade_cluster = true,
        UpgradeId::ConcussNades => up.nade_force = (up.nade_force + 0.55).min(2.2),
        UpgradeId::ShortFuse => up.nade_fuse = (up.nade_fuse * 0.8).max(0.55),
        UpgradeId::Magnet => up.magnet += 0.35,
        UpgradeId::LastStand => up.last_stand = true,
        UpgradeId::MedBoost => up.med_boost += 0.3,
        UpgradeId::Thorns => up.thorns += 18.0,
        UpgradeId::JumpJets => up.jump += 0.18,
    }
    match up.taken.iter_mut().find(|(i, _)| *i == id) {
        Some((_, n)) => *n += 1,
        None => up.taken.push((id, 1)),
    }
}

#[derive(Resource)]
pub struct Progress {
    pub xp: f32,
    pub level: u32,
    pub next: f32,
    pub pending: u32,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            xp: 0.0,
            level: 1,
            next: xp_needed(1),
            pending: 0,
        }
    }
}

fn xp_needed(level: u32) -> f32 {
    60.0 + 38.0 * (level as f32 - 1.0).powf(1.15)
}

#[derive(Resource, Default)]
pub struct Combo {
    pub count: u32,
    pub timer: f32,
}

impl Combo {
    pub fn multiplier(&self) -> f32 {
        (1.0 + self.count.saturating_sub(1) as f32 * 0.1).min(5.0)
    }
}

#[derive(Resource, Default)]
pub struct LevelUpChoices(pub Vec<UpgradeId>);

pub fn roll_choices(up: &Upgrades, arsenal: &Arsenal) -> Vec<UpgradeId> {
    let mut rng = rand::thread_rng();
    let mut pool: Vec<UpgradeId> = ALL_UPGRADES
        .iter()
        .copied()
        .filter(|id| match id {
            UpgradeId::Shotgun => {
                arsenal.slots[WeaponKind::Shotgun.index()].owned
                    || arsenal.slots[WeaponKind::SuperShotgun.index()].owned
            }
            UpgradeId::Revolver => {
                arsenal.slots[WeaponKind::Revolver.index()].owned
                    || arsenal.slots[WeaponKind::HandCannon.index()].owned
            }
            UpgradeId::HeavyArms => WeaponKind::ALL
                .iter()
                .any(|k| k.family() == crate::weapons::WeaponFamily::Heavy && arsenal.slots[k.index()].owned),
            UpgradeId::SpecialOps => WeaponKind::ALL.iter().any(|k| {
                k.family() == crate::weapons::WeaponFamily::Special && arsenal.slots[k.index()].owned
            }),
            UpgradeId::StickyNades => !up.nade_sticky,
            UpgradeId::ClusterNades => !up.nade_cluster,
            UpgradeId::LastStand => !up.last_stand,
            UpgradeId::Vampire => up.stacks(*id) < 5,
            UpgradeId::Crit => up.crit < 0.6,
            UpgradeId::DashCd => up.stacks(*id) < 4,
            UpgradeId::Secondary => up.stacks(*id) < 4,
            UpgradeId::Greed => up.stacks(*id) < 4,
            UpgradeId::NadeSatchel => up.stacks(*id) < 4,
            UpgradeId::ConcussNades => up.stacks(*id) < 3,
            UpgradeId::ShortFuse => up.stacks(*id) < 3,
            UpgradeId::Magnet => up.stacks(*id) < 3,
            UpgradeId::MedBoost => up.stacks(*id) < 3,
            UpgradeId::Thorns => up.stacks(*id) < 4,
            UpgradeId::JumpJets => up.stacks(*id) < 3,
            _ => true,
        })
        .collect();
    pool.shuffle(&mut rng);
    pool.truncate(3);
    pool
}

fn kill_value(kind: EnemyKind) -> (u64, f32) {
    match kind {
        EnemyKind::Swarm => (60, 6.0),
        EnemyKind::Grunt => (100, 10.0),
        EnemyKind::Rusher | EnemyKind::Leaper | EnemyKind::Crawler => (95, 9.0),
        EnemyKind::Stalker | EnemyKind::Phantom => (140, 12.0),
        EnemyKind::Bomber => (150, 12.0),
        EnemyKind::Spitter => (160, 13.0),
        EnemyKind::Drone | EnemyKind::Flayer => (170, 14.0),
        EnemyKind::Marksman | EnemyKind::Sentry | EnemyKind::Virt => (220, 18.0),
        EnemyKind::Berserker => (250, 20.0),
        EnemyKind::Shield | EnemyKind::Cannon => (320, 28.0),
        EnemyKind::Bruiser => (380, 34.0),
        EnemyKind::Heavy => (450, 40.0),
        EnemyKind::Warden => (550, 48.0),
        EnemyKind::Goliath => (800, 70.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn process_kills(
    mut kills: EventReader<Kill>,
    mut stats: ResMut<RunStats>,
    mut progress: ResMut<Progress>,
    mut combo: ResMut<Combo>,
    mut vitals: ResMut<Vitals>,
    mut wallet: ResMut<Wallet>,
    mut cam_fx: ResMut<CameraFx>,
    mut arsenal: ResMut<Arsenal>,
    up: Res<Upgrades>,
    choices: ResMut<LevelUpChoices>,
    mut next_phase: ResMut<NextState<Phase>>,
    mut sfx: EventWriter<PlaySfx>,
) {
    let mut choices = choices;
    for kill in kills.read() {
        let (base_score, base_xp) = kill_value(kill.kind);
        let coin_mult = up.coin_mult * if vitals.coin_boost > 0.0 { 2.0 } else { 1.0 };
        let coins = (coin_value(kill.kind, kill.elite) as f32 * coin_mult).round() as u32;
        wallet.coins = wallet.coins.saturating_add(coins.max(1));
        let elite_mult = if kill.elite { 3 } else { 1 };
        combo.count = if combo.timer > 0.0 {
            combo.count + 1
        } else {
            1
        };
        combo.timer = 4.5;
        stats.best_combo = stats.best_combo.max(combo.count);
        stats.streak += 1;
        stats.best_streak = stats.best_streak.max(stats.streak);
        stats.kills += 1;

        let mut bonus = 0;
        if kill.headshot {
            bonus += 50;
            stats.headshots += 1;
        }
        match kill.via {
            HitKind::Explosion => bonus += 75,
            HitKind::Slam => bonus += 160,
            HitKind::Melee | HitKind::Slide | HitKind::Dash => bonus += 100,
            HitKind::Chainsaw => bonus += 140,
            HitKind::Finisher => bonus += 350,
            HitKind::Parry => bonus += 400,
            HitKind::Bullet => {}
        }
        if matches!(
            kill.via,
            HitKind::Slam
                | HitKind::Slide
                | HitKind::Dash
                | HitKind::Melee
                | HitKind::Chainsaw
                | HitKind::Parry
                | HitKind::Finisher
        ) && combo.count >= 2
        {
            cam_fx.say(match kill.via {
                HitKind::Slam => "+ STYLE SLAM",
                HitKind::Slide => "+ STYLE SLIDE",
                HitKind::Dash => "+ STYLE DASH",
                HitKind::Parry => "+ STYLE PARRY",
                HitKind::Finisher => "+ STYLE GLORY",
                HitKind::Chainsaw => "+ STYLE SAW",
                _ => "+ STYLE",
            });
        }
        let mut xp = base_xp * elite_mult as f32 * up.xp;
        if kill.via == HitKind::Finisher || kill.execution {
            bonus += 250;
            stats.executions += 1;
            // Glory / executions: biggest health return.
            let heal = if kill.via == HitKind::Finisher {
                48.0
            } else {
                28.0
            };
            vitals.hp = (vitals.hp + heal).min(vitals.max_hp);
            vitals.armor = (vitals.armor + 12.0).min(vitals.max_armor);
            vitals.invuln = vitals.invuln.max(0.45);
            xp *= if kill.via == HitKind::Finisher {
                1.55
            } else {
                1.25
            };
            cam_fx.say(if kill.via == HitKind::Finisher {
                "GLORY KILL"
            } else {
                "EXECUTION"
            });
            cam_fx.punch(0.35, 5.0);
            cam_fx.kill_flash = cam_fx.kill_flash.max(0.9);
            sfx.write(PlaySfx::loud(Sfx::Finisher, 1.15));
        } else if kill.via == HitKind::Chainsaw {
            // Chainsaw: ammo first, light heal, solid XP.
            arsenal.add_ammo_all(0.28, up.ammo);
            vitals.hp = (vitals.hp + 8.0).min(vitals.max_hp);
            xp *= 1.2;
            cam_fx.say("+ AMMO FROM SAW");
            sfx.write(PlaySfx::loud(Sfx::KillConfirm, 1.05));
        } else if kill.headshot {
            cam_fx.say("HEADSHOT");
            sfx.write(PlaySfx::loud(Sfx::KillConfirm, 1.05));
        }
        stats.score += ((base_score * elite_mult + bonus) as f32 * combo.multiplier()) as u64;
        progress.xp += xp;
        if up.vampire > 0.0 {
            vitals.hp = (vitals.hp + up.vampire).min(vitals.max_hp);
        }

        let message = match combo.count {
            3 => Some(("TRIPLE KILL", 0.0, 0.2)),
            5 => Some(("RAMPAGE!", 0.0, 0.3)),
            8 => Some(("UNSTOPPABLE!", 6.0, 0.45)),
            12 => Some(("OVERDRIVE!!", 10.0, 0.6)),
            16 => Some(("BLACKSITE LEGEND", 10.0, 0.75)),
            n if n > 16 && n % 8 == 0 => Some(("GODLIKE", 8.0, 0.7)),
            _ => None,
        };
        if let Some((text, boost, flash)) = message {
            cam_fx.say(text);
            cam_fx.punch(0.18 + flash * 0.4, 3.0 + flash * 8.0);
            cam_fx.kill_flash = cam_fx.kill_flash.max(0.5 + flash);
            cam_fx.bloom_boost = cam_fx.bloom_boost.max(0.4 + flash);
            vitals.dmg_boost = vitals.dmg_boost.max(boost);
            if combo.count >= 8 {
                arsenal.add_ammo_all(0.2, up.ammo);
                vitals.hp = (vitals.hp + 15.0).min(vitals.max_hp);
            }
            sfx.write(PlaySfx::loud(Sfx::Streak, 1.25));
        }
    }

    while progress.xp >= progress.next {
        progress.xp -= progress.next;
        progress.level += 1;
        progress.pending += 1;
        progress.next = xp_needed(progress.level);
    }
    if progress.pending > 0 {
        choices.0 = roll_choices(&up, &arsenal);
        sfx.write(PlaySfx::ui(Sfx::LevelUp));
        next_phase.set(Phase::LevelUp);
    }
}

fn tick_timers(
    time: Res<Time>,
    mut combo: ResMut<Combo>,
    mut vitals: ResMut<Vitals>,
    mut stats: ResMut<RunStats>,
) {
    let dt = time.delta_secs();
    stats.time += dt;
    combo.timer = (combo.timer - dt).max(0.0);
    if combo.timer <= 0.0 {
        combo.count = 0;
    }
    vitals.dmg_boost = (vitals.dmg_boost - dt).max(0.0);
    vitals.speed_boost = (vitals.speed_boost - dt).max(0.0);
    vitals.rapid_boost = (vitals.rapid_boost - dt).max(0.0);
    vitals.resist_boost = (vitals.resist_boost - dt).max(0.0);
    vitals.magnet_boost = (vitals.magnet_boost - dt).max(0.0);
    vitals.jump_boost = (vitals.jump_boost - dt).max(0.0);
    vitals.coin_boost = (vitals.coin_boost - dt).max(0.0);
    vitals.invuln = (vitals.invuln - dt).max(0.0);
}

pub struct ProgressionPlugin;

impl Plugin for ProgressionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Upgrades>()
            .init_resource::<Progress>()
            .init_resource::<Combo>()
            .init_resource::<LevelUpChoices>()
            .init_resource::<Wallet>()
            .add_systems(
                Update,
                (tick_timers, process_kills).chain().in_set(Sim::Resolve),
            );
    }
}
