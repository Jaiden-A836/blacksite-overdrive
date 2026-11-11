//! Procedural retro item / terminal sprites on Doom-style upright billboards.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::assets::GameAssets;
use crate::core::GameCamera;
use crate::pickups::PickupKind;
use crate::shop::ShopOffer;
use crate::weapons::{GrenadeKind, WeaponFamily, WeaponKind};

const N: usize = 48;
/// Larger canvas for first-person foreshortened viewmodels (Doom 2 style).
const VIEW_N: usize = 64;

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
    pub fn from_pickup(kind: PickupKind) -> Self {
        match kind {
            PickupKind::Health => Self::Medkit,
            PickupKind::Armor => Self::Armor,
            PickupKind::Ammo => Self::Ammo,
            PickupKind::DamageBoost => Self::Damage,
            PickupKind::SpeedBoost => Self::Speed,
            PickupKind::Weapon(w) => Self::from_weapon(w),
            PickupKind::Grenade(g) => Self::from_grenade(g),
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
            ShopOffer::Weapon(w) => Self::from_weapon(w),
            ShopOffer::Grenade(g) => Self::from_grenade(g),
            ShopOffer::SawFuel => Self::Chainsaw,
        }
    }

    fn from_weapon(kind: WeaponKind) -> Self {
        Self::from_family(kind.family())
    }

    fn from_grenade(kind: GrenadeKind) -> Self {
        match kind {
            GrenadeKind::Frag => Self::NadeFrag,
            GrenadeKind::Sticky => Self::NadeSticky,
            GrenadeKind::Cluster => Self::NadeCluster,
            GrenadeKind::Concussion => Self::NadeConc,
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
            Self::Chainsaw => Vec2::new(0.86, 0.62),
            Self::Fist => Vec2::new(0.52, 0.60),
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
        Self::from_grenade(kind)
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

    /// Doom-style FP framing: taller near grip, weapon points up-left into scene.
    pub fn gun_view_size(&self, kind: WeaponKind) -> Vec2 {
        match kind {
            WeaponKind::Pistol | WeaponKind::Revolver => Vec2::new(0.48, 0.46),
            WeaponKind::HandCannon => Vec2::new(0.54, 0.50),
            WeaponKind::Smg => Vec2::new(0.58, 0.48),
            WeaponKind::Rifle | WeaponKind::Plasma => Vec2::new(0.70, 0.50),
            WeaponKind::Shotgun | WeaponKind::SuperShotgun => Vec2::new(0.66, 0.48),
            WeaponKind::Flamethrower => Vec2::new(0.62, 0.54),
            WeaponKind::Sniper => Vec2::new(0.78, 0.46),
            WeaponKind::Launcher => Vec2::new(0.64, 0.54),
            WeaponKind::Minigun => Vec2::new(0.70, 0.56),
            WeaponKind::Bfg => Vec2::new(0.76, 0.60),
        }
    }
}

/// Marker on an entity (root or child) that should yaw-face the camera.
#[derive(Component)]
pub struct ItemBillboard;

pub fn setup_item_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let icons = [
        ItemIcon::Medkit,
        ItemIcon::Armor,
        ItemIcon::Ammo,
        ItemIcon::Damage,
        ItemIcon::Speed,
        ItemIcon::MaxHp,
        ItemIcon::Chip,
        ItemIcon::Sidearm,
        ItemIcon::Scatter,
        ItemIcon::Assault,
        ItemIcon::Heavy,
        ItemIcon::NadeFrag,
        ItemIcon::NadeSticky,
        ItemIcon::NadeCluster,
        ItemIcon::NadeConc,
        ItemIcon::Terminal,
        ItemIcon::Chainsaw,
        ItemIcon::Fist,
        ItemIcon::Coin,
        ItemIcon::Xp,
        ItemIcon::Dash,
        ItemIcon::Skull,
        ItemIcon::Clock,
    ];
    let mut mats = Vec::with_capacity(icons.len());
    let mut imgs = Vec::with_capacity(icons.len());
    for icon in icons {
        let handle = images.add(paint_icon(icon));
        imgs.push((icon, handle.clone()));
        mats.push((icon, sprite_mat(&mut materials, handle)));
    }
    let mut guns = Vec::with_capacity(WeaponKind::ALL.len());
    for kind in WeaponKind::ALL {
        let handle = images.add(paint_gun(kind));
        guns.push((kind, sprite_mat(&mut materials, handle)));
    }
    let fist_view = sprite_mat(&mut materials, images.add(paint_view_fist()));
    let saw_view = sprite_mat(&mut materials, images.add(paint_view_chainsaw()));
    commands.insert_resource(ItemSprites {
        mats,
        imgs,
        guns,
        fist_view,
        saw_view,
    });
}

