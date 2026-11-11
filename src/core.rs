//! Shared constants, components, resources and events used across the game.

use bevy::prelude::*;

use crate::audio::Sfx;

pub const CELL: f32 = 3.0;
pub const WALL_H: f32 = 7.5;
pub const COVER_H: f32 = 1.25;
pub const PLATFORM_H: f32 = 2.6;
pub const EYE_H: f32 = 1.65;
pub const AIR_JUMPS: u8 = 1;
pub const GRAVITY: f32 = 28.0;
pub const PLAYER_RADIUS: f32 = 0.38;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppState {
    #[default]
    Menu,
    Run,
    Restart,
}

#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(AppState = AppState::Run)]
pub enum Phase {
    #[default]
    Playing,
    LevelUp,
    Paused,
    /// Full-screen map overlay; simulation is frozen like pause.
    Map,
    Transition,
    Dead,
}

/// Ordered simulation stages for everything that runs while playing.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sim {
    Input,
    Move,
    Combat,
    Resolve,
    Fx,
    Camera,
}

/// Floor build, then pool recycle, both before the playing simulation.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Boot {
    Generate,
    Recycle,
}

pub fn playing(phase: Option<Res<State<Phase>>>, level: Option<Res<crate::level::Level>>) -> bool {
    level.is_some() && phase.is_some_and(|p| *p.get() == Phase::Playing)
}

/// Despawned whenever a floor is torn down.
#[derive(Component)]
pub struct LevelEntity;

/// Despawned when the run ends.
#[derive(Component)]
pub struct RunEntity;

#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
pub struct Player {
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub coyote: f32,
    pub jump_buffer: f32,
    pub slide_t: f32,
    pub dash_t: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec3,
    pub eye: f32,
    pub step_t: f32,
    pub roll: f32,
    pub bob: f32,
    pub melee_cd: f32,
    pub air_time: f32,
    /// Remaining mid-air jumps (refreshed on ground / wall run).
    pub air_jumps: u8,
    /// Active wall-run timer.
    pub wall_run_t: f32,
    /// Outward normal of the wall currently (or recently) contacted.
    pub wall_normal: Vec3,
    /// Brief window after leaving a wall to still wall-jump.
    pub wall_coyote: f32,
    /// Diving ground-slam (CTRL in air).
    pub slam_t: f32,
}

impl Player {
    pub fn new(yaw: f32) -> Self {
        Self {
            vel: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            grounded: true,
            coyote: 0.0,
            jump_buffer: 0.0,
            slide_t: 0.0,
            dash_t: 0.0,
            dash_cd: 0.0,
            dash_dir: Vec3::NEG_Z,
            eye: EYE_H,
            step_t: 0.0,
            roll: 0.0,
            bob: 0.0,
            melee_cd: 0.0,
            air_time: 0.0,
            air_jumps: AIR_JUMPS,
            wall_run_t: 0.0,
            wall_normal: Vec3::ZERO,
            wall_coyote: 0.0,
            slam_t: 0.0,
        }
    }

    pub fn eye_pos(&self, feet: Vec3) -> Vec3 {
        feet + Vec3::Y * self.eye
    }

    pub fn look_dir(&self) -> Vec3 {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0) * Vec3::NEG_Z
    }

    /// Kill all momentum and cancel movement abilities (used when leaving a floor).
    pub fn halt(&mut self) {
        self.vel = Vec3::ZERO;
        self.dash_t = 0.0;
        self.slide_t = 0.0;
        self.slam_t = 0.0;
        self.wall_run_t = 0.0;
    }
}

