//! Shop floors: Ultrakill-style terminal + billboarded stock on pedestals.

use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::assets::{glow, matte, GameAssets};
use crate::audio::Sfx;
use crate::core::{CameraFx, LevelEntity, PlaySfx, Player, PlayerInput, Sim, Vitals};
use crate::fx;
use crate::item_sprites::{attach_billboard, ItemBillboard, ItemIcon, ItemSprites};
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
    /// +2 chainsaw fuel charges.
    SawFuel,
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
            Self::SawFuel => "SAW FUEL +2".into(),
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
            Self::SawFuel => 55,
        }
    }
}

#[derive(Component)]
pub struct ShopGood {
    pub offer: ShopOffer,
    pub cost: u32,
}

#[derive(Component)]
pub struct ShopTerminal;

/// Catalog overlay is only open after using the world terminal (Ultrakill-style).
#[derive(Resource, Default)]
pub struct ShopCatalogOpen(pub bool);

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
        ShopOffer::SawFuel,
        ShopOffer::SawFuel,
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

pub fn spawn_shop_terminal(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &ItemSprites,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
) {
    let body = matte(materials, Color::srgb(0.16, 0.18, 0.15));
    let trim = glow(materials, Color::srgb(0.35, 1.0, 0.55));
    let accent = glow(materials, Color::srgb(1.0, 0.75, 0.2));
    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            ShopTerminal,
            LevelEntity,
        ))
        .with_children(|p| {
            // Pedestal / desk
            // Desk body
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(body.clone()),
                Transform::from_xyz(0.0, 0.45, 0.2).with_scale(Vec3::new(2.0, 0.9, 1.15)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(body),
                Transform::from_xyz(0.0, 0.08, 0.2).with_scale(Vec3::new(2.3, 0.18, 1.35)),
            ));
            // Neon rail + status lamp
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim.clone()),
                Transform::from_xyz(0.0, 0.92, -0.2).with_scale(Vec3::new(1.7, 0.08, 0.14)),
            ));
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(accent),
                Transform::from_xyz(0.8, 0.92, 0.25).with_scale(Vec3::new(0.22, 0.1, 0.22)),
            ));
            p.spawn((
                PointLight {
                    color: Color::srgb(0.45, 1.0, 0.6),
                    intensity: 380_000.0,
                    range: 11.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 1.9, 0.15),
            ));
        });
    // CRT face billboard (yaw-locks to the player).
    let size = ItemIcon::Terminal.world_size();
    commands
        .spawn((
            Transform::from_translation(pos + Vec3::new(0.0, 1.05 + size.y * 0.5, 0.05)),
            Visibility::default(),
            ItemBillboard,
            LevelEntity,
        ))
        .with_children(|p| {
            // Bezel
            p.spawn((
                Mesh3d(assets.cube.clone()),
                MeshMaterial3d(trim),
                Transform::from_xyz(0.0, 0.0, -0.05).with_scale(Vec3::new(
                    size.x * 1.12,
                    size.y * 1.12,
                    0.12,
                )),
            ));
            p.spawn((
                Mesh3d(assets.quad.clone()),
                MeshMaterial3d(sprites.mat(ItemIcon::Terminal)),
                Transform::from_xyz(0.0, 0.0, 0.02).with_scale(Vec3::new(size.x, size.y, 1.0)),
            ));
        });
}

pub fn spawn_shop_good(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &ItemSprites,
    offer: ShopOffer,
    cost: u32,
    pos: Vec3,
) {
    let icon = ItemIcon::from_offer(offer);
    let base_y = pos.y + 0.55;
    commands
        .spawn((
            Transform::from_translation(Vec3::new(pos.x, base_y, pos.z)),
            Visibility::default(),
            ShopGood { offer, cost },
            ShopFloat {
                base_y,
                phase: pos.x * 1.3 + pos.z,
            },
            ItemBillboard,
            LevelEntity,
        ))
        .with_children(|p| {
            attach_billboard(p, assets, sprites, icon);
        });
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
    saw: &mut crate::weapons::Chainsaw,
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
            apply_upgrade(id, upgrades, vitals, arsenal, saw);
        }
        ShopOffer::MaxHp => {
            vitals.max_hp += 25.0;
            vitals.hp = (vitals.hp + 25.0).min(vitals.max_hp);
        }
        ShopOffer::SawFuel => {
            saw.add_charges(2);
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

fn aiming_near(eye: Vec3, dir: Vec3, target: Vec3, max_dist: f32, radius: f32) -> bool {
    let to = target - eye;
    let dist = to.length();
    if dist > max_dist || dist < 0.05 {
        return false;
    }
    let t = to.dot(dir).clamp(0.0, max_dist);
    (eye + dir * t).distance(target) <= radius
}

#[derive(bevy::ecs::system::SystemParam)]
struct ShopBuyEnv<'w> {
    upgrades: ResMut<'w, Upgrades>,
    wallet: ResMut<'w, Wallet>,
    vitals: ResMut<'w, Vitals>,
    arsenal: ResMut<'w, Arsenal>,
    saw: ResMut<'w, crate::weapons::Chainsaw>,
    nades: ResMut<'w, GrenadeLoadout>,
    cam_fx: ResMut<'w, CameraFx>,
    sfx: EventWriter<'w, PlaySfx>,
}