fn sprite_mat(
    materials: &mut Assets<StandardMaterial>,
    handle: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(handle),
        emissive: LinearRgba::rgb(0.35, 0.4, 0.3),
        alpha_mode: AlphaMode::Mask(0.35),
        unlit: true,
        cull_mode: None,
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    })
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

fn item_billboard_face(
    cams: Query<&GlobalTransform, With<GameCamera>>,
    mut roots: Query<&mut Transform, With<ItemBillboard>>,
) {
    let Ok(cam) = cams.single() else {
        return;
    };
    let cam_pos = cam.translation();
    for mut tf in &mut roots {
        let to = cam_pos - tf.translation;
        if to.length_squared() < 0.0001 {
            continue;
        }
        // Yaw-only upright billboard (Doom / Ultrakill terminal style).
        tf.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
    }
}

pub struct ItemSpritePlugin;

impl Plugin for ItemSpritePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_item_sprites)
            .add_systems(Update, item_billboard_face);
    }
}

fn paint_icon(icon: ItemIcon) -> Image {
    let mut px = vec![0u8; N * N * 4];
    match icon {
        ItemIcon::Medkit => {
            fill_rect(&mut px, 10, 14, 28, 22, [40, 120, 55, 255]);
            fill_rect(&mut px, 12, 16, 24, 18, [55, 200, 90, 255]);
            fill_rect(&mut px, 20, 18, 8, 14, [240, 240, 230, 255]);
            fill_rect(&mut px, 14, 22, 20, 6, [240, 240, 230, 255]);
            hatch(&mut px, 10, 14, 28, 22, [25, 80, 40, 255], 4);
        }
        ItemIcon::Armor => {
            fill_rect(&mut px, 12, 12, 24, 26, [30, 90, 110, 255]);
            fill_rect(&mut px, 14, 14, 20, 10, [80, 220, 240, 255]);
            fill_rect(&mut px, 16, 26, 16, 10, [50, 160, 190, 255]);
            fill_rect(&mut px, 18, 16, 4, 4, [20, 40, 50, 255]);
            fill_rect(&mut px, 26, 16, 4, 4, [20, 40, 50, 255]);
        }
        ItemIcon::Ammo => {
            fill_rect(&mut px, 14, 10, 8, 28, [180, 150, 40, 255]);
            fill_rect(&mut px, 24, 14, 8, 24, [210, 175, 50, 255]);
            fill_rect(&mut px, 34, 18, 6, 20, [150, 120, 30, 255]);
            fill_rect(&mut px, 14, 10, 8, 4, [240, 220, 120, 255]);
            fill_rect(&mut px, 24, 14, 8, 4, [240, 220, 120, 255]);
        }
        ItemIcon::Damage => {
            fill_ellipse(&mut px, 24, 24, 14, 14, [160, 30, 25, 255]);
            fill_ellipse(&mut px, 24, 24, 9, 9, [240, 70, 40, 255]);
            put_cross(&mut px, 24, 24, 6, [255, 220, 80, 255]);
        }
        ItemIcon::Speed => {
            fill_rect(&mut px, 8, 20, 32, 8, [200, 200, 210, 255]);
            fill_rect(&mut px, 28, 14, 12, 20, [240, 240, 245, 255]);
            fill_rect(&mut px, 4, 18, 8, 4, [120, 200, 255, 255]);
            fill_rect(&mut px, 4, 24, 10, 4, [80, 160, 220, 255]);
        }
        ItemIcon::MaxHp => {
            fill_rect(&mut px, 10, 12, 28, 24, [35, 100, 50, 255]);
            fill_rect(&mut px, 18, 8, 12, 8, [55, 180, 80, 255]);
            fill_rect(&mut px, 20, 16, 8, 14, [230, 240, 220, 255]);
            fill_rect(&mut px, 14, 20, 20, 6, [230, 240, 220, 255]);
            fill_rect(&mut px, 22, 30, 4, 6, [255, 210, 60, 255]);
        }
        ItemIcon::Chip => {
            fill_rect(&mut px, 12, 14, 24, 20, [40, 20, 55, 255]);
            fill_rect(&mut px, 14, 16, 20, 16, [180, 60, 220, 255]);
            hatch(&mut px, 14, 16, 20, 16, [90, 20, 120, 255], 3);
            fill_rect(&mut px, 10, 18, 4, 3, [220, 180, 255, 255]);
            fill_rect(&mut px, 34, 22, 4, 3, [220, 180, 255, 255]);
            fill_rect(&mut px, 10, 26, 4, 3, [220, 180, 255, 255]);
        }
        ItemIcon::Sidearm => {
            fill_rect(&mut px, 10, 22, 26, 8, [70, 70, 80, 255]);
            fill_rect(&mut px, 30, 20, 10, 6, [50, 50, 58, 255]);
            fill_rect(&mut px, 12, 28, 8, 10, [90, 70, 50, 255]);
            fill_rect(&mut px, 34, 18, 4, 4, [200, 200, 120, 255]);
        }
        ItemIcon::Scatter => {
            fill_rect(&mut px, 8, 20, 30, 10, [60, 60, 70, 255]);
            fill_rect(&mut px, 6, 18, 8, 14, [80, 80, 90, 255]);
            fill_rect(&mut px, 10, 28, 8, 10, [70, 55, 40, 255]);
            fill_rect(&mut px, 32, 16, 10, 6, [40, 40, 48, 255]);
            fill_rect(&mut px, 34, 22, 8, 4, [40, 40, 48, 255]);
        }
        ItemIcon::Assault => {
            fill_rect(&mut px, 6, 22, 34, 6, [55, 60, 70, 255]);
            fill_rect(&mut px, 28, 16, 6, 8, [90, 100, 80, 255]);
            fill_rect(&mut px, 8, 26, 8, 10, [70, 55, 40, 255]);
            fill_rect(&mut px, 36, 20, 8, 4, [180, 200, 120, 255]);
        }
        ItemIcon::Heavy => {
            fill_rect(&mut px, 6, 18, 32, 12, [50, 52, 60, 255]);
            fill_rect(&mut px, 10, 12, 14, 10, [70, 72, 80, 255]);
            fill_rect(&mut px, 30, 14, 12, 16, [40, 42, 50, 255]);
            hatch(&mut px, 6, 18, 32, 12, [30, 30, 36, 255], 3);
            fill_rect(&mut px, 8, 28, 10, 8, [65, 50, 35, 255]);
            fill_ellipse(&mut px, 38, 22, 6, 6, [120, 70, 35, 255]);
        }
        ItemIcon::NadeFrag => {
            fill_ellipse(&mut px, 24, 26, 12, 12, [70, 90, 40, 255]);
            fill_rect(&mut px, 20, 12, 8, 8, [120, 120, 80, 255]);
            fill_rect(&mut px, 26, 10, 6, 4, [200, 180, 60, 255]);
            hatch(&mut px, 14, 18, 20, 18, [40, 55, 25, 255], 3);
        }
        ItemIcon::NadeSticky => {
            fill_ellipse(&mut px, 24, 26, 12, 12, [140, 40, 150, 255]);
            fill_rect(&mut px, 20, 12, 8, 8, [90, 30, 100, 255]);
            fill_ellipse(&mut px, 18, 30, 3, 3, [220, 120, 240, 255]);
            fill_ellipse(&mut px, 30, 22, 3, 3, [220, 120, 240, 255]);
        }
        ItemIcon::NadeCluster => {
            fill_ellipse(&mut px, 24, 24, 11, 11, [180, 80, 30, 255]);
            fill_ellipse(&mut px, 16, 18, 5, 5, [220, 120, 40, 255]);
            fill_ellipse(&mut px, 32, 18, 5, 5, [220, 120, 40, 255]);
            fill_ellipse(&mut px, 24, 34, 5, 5, [220, 120, 40, 255]);
        }
        ItemIcon::NadeConc => {
            fill_ellipse(&mut px, 24, 26, 12, 12, [40, 120, 150, 255]);
            fill_rect(&mut px, 20, 12, 8, 8, [80, 180, 210, 255]);
            fill_ellipse(&mut px, 24, 26, 5, 5, [200, 240, 255, 255]);
        }
        ItemIcon::Terminal => {
            // CRT chassis
            fill_rect(&mut px, 6, 6, 36, 30, [35, 40, 38, 255]);
            fill_rect(&mut px, 8, 8, 32, 24, [10, 18, 14, 255]);
            // Screen glow + scan
            fill_rect(&mut px, 10, 10, 28, 20, [20, 60, 35, 255]);
            hatch(&mut px, 10, 10, 28, 20, [30, 120, 70, 255], 2);
            fill_rect(&mut px, 12, 12, 24, 3, [60, 220, 120, 255]);
            fill_rect(&mut px, 12, 17, 18, 2, [40, 160, 90, 255]);
            fill_rect(&mut px, 12, 21, 14, 2, [40, 160, 90, 255]);
            fill_rect(&mut px, 12, 25, 20, 2, [255, 180, 50, 255]);
            // Bezel lights
            fill_rect(&mut px, 10, 32, 3, 2, [80, 255, 120, 255]);
            fill_rect(&mut px, 15, 32, 3, 2, [255, 80, 60, 255]);
            // Neck + base
            fill_rect(&mut px, 20, 36, 8, 4, [45, 50, 48, 255]);
            fill_rect(&mut px, 12, 40, 24, 5, [30, 34, 32, 255]);
        }
        ItemIcon::Chainsaw => paint_chainsaw(&mut px),
        ItemIcon::Fist => paint_fist(&mut px),
        ItemIcon::Coin => {
            fill_ellipse(&mut px, 24, 24, 14, 14, [140, 100, 20, 255]);
            fill_ellipse(&mut px, 24, 24, 11, 11, [230, 190, 50, 255]);
            fill_ellipse(&mut px, 24, 24, 6, 6, [255, 230, 120, 255]);
            fill_rect(&mut px, 22, 18, 4, 12, [140, 100, 20, 255]);
        }
        ItemIcon::Xp => {
            fill_rect(&mut px, 22, 8, 4, 32, [200, 150, 30, 255]);
            fill_rect(&mut px, 8, 22, 32, 4, [200, 150, 30, 255]);
            fill_ellipse(&mut px, 24, 24, 10, 10, [255, 200, 60, 255]);
            fill_ellipse(&mut px, 24, 24, 5, 5, [40, 30, 10, 255]);
        }
        ItemIcon::Dash => {
            fill_rect(&mut px, 8, 18, 10, 4, [60, 180, 220, 255]);
            fill_rect(&mut px, 14, 22, 10, 4, [80, 210, 240, 255]);
            fill_rect(&mut px, 20, 26, 10, 4, [120, 230, 255, 255]);
            fill_rect(&mut px, 28, 16, 12, 16, [40, 100, 130, 255]);
            fill_rect(&mut px, 30, 18, 8, 12, [100, 220, 255, 255]);
        }
        ItemIcon::Skull => {
            fill_ellipse(&mut px, 24, 20, 12, 12, [210, 220, 200, 255]);
            fill_rect(&mut px, 16, 28, 16, 10, [180, 190, 170, 255]);
            fill_ellipse(&mut px, 18, 20, 3, 4, [20, 25, 20, 255]);
            fill_ellipse(&mut px, 30, 20, 3, 4, [20, 25, 20, 255]);
            fill_rect(&mut px, 22, 26, 4, 3, [20, 25, 20, 255]);
            fill_rect(&mut px, 18, 34, 3, 4, [20, 25, 20, 255]);
            fill_rect(&mut px, 23, 34, 3, 4, [20, 25, 20, 255]);
            fill_rect(&mut px, 28, 34, 3, 4, [20, 25, 20, 255]);
        }
        ItemIcon::Clock => {
            fill_ellipse(&mut px, 24, 24, 14, 14, [50, 80, 70, 255]);
            fill_ellipse(&mut px, 24, 24, 11, 11, [20, 40, 35, 255]);
            fill_rect(&mut px, 23, 14, 2, 10, [80, 220, 140, 255]);
            fill_rect(&mut px, 23, 23, 8, 2, [200, 240, 180, 255]);
            fill_rect(&mut px, 22, 8, 4, 4, [180, 200, 160, 255]);
        }
    }
    nearest_image(px)
}

