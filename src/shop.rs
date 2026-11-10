//! Intermittent shop floors with a shopkeeper counter and purchasable goods.

use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::assets::{glow, matte, GameAssets};
use crate::audio::Sfx;
use crate::core::{CameraFx, LevelEntity, PlaySfx, Player, PlayerInput, Sim, Vitals};
use crate::fx;
use crate::level::{cell_center, Level};
use crate::progression::{apply_upgrade, roll_choices, UpgradeId, Upgrades, Wallet};
use crate::weapons::{Arsenal, GrenadeKind, GrenadeLoadout, WeaponKind};

#[derive(Clone, Copy, Debug)]
pub enum ShopOffer {
    Heal,
    Armor,
    Ammo,
    DamageBoost,
    SpeedBoost,
    Weapon(WeaponKind),
    Grenade(GrenadeKind),
    Upgrade(UpgradeId),
    MaxHp,
}

impl ShopOffer {
    pub fn label(self) -> String {
        match self {
            Self::Heal => "FULL REPAIR".into(),
            Self::Armor => "ARMOR KIT".into(),
            Self::Ammo => "AMMO DUMP".into(),
            Self::DamageBoost => "DAMAGE BOOST".into(),
            Self::SpeedBoost => "SPEED BOOST".into(),
            Self::Weapon(k) => format!("WEAPON: {}", k.def().name),
            Self::Grenade(k) => format!("NADE: {}", k.name()),
            Self::Upgrade(u) => format!("CHIP: {}", u.name()),
            Self::MaxHp => "+25 MAX HP".into(),
        }
    }

    pub fn base_cost(self) -> u32 {
        match self {
            Self::Heal => 40,
            Self::Armor => 35,
            Self::Ammo => 45,
            Self::DamageBoost => 30,
            Self::SpeedBoost => 28,
            Self::Weapon(WeaponKind::Bfg) => 160,
            Self::Weapon(WeaponKind::Minigun | WeaponKind::Launcher | WeaponKind::Sniper) => 120,
            Self::Weapon(WeaponKind::Revolver | WeaponKind::SuperShotgun | WeaponKind::Plasma) => {
                90
            }
            Self::Weapon(_) => 70,
            Self::Grenade(GrenadeKind::Frag) => 35,
            Self::Grenade(GrenadeKind::Sticky) => 50,
            Self::Grenade(GrenadeKind::Cluster) => 55,
            Self::Grenade(GrenadeKind::Concussion) => 45,
            Self::Upgrade(_) => 95,
            Self::MaxHp => 75,
        }
    }
}

#[derive(Component)]
pub struct ShopGood {
    pub offer: ShopOffer,
    pub cost: u32,
}

#[derive(Component)]
pub struct Shopkeeper;

pub fn price(offer: ShopOffer, up: &Upgrades) -> u32 {
    ((offer.base_cost() as f32) * up.shop_discount)
        .round()
        .max(1.0) as u32
}

pub fn roll_stock(
    arsenal: &Arsenal,
    nades: &GrenadeLoadout,
    up: &Upgrades,
    rng: &mut impl Rng,
) -> Vec<(ShopOffer, u32)> {
    let mut pool: Vec<ShopOffer> = vec![
        ShopOffer::Heal,
        ShopOffer::Armor,
        ShopOffer::Ammo,
        ShopOffer::DamageBoost,
        ShopOffer::SpeedBoost,
        ShopOffer::MaxHp,
    ];
    for kind in WeaponKind::ALL {
        if !arsenal.slots[kind.index()].owned || rng.gen_bool(0.35) {
            pool.push(ShopOffer::Weapon(kind));
        }
    }
    for kind in GrenadeKind::ALL {
        let slot = nades.slots[kind.index()];
        if !slot.owned || slot.count < kind.def().max_count || rng.gen_bool(0.3) {
            pool.push(ShopOffer::Grenade(kind));
        }
    }
    for id in roll_choices(up, arsenal) {
        pool.push(ShopOffer::Upgrade(id));
    }
    pool.shuffle(rng);
    pool.truncate(5);
    pool.into_iter().map(|o| (o, price(o, up))).collect()
}

pub fn spawn_shopkeeper(
    commands: &mut Commands,
    assets: &GameAssets,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
) {
    let body = matte(materials, Color::srgb(0.12, 0.1, 0.09));
    let trim = glow(materials, Color::srgb(0.95, 0.7, 0.2));
    let eyes = glow(materials, Color::srgb(0.2, 1.0, 0.55));
    commands
        .spawn((
            Transform::from_translation(pos + Vec3::Y * 0.95),
            Visibility::default(),
            Shopkeeper,
            LevelEntity,
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.7, 1.4, 0.45)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(body),
                Transform::from_xyz(0.0, 0.95, 0.0).with_scale(Vec3::new(0.45, 0.45, 0.45)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(eyes),
                Transform::from_xyz(0.0, 0.98, -0.24).with_scale(Vec3::new(0.28, 0.1, 0.08)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim),
                Transform::from_xyz(0.0, -0.55, -0.55).with_scale(Vec3::new(2.4, 0.7, 0.7)),
            ));
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.85, 0.4),
                    intensity: 280_000.0,
                    range: 10.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.4, -0.2),
            ));
        });
}

