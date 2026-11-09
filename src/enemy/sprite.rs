//! Procedural Doom-style pixel sprites for enemy billboards.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::assets::matte;
use crate::core::EnemyKind;

const N: usize = 64;

#[derive(Resource)]
pub struct EnemySprites {
    mats: Vec<(EnemyKind, Handle<StandardMaterial>)>,
    elite: Handle<StandardMaterial>,
}

impl EnemySprites {
    pub fn mat(&self, kind: EnemyKind) -> Handle<StandardMaterial> {
        self.mats
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, h)| h.clone())
            .unwrap_or_else(|| self.mats[0].1.clone())
    }

    pub fn elite_mat(&self) -> Handle<StandardMaterial> {
        self.elite.clone()
    }
}

pub fn setup_enemy_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let kinds = [
        EnemyKind::Grunt,
        EnemyKind::Rusher,
        EnemyKind::Heavy,
        EnemyKind::Marksman,
        EnemyKind::Bomber,
        EnemyKind::Swarm,
        EnemyKind::Spitter,
        EnemyKind::Stalker,
        EnemyKind::Berserker,
        EnemyKind::Shield,
        EnemyKind::Drone,
        EnemyKind::Bruiser,
        EnemyKind::Cannon,
        EnemyKind::Leaper,
        EnemyKind::Warden,
        EnemyKind::Phantom,
        EnemyKind::Virt,
        EnemyKind::Crawler,
        EnemyKind::Sentry,
        EnemyKind::Flayer,
        EnemyKind::Goliath,
    ];
    let mut mats = Vec::with_capacity(kinds.len());
    for kind in kinds {
        let img = paint_sprite(kind);
        let handle = images.add(img);
        mats.push((
            kind,
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(handle),
                alpha_mode: AlphaMode::Mask(0.35),
                unlit: true,
                cull_mode: None,
                reflectance: 0.0,
                perceptual_roughness: 1.0,
                ..default()
            }),
        ));
    }
    let elite = matte(&mut materials, Color::srgb(1.0, 0.82, 0.2));
    commands.insert_resource(EnemySprites { mats, elite });
}