/// Compact HUD fist glyph (not foreshortened).
fn paint_fist(px: &mut [u8]) {
    let skin = [210, 160, 120, 255];
    let mid = [180, 120, 90, 255];
    let dark = [120, 75, 55, 255];
    let knuckle = [235, 200, 170, 255];
    fill_rect(px, 18, 34, 14, 10, dark);
    fill_rect(px, 19, 32, 12, 4, [60, 55, 50, 255]);
    fill_rect(px, 14, 18, 22, 16, skin);
    fill_rect(px, 16, 20, 18, 12, mid);
    fill_rect(px, 8, 20, 7, 12, skin);
    fill_rect(px, 9, 22, 5, 8, mid);
    fill_rect(px, 15, 10, 5, 10, skin);
    fill_rect(px, 21, 8, 5, 12, skin);
    fill_rect(px, 27, 8, 5, 12, skin);
    fill_rect(px, 33, 10, 5, 10, skin);
    fill_rect(px, 16, 10, 3, 3, knuckle);
    fill_rect(px, 22, 8, 3, 3, knuckle);
    fill_rect(px, 28, 8, 3, 3, knuckle);
    fill_rect(px, 34, 10, 3, 3, knuckle);
    fill_rect(px, 20, 24, 12, 2, dark);
    hatch(px, 14, 18, 22, 16, dark, 6);
}

