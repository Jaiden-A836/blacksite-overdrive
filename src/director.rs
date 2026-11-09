//! Run lifecycle and the "director": builds each floor, spawns encounters, handles the exit portal.

use bevy::ecs::system::SystemParam;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::assets::{glow, matte, GameAssets};
use crate::audio::{self, Music, Sfx, SoundBank};
use crate::core::{
    AppState, CameraFx, EnemyKind, GameCamera, LevelEntity, Phase, PlaySfx, Player, RunEntity,
    RunStats, Settings, Sim, Vitals, CELL,
};
use crate::doors::spawn_door;
use crate::enemy::{spawn_enemy, Enemy, PlayerField};
use crate::fx::GoreBudget;
use crate::level::{self, cell_center, Level, RoomKind, THEMES};
use crate::pickups::{spawn_pickup, PickupKind};
use crate::progression::{Combo, Progress, Upgrades, Wallet};
use crate::props::{spawn_barrel, spawn_crate};
use crate::shop::{self, roll_stock, spawn_shop_good, spawn_shopkeeper};
use crate::weapons::{Arsenal, WeaponKind};

/// Set to request a fresh floor to be generated next frame.
#[derive(Resource, Default)]
pub struct GenRequest(pub bool);

#[derive(Resource)]
pub struct RunSeed {
    pub seed: u64,
    pub theme_offset: usize,
}

#[derive(Resource, Default)]
pub struct FloorState {
    pub total: u32,
    pub exit_open: bool,
    pub exit_pos: Vec3,
    pub ambush_done: Vec<bool>,
    /// Second reinforcement wave fired after first ambush is cleared.
    pub wave2_done: Vec<bool>,
    pub arena_alive: Vec<u32>,
    pub timer: f32,
    pub transition_t: f32,
    pub is_shop: bool,
    /// Next floor index that becomes a shop (re-rolled after each visit).
    pub next_shop_floor: u32,
}

#[derive(Component)]
pub struct ExitPortal;

#[derive(Component)]
struct PortalRing;

#[allow(clippy::too_many_arguments)]
fn reset_run(
    mut commands: Commands,
    mut vitals: ResMut<Vitals>,
    mut stats: ResMut<RunStats>,
    mut progress: ResMut<Progress>,
    mut upgrades: ResMut<Upgrades>,
    mut arsenal: ResMut<Arsenal>,
    mut combo: ResMut<Combo>,
    mut wallet: ResMut<Wallet>,
    mut cam_fx: ResMut<CameraFx>,
    mut gen: ResMut<GenRequest>,
    mut floor: ResMut<FloorState>,
) {
    *vitals = Vitals::default();
    *stats = RunStats::default();
    *progress = Progress::default();
    *upgrades = Upgrades::default();
    *arsenal = Arsenal::default();
    *combo = Combo::default();
    *wallet = Wallet { coins: 15 };
    *cam_fx = CameraFx::default();
    let mut rng = rand::thread_rng();
    *floor = FloorState {
        next_shop_floor: rng.gen_range(3..=4),
        ..default()
    };
    commands.insert_resource(RunSeed {
        seed: rng.gen(),
        theme_offset: rng.gen_range(0..THEMES.len()),
    });
    commands.spawn((
        Transform::default(),
        Visibility::default(),
        Player::new(0.0),
        RunEntity,
    ));
    gen.0 = true;
}

fn cleanup_run(
    mut commands: Commands,
    run: Query<Entity, With<RunEntity>>,
    level_entities: Query<Entity, With<LevelEntity>>,
) {
    for e in &run {
        commands.entity(e).despawn();
    }
    for e in &level_entities {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<Level>();
}

fn to_restart(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::Run);
}

fn hp_scale(diff: f32) -> f32 {
    1.0 + 0.035 * diff
}

fn dmg_scale(diff: f32) -> f32 {
    (1.0 + 0.02 * diff).min(1.9)
}

pub fn difficulty(stats: &RunStats, progress: &Progress) -> f32 {
    stats.floor.saturating_sub(1) as f32 * 0.65
        + (progress.level.saturating_sub(1)) as f32 * 0.18
        + stats.time / 150.0 * 0.35
        + stats.kills as f32 / 100.0
}