fn paint_sprite(kind: EnemyKind) -> Image {
    let mut px = vec![0u8; N * N * 4];
    let (body, accent, eye, shade) = palette(kind);
    match kind {
        EnemyKind::Grunt => {
            // Classic soldier: rifle + helmet ridge.
            fill_rect(&mut px, 24, 18, 16, 24, body);
            hatch(&mut px, 24, 18, 16, 24, shade, 3);
            fill_ellipse(&mut px, 32, 14, 8, 8, body);
            fill_rect(&mut px, 24, 10, 16, 3, accent);
            fill_rect(&mut px, 28, 12, 8, 2, eye);
            fill_rect(&mut px, 38, 26, 16, 4, accent);
            fill_rect(&mut px, 50, 24, 4, 8, shade);
            fill_rect(&mut px, 22, 42, 8, 14, body);
            fill_rect(&mut px, 34, 42, 8, 14, body);
        }
        EnemyKind::Rusher => {
            // Forward-leaning sprinter with trailing cape streak.
            fill_rect(&mut px, 26, 16, 14, 20, body);
            fill_ellipse(&mut px, 34, 12, 8, 7, body);
            fill_rect(&mut px, 30, 10, 10, 2, eye);
            fill_rect(&mut px, 12, 22, 14, 6, accent);
            fill_rect(&mut px, 8, 28, 10, 4, shade);
            fill_rect(&mut px, 20, 36, 10, 16, body);
            fill_rect(&mut px, 34, 34, 12, 18, body);
            fill_rect(&mut px, 40, 20, 6, 10, accent);
        }
        EnemyKind::Heavy => {
            // Bulky armor block with chest plate + shoulder pads.
            fill_rect(&mut px, 16, 16, 32, 30, body);
            hatch(&mut px, 16, 16, 32, 30, shade, 4);
            fill_rect(&mut px, 20, 8, 24, 12, body);
            fill_rect(&mut px, 22, 10, 20, 4, eye);
            fill_rect(&mut px, 8, 18, 12, 14, accent);
            fill_rect(&mut px, 44, 18, 12, 14, accent);
            fill_rect(&mut px, 24, 28, 16, 10, accent);
            fill_rect(&mut px, 18, 46, 12, 14, body);
            fill_rect(&mut px, 34, 46, 12, 14, body);
        }
        EnemyKind::Marksman => {
            // Slim sniper with long barrel and scope.
            fill_rect(&mut px, 27, 14, 10, 30, body);
            fill_ellipse(&mut px, 32, 11, 6, 6, body);
            fill_rect(&mut px, 29, 9, 6, 2, eye);
            fill_rect(&mut px, 36, 22, 22, 3, accent);
            fill_rect(&mut px, 52, 19, 5, 9, eye);
            fill_rect(&mut px, 40, 18, 6, 4, shade);
            fill_rect(&mut px, 24, 44, 7, 14, body);
            fill_rect(&mut px, 35, 44, 7, 14, body);
        }
        EnemyKind::Bomber => {
            // Round fuse-bomb body with X marking.
            fill_ellipse(&mut px, 32, 34, 17, 18, body);
            fill_ellipse(&mut px, 32, 34, 12, 12, shade);
            fill_ellipse(&mut px, 32, 16, 10, 10, body);
            fill_rect(&mut px, 26, 14, 12, 3, eye);
            fill_rect(&mut px, 30, 6, 4, 8, accent);
            put_cross(&mut px, 32, 36, 5, eye);
            fill_rect(&mut px, 20, 48, 8, 6, accent);
            fill_rect(&mut px, 36, 48, 8, 6, accent);
        }
        EnemyKind::Swarm => {
            // Small twin-blob insectoid.
            fill_ellipse(&mut px, 32, 38, 11, 12, body);
            fill_ellipse(&mut px, 32, 24, 9, 8, body);
            fill_rect(&mut px, 26, 22, 12, 3, eye);
            fill_rect(&mut px, 22, 18, 3, 8, accent);
            fill_rect(&mut px, 39, 18, 3, 8, accent);
            fill_rect(&mut px, 18, 42, 8, 10, accent);
            fill_rect(&mut px, 38, 42, 8, 10, accent);
            speck(&mut px, 24, 30, 16, 14, shade);
        }
        EnemyKind::Spitter => {
            // Fat gut sack + open maw.
            fill_rect(&mut px, 22, 18, 20, 22, body);
            hatch(&mut px, 22, 18, 20, 22, shade, 3);
            fill_ellipse(&mut px, 32, 14, 11, 9, body);
            fill_rect(&mut px, 24, 12, 16, 4, eye);
            fill_ellipse(&mut px, 32, 34, 13, 11, accent);
            fill_ellipse(&mut px, 32, 34, 7, 6, eye);
            fill_rect(&mut px, 18, 44, 10, 14, body);
            fill_rect(&mut px, 36, 44, 10, 14, body);
        }
        EnemyKind::Stalker => {
            // Tall thin assassin with blade arms.
            fill_rect(&mut px, 29, 10, 6, 36, body);
            fill_ellipse(&mut px, 32, 8, 6, 6, body);
            fill_rect(&mut px, 29, 6, 6, 2, eye);
            fill_rect(&mut px, 12, 18, 16, 3, accent);
            fill_rect(&mut px, 36, 18, 16, 3, accent);
            fill_rect(&mut px, 10, 16, 4, 10, eye);
            fill_rect(&mut px, 50, 16, 4, 10, eye);
            fill_rect(&mut px, 20, 42, 6, 16, shade);
            fill_rect(&mut px, 38, 42, 6, 16, shade);
        }
        EnemyKind::Berserker => {
            // Broad rage unit with dual cleavers.
            fill_rect(&mut px, 22, 16, 20, 26, body);
            hatch(&mut px, 22, 16, 20, 26, shade, 3);
            fill_ellipse(&mut px, 32, 12, 10, 9, body);
            fill_rect(&mut px, 26, 10, 12, 3, eye);
            fill_rect(&mut px, 8, 20, 14, 5, accent);
            fill_rect(&mut px, 42, 20, 14, 5, accent);
            fill_rect(&mut px, 6, 16, 4, 14, eye);
            fill_rect(&mut px, 54, 16, 4, 14, eye);
            fill_rect(&mut px, 20, 42, 10, 16, body);
            fill_rect(&mut px, 34, 42, 10, 16, body);
        }
        EnemyKind::Shield => {
            // Body behind a tall kite shield.
            fill_rect(&mut px, 28, 16, 14, 28, body);
            fill_ellipse(&mut px, 35, 12, 7, 7, body);
            fill_rect(&mut px, 32, 10, 6, 2, eye);
            fill_rect(&mut px, 10, 14, 16, 34, accent);
            hatch(&mut px, 10, 14, 16, 34, shade, 4);
            fill_rect(&mut px, 14, 28, 8, 8, eye);
            fill_rect(&mut px, 30, 46, 8, 12, body);
            fill_rect(&mut px, 40, 46, 8, 12, body);
        }
        EnemyKind::Drone => {
            // Flying saucer with rotor bars.
            fill_ellipse(&mut px, 32, 30, 18, 10, body);
            fill_ellipse(&mut px, 32, 30, 10, 6, shade);
            fill_rect(&mut px, 24, 28, 16, 4, eye);
            fill_rect(&mut px, 6, 26, 14, 3, accent);
            fill_rect(&mut px, 44, 26, 14, 3, accent);
            fill_rect(&mut px, 28, 38, 8, 6, accent);
            put_cross(&mut px, 32, 22, 3, eye);
        }
        EnemyKind::Bruiser => {
            // Boxer stance, oversized fists.
            fill_rect(&mut px, 22, 18, 20, 24, body);
            fill_ellipse(&mut px, 32, 14, 9, 8, body);
            fill_rect(&mut px, 28, 12, 8, 2, eye);
            fill_ellipse(&mut px, 12, 28, 8, 8, accent);
            fill_ellipse(&mut px, 52, 28, 8, 8, accent);
            fill_rect(&mut px, 8, 26, 4, 4, shade);
            fill_rect(&mut px, 52, 26, 4, 4, shade);
            fill_rect(&mut px, 22, 42, 9, 16, body);
            fill_rect(&mut px, 33, 42, 9, 16, body);
        }
        EnemyKind::Cannon => {
            // Turret torso with barrel muzzle.
            fill_ellipse(&mut px, 32, 30, 16, 14, body);
            hatch(&mut px, 20, 22, 24, 20, shade, 4);
            fill_rect(&mut px, 24, 24, 16, 6, eye);
            fill_rect(&mut px, 28, 10, 8, 14, accent);
            fill_ellipse(&mut px, 32, 10, 6, 5, eye);
            fill_rect(&mut px, 18, 42, 28, 10, accent);
            fill_rect(&mut px, 22, 50, 8, 6, body);
            fill_rect(&mut px, 34, 50, 8, 6, body);
        }
        EnemyKind::Leaper => {
            // Frog-legged crouch with spring thighs.
            fill_rect(&mut px, 24, 20, 16, 16, body);
            fill_ellipse(&mut px, 32, 16, 9, 8, body);
            fill_rect(&mut px, 26, 14, 12, 2, eye);
            fill_rect(&mut px, 10, 30, 14, 6, accent);
            fill_rect(&mut px, 40, 30, 14, 6, accent);
            fill_rect(&mut px, 12, 36, 8, 16, body);
            fill_rect(&mut px, 44, 36, 8, 16, body);
            fill_rect(&mut px, 8, 50, 12, 4, shade);
            fill_rect(&mut px, 44, 50, 12, 4, shade);
        }
        EnemyKind::Warden => {
            // Crown + ornate chest + cape-like body.
            fill_rect(&mut px, 14, 14, 36, 32, body);
            hatch(&mut px, 14, 14, 36, 32, shade, 5);
            fill_rect(&mut px, 20, 4, 24, 12, body);
            fill_rect(&mut px, 18, 2, 4, 8, accent);
            fill_rect(&mut px, 30, 0, 4, 8, accent);
            fill_rect(&mut px, 42, 2, 4, 8, accent);
            fill_rect(&mut px, 22, 8, 20, 4, eye);
            fill_rect(&mut px, 26, 26, 12, 12, accent);
            fill_rect(&mut px, 18, 46, 12, 14, shade);
            fill_rect(&mut px, 34, 46, 12, 14, shade);
        }
        EnemyKind::Phantom => {
            // Ghostly tapered cloak with hollow eyes.
            fill_ellipse(&mut px, 32, 18, 12, 14, body);
            fill_rect(&mut px, 22, 24, 20, 28, body);
            for i in 0..5 {
                fill_rect(&mut px, 22 + i * 4, 48, 3, 8 + (i % 2) * 4, shade);
            }
            fill_rect(&mut px, 26, 16, 4, 4, eye);
            fill_rect(&mut px, 34, 16, 4, 4, eye);
            fill_rect(&mut px, 28, 24, 8, 3, accent);
            speck(&mut px, 24, 30, 16, 20, shade);
        }
        EnemyKind::Virt => {
            // Angelic oval with halo and wing blades.
            fill_ellipse(&mut px, 32, 30, 12, 18, body);
            fill_rect(&mut px, 20, 10, 24, 4, accent);
            fill_ellipse(&mut px, 32, 8, 10, 4, eye);
            fill_rect(&mut px, 28, 6, 8, 6, shade);
            fill_rect(&mut px, 8, 22, 14, 4, accent);
            fill_rect(&mut px, 42, 22, 14, 4, accent);
            fill_rect(&mut px, 10, 28, 8, 16, accent);
            fill_rect(&mut px, 46, 28, 8, 16, accent);
            fill_rect(&mut px, 30, 46, 4, 12, eye);
        }
        EnemyKind::Crawler => {
            // Low wide body with many legs (wall-crawler).
            fill_ellipse(&mut px, 32, 34, 20, 10, body);
            hatch(&mut px, 16, 28, 32, 14, shade, 3);
            fill_ellipse(&mut px, 32, 24, 10, 8, body);
            fill_rect(&mut px, 26, 22, 12, 3, eye);
            for i in 0..4 {
                let x = 14 + i * 10;
                fill_rect(&mut px, x, 40, 4, 12, accent);
                fill_rect(&mut px, x - 2, 50, 8, 3, shade);
            }
            fill_rect(&mut px, 12, 20, 8, 3, accent);
            fill_rect(&mut px, 44, 20, 8, 3, accent);
        }
        EnemyKind::Sentry => {
            // Tripod turret with wide base.
            fill_rect(&mut px, 26, 14, 12, 22, body);
            fill_ellipse(&mut px, 32, 12, 8, 7, body);
            fill_rect(&mut px, 28, 10, 8, 2, eye);
            fill_rect(&mut px, 38, 20, 16, 4, accent);
            fill_rect(&mut px, 50, 18, 5, 8, eye);
            fill_rect(&mut px, 16, 42, 32, 8, accent);
            fill_rect(&mut px, 18, 50, 6, 8, shade);
            fill_rect(&mut px, 29, 50, 6, 8, shade);
            fill_rect(&mut px, 40, 50, 6, 8, shade);
        }
        EnemyKind::Flayer => {
            // Spined flyer with hanging blade tendrils.
            fill_ellipse(&mut px, 32, 24, 16, 12, body);
            fill_rect(&mut px, 24, 22, 16, 4, eye);
            fill_rect(&mut px, 8, 20, 14, 4, accent);
            fill_rect(&mut px, 42, 20, 14, 4, accent);
            for i in 0..3 {
                fill_rect(&mut px, 22 + i * 8, 34, 4, 18 + i * 2, accent);
                fill_rect(&mut px, 22 + i * 8, 50 + i * 2, 4, 4, eye);
            }
            speck(&mut px, 20, 16, 24, 12, shade);
        }
        EnemyKind::Goliath => {
            // Massive armored hulk with glowing core.
            fill_rect(&mut px, 10, 14, 44, 34, body);
            hatch(&mut px, 10, 14, 44, 34, shade, 5);
            fill_rect(&mut px, 18, 4, 28, 14, body);
            fill_rect(&mut px, 20, 8, 24, 5, eye);
            fill_rect(&mut px, 4, 20, 12, 18, accent);
            fill_rect(&mut px, 48, 20, 12, 18, accent);
            fill_ellipse(&mut px, 32, 30, 10, 8, eye);
            fill_rect(&mut px, 26, 28, 12, 4, accent);
            fill_rect(&mut px, 16, 48, 14, 12, shade);
            fill_rect(&mut px, 34, 48, 14, 12, shade);
        }
    }
    // Boots / ground contact shadow for readability.
    fill_rect(&mut px, 20, 58, 24, 3, [18, 16, 14, 200]);

    let mut image = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    image
}