/// Compact HUD chainsaw glyph (side silhouette).
fn paint_chainsaw(px: &mut [u8]) {
    let body = [200, 70, 35, 255];
    let body_hi = [240, 120, 50, 255];
    let bar = [70, 75, 70, 255];
    let bar_hi = [120, 125, 115, 255];
    let tooth = [230, 220, 180, 255];
    let grip = [40, 40, 38, 255];
    fill_rect(px, 2, 18, 30, 10, bar);
    fill_rect(px, 4, 20, 26, 6, bar_hi);
    for i in 0..9 {
        let x = 4 + i * 3;
        fill_rect(px, x, 16, 2, 3, tooth);
        fill_rect(px, x + 1, 27, 2, 3, tooth);
    }
    fill_rect(px, 28, 12, 16, 22, body);
    fill_rect(px, 30, 14, 12, 10, body_hi);
    fill_rect(px, 32, 16, 6, 4, [30, 30, 28, 255]);
    fill_rect(px, 36, 30, 8, 10, grip);
    fill_rect(px, 24, 26, 6, 8, grip);
    fill_rect(px, 40, 14, 4, 6, [255, 200, 60, 255]);
    hatch(px, 28, 12, 16, 22, [140, 40, 20, 255], 5);
}

/// Doom 2 FP fist: wrist near/bottom-left, knuckles taper up-right into the scene.
fn paint_view_fist() -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let skin = [210, 160, 120, 255];
    let mid = [180, 120, 90, 255];
    let dark = [110, 70, 50, 255];
    let knuckle = [235, 200, 170, 255];
    let cuff = [55, 50, 45, 255];
    // Near wrist / sleeve (large)
    fill_taper(&mut px, n, 18, 58, 28, 42, 18.0, 14.0, cuff);
    fill_taper(&mut px, n, 22, 54, 30, 40, 14.0, 12.0, dark);
    // Palm block foreshortened toward knuckles
    fill_taper(&mut px, n, 26, 44, 38, 22, 16.0, 10.0, skin);
    fill_taper(&mut px, n, 28, 42, 36, 24, 12.0, 8.0, mid);
    // Thumb tucked along near edge
    fill_taper(&mut px, n, 14, 40, 24, 28, 7.0, 4.0, skin);
    fill_taper(&mut px, n, 16, 38, 22, 30, 4.0, 3.0, mid);
    // Knuckle row (smaller / farther) pointing into scene
    for (i, (ox, oy)) in [(0, 0), (5, -2), (10, -3), (15, -1)].iter().enumerate() {
        let cx = 34 + ox;
        let cy = 18 + oy;
        let r = 4 - (i as i32 / 2);
        fill_ellipse_n(&mut px, n, cx, cy, r + 1, r, skin);
        fill_ellipse_n(&mut px, n, cx, cy - 1, 2, 2, knuckle);
    }
    // Crease shadow for volume
    fill_taper(&mut px, n, 30, 36, 36, 26, 2.0, 1.0, dark);
    nearest_image_n(px, n)
}

