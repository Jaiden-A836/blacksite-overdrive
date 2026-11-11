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

    /// Doom-style FP framing: unique footprint per weapon.
    pub fn gun_view_size(&self, kind: WeaponKind) -> Vec2 {
        gun_view_size_for(kind)
    }
}

/// Camera-local barrel tip on the gun quad (matches `paint_gun` tip pixels).
pub fn gun_barrel_offset(kind: WeaponKind) -> Vec3 {
    let size = gun_view_size_for(kind);
    let (tx, ty) = gun_tip_px(kind);
    let n = VIEW_N as f32;
    let lx = ((tx as f32 + 0.5) / n - 0.5) * size.x;
    let ly = (0.5 - (ty as f32 + 0.5) / n) * size.y;
    // Slightly forward of the card so shots clear the sprite face.
    Vec3::new(lx, ly, -0.05)
}

fn gun_view_size_for(kind: WeaponKind) -> Vec2 {
    match kind {
        WeaponKind::Pistol => Vec2::new(0.52, 0.54),
        WeaponKind::Revolver => Vec2::new(0.58, 0.56),
        WeaponKind::HandCannon => Vec2::new(0.68, 0.62),
        WeaponKind::Smg => Vec2::new(0.72, 0.60),
        WeaponKind::Rifle => Vec2::new(0.88, 0.58),
        WeaponKind::Shotgun => Vec2::new(0.82, 0.60),
        WeaponKind::SuperShotgun => Vec2::new(0.84, 0.62),
        WeaponKind::Plasma => Vec2::new(0.78, 0.66),
        WeaponKind::Flamethrower => Vec2::new(0.80, 0.70),
        WeaponKind::Sniper => Vec2::new(0.98, 0.54),
        WeaponKind::Launcher => Vec2::new(0.80, 0.68),
        WeaponKind::Minigun => Vec2::new(0.90, 0.72),
        WeaponKind::Bfg => Vec2::new(0.96, 0.76),
    }
}

