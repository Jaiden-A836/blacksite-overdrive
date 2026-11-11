//! Floor construction: geometry, lighting, doors, props, loot, the shop and encounters.

use bevy::ecs::system::SystemParam;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::{encounters, lighting, ExitPortal, FloorState, GenRequest, PortalRing, RunSeed};
use crate::assets::{glow, matte, GameAssets};
use crate::audio::{self, Music, Sfx, SoundBank};
use crate::core::{
    CameraFx, EnemyKind, GameCamera, LevelEntity, Phase, PlaySfx, Player, RunStats, Settings, Vitals,
    AIR_JUMPS, CELL,
};
use crate::doors::{door_runs, spawn_door};
use crate::enemy::{EnemySpawner, PlayerField};
use crate::fx::{FxPool, GoreBudget};
use crate::item_sprites::ItemSprites;
use crate::level::{self, Level, RoomKind, Theme, THEMES};
use crate::pickups::{spawn_pickup, PickupKind};
use crate::progression::{Progress, Upgrades, Wallet};
use crate::projectile::ProjectilePool;
use crate::props::{spawn_barrel, spawn_crate};
use crate::render::{retro_textured, RetroMaterial};
use crate::shop::{
    roll_stock, shop_terminal_pos, spawn_shop_terminal, ShopRerolls, ShopStock,
};
use crate::weapons::{Arsenal, GrenadeLoadout, WeaponKind};

/// Order in which weapon caches hand out new guns as floors progress.
const CACHE_WEAPONS: [WeaponKind; 14] = [
    WeaponKind::Smg,
    WeaponKind::Shotgun,
    WeaponKind::Revolver,
    WeaponKind::Rifle,
    WeaponKind::HandCannon,
    WeaponKind::Plasma,
    WeaponKind::SuperShotgun,
    WeaponKind::Flamethrower,
    WeaponKind::Nailgun,
    WeaponKind::Launcher,
    WeaponKind::Sniper,
    WeaponKind::ArcCaster,
    WeaponKind::Minigun,
    WeaponKind::Bfg,
];

#[derive(SystemParam)]
pub(super) struct GenEnv<'w, 's> {
    meshes: ResMut<'w, Assets<Mesh>>,
    retro: ResMut<'w, Assets<RetroMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    ambient: ResMut<'w, AmbientLight>,
    clear: ResMut<'w, ClearColor>,
    field: ResMut<'w, PlayerField>,
    cam_fx: ResMut<'w, CameraFx>,
    sfx: EventWriter<'w, PlaySfx>,
    arsenal: Res<'w, Arsenal>,
    nades: Res<'w, GrenadeLoadout>,
    vitals: Res<'w, Vitals>,
    up: Res<'w, Upgrades>,
    wallet: ResMut<'w, Wallet>,
    items: Res<'w, ItemSprites>,
    gore: ResMut<'w, GoreBudget>,
    fx_pool: ResMut<'w, FxPool>,
    proj_pool: ResMut<'w, ProjectilePool>,
    fog: Query<'w, 's, &'static mut DistanceFog, With<GameCamera>>,
    old: Query<'w, 's, Entity, With<LevelEntity>>,
}