/// Doom 2 FP chainsaw: housing near/bottom-left, bar tapers up-right away from camera.
fn paint_view_chainsaw() -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let body = [200, 70, 35, 255];
    let body_hi = [240, 120, 50, 255];
    let body_lo = [140, 40, 20, 255];
    let bar = [70, 75, 70, 255];
    let bar_hi = [130, 135, 125, 255];
    let tooth = [230, 220, 180, 255];
    let grip = [40, 40, 38, 255];
    // Guide bar foreshortened toward tip
    fill_taper(&mut px, n, 10, 18, 36, 36, 5.0, 11.0, bar);
    fill_taper(&mut px, n, 12, 16, 34, 34, 2.5, 6.0, bar_hi);
    for i in 0..8 {
        let t = i as f32 / 7.0;
        let x = (10.0 + 26.0 * t).round() as i32;
        let y = (18.0 + 18.0 * t).round() as i32;
        let s = (2.0 + t * 1.5).round() as i32;
        fill_rect_n(&mut px, n, x, y - s - 1, s, 2, tooth);
        fill_rect_n(&mut px, n, x + 1, y + s, s, 2, tooth);
    }
    // Engine housing (near / large) with top face
    fill_taper(&mut px, n, 34, 28, 48, 48, 16.0, 20.0, body);
    fill_taper(&mut px, n, 36, 26, 46, 42, 8.0, 12.0, body_hi);
    fill_taper(&mut px, n, 38, 40, 48, 52, 6.0, 8.0, body_lo);
    fill_rect_n(&mut px, n, 40, 32, 6, 4, [30, 30, 28, 255]);
    fill_rect_n(&mut px, n, 50, 28, 4, 5, [255, 200, 60, 255]);
    // Grips
    fill_taper(&mut px, n, 42, 48, 52, 58, 6.0, 7.0, grip);
    fill_taper(&mut px, n, 30, 40, 36, 50, 5.0, 6.0, grip);
    nearest_image_n(px, n)
}

