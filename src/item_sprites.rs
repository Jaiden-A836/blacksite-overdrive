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
    /// HUD-only glyphs (also usable as world billboards if needed).
    Chainsaw,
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
            Self::Sidearm | Self::Scatter | Self::Assault => Vec2::new(0.95, 0.8),
            _ => Vec2::new(0.85, 0.85),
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
        mats.push((
            icon,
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
            }),
        ));
    }
    commands.insert_resource(ItemSprites { mats, imgs });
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
        ItemIcon::Chainsaw => {
            fill_rect(&mut px, 8, 20, 28, 10, [50, 55, 48, 255]);
            fill_rect(&mut px, 10, 22, 24, 6, [70, 80, 60, 255]);
            for i in 0..7 {
                let x = 12 + i * 3;
                fill_rect(&mut px, x, 18, 2, 4, [220, 200, 80, 255]);
                fill_rect(&mut px, x, 28, 2, 4, [220, 200, 80, 255]);
            }
            fill_rect(&mut px, 30, 16, 10, 16, [40, 120, 55, 255]);
            fill_rect(&mut px, 32, 18, 6, 12, [80, 200, 100, 255]);
            fill_rect(&mut px, 34, 20, 3, 4, [20, 40, 25, 255]);
        }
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

fn nearest_image(px: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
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

fn idx(x: i32, y: i32) -> Option<usize> {
    if (0..N as i32).contains(&x) && (0..N as i32).contains(&y) {
        Some(((y as usize) * N + x as usize) * 4)
    } else {
        None
    }
}

fn put(px: &mut [u8], x: i32, y: i32, rgba: [u8; 4]) {
    if let Some(i) = idx(x, y) {
        px[i..i + 4].copy_from_slice(&rgba);
    }
}

fn fill_rect(px: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    for yy in y..y + h {
        for xx in x..x + w {
            put(px, xx, yy, rgba);
        }
    }
}

fn fill_ellipse(px: &mut [u8], cx: i32, cy: i32, rx: i32, ry: i32, rgba: [u8; 4]) {
    let rx2 = (rx * rx).max(1);
    let ry2 = (ry * ry).max(1);
    for yy in (cy - ry)..=(cy + ry) {
        for xx in (cx - rx)..=(cx + rx) {
            let dx = xx - cx;
            let dy = yy - cy;
            if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                put(px, xx, yy, rgba);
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

fn hatch(px: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4], step: i32) {
    let step = step.max(2);
    for yy in y..y + h {
        for xx in x..x + w {
            if (xx + yy) % step == 0 {
                put(px, xx, yy, rgba);
            }
        }
    }
}
