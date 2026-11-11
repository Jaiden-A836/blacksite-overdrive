//! Shop floors: Ultrakill-style CRT terminal catalog (no world pedestals).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

use crate::assets::{glow, matte, GameAssets};
use crate::audio::Sfx;
use crate::core::{CameraFx, LevelEntity, PlaySfx, Player, PlayerInput, Sim, Vitals};
use crate::fx::Fx;
use crate::item_sprites::{ItemIcon, ItemSprites};
use crate::level::{cell_center, Level};
use crate::progression::{apply_upgrade, roll_choices, UpgradeId, Upgrades, Wallet};
use crate::sprite::Billboard;
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, WeaponKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopOffer {
    Heal,
    Armor,
    Ammo,
    DamageBoost,
    SpeedBoost,
    RapidBoost,
    ResistBoost,
    MagnetBoost,
    JumpBoost,
    CoinBoost,
    Weapon(WeaponKind),
    /// Restock grenades toward capacity.
    GrenadePack,
    /// Permanent sticky grenade behavior.
    StickyKit,
    /// Permanent cluster grenade behavior.
    ClusterKit,
    /// Permanent concussion knockback on grenades.
    ConcussKit,
    Upgrade(UpgradeId),
    MaxHp,
    /// +2 chainsaw fuel charges.
    SawFuel,
    /// +1 extra life (up to max) — intentionally very expensive.
    ExtraLife,
    /// +25 max armor and fill armor.
    MaxArmor,
    /// Fill grenades to max.
    NadeCrate,
    /// Heal 50% max HP and grant brief invulnerability.
    StimPack,
}

impl ShopOffer {
    pub fn label(self) -> String {
        match self {
            Self::Heal => "FULL REPAIR".into(),
            Self::Armor => "ARMOR KIT".into(),
            Self::Ammo => "AMMO DUMP".into(),
            Self::DamageBoost => "DAMAGE BOOST".into(),
            Self::SpeedBoost => "SPEED BOOST".into(),
            Self::RapidBoost => "RAPID FIRE".into(),
            Self::ResistBoost => "HARDENED".into(),
            Self::MagnetBoost => "MAGNET FIELD".into(),
            Self::JumpBoost => "SPRING LEGS".into(),
            Self::CoinBoost => "GREED SURGE".into(),
            Self::Weapon(k) => format!("WEAPON: {}", k.def().name),
            Self::GrenadePack => "GRENADE PACK".into(),
            Self::StickyKit => "STICKY MOD".into(),
            Self::ClusterKit => "CLUSTER MOD".into(),
            Self::ConcussKit => "CONCUSS MOD".into(),
            Self::Upgrade(u) => format!("CHIP: {}", u.name()),
            Self::MaxHp => "+25 MAX HP".into(),
            Self::SawFuel => "SAW FUEL +2".into(),
            Self::ExtraLife => "EXTRA LIFE".into(),
            Self::MaxArmor => "+25 MAX ARMOR".into(),
            Self::NadeCrate => "NADE CRATE".into(),
            Self::StimPack => "STIM PACK".into(),
        }
    }