/// Doom 2 FP gun: grip near (bottom-right), barrel tapers up-left into the scene.
fn paint_gun(kind: WeaponKind) -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let dark = [30, 34, 32, 255];
    let mid = [70, 80, 75, 255];
    let light = [150, 160, 150, 255];
    let shade = [45, 52, 48, 255];
    let accent = [220, 180, 60, 255];
    let glow = [80, 220, 140, 255];
    let hand = [195, 145, 110, 255];
    let hand_d = [140, 95, 70, 255];

    // Shared Doom FP skeleton: tip (far) -> receiver -> grip (near) + hand.
    let (tip, grip, body_w0, body_w1, grip_len) = match kind {
        WeaponKind::Pistol | WeaponKind::Revolver => ((10, 14), (44, 42), 4.0, 10.0, 14),
        WeaponKind::HandCannon => ((8, 12), (46, 44), 5.5, 12.0, 16),
        WeaponKind::Smg => ((6, 16), (46, 42), 4.5, 11.0, 14),
        WeaponKind::Rifle | WeaponKind::Sniper => ((4, 12), (48, 44), 3.5, 10.0, 14),
        WeaponKind::Shotgun | WeaponKind::SuperShotgun => ((4, 14), (48, 44), 5.0, 12.0, 15),
        WeaponKind::Plasma | WeaponKind::Flamethrower => ((8, 14), (46, 44), 7.0, 14.0, 14),
        WeaponKind::Launcher => ((8, 12), (46, 44), 8.0, 15.0, 15),
        WeaponKind::Minigun => ((6, 14), (48, 46), 8.0, 16.0, 14),
        WeaponKind::Bfg => ((6, 12), (48, 46), 10.0, 18.0, 16),
    };
    let (tx, ty) = tip;
    let (gx, gy) = grip;

    // Underside shadow (gives thickness)
    fill_taper(
        &mut px,
        n,
        tx + 2,
        ty + 3,
        gx + 1,
        gy + 3,
        body_w0 * 0.7,
        body_w1 * 0.85,
        shade,
    );
    // Main receiver / barrel taper
    fill_taper(&mut px, n, tx, ty, gx, gy, body_w0, body_w1, mid);
    // Top face highlight (3/4 look — weapon pointing away)
    fill_taper(
        &mut px,
        n,
        tx,
        ty - 2,
        gx - 2,
        gy - 3,
        body_w0 * 0.45,
        body_w1 * 0.4,
        light,
    );

    match kind {
        WeaponKind::Pistol => {
            fill_taper(&mut px, n, tx, ty, tx + 10, ty + 6, 2.0, 4.0, light);
            fill_rect_n(&mut px, n, gx - 2, gy - 8, 5, 4, accent);
        }
        WeaponKind::Revolver => {
            fill_ellipse_n(&mut px, n, gx - 8, gy - 6, 7, 7, light);
            fill_ellipse_n(&mut px, n, gx - 8, gy - 6, 4, 4, shade);
            fill_taper(&mut px, n, tx, ty, tx + 12, ty + 5, 2.0, 3.5, light);
        }
        WeaponKind::HandCannon => {
            fill_taper(&mut px, n, tx, ty, tx + 14, ty + 8, 3.5, 6.0, light);
            fill_rect_n(&mut px, n, gx - 6, gy - 12, 7, 5, accent);
        }
        WeaponKind::Smg => {
            fill_taper(&mut px, n, gx - 10, gy + 2, gx - 6, gy + 14, 3.0, 4.0, dark);
            fill_rect_n(&mut px, n, gx - 4, gy - 10, 8, 4, accent);
            fill_taper(&mut px, n, tx, ty, tx + 12, ty + 5, 2.0, 3.5, light);
        }
        WeaponKind::Rifle => {
            fill_taper(&mut px, n, tx - 2, ty, gx - 8, gy - 2, 2.5, 5.0, light);
            fill_rect_n(&mut px, n, gx - 12, gy - 14, 10, 5, accent);
            fill_taper(&mut px, n, gx - 6, gy + 2, gx - 2, gy + 12, 2.5, 3.5, dark);
        }
        WeaponKind::Shotgun => {
            fill_taper(&mut px, n, tx, ty - 2, gx - 4, gy - 2, 2.5, 4.5, light);
            fill_taper(&mut px, n, tx, ty + 3, gx - 4, gy + 4, 2.5, 4.5, shade);
            fill_rect_n(&mut px, n, gx - 10, gy - 12, 8, 5, accent);
        }
        WeaponKind::SuperShotgun => {
            fill_taper(&mut px, n, tx, ty - 4, gx - 4, gy - 4, 2.5, 5.0, light);
            fill_taper(&mut px, n, tx, ty + 4, gx - 4, gy + 5, 2.5, 5.0, mid);
            fill_rect_n(&mut px, n, gx - 8, gy - 14, 8, 5, accent);
        }
        WeaponKind::Plasma => {
            fill_ellipse_n(&mut px, n, tx + 4, ty + 2, 6, 5, glow);
            fill_taper(&mut px, n, tx + 2, ty, gx - 6, gy - 2, 4.0, 8.0, light);
            fill_rect_n(&mut px, n, gx - 10, gy - 12, 9, 5, accent);
        }
        WeaponKind::Flamethrower => {
            fill_ellipse_n(&mut px, n, tx + 3, ty + 2, 6, 5, [255, 140, 40, 255]);
            fill_taper(&mut px, n, gx - 14, gy - 2, gx - 4, gy + 8, 6.0, 8.0, mid);
            fill_rect_n(&mut px, n, gx - 8, gy - 12, 8, 5, accent);
        }
        WeaponKind::Sniper => {
            fill_taper(&mut px, n, tx - 2, ty, gx - 10, gy - 4, 2.0, 4.0, light);
            fill_rect_n(&mut px, n, gx - 16, gy - 16, 12, 6, accent);
            fill_rect_n(&mut px, n, gx - 14, gy - 14, 8, 3, light);
            fill_taper(&mut px, n, gx - 4, gy + 2, gx, gy + 12, 2.0, 3.0, dark);
        }
        WeaponKind::Launcher => {
            fill_ellipse_n(&mut px, n, tx + 4, ty + 2, 7, 6, light);
            fill_ellipse_n(&mut px, n, tx + 4, ty + 2, 3, 3, shade);
            fill_rect_n(&mut px, n, gx - 10, gy - 12, 9, 5, accent);
        }
        WeaponKind::Minigun => {
            for i in 0..4 {
                let oy = -4 + i * 3;
                fill_taper(
                    &mut px,
                    n,
                    tx,
                    ty + oy,
                    tx + 16,
                    ty + 8 + oy,
                    1.5,
                    2.5,
                    light,
                );
            }
            fill_rect_n(&mut px, n, gx - 10, gy - 14, 9, 5, accent);
        }
        WeaponKind::Bfg => {
            fill_ellipse_n(&mut px, n, tx + 6, ty + 2, 9, 8, glow);
            fill_ellipse_n(&mut px, n, tx + 6, ty + 2, 4, 4, light);
            fill_taper(&mut px, n, tx + 8, ty, gx - 4, gy - 2, 6.0, 12.0, mid);
            fill_rect_n(&mut px, n, gx - 12, gy - 14, 10, 6, accent);
            hatch_n(&mut px, n, gx - 20, gy - 10, 18, 14, shade, 5);
        }
    }

    // Vertical grip (near) + holding hand for Doom depth cue
    fill_taper(
        &mut px,
        n,
        gx - 2,
        gy,
        gx + 2,
        gy + grip_len,
        body_w1 * 0.55,
        body_w1 * 0.7,
        dark,
    );
    fill_taper(
        &mut px,
        n,
        gx - 6,
        gy + 4,
        gx + 6,
        gy + grip_len + 4,
        8.0,
        11.0,
        hand,
    );
    fill_taper(
        &mut px,
        n,
        gx - 4,
        gy + 6,
        gx + 4,
        gy + grip_len + 2,
        5.0,
        7.0,
        hand_d,
    );
    nearest_image_n(px, n)
}