fn palette(kind: EnemyKind) -> ([u8; 4], [u8; 4], [u8; 4], [u8; 4]) {
    match kind {
        EnemyKind::Grunt => (
            [196, 92, 54, 255],
            [120, 78, 48, 255],
            [255, 220, 90, 255],
            [140, 60, 36, 255],
        ),
        EnemyKind::Rusher => (
            [230, 64, 42, 255],
            [160, 28, 22, 255],
            [255, 120, 70, 255],
            [170, 40, 28, 255],
        ),
        EnemyKind::Heavy => (
            [70, 110, 168, 255],
            [40, 70, 120, 255],
            [120, 220, 255, 255],
            [45, 75, 120, 255],
        ),
        EnemyKind::Marksman => (
            [40, 150, 105, 255],
            [24, 90, 68, 255],
            [255, 70, 90, 255],
            [28, 100, 70, 255],
        ),
        EnemyKind::Bomber => (
            [220, 150, 36, 255],
            [180, 70, 18, 255],
            [255, 90, 20, 255],
            [160, 100, 24, 255],
        ),
        EnemyKind::Swarm => (
            [210, 60, 150, 255],
            [140, 30, 110, 255],
            [255, 170, 230, 255],
            [150, 40, 110, 255],
        ),
        EnemyKind::Spitter => (
            [80, 190, 50, 255],
            [45, 120, 30, 255],
            [190, 255, 70, 255],
            [50, 120, 30, 255],
        ),
        EnemyKind::Stalker => (
            [110, 70, 170, 255],
            [55, 30, 105, 255],
            [230, 120, 255, 255],
            [70, 40, 110, 255],
        ),
        EnemyKind::Berserker => (
            [210, 42, 34, 255],
            [130, 16, 16, 255],
            [255, 190, 40, 255],
            [150, 28, 22, 255],
        ),
        EnemyKind::Shield => (
            [85, 125, 170, 255],
            [40, 190, 255, 255],
            [190, 235, 255, 255],
            [55, 85, 120, 255],
        ),
        EnemyKind::Drone => (
            [55, 155, 210, 255],
            [30, 95, 140, 255],
            [70, 255, 255, 255],
            [35, 100, 145, 255],
        ),
        EnemyKind::Bruiser => (
            [190, 95, 42, 255],
            [125, 55, 24, 255],
            [255, 150, 55, 255],
            [135, 65, 28, 255],
        ),
        EnemyKind::Cannon => (
            [200, 60, 55, 255],
            [130, 30, 30, 255],
            [255, 140, 35, 255],
            [140, 40, 36, 255],
        ),
        EnemyKind::Leaper => (
            [35, 185, 125, 255],
            [22, 120, 85, 255],
            [70, 255, 180, 255],
            [24, 120, 85, 255],
        ),
        EnemyKind::Warden => (
            [155, 55, 190, 255],
            [90, 25, 125, 255],
            [255, 80, 210, 255],
            [100, 35, 130, 255],
        ),
        EnemyKind::Phantom => (
            [95, 130, 195, 255],
            [50, 75, 130, 255],
            [150, 230, 255, 255],
            [60, 85, 140, 200],
        ),
        EnemyKind::Virt => (
            [245, 235, 175, 255],
            [215, 180, 80, 255],
            [255, 255, 150, 255],
            [200, 185, 120, 255],
        ),
        EnemyKind::Crawler => (
            [175, 140, 90, 255],
            [110, 75, 40, 255],
            [255, 205, 70, 255],
            [120, 90, 55, 255],
        ),
        EnemyKind::Sentry => (
            [130, 145, 115, 255],
            [75, 90, 65, 255],
            [255, 55, 55, 255],
            [90, 100, 75, 255],
        ),
        EnemyKind::Flayer => (
            [185, 70, 210, 255],
            [100, 30, 145, 255],
            [255, 120, 255, 255],
            [125, 45, 150, 255],
        ),
        EnemyKind::Goliath => (
            [155, 90, 55, 255],
            [95, 50, 28, 255],
            [255, 165, 55, 255],
            [105, 60, 35, 255],
        ),
    }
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

fn speck(px: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
    for yy in y..y + h {
        for xx in x..x + w {
            if ((xx * 17 + yy * 31) & 7) == 0 {
                put(px, xx, yy, rgba);
            }
        }
    }
}