#[derive(SystemParam)]
pub(super) struct MusicEnv<'w, 's> {
    bank: Option<ResMut<'w, SoundBank>>,
    sources: ResMut<'w, Assets<bevy::audio::AudioSource>>,
    settings: Res<'w, Settings>,
    playing: Query<'w, 's, (Entity, &'static Music)>,
}

fn rgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

/// Tears down the previous floor and builds the next one when a [`GenRequest`] is pending.
#[allow(clippy::too_many_arguments)]
pub(super) fn generate_floor(
    mut commands: Commands,
    mut gen: ResMut<GenRequest>,
    seed: Res<RunSeed>,
    assets: Res<GameAssets>,
    mut stats: ResMut<RunStats>,
    progress: Res<Progress>,
    mut floor_state: ResMut<FloorState>,
    mut env: GenEnv,
    mut spawner: EnemySpawner,
    mut music: MusicEnv,
    mut player: Query<(&mut Transform, &mut Player)>,
    phase: Option<ResMut<NextState<Phase>>>,
) {
    if !gen.0 {
        return;
    }
    gen.0 = false;
    for entity in &env.old {
        commands.entity(entity).despawn();
    }
    env.gore.decals.clear();
    env.fx_pool.pending_recycle = true;
    env.proj_pool.pending_recycle = true;

    stats.floor += 1;
    let floor = stats.floor;
    let difficulty = encounters::difficulty(&stats, &progress);
    let mut rng =
        StdRng::seed_from_u64(seed.seed ^ (floor as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let theme_idx = (seed.theme_offset + floor as usize - 1) % THEMES.len();
    let theme = &THEMES[theme_idx];
    let is_shop = floor_state.next_shop_floor > 0 && floor == floor_state.next_shop_floor;
    let level = if is_shop {
        // Schedule the next shop 3–5 floors out, and pay a visiting stipend.
        floor_state.next_shop_floor = floor + rng.gen_range(3..=5);
        env.wallet.coins = env.wallet.coins.saturating_add(8 + floor * 2);
        level::generate_shop(floor, theme_idx, &mut rng)
    } else {
        level::generate(floor, theme_idx, &mut rng)
    };

    let materials = &mut spawner.materials;
    spawn_geometry(&mut commands, &mut env, materials, &level, theme, &mut rng);
    lighting::spawn_level_lights(&mut commands, &level, theme);
    spawn_doors(&mut commands, &assets, materials, &level, theme);
    if !is_shop {
        spawn_props(&mut commands, &assets, materials, &level, &mut rng);
    }

    let start = level.rooms[level.start_room].center();
    let exit = level.rooms[level.exit_room].center();
    if let Ok((mut tf, mut pl)) = player.single_mut() {
        place_player(&mut tf, &mut pl, start, exit);
    }

    let total = if is_shop {
        let counter = shop_terminal_pos(&level);
        spawn_shop_terminal(&mut commands, &assets, &env.items, materials, counter);
        commands.insert_resource(ShopStock(roll_stock(
            &env.arsenal,
            &env.nades,
            &env.vitals,
            &env.up,
            &mut rng,
        )));
        commands.insert_resource(ShopRerolls::default());
        0
    } else {
        commands.insert_resource(ShopStock::default());
        commands.insert_resource(ShopRerolls::default());
        spawn_loot(&mut commands, &assets, &env.items, &level, floor, &mut rng);
        spawn_encounters(&mut spawner, &level, floor, difficulty, &mut rng)
    };

    spawn_portal(
        &mut commands,
        &assets,
        &mut spawner.materials,
        exit,
        is_shop,
    );
    *floor_state = FloorState {
        total,
        exit_open: is_shop,
        exit_pos: exit,
        ambush_done: vec![false; level.rooms.len()],
        wave2_done: vec![false; level.rooms.len()],
        is_shop,
        next_shop_floor: floor_state.next_shop_floor,
        transition_t: floor_state.transition_t,
    };

    env.field.data.clear();
    env.cam_fx.say(if is_shop {
        format!("SECTOR {floor:02} // BLACK MARKET")
    } else {
        format!("SECTOR {floor:02} // {}", theme.name)
    });
    if let Some(bank) = music.bank.as_mut() {
        audio::switch_track(
            &mut commands,
            bank,
            &mut music.sources,
            &music.settings,
            &music.playing,
            floor,
        );
    }
    env.sfx.write(PlaySfx::ui(Sfx::Switch));
    commands.insert_resource(level);
    if let Some(mut phase) = phase {
        phase.set(Phase::Playing);
    }
}

/// Walls, floor, ceiling and trim meshes, plus fog and ambient light for the theme.
fn spawn_geometry(
    commands: &mut Commands,
    env: &mut GenEnv,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    theme: &Theme,
    rng: &mut StdRng,
) {
    let mut textured = |base, style, metallic, roughness| {
        let texture = env.images.add(level::make_texture(base, style, rng));
        env.retro.add(retro_textured(texture, metallic, roughness))
    };
    let wall = textured(theme.wall, theme.wall_style, 0.08, 0.92);
    let floor = textured(theme.floor, theme.floor_style, 0.04, 0.95);
    let ceiling = textured(theme.ceil, 1, 0.2, 0.85);
    let lamp = glow(materials, rgb(theme.lamp));
    let cover = matte(materials, rgb(theme.cover));
    let blend = |i: usize| (theme.cover[i] * 0.7 + theme.trim[i] * 0.3).min(1.0);
    let platform = matte(materials, Color::srgb(blend(0), blend(1), blend(2)));
    let trim = glow(materials, rgb(theme.trim));

    for chunk in level::build_meshes(level).chunks {
        for (mesh, material) in [
            (chunk.walls, &wall),
            (chunk.floor, &floor),
            (chunk.ceiling, &ceiling),
        ] {
            if let Some(mesh) = mesh {
                commands.spawn((
                    Mesh3d(env.meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    LevelEntity,
                ));
            }
        }
        for (mesh, material) in [
            (chunk.lamps, &lamp),
            (chunk.cover, &cover),
            (chunk.platform, &platform),
            (chunk.trim, &trim),
        ] {
            if let Some(mesh) = mesh {
                commands.spawn((
                    Mesh3d(env.meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    LevelEntity,
                ));
            }
        }
    }

    let fog = rgb(theme.fog);
    env.clear.0 = fog;
    env.ambient.color = rgb(theme.ambient);
    // High ambient floor: arenas should never collapse to pitch black.
    env.ambient.brightness = 1_050.0;
    if let Ok(mut camera_fog) = env.fog.single_mut() {
        camera_fog.color = fog;
        camera_fog.falloff = FogFalloff::Linear {
            start: 48.0,
            end: theme.fog_end,
        };
    }
}

/// Smashable doors: corridor seals and secret entrances.
fn spawn_doors(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    theme: &Theme,
) {
    let body = matte(materials, Color::srgb(0.12, 0.13, 0.14));
    let trim = glow(
        materials,
        Color::srgb(
            theme.trim[0] * 0.85,
            theme.trim[1] * 0.75,
            theme.trim[2] * 0.55,
        ),
    );
    for (cells, secret) in door_runs(level) {
        spawn_door(
            commands,
            assets,
            body.clone(),
            trim.clone(),
            &cells,
            secret,
            level,
        );
    }
}

fn spawn_props(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    rng: &mut StdRng,
) {
    let crate_mat = matte(materials, Color::srgb(0.45, 0.32, 0.18));
    let barrel_mat = matte(materials, Color::srgb(0.7, 0.12, 0.1));
    for (i, room) in level.rooms.iter().enumerate() {
        if i == level.start_room {
            continue;
        }
        let (crates, barrels) = match room.kind {
            RoomKind::Storage => (rng.gen_range(6..10), rng.gen_range(1..4)),
            RoomKind::Arena => (rng.gen_range(2..5), rng.gen_range(2..5)),
            RoomKind::Secret | RoomKind::Start | RoomKind::Cache | RoomKind::Shop => continue,
            RoomKind::Combat | RoomKind::Elite | RoomKind::Exit => {
                (rng.gen_range(0..4), rng.gen_range(0..3))
            }
        };
        for _ in 0..crates {
            if let Some(p) = level.random_floor_in(room, rng, 1) {
                let size = rng.gen_range(0.8..1.3);
                spawn_crate(commands, assets, crate_mat.clone(), p, size);
            }
        }
        for _ in 0..barrels {
            if let Some(p) = level.random_floor_in(room, rng, 1) {
                spawn_barrel(commands, assets, barrel_mat.clone(), p);
            }
        }
    }
}

/// Drop the player at the start facing the exit, with all momentum cleared
/// so a dash through the portal does not carry into the next floor.
fn place_player(tf: &mut Transform, pl: &mut Player, start: Vec3, exit: Vec3) {
    tf.translation = start;
    pl.halt();
    pl.dash_cd = 0.0;
    pl.wall_coyote = 0.0;
    pl.air_time = 0.0;
    pl.coyote = 0.0;
    pl.jump_buffer = 0.0;
    pl.grounded = true;
    pl.air_jumps = AIR_JUMPS;
    let to_exit = exit - start;
    pl.yaw = (-to_exit.x).atan2(-to_exit.z);
    pl.pitch = 0.0;
}

/// Weapon caches and secret-room rewards.
fn spawn_loot(
    commands: &mut Commands,
    assets: &GameAssets,
    items: &ItemSprites,
    level: &Level,
    floor: u32,
    rng: &mut StdRng,
) {
    let mut put = |kind, at| spawn_pickup(commands, assets, items, kind, at);
    let start = level.rooms[level.start_room].center();
    let mut caches: Vec<Vec3> = level
        .rooms
        .iter()
        .filter(|r| r.kind == RoomKind::Cache)
        .map(|r| r.center())
        .collect();
    if floor == 1 {
        // Guarantee a starter gun in the first room outside the airlock.
        let first = level.rooms.iter().enumerate().find(|(i, r)| {
            *i != level.start_room
                && !matches!(r.kind, RoomKind::Secret | RoomKind::Shop | RoomKind::Exit)
        });
        if let Some((_, room)) = first {
            caches.insert(0, room.center());
        }
    }
    let weapons = CACHE_WEAPONS
        .iter()
        .cycle()
        .skip((floor as usize - 1) % CACHE_WEAPONS.len());
    for (spot, &weapon) in caches.iter().zip(weapons) {
        let at = if spot.distance(start) < 3.0 {
            *spot + Vec3::X * CELL * 2.0
        } else {
            *spot
        };
        put(PickupKind::Weapon(weapon), at);
        put(PickupKind::Ammo, at + Vec3::X * 1.5);
        put(PickupKind::Health, at - Vec3::X * 1.5);
        put(PickupKind::Grenade, at + Vec3::Z * 1.4);
    }

    for room in level.rooms.iter().filter(|r| r.kind == RoomKind::Secret) {
        let Some(at) = level.random_floor_in(room, rng, 0) else {
            continue;
        };
        // Secrets: uncommon extra life, otherwise boosts / guns / grenades.
        let bonus = if rng.gen_bool(0.14) {
            PickupKind::Life
        } else {
            match rng.gen_range(0..8) {
                0 => PickupKind::DamageBoost,
                1 => PickupKind::SpeedBoost,
                2 => PickupKind::RapidBoost,
                3 => PickupKind::ResistBoost,
                4 => PickupKind::Weapon(WeaponKind::SuperShotgun),
                5 => PickupKind::Weapon(WeaponKind::Revolver),
                6 => PickupKind::Grenade,
                _ => PickupKind::Weapon(WeaponKind::Plasma),
            }
        };
        put(PickupKind::Armor, at);
        put(PickupKind::Ammo, at + Vec3::X * 1.2);
        put(PickupKind::Health, at - Vec3::X * 1.2);
        put(bonus, at + Vec3::Z * 1.3);
    }
}

/// Populate rooms with sleeping squads plus a few awake wanderers. Returns the enemy count.
fn spawn_encounters(
    spawner: &mut EnemySpawner,
    level: &Level,
    floor: u32,
    difficulty: f32,
    rng: &mut StdRng,
) -> u32 {
    let mut total = 0;
    let base_budget = 2.7 + difficulty * 0.95;
    for (i, room) in level.rooms.iter().enumerate() {
        let budget = match room.kind {
            RoomKind::Start | RoomKind::Cache | RoomKind::Secret | RoomKind::Shop => continue,
            RoomKind::Arena => base_budget * 1.15,
            RoomKind::Exit => base_budget * 0.85,
            RoomKind::Storage => base_budget * 0.55,
            RoomKind::Elite | RoomKind::Combat => base_budget * (0.65 + room.area() as f32 / 95.0),
        };
        let squad = encounters::compose_encounter(rng, difficulty, budget.min(20.0), room.kind);
        for (kind, elite) in squad {
            // Ranged and flying units may hug the walls; melee units need room to path.
            let ranged = matches!(
                kind,
                EnemyKind::Marksman
                    | EnemyKind::Drone
                    | EnemyKind::Sentry
                    | EnemyKind::Virt
                    | EnemyKind::Flayer
            );
            if let Some(pos) = level.random_floor_in(room, rng, if ranged { 0 } else { 1 }) {
                spawner.spawn(kind, elite, pos, i, difficulty, false);
                total += 1;
            }
        }
    }
    // A few rushers already awake in the corridors keep the pace up.
    for _ in 0..floor.min(4) {
        let room = &level.rooms[rng.gen_range(0..level.rooms.len())];
        if matches!(
            room.kind,
            RoomKind::Start | RoomKind::Secret | RoomKind::Shop | RoomKind::Cache
        ) {
            continue;
        }
        if let Some(pos) = level.random_floor_in(room, rng, 1) {
            spawner.spawn(EnemyKind::Rusher, false, pos, 0, difficulty, true);
            total += 1;
        }
    }
    total
}

fn spawn_portal(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
    open: bool,
) {
    let color = if open {
        Color::srgb(0.2, 1.0, 0.4)
    } else {
        Color::srgb(1.0, 0.15, 0.1)
    };
    let material = glow(materials, color);
    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            ExitPortal,
            LevelEntity,
        ))
        .with_children(|p| {
            for i in 0..3 {
                let width = 2.6 - i as f32 * 0.4;
                p.spawn((
                    Mesh3d(assets.cylinder.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz(0.0, 0.1 + i as f32, 0.0)
                        .with_scale(Vec3::new(width, 0.08, width)),
                    PortalRing,
                ));
            }
            p.spawn((
                PointLight {
                    color,
                    intensity: 400_000.0,
                    range: 12.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.5, 0.0),
            ));
        });
}