fn enemy_cost(k: EnemyKind) -> f32 {
    match k {
        EnemyKind::Swarm => 0.55,
        EnemyKind::Grunt | EnemyKind::Rusher | EnemyKind::Leaper => 1.0,
        EnemyKind::Bomber | EnemyKind::Stalker | EnemyKind::Phantom => 1.35,
        EnemyKind::Spitter | EnemyKind::Drone => 1.5,
        EnemyKind::Marksman | EnemyKind::Berserker => 2.0,
        EnemyKind::Shield | EnemyKind::Cannon => 2.9,
        EnemyKind::Bruiser => 3.2,
        EnemyKind::Heavy | EnemyKind::Warden => 4.2,
    }
}

/// Pick enemy kinds for a room encounter. Returns (kind, elite) entries.
fn compose_encounter(
    rng: &mut impl Rng,
    diff: f32,
    budget: f32,
    kind: RoomKind,
) -> Vec<(EnemyKind, bool)> {
    let mut out = Vec::new();
    let elite_chance = ((diff - 3.5) * 0.035).clamp(0.0, 0.25);
    let mut pool = vec![EnemyKind::Grunt, EnemyKind::Grunt, EnemyKind::Swarm];
    if diff >= 0.3 {
        pool.push(EnemyKind::Rusher);
        pool.push(EnemyKind::Leaper);
    }
    if diff >= 0.8 {
        pool.push(EnemyKind::Swarm);
        pool.push(EnemyKind::Stalker);
        pool.push(EnemyKind::Phantom);
    }
    if diff >= 1.2 {
        pool.push(EnemyKind::Bomber);
        pool.push(EnemyKind::Spitter);
    }
    if diff >= 1.8 {
        pool.push(EnemyKind::Drone);
        pool.push(EnemyKind::Marksman);
        pool.push(EnemyKind::Cannon);
    }
    if diff >= 2.4 {
        pool.push(EnemyKind::Berserker);
        pool.push(EnemyKind::Shield);
    }
    if diff >= 3.0 {
        pool.push(EnemyKind::Bruiser);
        pool.push(EnemyKind::Heavy);
        pool.push(EnemyKind::Warden);
    }
    let mut left = budget;
    // Scripted openers that force movement / priority targeting.
    match rng.gen_range(0..10) {
        0 if diff >= 3.0 => {
            out.push((EnemyKind::Heavy, false));
            out.push((EnemyKind::Swarm, false));
            out.push((EnemyKind::Swarm, false));
            left -= 5.1;
        }
        1 if diff >= 2.0 => {
            out.push((EnemyKind::Marksman, false));
            out.push((EnemyKind::Rusher, false));
            out.push((EnemyKind::Rusher, false));
            left -= 4.0;
        }
        2 if diff >= 0.3 => {
            for _ in 0..5 {
                out.push((EnemyKind::Swarm, false));
                left -= 0.55;
            }
            out.push((EnemyKind::Leaper, false));
            left -= 1.0;
        }
        3 if diff >= 1.8 => {
            out.push((EnemyKind::Shield, false));
            out.push((EnemyKind::Grunt, false));
            out.push((EnemyKind::Bomber, false));
            left -= 5.15;
        }
        4 if diff >= 2.4 => {
            out.push((EnemyKind::Berserker, false));
            out.push((EnemyKind::Drone, false));
            left -= 3.5;
        }
        5 if diff >= 1.8 => {
            out.push((EnemyKind::Cannon, false));
            out.push((EnemyKind::Swarm, false));
            left -= 3.45;
        }
        6 if diff >= 3.0 => {
            out.push((EnemyKind::Warden, false));
            out.push((EnemyKind::Leaper, false));
            left -= 5.2;
        }
        7 => {
            out.push((EnemyKind::Rusher, false));
            out.push((EnemyKind::Rusher, false));
            out.push((EnemyKind::Grunt, false));
            left -= 3.0;
        }
        8 if diff >= 1.2 => {
            out.push((EnemyKind::Spitter, false));
            out.push((EnemyKind::Leaper, false));
            out.push((EnemyKind::Swarm, false));
            left -= 3.05;
        }
        _ => {}
    }
    while left > 0.4 && out.len() < 24 {
        let k = pool[rng.gen_range(0..pool.len())];
        let c = enemy_cost(k);
        if c > left + 1.0 {
            continue;
        }
        left -= c;
        out.push((k, false));
    }
    for entry in out.iter_mut() {
        if entry.0 != EnemyKind::Bomber && rng.gen::<f32>() < elite_chance {
            entry.1 = true;
        }
    }
    if kind == RoomKind::Elite {
        let k = if diff >= 3.0 && rng.gen_bool(0.45) {
            EnemyKind::Warden
        } else if diff >= 3.0 {
            EnemyKind::Heavy
        } else if diff >= 2.4 {
            EnemyKind::Bruiser
        } else {
            EnemyKind::Berserker
        };
        out.push((k, true));
        out.push((EnemyKind::Leaper, true));
        if diff >= 1.8 {
            out.push((EnemyKind::Cannon, true));
        }
    }
    out
}