#[allow(clippy::too_many_arguments)]
fn shop_interact(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
    assets: Res<GameAssets>,
    input: Res<PlayerInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut open: ResMut<ShopCatalogOpen>,
    mut env: ShopBuyEnv,
    player: Query<(&Transform, &Player)>,
    terminals: Query<&Transform, With<ShopTerminal>>,
    goods: Query<(Entity, &Transform, &ShopGood), Without<Player>>,
) {
    if keys.just_pressed(KeyCode::Escape) && open.0 {
        open.0 = false;
        env.cam_fx.say("TERMINAL CLOSED");
        return;
    }

    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let eye = pl.eye_pos(ptf.translation);
    let dir = pl.look_dir();

    // Walk away from the booth → close catalog.
    let near_booth = terminals
        .iter()
        .any(|tf| horizontal_dist(ptf.translation, tf.translation) < 5.5);
    if open.0 && !near_booth {
        open.0 = false;
    }

    if open.0 {
        // Catalog UI owns LMB while open.
        return;
    }

    if !(input.fire_pressed || input.melee) {
        return;
    }

    // Prefer world stock under the crosshair.
    let mut best_good: Option<(Entity, Vec3, ShopGood, f32)> = None;
    for (e, tf, good) in &goods {
        let aim = tf.translation + Vec3::Y * 0.35;
        if !aiming_near(eye, dir, aim, 4.5, 0.85) {
            continue;
        }
        let d = eye.distance(aim);
        if best_good.as_ref().is_none_or(|b| d < b.3) {
            best_good = Some((
                e,
                tf.translation,
                ShopGood {
                    offer: good.offer,
                    cost: good.cost,
                },
                d,
            ));
        }
    }
    if let Some((e, pos, good, _)) = best_good {
        buy_good(
            &mut commands,
            &mut fx,
            &assets,
            e,
            &good,
            pos,
            &mut env.upgrades,
            &mut env.wallet,
            &mut env.vitals,
            &mut env.arsenal,
            &mut env.saw,
            &mut env.nades,
            &mut env.cam_fx,
            &mut env.sfx,
        );
        return;
    }

    // Use the CRT terminal to open the catalog.
    let on_terminal = terminals.iter().any(|tf| {
        let screen = tf.translation + Vec3::Y * 1.5;
        aiming_near(eye, dir, screen, 5.0, 1.15)
            && horizontal_dist(ptf.translation, tf.translation) < 4.5
    });
    if on_terminal && input.fire_pressed {
        open.0 = true;
        env.cam_fx.say("BLACK MARKET ONLINE");
        env.sfx.write(PlaySfx::ui(Sfx::UiSelect));
    }
}

fn horizontal_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

#[derive(Component)]
struct ShopFloat {
    base_y: f32,
    phase: f32,
}

fn shop_bob(time: Res<Time>, mut goods: Query<(&mut Transform, &ShopFloat)>) {
    let t = time.elapsed_secs();
    for (mut tf, float) in &mut goods {
        tf.translation.y = float.base_y + (t * 2.2 + float.phase).sin() * 0.1;
    }
}

fn clear_catalog_off_shop(
    floor: Option<Res<crate::director::FloorState>>,
    mut open: ResMut<ShopCatalogOpen>,
) {
    if floor.is_none_or(|f| !f.is_shop) {
        open.0 = false;
    }
}

/// Layout helpers used by the director when building a shop floor.
pub fn shop_counter_cells(level: &Level) -> (Vec3, Vec<Vec3>) {
    let room = &level.rooms[level.start_room];
    let cx = (room.x0 + room.x1) / 2;
    let cz = (room.z0 + room.z1) / 2;
    // Terminal toward the -Z wall; stock lined up in front so both read in one view.
    let keeper = cell_center(cx, cz - 3);
    let pedestals = [-4, -2, 0, 2, 4]
        .into_iter()
        .map(|dx| cell_center(cx + dx, cz - 1))
        .collect();
    (keeper, pedestals)
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShopCatalogOpen>().add_systems(
            Update,
            (clear_catalog_off_shop, shop_bob, shop_interact)
                .chain()
                .in_set(Sim::Resolve),
        );
    }
}