pub fn spawn_shop_good(
    commands: &mut Commands,
    assets: &GameAssets,
    offer: ShopOffer,
    cost: u32,
    pos: Vec3,
) {
    let mat = match offer {
        ShopOffer::Heal | ShopOffer::MaxHp => assets.green.clone(),
        ShopOffer::Armor => assets.cyan.clone(),
        ShopOffer::Ammo => assets.gold.clone(),
        ShopOffer::DamageBoost => assets.red.clone(),
        ShopOffer::SpeedBoost => assets.white.clone(),
        ShopOffer::Weapon(_) => assets.gold.clone(),
        ShopOffer::Grenade(_) => assets.fire.clone(),
        ShopOffer::Upgrade(_) => assets.magenta.clone(),
    };
    let base_y = pos.y + 0.9;
    commands.spawn((
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(mat),
        Transform::from_translation(Vec3::new(pos.x, base_y, pos.z)).with_scale(Vec3::splat(0.55)),
        ShopGood { offer, cost },
        ShopFloat {
            base_y,
            phase: pos.x * 1.3 + pos.z,
        },
        LevelEntity,
    ));
}

/// Apply a shop purchase for `entity`. Returns false if the buy failed.
#[allow(clippy::too_many_arguments)]
pub fn buy_good(
    commands: &mut Commands,
    fx: &mut crate::fx::FxPool,
    assets: &GameAssets,
    entity: Entity,
    good: &ShopGood,
    pos: Vec3,
    upgrades: &mut Upgrades,
    wallet: &mut Wallet,
    vitals: &mut Vitals,
    arsenal: &mut Arsenal,
    nades: &mut GrenadeLoadout,
    cam_fx: &mut CameraFx,
    sfx: &mut EventWriter<PlaySfx>,
) -> bool {
    if wallet.coins < good.cost {
        cam_fx.say(format!("NEED {} COINS", good.cost));
        sfx.write(PlaySfx::ui(Sfx::Empty));
        return false;
    }
    wallet.coins -= good.cost;
    match good.offer {
        ShopOffer::Heal => {
            vitals.hp = vitals.max_hp;
            cam_fx.heal = 0.7;
        }
        ShopOffer::Armor => {
            vitals.armor = vitals.max_armor;
        }
        ShopOffer::Ammo => {
            arsenal.add_ammo_all(1.0, upgrades.ammo);
            nades.add_ammo_all(1.0);
        }
        ShopOffer::DamageBoost => {
            vitals.dmg_boost = 16.0;
        }
        ShopOffer::SpeedBoost => {
            vitals.speed_boost = 14.0;
        }
        ShopOffer::Weapon(kind) => {
            arsenal.give(kind, upgrades.ammo);
        }
        ShopOffer::Grenade(kind) => {
            nades.give(kind);
        }
        ShopOffer::Upgrade(id) => {
            apply_upgrade(id, upgrades, vitals, arsenal);
        }
        ShopOffer::MaxHp => {
            vitals.max_hp += 25.0;
            vitals.hp = (vitals.hp + 25.0).min(vitals.max_hp);
        }
    }
    cam_fx.say(format!("BOUGHT: {}", good.offer.label()));
    sfx.write(PlaySfx::ui(Sfx::Pickup));
    fx::burst(
        commands,
        fx,
        assets,
        &assets.gold,
        pos,
        Vec3::Y,
        10,
        5.0,
        0.12,
        0.5,
        5.0,
        false,
    );
    commands.entity(entity).despawn();
    true
}

#[allow(clippy::too_many_arguments)]
fn shop_purchase(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    input: Res<PlayerInput>,
    mut upgrades: ResMut<Upgrades>,
    mut wallet: ResMut<Wallet>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut nades: ResMut<GrenadeLoadout>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<&Transform, With<Player>>,
    goods: Query<(Entity, &Transform, &ShopGood), Without<Player>>,
) {
    if !(input.melee || input.fire_pressed) {
        return;
    }
    let Ok(ptf) = player.single() else {
        return;
    };
    let center = ptf.translation + Vec3::Y * 0.9;
    let Some((e, tf, good)) = goods
        .iter()
        .filter(|(_, tf, _)| center.distance(tf.translation) <= 2.2)
        .min_by(|a, b| {
            center
                .distance(a.1.translation)
                .total_cmp(&center.distance(b.1.translation))
        })
    else {
        return;
    };
    buy_good(
        &mut commands,
        &mut fx,
        &assets,
        e,
        good,
        tf.translation,
        &mut upgrades,
        &mut wallet,
        &mut vitals,
        &mut arsenal,
        &mut nades,
        &mut cam_fx,
        &mut sfx,
    );
}

#[derive(Component)]
struct ShopFloat {
    base_y: f32,
    phase: f32,
}

fn shop_bob(time: Res<Time>, mut goods: Query<(&mut Transform, &ShopFloat)>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    for (mut tf, float) in &mut goods {
        tf.translation.y = float.base_y + (t * 2.2 + float.phase).sin() * 0.1;
        tf.rotate_y(dt * 1.8);
    }
}

/// Layout helpers used by the director when building a shop floor.
pub fn shop_counter_cells(level: &Level) -> (Vec3, Vec<Vec3>) {
    let room = &level.rooms[level.start_room];
    let cx = (room.x0 + room.x1) / 2;
    let cz = (room.z0 + room.z1) / 2;
    let keeper = cell_center(cx, cz - 1);
    let pedestals = [-4, -2, 0, 2, 4]
        .into_iter()
        .map(|dx| cell_center(cx + dx, cz + 2))
        .collect();
    (keeper, pedestals)
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (shop_bob, shop_purchase).chain().in_set(Sim::Resolve),
        );
    }
}