#[derive(Resource, Default, Clone)]
pub struct PlayerInput {
    pub axis: Vec2,
    pub look: Vec2,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub sprint: bool,
    pub slide_pressed: bool,
    pub slide_held: bool,
    pub dash: bool,
    pub fire_pressed: bool,
    pub fire_held: bool,
    /// Right mouse — secondary / alt-fire (sniper scope when that weapon's alt is Aim).
    pub secondary_pressed: bool,
    pub secondary_held: bool,
    /// Hold R — rev chainsaw (spends a charge on contact).
    pub chainsaw_held: bool,
    /// F just pressed (shop buys / stun / glory kill).
    pub melee: bool,
    pub melee_held: bool,
    pub melee_released: bool,
    /// G held / released — tap cycles grenade, hold+release throws.
    pub throw_grenade_held: bool,
    pub throw_grenade_released: bool,
    /// Digit 1-5 → weapon family (Ultrakill-style).
    pub select: Option<usize>,
    pub scroll: i32,
}

#[derive(Resource)]
pub struct Settings {
    pub sensitivity: f32,
    pub music: f32,
    pub sfx: f32,
    pub fov: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 1.0,
            music: 0.5,
            sfx: 0.8,
            fov: 95.0,
        }
    }
}

/// Default stock and cap for extra lives.
pub const MAX_LIVES: u8 = 3;

#[derive(Resource)]
pub struct Vitals {
    pub hp: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub max_armor: f32,
    /// Extra lives: death spends one and revives unless this is already 0.
    pub lives: u8,
    pub max_lives: u8,
    pub dmg_boost: f32,
    pub speed_boost: f32,
    /// Temporary fire-rate multiplier timer.
    pub rapid_boost: f32,
    /// Temporary incoming damage reduction timer.
    pub resist_boost: f32,
    /// Temporary pickup magnet range timer.
    pub magnet_boost: f32,
    /// Temporary jump height timer.
    pub jump_boost: f32,
    /// Temporary coin multiplier timer.
    pub coin_boost: f32,
    pub invuln: f32,
}

impl Default for Vitals {
    fn default() -> Self {
        Self {
            hp: 125.0,
            max_hp: 125.0,
            armor: 25.0,
            max_armor: 125.0,
            lives: MAX_LIVES,
            max_lives: MAX_LIVES,
            dmg_boost: 0.0,
            speed_boost: 0.0,
            rapid_boost: 0.0,
            resist_boost: 0.0,
            magnet_boost: 0.0,
            jump_boost: 0.0,
            coin_boost: 0.0,
            invuln: 0.0,
        }
    }
}

impl Vitals {
    /// Add one life if under the cap. Returns whether a life was added.
    pub fn add_life(&mut self) -> bool {
        if self.lives >= self.max_lives {
            return false;
        }
        self.lives += 1;
        true
    }

    /// Spend a life and partially restore the operative. Returns false if none left.
    pub fn spend_life(&mut self) -> bool {
        if self.lives == 0 {
            return false;
        }
        self.lives -= 1;
        self.hp = (self.max_hp * 0.6).max(1.0);
        self.armor = (self.armor + 20.0).min(self.max_armor);
        self.invuln = self.invuln.max(1.5);
        true
    }
}

#[derive(Resource, Default)]
pub struct RunStats {
    pub score: u64,
    pub kills: u32,
    pub headshots: u32,
    pub time: f32,
    pub floor: u32,
    pub best_streak: u32,
    pub best_combo: u32,
    pub damage_taken: f32,
    pub executions: u32,
    pub streak: u32,
}