#[derive(SystemParam)]
struct GenEnv<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    ambient: ResMut<'w, AmbientLight>,
    clear: ResMut<'w, ClearColor>,
    field: ResMut<'w, PlayerField>,
    cam_fx: ResMut<'w, CameraFx>,
    settings: Res<'w, Settings>,
    sfx: EventWriter<'w, PlaySfx>,
    arsenal: Res<'w, Arsenal>,
    up: Res<'w, Upgrades>,
    wallet: ResMut<'w, Wallet>,
}

#[allow(clippy::too_many_arguments)]
fn generate_floor(
    mut commands: Commands,
    mut gen: ResMut<GenRequest>,
    seed: Res<RunSeed>,
    assets: Res<GameAssets>,
    mut stats: ResMut<RunStats>,
    progress: Res<Progress>,
    mut floor_state: ResMut<FloorState>,
    mut gore: ResMut<GoreBudget>,
    mut env: GenEnv,
    mut camera: Query<&mut DistanceFog, With<GameCamera>>,
    mut player: Query<(&mut Transform, &mut Player)>,
    old: Query<Entity, With<LevelEntity>>,
    mut phase: Option<ResMut<NextState<Phase>>>,
    music: Query<(Entity, &Music)>,
    bank: Option<Res<SoundBank>>,
) {
    if !gen.0 {
        return;
    }
    gen.0 = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    gore.decals.clear();
    stats.floor += 1;
    let floor = stats.floor;
    stats.floor_kills = 0;
    let diff = difficulty(&stats, &progress);
    let mut rng =
        StdRng::seed_from_u64(seed.seed ^ (floor as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let theme_idx = (seed.theme_offset + floor as usize - 1) % THEMES.len();
    let theme = &THEMES[theme_idx];
    let is_shop = floor_state.next_shop_floor > 0 && floor == floor_state.next_shop_floor;
    floor_state.is_shop = is_shop;
    let level = if is_shop {
        // Schedule the next shop 3–5 floors out with a little jitter.
        floor_state.next_shop_floor = floor + rng.gen_range(3..=5);
        env.wallet.coins = env.wallet.coins.saturating_add(20 + floor * 3);
        level::generate_shop(floor, theme_idx, &mut rng)
    } else {
        level::generate(floor, theme_idx, &mut rng)
    };

    // Environment meshes.
    let built = level::build_meshes(&level);
    let wall_tex = env
        .images
        .add(level::make_texture(theme.wall, theme.wall_style, &mut rng));
    let floor_tex = env.images.add(level::make_texture(
        theme.floor,
        theme.floor_style,
        &mut rng,
    ));
    let ceil_tex = env.images.add(level::make_texture(theme.ceil, 1, &mut rng));
    let textured = |tex: Handle<Image>| StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        perceptual_roughness: 1.0,
        reflectance: 0.04,
        ..default()
    };
    let lamp_color = Color::srgb(theme.lamp[0], theme.lamp[1], theme.lamp[2]);
    let lamp_mat = glow(&mut env.materials, lamp_color);
    for (mesh, mat) in [
        (built.walls, textured(wall_tex)),
        (built.floor, textured(floor_tex)),
        (built.ceiling, textured(ceil_tex)),
    ] {
        commands.spawn((
            Mesh3d(env.meshes.add(mesh)),
            MeshMaterial3d(env.materials.add(mat)),
            Transform::default(),
            LevelEntity,
        ));
    }
    commands.spawn((
        Mesh3d(env.meshes.add(built.lamps)),
        MeshMaterial3d(lamp_mat),
        Transform::default(),
        LevelEntity,
    ));

    let fog = Color::srgb(theme.fog[0], theme.fog[1], theme.fog[2]);
    env.clear.0 = fog;
    env.ambient.color = Color::srgb(theme.ambient[0], theme.ambient[1], theme.ambient[2]);
    env.ambient.brightness = 220.0;
    if let Ok(mut f) = camera.single_mut() {
        f.color = fog;
        f.falloff = FogFalloff::Linear {
            start: 22.0,
            end: theme.fog_end,
        };
    }

    // Cover crates and raised parkour platforms.
    let cover_mat = matte(
        &mut env.materials,
        Color::srgb(theme.cover[0], theme.cover[1], theme.cover[2]),
    );
    let platform_mat = matte(
        &mut env.materials,
        Color::srgb(
            (theme.cover[0] * 0.7 + theme.trim[0] * 0.3).min(1.0),
            (theme.cover[1] * 0.7 + theme.trim[1] * 0.3).min(1.0),
            (theme.cover[2] * 0.7 + theme.trim[2] * 0.3).min(1.0),
        ),
    );
    let trim_mat = glow(
        &mut env.materials,
        Color::srgb(theme.trim[0], theme.trim[1], theme.trim[2]),
    );
    for z in 0..level.h {
        for x in 0..level.w {
            let tile = level.tile(x, z);
            if tile == level::Tile::Cover {
                let c = cell_center(x, z);
                commands
                    .spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(cover_mat.clone()),
                        Transform::from_xyz(c.x, crate::core::COVER_H * 0.5, c.z)
                            .with_scale(Vec3::new(CELL - 0.4, crate::core::COVER_H, CELL - 0.4)),
                        LevelEntity,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(trim_mat.clone()),
                            Transform::from_xyz(0.0, 0.5, 0.0)
                                .with_scale(Vec3::new(1.02, 0.06, 1.02)),
                        ));
                    });
            } else if tile == level::Tile::Platform {
                let c = cell_center(x, z);
                let h = crate::core::PLATFORM_H;
                commands
                    .spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(platform_mat.clone()),
                        Transform::from_xyz(c.x, h * 0.5, c.z).with_scale(Vec3::new(
                            CELL - 0.15,
                            h,
                            CELL - 0.15,
                        )),
                        LevelEntity,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.cube.clone()),
                            MeshMaterial3d(trim_mat.clone()),
                            Transform::from_xyz(0.0, 0.48, 0.0)
                                .with_scale(Vec3::new(1.04, 0.05, 1.04)),
                        ));
                    });
            }
        }
    }

    // Lighting: bright room fills + ceiling lamps + wall sconces for readability.
    let light_color = Color::srgb(theme.light[0], theme.light[1], theme.light[2]);
    let lamp_glow = Color::srgb(theme.lamp[0], theme.lamp[1], theme.lamp[2]);
    for room in &level.rooms {
        if room.kind == RoomKind::Secret {
            continue;
        }
        let spots = if room.area() > 160 {
            5
        } else if room.area() > 90 {
            3
        } else {
            2
        };
        for i in 0..spots {
            let t = i as f32 / spots.max(1) as f32;
            let offset = Vec3::new(
                (t - 0.5) * (room.x1 - room.x0) as f32 * CELL * 0.45,
                0.0,
                ((i % 2) as f32 - 0.5) * (room.z1 - room.z0) as f32 * CELL * 0.35,
            );
            commands.spawn((
                PointLight {
                    color: light_color,
                    intensity: 1_450_000.0,
                    range: 30.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(room.center() + offset + Vec3::Y * 4.2),
                LevelEntity,
            ));
        }
    }
    // Real PointLights under ceiling lamp panels + hanging fixture meshes.
    let fixture_mat = matte(&mut env.materials, Color::srgb(0.18, 0.18, 0.2));
    let fixture_glow = glow(&mut env.materials, lamp_glow);
    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) == level::Tile::Wall {
                continue;
            }
            if (x * 7 + z * 13) % 3 != 0 {
                continue;
            }
            let c = cell_center(x, z);
            commands.spawn((
                PointLight {
                    color: lamp_glow,
                    intensity: 780_000.0,
                    range: 16.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_translation(c + Vec3::Y * 6.4),
                LevelEntity,
            ));
            // Hanging cage / panel fixture.
            commands
                .spawn((
                    Mesh3d(assets.cube.clone()),
                    MeshMaterial3d(fixture_mat.clone()),
                    Transform::from_translation(c + Vec3::Y * 6.9)
                        .with_scale(Vec3::new(0.9, 0.12, 0.9)),
                    LevelEntity,
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(fixture_glow.clone()),
                        Transform::from_xyz(0.0, -0.7, 0.0).with_scale(Vec3::new(0.7, 0.35, 0.7)),
                    ));
                });
        }
    }
    // Wall sconces on long walls for corridor/arena fill.
    let sconce_body = matte(&mut env.materials, Color::srgb(0.22, 0.2, 0.18));
    for z in 1..level.h - 1 {
        for x in 1..level.w - 1 {
            if level.tile(x, z) == level::Tile::Wall {
                continue;
            }
            if (x + z * 3) % 7 != 0 {
                continue;
            }
            for (dx, dz, nx, nz) in [
                (-1, 0, 1.0_f32, 0.0),
                (1, 0, -1.0, 0.0),
                (0, -1, 0.0, 1.0),
                (0, 1, 0.0, -1.0),
            ] {
                if level.tile(x + dx, z + dz) != level::Tile::Wall {
                    continue;
                }
                let c = cell_center(x, z) + Vec3::new(nx * 1.25, 2.4, nz * 1.25);
                commands.spawn((
                    PointLight {
                        color: lamp_glow,
                        intensity: 420_000.0,
                        range: 11.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(c),
                    LevelEntity,
                ));
                commands
                    .spawn((
                        Mesh3d(assets.cube.clone()),
                        MeshMaterial3d(sconce_body.clone()),
                        Transform::from_translation(c).with_scale(Vec3::new(0.28, 0.35, 0.18)),
                        LevelEntity,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(assets.sphere.clone()),
                            MeshMaterial3d(fixture_glow.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.35).with_scale(Vec3::splat(0.45)),
                        ));
                    });
                break;
            }
        }
    }

    // Smashable doors (corridor seals + secret entrances).
    let door_mat = matte(&mut env.materials, Color::srgb(0.18, 0.16, 0.14));
    let door_trim = glow(
        &mut env.materials,
        Color::srgb(
            theme.trim[0] * 0.7,
            theme.trim[1] * 0.7,
            theme.trim[2] * 0.7,
        ),
    );
    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) != level::Tile::Door {
                continue;
            }
            let secret = level.secret_doors.contains(&(x, z));
            spawn_door(
                &mut commands,
                &assets,
                door_mat.clone(),
                door_trim.clone(),
                (x, z),
                secret,
                &level,
            );
        }
    }

    // Props.
    let crate_mat = matte(&mut env.materials, Color::srgb(0.45, 0.32, 0.18));
    let barrel_mat = matte(&mut env.materials, Color::srgb(0.7, 0.12, 0.1));
    for (i, room) in level.rooms.iter().enumerate() {
        if i == level.start_room {
            continue;
        }
        let (crates, barrels) = match room.kind {
            RoomKind::Storage => (rng.gen_range(6..10), rng.gen_range(1..4)),
            RoomKind::Arena => (rng.gen_range(2..5), rng.gen_range(2..5)),
            RoomKind::Secret | RoomKind::Start | RoomKind::Cache | RoomKind::Shop => continue,
            _ => (rng.gen_range(0..4), rng.gen_range(0..3)),
        };
        for _ in 0..crates {
            if let Some(p) = level.random_floor_in(room, &mut rng, 1) {
                let size = rng.gen_range(0.8..1.3);
                spawn_crate(&mut commands, &assets, crate_mat.clone(), p, size);
            }
        }
        for _ in 0..barrels {
            if let Some(p) = level.random_floor_in(room, &mut rng, 1) {
                spawn_barrel(&mut commands, &assets, barrel_mat.clone(), p);
            }
        }
    }

    // Player placement.
    let start = level.rooms[level.start_room].center();
    if let Ok((mut tf, mut pl)) = player.single_mut() {
        tf.translation = start;
        pl.vel = Vec3::ZERO;
        pl.grounded = true;
        pl.yaw = std::f32::consts::PI * 0.0;
        // Face the exit room's direction.
        let exit = level.rooms[level.exit_room].center();
        let d = exit - start;
        pl.yaw = (-d.x).atan2(-d.z);
        pl.pitch = 0.0;
    }

    // Weapon caches / secrets — combat floors only.
    if !is_shop {
        let mut cache_spots = Vec::new();
        for room in &level.rooms {
            if room.kind == RoomKind::Cache {
                cache_spots.push(room.center());
            }
        }
        // Floor 1: place a single starter SMG pickup well clear of the spawn pad.
        if floor == 1 {
            let start_room = &level.rooms[level.start_room];
            let offset = Vec3::new(0.0, 0.0, CELL * 2.5);
            cache_spots.insert(0, start_room.center() + offset);
        }
        let order = [
            WeaponKind::Smg,
            WeaponKind::Shotgun,
            WeaponKind::Revolver,
            WeaponKind::Rifle,
            WeaponKind::HandCannon,
            WeaponKind::Plasma,
            WeaponKind::SuperShotgun,
            WeaponKind::Flamethrower,
            WeaponKind::Launcher,
            WeaponKind::Sniper,
            WeaponKind::Minigun,
            WeaponKind::Bfg,
        ];
        let mut weapon_iter = order
            .iter()
            .cycle()
            .skip((floor as usize - 1) % order.len());
        for spot in &cache_spots {
            let kind = *weapon_iter.next().unwrap_or(&WeaponKind::Shotgun);
            let at = if spot.distance(start) < 3.0 {
                *spot + Vec3::new(CELL * 2.0, 0.0, 0.0)
            } else {
                *spot
            };
            spawn_pickup(&mut commands, &assets, PickupKind::Weapon(kind), at);
            spawn_pickup(
                &mut commands,
                &assets,
                PickupKind::Ammo,
                at + Vec3::new(1.5, 0.0, 0.0),
            );
            spawn_pickup(
                &mut commands,
                &assets,
                PickupKind::Health,
                at + Vec3::new(-1.5, 0.0, 0.0),
            );
        }

        for room in &level.rooms {
            if room.kind != RoomKind::Secret {
                continue;
            }
            let Some(at) = level.random_floor_in(room, &mut rng, 0) else {
                continue;
            };
            spawn_pickup(&mut commands, &assets, PickupKind::Armor, at);
            spawn_pickup(
                &mut commands,
                &assets,
                PickupKind::Ammo,
                at + Vec3::new(1.2, 0.0, 0.0),
            );
            spawn_pickup(
                &mut commands,
                &assets,
                PickupKind::Health,
                at + Vec3::new(-1.2, 0.0, 0.0),
            );
            let bonus = match rng.gen_range(0..5) {
                0 => PickupKind::DamageBoost,
                1 => PickupKind::SpeedBoost,
                2 => PickupKind::Weapon(WeaponKind::SuperShotgun),
                3 => PickupKind::Weapon(WeaponKind::Revolver),
                _ => PickupKind::Weapon(WeaponKind::Plasma),
            };
            spawn_pickup(&mut commands, &assets, bonus, at + Vec3::new(0.0, 0.0, 1.3));
        }
    }

    // Shop stock / shopkeeper (safe floor).
    if is_shop {
        let (keeper_pos, pedestals) = shop::shop_counter_cells(&level);
        spawn_shopkeeper(&mut commands, &assets, &mut env.materials, keeper_pos);
        let stock = roll_stock(&env.arsenal, &env.up, &mut rng);
        for (i, (offer, cost)) in stock.into_iter().enumerate() {
            let pos = pedestals.get(i).copied().unwrap_or(keeper_pos);
            spawn_shop_good(&mut commands, &assets, offer, cost, pos);
        }
    }

    // Encounters (skipped on shop floors).
    let mut total = 0;
    let base_budget = 3.2 + diff * 1.15;
    floor_state.ambush_done = vec![false; level.rooms.len()];
    floor_state.wave2_done = vec![false; level.rooms.len()];
    floor_state.arena_alive = vec![0; level.rooms.len()];
    if !is_shop {
        for (i, room) in level.rooms.iter().enumerate() {
            let budget = match room.kind {
                RoomKind::Start | RoomKind::Cache | RoomKind::Secret | RoomKind::Shop => continue,
                RoomKind::Arena => base_budget * 1.2,
                RoomKind::Exit => base_budget * 0.9,
                RoomKind::Storage => base_budget * 0.6,
                RoomKind::Elite | RoomKind::Combat => {
                    base_budget * (0.7 + room.area() as f32 / 120.0)
                }
            };
            let squad = compose_encounter(&mut rng, diff, budget.min(26.0), room.kind);
            for (kind, elite) in squad {
                let margin = if matches!(kind, EnemyKind::Marksman | EnemyKind::Drone) {
                    0
                } else {
                    1
                };
                let Some(p) = level.random_floor_in(room, &mut rng, margin) else {
                    continue;
                };
                spawn_enemy(
                    &mut commands,
                    &assets,
                    &mut env.materials,
                    kind,
                    elite,
                    p,
                    i,
                    hp_scale(diff),
                    dmg_scale(diff),
                    false,
                );
                total += 1;
                if room.kind == RoomKind::Arena {
                    floor_state.arena_alive[i] += 1;
                }
            }
        }
        // A few wanderers already awake in the corridors keep the pace up on later floors.
        for _ in 0..(floor.min(6)) {
            let room = &level.rooms[rng.gen_range(1..level.rooms.len())];
            if matches!(room.kind, RoomKind::Secret | RoomKind::Shop) {
                continue;
            }
            if let Some(p) = level.random_floor_in(room, &mut rng, 1) {
                spawn_enemy(
                    &mut commands,
                    &assets,
                    &mut env.materials,
                    EnemyKind::Rusher,
                    false,
                    p,
                    0,
                    hp_scale(diff),
                    dmg_scale(diff),
                    true,
                );
                total += 1;
            }
        }
    }
    floor_state.total = total;
    stats.floor_total = total;

    // Exit portal.
    let exit = level.rooms[level.exit_room].center();
    floor_state.exit_pos = exit;
    floor_state.exit_open = is_shop;
    floor_state.timer = 0.0;
    let portal_col = if is_shop {
        Color::srgb(0.2, 1.0, 0.4)
    } else {
        Color::srgb(1.0, 0.15, 0.1)
    };
    let portal_mat = glow(&mut env.materials, portal_col);
    commands
        .spawn((
            Transform::from_translation(exit),
            Visibility::default(),
            ExitPortal,
            LevelEntity,
        ))
        .with_children(|p| {
            for i in 0..3 {
                p.spawn((
                    Mesh3d(assets.cylinder.clone()),
                    MeshMaterial3d(portal_mat.clone()),
                    Transform::from_xyz(0.0, 0.1 + i as f32 * 1.0, 0.0).with_scale(Vec3::new(
                        2.6 - i as f32 * 0.4,
                        0.08,
                        2.6 - i as f32 * 0.4,
                    )),
                    PortalRing,
                ));
            }
            p.spawn((
                PointLight {
                    color: portal_col,
                    intensity: 1_500_000.0,
                    range: 18.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.5, 0.0),
            ));
        });

    env.field.data.clear();
    env.cam_fx.say(if is_shop {
        format!("SECTOR {floor:02} // BLACK MARKET")
    } else {
        format!("SECTOR {floor:02} // {}", theme.name)
    });
    if let Some(bank) = bank {
        audio::switch_track(&mut commands, &bank, &env.settings, &music, floor);
    }
    env.sfx.write(PlaySfx::ui(Sfx::Switch));
    commands.insert_resource(level);
    if let Some(phase) = phase.as_mut() {
        phase.set(Phase::Playing);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_arena_wave(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    level: &Level,
    room: &level::Room,
    room_idx: usize,
    floor: &mut FloorState,
    rng: &mut impl Rng,
    diff: f32,
    budget: f32,
    player_pos: Vec3,
    burst_mat: &Handle<StandardMaterial>,
) {
    let squad = compose_encounter(rng, diff, budget, RoomKind::Arena);
    for (kind, elite) in squad {
        let Some(p) = level.random_floor_in(room, rng, 1) else {
            continue;
        };
        if p.distance(player_pos) < 7.5 {
            continue;
        }
        spawn_enemy(
            commands,
            assets,
            materials,
            kind,
            elite,
            p,
            room_idx,
            hp_scale(diff),
            dmg_scale(diff),
            true,
        );
        floor.total += 1;
        floor.arena_alive[room_idx] += 1;
        crate::fx::flash_light(
            commands,
            p + Vec3::Y,
            Color::srgb(0.4, 0.8, 1.0),
            2_000_000.0,
            0.5,
            10.0,
        );
        crate::fx::burst(
            commands,
            assets,
            burst_mat,
            p + Vec3::Y,
            Vec3::Y,
            12,
            6.0,
            0.15,
            0.6,
            3.0,
            false,
        );
    }
}

/// Exit logic, ambushes and arena clears.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn floor_logic(
    mut commands: Commands,
    time: Res<Time>,
    level: Res<Level>,
    assets: Res<GameAssets>,
    stats: Res<RunStats>,
    progress: Res<Progress>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut floor: ResMut<FloorState>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    mut next_phase: ResMut<NextState<Phase>>,
    player: Query<&Transform, With<Player>>,
    enemies: Query<&Enemy>,
    mut rings: Query<
        (&mut Transform, &mut MeshMaterial3d<StandardMaterial>),
        (With<PortalRing>, Without<Player>),
    >,
) {
    let Ok(ptf) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    floor.timer += dt;
    let diff = difficulty(&stats, &progress);

    let alive = enemies.iter().count() as u32;
    let needed = (floor.total as f32 * 0.65).ceil() as u32;
    let dead = floor.total.saturating_sub(alive);
    if floor.is_shop && !floor.exit_open {
        floor.exit_open = true;
    }
    if !floor.exit_open && dead >= needed {
        floor.exit_open = true;
        cam_fx.say("EXIT UNLOCKED");
        sfx.write(PlaySfx::ui(Sfx::PortalOpen));
        let green = glow(&mut materials, Color::srgb(0.2, 1.0, 0.4));
        for (_, mut mat) in &mut rings {
            mat.0 = green.clone();
        }
    }
    let t = time.elapsed_secs();
    for (i, (mut tf, _)) in rings.iter_mut().enumerate() {
        tf.rotate_y(dt * (1.0 + i as f32));
        tf.translation.y = 0.2 + i as f32 * 0.9 + (t * 2.0 + i as f32).sin() * 0.08;
    }

    // Ambush + second wave: arena fights escalate like Ultrakill encounters.
    if let Some(room_idx) = level.room_at(ptf.translation) {
        let room = &level.rooms[room_idx];
        if room.kind == RoomKind::Arena {
            let mut rng = rand::thread_rng();
            if !floor.ambush_done[room_idx] {
                floor.ambush_done[room_idx] = true;
                cam_fx.say("AMBUSH!");
                spawn_arena_wave(
                    &mut commands,
                    &assets,
                    &mut materials,
                    &level,
                    room,
                    room_idx,
                    &mut floor,
                    &mut rng,
                    diff,
                    5.0 + diff * 1.0,
                    ptf.translation,
                    &assets.cyan,
                );
            } else if !floor.wave2_done[room_idx] {
                let living = enemies.iter().filter(|e| e.room == room_idx).count();
                if living == 0 {
                    floor.wave2_done[room_idx] = true;
                    cam_fx.say("REINFORCEMENTS!");
                    spawn_arena_wave(
                        &mut commands,
                        &assets,
                        &mut materials,
                        &level,
                        room,
                        room_idx,
                        &mut floor,
                        &mut rng,
                        diff,
                        4.5 + diff * 0.85,
                        ptf.translation,
                        &assets.magenta,
                    );
                }
            }
        }
    }

    if floor.exit_open {
        let d = Vec3::new(
            ptf.translation.x - floor.exit_pos.x,
            0.0,
            ptf.translation.z - floor.exit_pos.z,
        )
        .length();
        if d < 2.0 {
            floor.transition_t = 0.0;
            next_phase.set(Phase::Transition);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn transition_tick(
    time: Res<Time>,
    mut floor: ResMut<FloorState>,
    mut gen: ResMut<GenRequest>,
    mut stats: ResMut<RunStats>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut wallet: ResMut<Wallet>,
    up: Res<Upgrades>,
) {
    let before = floor.transition_t;
    floor.transition_t += time.delta_secs();
    if before < 1.6 && floor.transition_t >= 1.6 && !gen.0 {
        // Clearing a floor rewards a bounty and a partial resupply.
        stats.score += 500 * stats.floor as u64;
        let payout = ((25 + stats.floor * 4) as f32 * up.coin_mult).round() as u32;
        wallet.coins = wallet.coins.saturating_add(payout);
        vitals.hp = (vitals.hp + vitals.max_hp * 0.4).min(vitals.max_hp);
        vitals.armor = (vitals.armor + 20.0).min(vitals.max_armor);
        arsenal.add_ammo_all(0.4, up.ammo);
        gen.0 = true;
    }
}

pub struct DirectorPlugin;

impl Plugin for DirectorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GenRequest>()
            .init_resource::<FloorState>()
            .insert_resource(AmbientLight {
                color: Color::srgb(0.7, 0.66, 0.6),
                brightness: 200.0,
                ..default()
            })
            .add_systems(OnEnter(AppState::Run), reset_run)
            .add_systems(OnExit(AppState::Run), cleanup_run)
            .add_systems(OnEnter(AppState::Restart), to_restart)
            .add_systems(Update, generate_floor.run_if(in_state(AppState::Run)))
            .add_systems(Update, floor_logic.in_set(Sim::Resolve))
            .add_systems(Update, transition_tick.run_if(in_state(Phase::Transition)));
    }
}