    pub fn base_cost(self) -> u32 {
        match self {
            Self::Heal => 40,
            Self::Armor => 35,
            Self::Ammo => 45,
            Self::DamageBoost => 30,
            Self::SpeedBoost => 28,
            Self::RapidBoost => 32,
            Self::ResistBoost => 34,
            Self::MagnetBoost => 30,
            Self::JumpBoost => 28,
            Self::CoinBoost => 36,
            Self::Weapon(WeaponKind::Bfg) => 420,
            Self::Weapon(
                WeaponKind::Minigun
                    | WeaponKind::Launcher
                    | WeaponKind::Sniper
                    | WeaponKind::ArcCaster,
            ) => 300,
            Self::Weapon(
                WeaponKind::Revolver
                    | WeaponKind::SuperShotgun
                    | WeaponKind::Plasma
                    | WeaponKind::Nailgun,
            ) => 220,
            Self::Weapon(_) => 170,
            Self::GrenadePack => 40,
            Self::StickyKit => 110,
            Self::ClusterKit => 125,
            Self::ConcussKit => 100,
            Self::Upgrade(_) => 95,
            Self::MaxHp => 75,
            Self::SawFuel => 55,
            Self::ExtraLife => 360,
            Self::MaxArmor => 70,
            Self::NadeCrate => 60,
            Self::StimPack => 45,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShopListing {
    pub offer: ShopOffer,
    pub cost: u32,
    /// Marked deal — already discounted in `cost`.
    pub deal: bool,
}

/// Current Black Market stock. Populated on shop floors; empty otherwise.
#[derive(Resource, Default)]
pub struct ShopStock(pub Vec<ShopListing>);

/// How many times the player has rerolled stock on this shop floor.
#[derive(Resource, Default)]
pub struct ShopRerolls(pub u32);

/// Base coin cost for the first catalog reroll; each reroll adds this again.
pub const SHOP_REROLL_BASE: u32 = 18;

pub fn reroll_cost(rerolls: u32) -> u32 {
    SHOP_REROLL_BASE.saturating_add(rerolls.saturating_mul(12))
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
    vitals: &Vitals,
    up: &Upgrades,
    rng: &mut impl Rng,
) -> Vec<ShopListing> {
    let mut pool: Vec<ShopOffer> = vec![
        ShopOffer::Heal,
        ShopOffer::Armor,
        ShopOffer::Ammo,
        ShopOffer::DamageBoost,
        ShopOffer::SpeedBoost,
        ShopOffer::RapidBoost,
        ShopOffer::ResistBoost,
        ShopOffer::MagnetBoost,
        ShopOffer::JumpBoost,
        ShopOffer::CoinBoost,
        ShopOffer::MaxHp,
        ShopOffer::MaxArmor,
        ShopOffer::NadeCrate,
        ShopOffer::GrenadePack,
        ShopOffer::StimPack,
        ShopOffer::SawFuel,
    ];
    if vitals.lives < vitals.max_lives {
        pool.push(ShopOffer::ExtraLife);
    }
    if !up.nade_sticky {
        pool.push(ShopOffer::StickyKit);
    }
    if !up.nade_cluster {
        pool.push(ShopOffer::ClusterKit);
    }
    if up.nade_force < 1.5 {
        pool.push(ShopOffer::ConcussKit);
    }
    for kind in WeaponKind::ALL {
        if !arsenal.slots[kind.index()].owned || rng.gen_bool(0.25) {
            pool.push(ShopOffer::Weapon(kind));
        }
    }
    let _ = nades;
    for id in roll_choices(up, arsenal) {
        pool.push(ShopOffer::Upgrade(id));
    }
    pool.shuffle(rng);
    pool.truncate(7);
    let deal_idx = if pool.is_empty() {
        None
    } else {
        Some(rng.gen_range(0..pool.len()))
    };
    pool.into_iter()
        .enumerate()
        .map(|(i, o)| {
            let deal = deal_idx == Some(i);
            let mut cost = price(o, up);
            if deal {
                cost = ((cost as f32) * 0.75).round().max(1.0) as u32;
            }
            ShopListing {
                offer: o,
                cost,
                deal,
            }
        })
        .collect()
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
            // Desk body and plinth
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
            Billboard,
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

/// Everything a purchase can touch, shared by the catalog UI.
#[derive(SystemParam)]
pub struct Checkout<'w, 's> {
    fx: Fx<'w, 's>,
    assets: Res<'w, GameAssets>,
    upgrades: ResMut<'w, Upgrades>,
    wallet: ResMut<'w, Wallet>,
    vitals: ResMut<'w, Vitals>,
    arsenal: ResMut<'w, Arsenal>,
    saw: ResMut<'w, Chainsaw>,
    nades: ResMut<'w, GrenadeLoadout>,
    cam_fx: ResMut<'w, CameraFx>,
    sfx: EventWriter<'w, PlaySfx>,
    stock: ResMut<'w, ShopStock>,
    rerolls: ResMut<'w, ShopRerolls>,
}

impl Checkout<'_, '_> {
    /// Buy stock slot `index`. Returns false if the player cannot afford it or the slot is gone.
    pub fn buy(&mut self, index: usize, fx_pos: Vec3) -> bool {
        let Some(listing) = self.stock.0.get(index).copied() else {
            return false;
        };
        if self.wallet.coins < listing.cost {
            self.cam_fx.say(format!("NEED {} COINS", listing.cost));
            self.sfx.write(PlaySfx::ui(Sfx::Empty));
            return false;
        }
        self.wallet.coins -= listing.cost;
        let vitals = &mut self.vitals;
        match listing.offer {
            ShopOffer::Heal => {
                vitals.hp = vitals.max_hp;
                self.cam_fx.heal = 0.7;
            }
            ShopOffer::Armor => vitals.armor = vitals.max_armor,
            ShopOffer::Ammo => {
                self.arsenal.add_ammo_all(1.0, self.upgrades.ammo);
                self.nades.add_ammo(1.0, &self.upgrades);
            }
            ShopOffer::DamageBoost => vitals.dmg_boost = 16.0,
            ShopOffer::SpeedBoost => vitals.speed_boost = 14.0,
            ShopOffer::RapidBoost => vitals.rapid_boost = 12.0,
            ShopOffer::ResistBoost => vitals.resist_boost = 14.0,
            ShopOffer::MagnetBoost => vitals.magnet_boost = 18.0,
            ShopOffer::JumpBoost => vitals.jump_boost = 16.0,
            ShopOffer::CoinBoost => vitals.coin_boost = 22.0,
            ShopOffer::Weapon(kind) => self.arsenal.give(kind, self.upgrades.ammo),
            ShopOffer::GrenadePack => self.nades.give(&self.upgrades),
            ShopOffer::StickyKit => self.upgrades.nade_sticky = true,
            ShopOffer::ClusterKit => self.upgrades.nade_cluster = true,
            ShopOffer::ConcussKit => self.upgrades.nade_force = (self.upgrades.nade_force + 0.55).min(2.2),
            ShopOffer::Upgrade(id) => apply_upgrade(
                id,
                &mut self.upgrades,
                vitals,
                &mut self.arsenal,
                &mut self.saw,
                &mut self.nades,
            ),
            ShopOffer::MaxHp => {
                vitals.max_hp += 25.0;
                vitals.hp = (vitals.hp + 25.0).min(vitals.max_hp);
            }
            ShopOffer::SawFuel => self.saw.add_charges(2),
            ShopOffer::ExtraLife => {
                if !vitals.add_life() {
                    self.wallet.coins += listing.cost;
                    self.cam_fx.say("LIVES FULL");
                    self.sfx.write(PlaySfx::ui(Sfx::Empty));
                    return false;
                }
            }
            ShopOffer::MaxArmor => {
                vitals.max_armor += 25.0;
                vitals.armor = vitals.max_armor;
            }
            ShopOffer::NadeCrate => self.nades.refill_full_up(&self.upgrades),
            ShopOffer::StimPack => {
                vitals.hp = (vitals.hp + vitals.max_hp * 0.5).min(vitals.max_hp);
                vitals.invuln = vitals.invuln.max(2.5);
                self.cam_fx.heal = 0.55;
            }
        }
        let tag = if listing.deal { "DEAL " } else { "" };
        self.cam_fx
            .say(format!("BOUGHT: {tag}{}", listing.offer.label()));
        self.sfx.write(PlaySfx::ui(Sfx::Pickup));
        self.fx.burst(
            &self.assets.gold,
            fx_pos,
            Vec3::Y,
            10,
            5.0,
            0.12,
            0.5,
            5.0,
            false,
        );
        if index < self.stock.0.len() {
            self.stock.0.remove(index);
        }
        true
    }

    /// Pay to reshuffle the catalog. Cost rises with each reroll on this floor.
    pub fn reroll(&mut self) -> bool {
        let cost = reroll_cost(self.rerolls.0);
        if self.wallet.coins < cost {
            self.cam_fx.say(format!("NEED {cost} COINS"));
            self.sfx.write(PlaySfx::ui(Sfx::Empty));
            return false;
        }
        self.wallet.coins -= cost;
        self.rerolls.0 += 1;
        let mut rng = rand::thread_rng();
        self.stock.0 = roll_stock(
            &self.arsenal,
            &self.nades,
            &self.vitals,
            &self.upgrades,
            &mut rng,
        );
        self.cam_fx.say(format!("STOCK REROLLED (-{cost}c)"));
        self.sfx.write(PlaySfx::ui(Sfx::UiSelect));
        true
    }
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

fn shop_interact(
    input: Res<PlayerInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut open: ResMut<ShopCatalogOpen>,
    mut checkout: Checkout,
    player: Query<(&Transform, &Player)>,
    terminals: Query<&Transform, With<ShopTerminal>>,
) {
    if keys.just_pressed(KeyCode::Escape) && open.0 {
        open.0 = false;
        checkout.cam_fx.say("TERMINAL CLOSED");
        return;
    }
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    let eye = pl.eye_pos(ptf.translation);
    let dir = pl.look_dir();

    // Walking away from the booth closes the catalog.
    let near_booth = terminals
        .iter()
        .any(|tf| horizontal_dist(ptf.translation, tf.translation) < 5.5);
    if open.0 && !near_booth {
        open.0 = false;
    }
    // The catalog UI owns the mouse while it is open.
    if open.0 || !input.fire_pressed {
        return;
    }

    // LMB on the CRT terminal opens the catalog.
    let on_terminal = terminals.iter().any(|tf| {
        aiming_near(eye, dir, tf.translation + Vec3::Y * 1.5, 5.0, 1.15)
            && horizontal_dist(ptf.translation, tf.translation) < 4.5
    });
    if on_terminal {
        open.0 = true;
        checkout.cam_fx.say("BLACK MARKET ONLINE");
        checkout.sfx.write(PlaySfx::ui(Sfx::UiSelect));
    }
}

fn horizontal_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

fn clear_catalog_off_shop(
    floor: Option<Res<crate::director::FloorState>>,
    mut open: ResMut<ShopCatalogOpen>,
    mut stock: ResMut<ShopStock>,
) {
    if floor.is_none_or(|f| !f.is_shop) {
        open.0 = false;
        stock.0.clear();
    }
}

/// Terminal placement used by the director when building a shop floor.
pub fn shop_terminal_pos(level: &Level) -> Vec3 {
    let room = &level.rooms[level.start_room];
    let cx = (room.x0 + room.x1) / 2;
    let cz = (room.z0 + room.z1) / 2;
    cell_center(cx, cz - 3)
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShopCatalogOpen>()
            .init_resource::<ShopStock>()
            .init_resource::<ShopRerolls>()
            .add_systems(
                Update,
                (clear_catalog_off_shop, shop_interact)
                    .chain()
                    .in_set(Sim::Resolve),
            );
    }
}