/// Screen-space and camera feedback state.
#[derive(Resource, Default)]
pub struct CameraFx {
    pub trauma: f32,
    pub recoil: f32,
    pub fov_kick: f32,
    pub hurt: f32,
    pub heal: f32,
    pub hitmarker: f32,
    pub hitmarker_head: bool,
    pub muzzle: f32,
    pub banner: String,
    pub banner_t: f32,
    pub zoom: bool,
    /// Brief white/amber flash on kills.
    pub kill_flash: f32,
    /// Real-time seconds of combat hitstop remaining.
    pub hitstop: f32,
    /// Temporary bloom intensity boost (0..1+).
    pub bloom_boost: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum EnemyKind {
    Grunt,
    Rusher,
    Heavy,
    Marksman,
    Bomber,
    Swarm,
    Spitter,
    Stalker,
    Berserker,
    Shield,
    Drone,
    Bruiser,
    /// Slow, high-HP mortar face — big glowing shots.
    Cannon,
    /// Aggressive jumper that closes gaps fast.
    Leaper,
    /// Ultra-tank that ground-slams at close range.
    Warden,
    /// Blinks toward the player and claws.
    Phantom,
    /// High floater that charges a divine pillar beam (Virtue-like role).
    Virt,
    /// Wall/ceiling climber that drops into melee (Mannequin-like role).
    Crawler,
    /// Rooted stationary turret that fires large parryable bolts.
    Sentry,
    /// Flying blink-shooter (Mindflayer-like role).
    Flayer,
    /// Massive arena tank — oversized health and slam pressure.
    Goliath,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 21] = [
        Self::Grunt,
        Self::Rusher,
        Self::Heavy,
        Self::Marksman,
        Self::Bomber,
        Self::Swarm,
        Self::Spitter,
        Self::Stalker,
        Self::Berserker,
        Self::Shield,
        Self::Drone,
        Self::Bruiser,
        Self::Cannon,
        Self::Leaper,
        Self::Warden,
        Self::Phantom,
        Self::Virt,
        Self::Crawler,
        Self::Sentry,
        Self::Flayer,
        Self::Goliath,
    ];

    /// Arena-tier enemies that resist instant kills and drop guaranteed saw fuel.
    pub fn is_boss(self) -> bool {
        matches!(self, Self::Warden | Self::Goliath)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HitKind {
    Bullet,
    Explosion,
    Melee,
    Slide,
    Dash,
    Finisher,
    /// Aerial ground-slam impact.
    Slam,
    /// Deflected / parried projectile returned at an enemy.
    Parry,
    /// Charge-limited chainsaw shred (oneshots fodder).
    Chainsaw,
}

#[derive(Event)]
pub struct Hit {
    pub target: Entity,
    pub damage: f32,
    pub dir: Vec3,
    pub knockback: f32,
    pub headshot: bool,
    pub point: Vec3,
    pub kind: HitKind,
}

#[derive(Event)]
pub struct PlayerHit {
    pub damage: f32,
    pub from: Vec3,
    pub knock: f32,
}

#[derive(Event)]
pub struct Explode {
    pub pos: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub by_player: bool,
    pub force: f32,
}

#[derive(Event)]
pub struct Kill {
    pub kind: EnemyKind,
    pub elite: bool,
    pub headshot: bool,
    pub via: HitKind,
    pub execution: bool,
}

#[derive(Event)]
pub struct PlaySfx {
    pub sfx: Sfx,
    pub pos: Option<Vec3>,
    pub volume: f32,
}

impl PlaySfx {
    pub fn ui(sfx: Sfx) -> Self {
        Self {
            sfx,
            pos: None,
            volume: 1.0,
        }
    }

    pub fn at(sfx: Sfx, pos: Vec3) -> Self {
        Self {
            sfx,
            pos: Some(pos),
            volume: 1.0,
        }
    }

    pub fn loud(sfx: Sfx, volume: f32) -> Self {
        Self {
            sfx,
            pos: None,
            volume,
        }
    }
}

/// True when the game is being driven by the built-in test bot.
#[derive(Resource)]
pub struct BotMode {
    pub god: bool,
}

/// In-run debug console (` key). Cursor unlocks while `open`.
#[derive(Resource, Default)]
pub struct DebugCheats {
    pub open: bool,
    pub god: bool,
}

pub fn horizontal(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// A loud event (gunshot, explosion) that wakes nearby enemies.
#[derive(Event)]
pub struct Noise {
    pub pos: Vec3,
    pub radius: f32,
}