/// Painted muzzle / tip pixel (top-left origin on the VIEW_N canvas).
fn gun_tip_px(kind: WeaponKind) -> (i32, i32) {
    match kind {
        WeaponKind::Pistol => (10, 14),
        WeaponKind::Revolver => (8, 16),
        WeaponKind::HandCannon => (6, 12),
        WeaponKind::Smg => (6, 18),
        WeaponKind::Rifle => (2, 14),
        WeaponKind::Shotgun => (4, 16),
        WeaponKind::SuperShotgun => (4, 14),
        WeaponKind::Plasma => (8, 14),
        WeaponKind::Flamethrower => (6, 14),
        WeaponKind::Sniper => (1, 12),
        WeaponKind::Launcher => (6, 14),
        WeaponKind::Minigun => (4, 14),
        WeaponKind::Bfg => (6, 12),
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
    let skin = [220, 170, 125, 255];
    let mid = [185, 125, 90, 255];
    let dark = [115, 70, 50, 255];
    let knuckle = [245, 210, 175, 255];
    let cuff = [50, 48, 44, 255];
    fill_rect(px, 16, 34, 18, 12, cuff);
    fill_rect(px, 18, 32, 14, 4, dark);
    fill_rect(px, 12, 16, 26, 18, skin);
    fill_rect(px, 14, 18, 22, 14, mid);
    fill_rect(px, 6, 18, 8, 14, skin);
    fill_rect(px, 7, 20, 6, 10, mid);
    // Four clear knuckle columns
    for (i, x) in [14, 21, 28, 35].iter().enumerate() {
        let h = 12 + (i % 2) as i32;
        fill_rect(px, *x, 8, 6, h, skin);
        fill_rect(px, *x + 1, 8, 4, 3, knuckle);
        fill_rect(px, *x + 1, 14, 4, 1, dark);
    }
    fill_rect(px, 18, 24, 14, 2, dark);
    hatch(px, 12, 16, 26, 18, dark, 6);
}

/// Compact HUD chainsaw glyph (side silhouette).
fn paint_chainsaw(px: &mut [u8]) {
    let body = [220, 80, 35, 255];
    let body_hi = [255, 140, 55, 255];
    let bar = [55, 60, 55, 255];
    let bar_hi = [140, 145, 130, 255];
    let tooth = [245, 235, 190, 255];
    let grip = [35, 35, 34, 255];
    fill_rect(px, 1, 17, 32, 12, bar);
    fill_rect(px, 3, 19, 28, 8, bar_hi);
    for i in 0..10 {
        let x = 3 + i * 3;
        fill_rect(px, x, 14, 2, 4, tooth);
        fill_rect(px, x + 1, 28, 2, 4, tooth);
    }
    fill_rect(px, 26, 10, 18, 26, body);
    fill_rect(px, 28, 12, 14, 12, body_hi);
    fill_rect(px, 30, 14, 8, 5, [25, 25, 24, 255]);
    fill_rect(px, 34, 30, 9, 12, grip);
    fill_rect(px, 22, 26, 7, 10, grip);
    fill_rect(px, 38, 12, 5, 7, [255, 210, 50, 255]);
    hatch(px, 26, 10, 18, 26, [150, 45, 20, 255], 5);
}

/// Doom 2 FP fist: chunky wrist near camera, clear knuckles tapering into the scene.
fn paint_view_fist() -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let skin = [220, 170, 125, 255];
    let mid = [185, 125, 90, 255];
    let dark = [110, 70, 50, 255];
    let knuckle = [245, 210, 175, 255];
    let cuff = [48, 46, 42, 255];
    let cuff_hi = [75, 72, 66, 255];
    // Oversized near cuff / wrist
    fill_taper(&mut px, n, 12, 60, 26, 40, 22.0, 16.0, cuff);
    fill_taper(&mut px, n, 14, 58, 24, 42, 10.0, 8.0, cuff_hi);
    fill_taper(&mut px, n, 18, 52, 28, 38, 16.0, 13.0, dark);
    // Palm mass
    fill_taper(&mut px, n, 22, 44, 40, 20, 18.0, 12.0, skin);
    fill_taper(&mut px, n, 24, 42, 38, 22, 14.0, 9.0, mid);
    fill_taper(&mut px, n, 28, 38, 36, 26, 3.0, 2.0, dark);
    // Thumb along near edge
    fill_taper(&mut px, n, 10, 42, 22, 26, 9.0, 5.0, skin);
    fill_taper(&mut px, n, 12, 40, 20, 28, 5.0, 3.0, mid);
    // Four readable knuckles (far / smaller)
    for (i, (ox, oy)) in [(0, 0), (6, -3), (12, -4), (18, -2)].iter().enumerate() {
        let cx = 32 + ox;
        let cy = 16 + oy;
        let r = 5 - (i as i32 / 2);
        fill_ellipse_n(&mut px, n, cx, cy, r + 1, r, skin);
        fill_ellipse_n(&mut px, n, cx, cy - 1, 3, 2, knuckle);
        fill_ellipse_n(&mut px, n, cx + 1, cy + 1, 2, 1, dark);
    }
    nearest_image_n(px, n)
}

/// Doom 2 FP chainsaw: big orange housing + long toothed bar pointing into the scene.
fn paint_view_chainsaw() -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let body = [220, 80, 35, 255];
    let body_hi = [255, 145, 55, 255];
    let body_lo = [140, 40, 20, 255];
    let bar = [55, 60, 55, 255];
    let bar_hi = [145, 150, 135, 255];
    let tooth = [245, 235, 190, 255];
    let grip = [35, 35, 34, 255];
    // Long guide bar (far tip upper-left)
    fill_taper(&mut px, n, 4, 12, 34, 34, 4.0, 12.0, bar);
    fill_taper(&mut px, n, 6, 10, 32, 32, 2.0, 7.0, bar_hi);
    for i in 0..10 {
        let t = i as f32 / 9.0;
        let x = (4.0 + 30.0 * t).round() as i32;
        let y = (12.0 + 22.0 * t).round() as i32;
        let s = (2.0 + t * 2.0).round() as i32;
        fill_rect_n(&mut px, n, x, y - s - 1, s.max(2), 2, tooth);
        fill_rect_n(&mut px, n, x + 1, y + s, s.max(2), 2, tooth);
    }
    // Engine housing (near / large) with clear orange read
    fill_taper(&mut px, n, 30, 26, 52, 52, 18.0, 22.0, body);
    fill_taper(&mut px, n, 32, 24, 50, 44, 9.0, 14.0, body_hi);
    fill_taper(&mut px, n, 36, 40, 52, 56, 7.0, 9.0, body_lo);
    fill_rect_n(&mut px, n, 38, 30, 8, 5, [25, 25, 24, 255]);
    fill_rect_n(&mut px, n, 52, 26, 5, 6, [255, 210, 50, 255]);
    fill_rect_n(&mut px, n, 36, 36, 10, 2, [255, 200, 80, 255]);
    // Grips
    fill_taper(&mut px, n, 44, 50, 56, 60, 7.0, 8.0, grip);
    fill_taper(&mut px, n, 26, 38, 34, 52, 6.0, 7.0, grip);
    nearest_image_n(px, n)
}