fn nearest_image(px: Vec<u8>) -> Image {
    nearest_image_n(px, N)
}

fn nearest_image_n(px: Vec<u8>, n: usize) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: n as u32,
            height: n as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

fn idx_n(n: usize, x: i32, y: i32) -> Option<usize> {
    if (0..n as i32).contains(&x) && (0..n as i32).contains(&y) {
        Some(((y as usize) * n + x as usize) * 4)
    } else {
        None
    }
}

fn put_n(px: &mut [u8], n: usize, x: i32, y: i32, rgba: [u8; 4]) {
    if let Some(i) = idx_n(n, x, y) {
        px[i..i + 4].copy_from_slice(&rgba);
    }
}

fn put(px: &mut [u8], x: i32, y: i32, rgba: [u8; 4]) {
    put_n(px, N, x, y, rgba);
}

fn fill_rect_n(px: &mut [u8], n: usize, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    for yy in y..y + h {
        for xx in x..x + w {
            put_n(px, n, xx, yy, rgba);
        }
    }
}

fn fill_rect(px: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    fill_rect_n(px, N, x, y, w, h, rgba);
}

fn fill_ellipse_n(px: &mut [u8], n: usize, cx: i32, cy: i32, rx: i32, ry: i32, rgba: [u8; 4]) {
    let rx2 = (rx * rx).max(1);
    let ry2 = (ry * ry).max(1);
    for yy in (cy - ry)..=(cy + ry) {
        for xx in (cx - rx)..=(cx + rx) {
            let dx = xx - cx;
            let dy = yy - cy;
            if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                put_n(px, n, xx, yy, rgba);
            }
        }
    }
}

