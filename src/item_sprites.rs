//! Procedural retro item / terminal sprites on Doom-style upright billboards.

mod icons;
mod viewmodels;

pub use viewmodels::gun_barrel_offset;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::pickups::PickupKind;
use crate::shop::ShopOffer;
use crate::sprite::cutout_material;
use crate::weapons::{GrenadeKind, WeaponFamily, WeaponKind};

/// Icons double as UI images, so they stay readable from the main world.
const USAGE: RenderAssetUsages = RenderAssetUsages::all();

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ItemIcon {
    Medkit,
    Armor,
    Ammo,
    Damage,
    Speed,
    MaxHp,
    Chip,
    Sidearm,
    Scatter,
    Assault,
    Heavy,
    NadeFrag,
    NadeSticky,
    NadeCluster,
    NadeConc,
    Terminal,
    /// HUD / viewmodel glyphs (also usable as world billboards if needed).
    Chainsaw,
    Fist,
    Coin,
    Xp,
    Dash,
    Skull,
    Clock,
}

impl ItemIcon {
    const ALL: [ItemIcon; 23] = [
        Self::Medkit,
        Self::Armor,
        Self::Ammo,
        Self::Damage,
        Self::Speed,
        Self::MaxHp,
        Self::Chip,
        Self::Sidearm,
        Self::Scatter,
        Self::Assault,
        Self::Heavy,
        Self::NadeFrag,
        Self::NadeSticky,
        Self::NadeCluster,
        Self::NadeConc,
        Self::Terminal,
        Self::Chainsaw,
        Self::Fist,
        Self::Coin,
        Self::Xp,
        Self::Dash,
        Self::Skull,
        Self::Clock,
    ];

    pub fn from_pickup(kind: PickupKind) -> Self {
        match kind {
            PickupKind::Health => Self::Medkit,
            PickupKind::Armor => Self::Armor,
            PickupKind::Ammo => Self::Ammo,
            PickupKind::DamageBoost => Self::Damage,
            PickupKind::SpeedBoost => Self::Speed,
            PickupKind::Weapon(w) => Self::from_family(w.family()),
            PickupKind::Grenade(g) => Self::from_nade(g),
            PickupKind::SawFuel => Self::Chainsaw,
        }
    }

    pub fn from_offer(offer: ShopOffer) -> Self {
        match offer {
            ShopOffer::Heal => Self::Medkit,
            ShopOffer::Armor => Self::Armor,
            ShopOffer::Ammo => Self::Ammo,
            ShopOffer::DamageBoost => Self::Damage,
            ShopOffer::SpeedBoost => Self::Speed,
            ShopOffer::MaxHp => Self::MaxHp,
            ShopOffer::Upgrade(_) => Self::Chip,
            ShopOffer::Weapon(w) => Self::from_family(w.family()),
            ShopOffer::Grenade(g) => Self::from_nade(g),
            ShopOffer::SawFuel => Self::Chainsaw,
        }
    }

    pub fn world_size(self) -> Vec2 {
        match self {
            Self::Terminal => Vec2::new(1.85, 2.15),
            Self::Heavy => Vec2::new(1.05, 0.95),
            Self::Chainsaw => Vec2::new(1.15, 0.7),
            Self::Fist => Vec2::new(0.75, 0.85),
            Self::Sidearm | Self::Scatter | Self::Assault => Vec2::new(0.95, 0.8),
            _ => Vec2::new(0.85, 0.85),
        }
    }

    /// First-person viewmodel sprite size (camera-local units).
    pub fn view_size(self) -> Vec2 {
        match self {
            Self::Chainsaw => Vec2::new(1.05, 0.78),
            Self::Fist => Vec2::new(0.68, 0.78),
            _ => {
                let w = self.world_size();
                Vec2::new(w.x * 0.35, w.y * 0.35)
            }
        }
    }