/// Doom 2 FP gun: grip near (bottom-right), barrel tapers up-left into the scene.
fn paint_gun(kind: WeaponKind) -> Image {
    let n = VIEW_N;
    let mut px = vec![0u8; n * n * 4];
    let dark = [28, 32, 30, 255];
    let mid = [85, 95, 88, 255];
    let light = [175, 185, 170, 255];
    let shade = [48, 55, 50, 255];
    let accent = [240, 195, 55, 255];
    let glow = [90, 240, 150, 255];
    let hand = [210, 155, 115, 255];
    let hand_d = [145, 95, 70, 255];
    let hole = [12, 12, 14, 255];
    let (tx, ty) = gun_tip_px(kind);

    // Unique skeleton per weapon so silhouettes don't collide.
    let (gx, gy, body_w0, body_w1, grip_len) = match kind {
        WeaponKind::Pistol => (44, 42, 3.5, 9.0, 14),
        WeaponKind::Revolver => (46, 44, 4.0, 11.0, 15),
        WeaponKind::HandCannon => (48, 46, 6.5, 14.0, 17),
        WeaponKind::Smg => (48, 42, 5.0, 13.0, 14),
        WeaponKind::Rifle => (50, 44, 3.5, 11.0, 15),
        WeaponKind::Shotgun => (50, 44, 5.5, 13.0, 16),
        WeaponKind::SuperShotgun => (50, 46, 7.0, 15.0, 16),
        WeaponKind::Plasma => (48, 44, 7.5, 15.0, 15),
        WeaponKind::Flamethrower => (48, 46, 8.0, 16.0, 15),
        WeaponKind::Sniper => (52, 42, 2.5, 10.0, 14),
        WeaponKind::Launcher => (48, 46, 9.0, 16.0, 16),
        WeaponKind::Minigun => (50, 48, 10.0, 18.0, 15),
        WeaponKind::Bfg => (50, 48, 12.0, 20.0, 17),
    };

    // Underside + body + top highlight (shared depth cue, per-weapon widths).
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
    fill_taper(&mut px, n, tx, ty, gx, gy, body_w0, body_w1, mid);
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
            // Short slide + thin barrel + block sight.
            fill_taper(&mut px, n, tx, ty, tx + 14, ty + 8, 2.0, 5.0, light);
            fill_rect_n(&mut px, n, gx - 14, gy - 6, 14, 6, mid);
            fill_rect_n(&mut px, n, gx - 12, gy - 8, 4, 3, accent);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 2, hole);
        }
        WeaponKind::Revolver => {
            // Fat cylinder mid-frame, short tube.
            fill_ellipse_n(&mut px, n, gx - 12, gy - 4, 8, 8, light);
            fill_ellipse_n(&mut px, n, gx - 12, gy - 4, 5, 5, shade);
            fill_ellipse_n(&mut px, n, gx - 12, gy - 4, 2, 2, dark);
            fill_taper(&mut px, n, tx, ty, gx - 16, gy - 2, 2.5, 4.0, light);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 2, hole);
            fill_rect_n(&mut px, n, gx - 2, gy - 2, 4, 8, [120, 80, 45, 255]);
        }
        WeaponKind::HandCannon => {
            // Oversized blocky slide + huge bore.
            fill_taper(&mut px, n, tx, ty, gx - 8, gy - 2, 5.0, 10.0, light);
            fill_rect_n(&mut px, n, gx - 18, gy - 10, 18, 10, mid);
            fill_rect_n(&mut px, n, gx - 16, gy - 12, 6, 4, accent);
            fill_ellipse_n(&mut px, n, tx, ty, 4, 3, hole);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 1, light);
        }
        WeaponKind::Smg => {
            // Boxy receiver, hanging mag, short compensator.
            fill_rect_n(&mut px, n, gx - 22, gy - 10, 22, 12, mid);
            fill_rect_n(&mut px, n, gx - 18, gy - 12, 10, 3, accent);
            fill_taper(&mut px, n, gx - 8, gy + 2, gx - 4, gy + 18, 4.0, 5.0, dark);
            fill_taper(&mut px, n, tx, ty, tx + 10, ty + 4, 2.0, 4.5, light);
            fill_rect_n(&mut px, n, tx, ty - 1, 5, 3, shade);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 2, hole);
        }
        WeaponKind::Rifle => {
            // Long thin barrel + stock + carry handle.
            fill_taper(&mut px, n, tx, ty, gx - 10, gy - 2, 2.0, 5.0, light);
            fill_rect_n(&mut px, n, gx - 14, gy - 12, 12, 5, accent);
            fill_rect_n(&mut px, n, gx - 12, gy - 16, 6, 5, mid);
            fill_taper(&mut px, n, gx - 4, gy + 2, gx + 6, gy + 14, 3.0, 5.0, dark);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 1, hole);
        }
        WeaponKind::Shotgun => {
            // Pump tube under barrel + thick receiver.
            fill_taper(&mut px, n, tx, ty - 2, gx - 6, gy - 2, 2.5, 5.0, light);
            fill_taper(&mut px, n, tx + 2, ty + 4, gx - 8, gy + 4, 2.5, 4.5, shade);
            fill_rect_n(&mut px, n, gx - 16, gy - 8, 12, 8, mid);
            fill_rect_n(&mut px, n, gx - 20, gy - 2, 8, 5, dark);
            fill_rect_n(&mut px, n, gx - 10, gy - 12, 8, 4, accent);
            fill_ellipse_n(&mut px, n, tx, ty, 3, 2, hole);
        }
        WeaponKind::SuperShotgun => {
            // Clear side-by-side double barrels.
            fill_taper(&mut px, n, tx, ty - 5, gx - 6, gy - 4, 2.5, 5.5, light);
            fill_taper(&mut px, n, tx, ty + 5, gx - 6, gy + 5, 2.5, 5.5, mid);
            fill_ellipse_n(&mut px, n, tx, ty - 5, 3, 2, hole);
            fill_ellipse_n(&mut px, n, tx, ty + 5, 3, 2, hole);
            fill_rect_n(&mut px, n, gx - 14, gy - 8, 12, 10, shade);
            fill_rect_n(&mut px, n, gx - 8, gy - 14, 8, 5, accent);
            fill_taper(
                &mut px,
                n,
                gx - 2,
                gy + 2,
                gx + 4,
                gy + 14,
                4.0,
                6.0,
                [110, 70, 40, 255],
            );
        }
        WeaponKind::Plasma => {
            // Glowing energy muzzle + curved tech body.
            fill_ellipse_n(&mut px, n, tx + 2, ty + 1, 7, 6, glow);
            fill_ellipse_n(&mut px, n, tx + 2, ty + 1, 3, 3, [200, 255, 220, 255]);
            fill_taper(&mut px, n, tx + 6, ty, gx - 4, gy - 2, 5.0, 11.0, light);
            fill_rect_n(&mut px, n, gx - 16, gy - 12, 12, 6, accent);
            hatch_n(&mut px, n, gx - 18, gy - 6, 14, 10, glow, 4);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 2, hole);
        }
        WeaponKind::Flamethrower => {
            // Fuel tank + hose + orange nozzle.
            let flame = [255, 140, 40, 255];
            fill_ellipse_n(&mut px, n, gx - 6, gy - 2, 10, 12, mid);
            fill_ellipse_n(&mut px, n, gx - 6, gy - 2, 6, 8, shade);
            fill_taper(&mut px, n, gx - 14, gy + 6, gx - 22, gy + 2, 2.0, 2.0, dark);
            fill_taper(&mut px, n, tx, ty, gx - 16, gy, 4.0, 8.0, mid);
            fill_ellipse_n(&mut px, n, tx + 2, ty + 1, 6, 5, flame);
            fill_ellipse_n(&mut px, n, tx, ty, 3, 2, [255, 220, 80, 255]);
            fill_rect_n(&mut px, n, gx - 10, gy - 14, 8, 5, accent);
        }
        WeaponKind::Sniper => {
            // Very long thin barrel + large scope tube.
            fill_taper(&mut px, n, tx, ty, gx - 8, gy - 2, 1.8, 4.5, light);
            fill_rect_n(&mut px, n, gx - 22, gy - 16, 16, 6, accent);
            fill_rect_n(&mut px, n, gx - 20, gy - 14, 12, 3, light);
            fill_ellipse_n(&mut px, n, gx - 22, gy - 13, 3, 3, shade);
            fill_ellipse_n(&mut px, n, gx - 6, gy - 13, 3, 3, shade);
            fill_taper(&mut px, n, gx - 2, gy + 2, gx + 4, gy + 14, 2.5, 4.0, dark);
            fill_ellipse_n(&mut px, n, tx, ty, 2, 1, hole);
        }
        WeaponKind::Launcher => {
            // Open tube muzzle + shoulder stock.
            fill_ellipse_n(&mut px, n, tx + 3, ty + 2, 8, 7, light);
            fill_ellipse_n(&mut px, n, tx + 3, ty + 2, 5, 4, shade);
            fill_ellipse_n(&mut px, n, tx + 3, ty + 2, 2, 2, hole);
            fill_taper(&mut px, n, tx + 8, ty + 2, gx - 2, gy, 8.0, 12.0, mid);
            fill_rect_n(&mut px, n, gx - 4, gy - 10, 10, 8, dark);
            fill_rect_n(&mut px, n, gx - 12, gy - 14, 9, 5, accent);
        }
        WeaponKind::Minigun => {
            // Multi-barrel cluster + ammo box.
            for i in 0..5 {
                let oy = -6 + i * 3;
                fill_taper(
                    &mut px,
                    n,
                    tx,
                    ty + oy,
                    tx + 18,
                    ty + 6 + oy,
                    1.4,
                    2.4,
                    if i % 2 == 0 { light } else { mid },
                );
            }
            fill_rect_n(&mut px, n, gx - 18, gy - 8, 14, 12, shade);
            fill_rect_n(&mut px, n, gx - 16, gy - 6, 10, 8, dark);
            fill_rect_n(&mut px, n, gx - 10, gy - 14, 9, 5, accent);
            fill_ellipse_n(&mut px, n, tx, ty, 3, 3, hole);
        }
        WeaponKind::Bfg => {
            // Huge glowing orb muzzle + vented chassis.
            fill_ellipse_n(&mut px, n, tx + 6, ty + 2, 10, 9, glow);
            fill_ellipse_n(&mut px, n, tx + 6, ty + 2, 5, 5, [180, 255, 210, 255]);
            fill_ellipse_n(&mut px, n, tx + 6, ty + 2, 2, 2, hole);
            fill_taper(&mut px, n, tx + 10, ty, gx - 2, gy - 2, 7.0, 14.0, mid);
            fill_rect_n(&mut px, n, gx - 14, gy - 14, 12, 7, accent);
            hatch_n(&mut px, n, gx - 22, gy - 8, 20, 16, glow, 4);
            fill_rect_n(&mut px, n, gx - 20, gy + 2, 6, 10, shade);
        }
    }

    // Near grip + holding hand (depth cue).
    fill_taper(
        &mut px,
        n,
        gx - 2,
        gy,
        gx + 3,
        gy + grip_len,
        body_w1 * 0.55,
        body_w1 * 0.75,
        dark,
    );
    fill_taper(
        &mut px,
        n,
        gx - 8,
        gy + 3,
        gx + 8,
        gy + grip_len + 5,
        10.0,
        13.0,
        hand,
    );
    fill_taper(
        &mut px,
        n,
        gx - 5,
        gy + 5,
        gx + 5,
        gy + grip_len + 2,
        6.0,
        8.0,
        hand_d,
    );
    fill_ellipse_n(&mut px, n, gx - 4, gy + 8, 2, 2, light);
    fill_ellipse_n(&mut px, n, gx + 1, gy + 10, 2, 2, light);
    fill_ellipse_n(&mut px, n, gx + 5, gy + 8, 2, 2, light);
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