fn fill_ellipse(px: &mut [u8], cx: i32, cy: i32, rx: i32, ry: i32, rgba: [u8; 4]) {
    fill_ellipse_n(px, N, cx, cy, rx, ry, rgba);
}

/// Soft tapered stroke (far width `w0` → near width `w1`) for Doom foreshortening.
#[allow(clippy::too_many_arguments)]
fn fill_taper(
    px: &mut [u8],
    n: usize,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    w0: f32,
    w1: f32,
    rgba: [u8; 4],
) {
    let dx = (x1 - x0) as f32;
    let dy = (y1 - y0) as f32;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let steps = len.ceil() as i32;
    let nx = -dy / len;
    let ny = dx / len;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let cx = x0 as f32 + dx * t;
        let cy = y0 as f32 + dy * t;
        let hw = (w0 + (w1 - w0) * t) * 0.5;
        let samples = (hw * 2.0).ceil() as i32 + 1;
        for s in -samples..=samples {
            let f = s as f32;
            if f.abs() <= hw {
                put_n(
                    px,
                    n,
                    (cx + nx * f).round() as i32,
                    (cy + ny * f).round() as i32,
                    rgba,
                );
            }
        }
    }
}

fn put_cross(px: &mut [u8], cx: i32, cy: i32, r: i32, rgba: [u8; 4]) {
    for i in -r..=r {
        put(px, cx + i, cy, rgba);
        put(px, cx, cy + i, rgba);
    }
}

#[allow(clippy::too_many_arguments)]
fn hatch_n(px: &mut [u8], n: usize, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4], step: i32) {
    let step = step.max(2);
    for yy in y..y + h {
        for xx in x..x + w {
            if (xx + yy) % step == 0 {
                put_n(px, n, xx, yy, rgba);
            }
        }
    }
}

fn hatch(px: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4], step: i32) {
    hatch_n(px, N, x, y, w, h, rgba, step);
}