    pub fn from_family(family: WeaponFamily) -> Self {
        match family {
            WeaponFamily::Sidearm => Self::Sidearm,
            WeaponFamily::Scatter => Self::Scatter,
            WeaponFamily::Assault => Self::Assault,
            WeaponFamily::Heavy => Self::Heavy,
        }
    }

    pub fn from_nade(kind: GrenadeKind) -> Self {
        match kind {
            GrenadeKind::Frag => Self::NadeFrag,
            GrenadeKind::Sticky => Self::NadeSticky,
            GrenadeKind::Cluster => Self::NadeCluster,
            GrenadeKind::Concussion => Self::NadeConc,
        }
    }
}

#[derive(Resource)]
pub struct ItemSprites {
    mats: Vec<(ItemIcon, Handle<StandardMaterial>)>,
    imgs: Vec<(ItemIcon, Handle<Image>)>,
    guns: Vec<(WeaponKind, Handle<StandardMaterial>)>,
    fist_view: Handle<StandardMaterial>,
    saw_view: Handle<StandardMaterial>,
}

impl ItemSprites {
    pub fn mat(&self, icon: ItemIcon) -> Handle<StandardMaterial> {
        self.mats
            .iter()
            .find(|(k, _)| *k == icon)
            .map(|(_, h)| h.clone())
            .unwrap_or_else(|| self.mats[0].1.clone())
    }

    /// Nearest-filtered UI / HUD texture for the icon.
    pub fn image(&self, icon: ItemIcon) -> Handle<Image> {
        self.imgs
            .iter()
            .find(|(k, _)| *k == icon)
            .map(|(_, h)| h.clone())
            .unwrap_or_else(|| self.imgs[0].1.clone())
    }

    pub fn gun_mat(&self, kind: WeaponKind) -> Handle<StandardMaterial> {
        self.guns
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, h)| h.clone())
            .unwrap_or_else(|| self.guns[0].1.clone())
    }

    pub fn fist_view_mat(&self) -> Handle<StandardMaterial> {
        self.fist_view.clone()
    }

    pub fn saw_view_mat(&self) -> Handle<StandardMaterial> {
        self.saw_view.clone()
    }

    /// Doom-style FP framing: unique footprint per weapon.
    pub fn gun_view_size(&self, kind: WeaponKind) -> Vec2 {
        viewmodels::gun_view_size(kind)
    }
}

fn setup_item_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut material = |image: Handle<Image>| {
        materials.add(cutout_material(
            image,
            Color::WHITE,
            LinearRgba::rgb(0.35, 0.4, 0.3),
        ))
    };
    let mut mats = Vec::with_capacity(ItemIcon::ALL.len());
    let mut imgs = Vec::with_capacity(ItemIcon::ALL.len());
    for icon in ItemIcon::ALL {
        let handle = images.add(icons::paint_icon(icon));
        imgs.push((icon, handle.clone()));
        mats.push((icon, material(handle)));
    }
    let guns = WeaponKind::ALL
        .into_iter()
        .map(|kind| (kind, material(images.add(viewmodels::paint_gun(kind)))))
        .collect();
    let fist_view = material(images.add(viewmodels::paint_view_fist()));
    let saw_view = material(images.add(viewmodels::paint_view_chainsaw()));
    commands.insert_resource(ItemSprites {
        mats,
        imgs,
        guns,
        fist_view,
        saw_view,
    });
}

/// Spawn an upright item billboard as a child (local origin at feet).
pub fn attach_billboard(
    parent: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    sprites: &ItemSprites,
    icon: ItemIcon,
) {
    let size = icon.world_size();
    parent.spawn((
        Mesh3d(assets.quad.clone()),
        MeshMaterial3d(sprites.mat(icon)),
        Transform::from_xyz(0.0, size.y * 0.5, 0.0).with_scale(Vec3::new(size.x, size.y, 1.0)),
    ));
}

pub struct ItemSpritePlugin;

impl Plugin for ItemSpritePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_item_sprites);
    }
}
