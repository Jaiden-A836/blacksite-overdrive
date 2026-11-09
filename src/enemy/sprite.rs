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
    let (body, accent, eye) = palette(kind);
    match kind {
        EnemyKind::Swarm => {
            fill_ellipse(&mut px, 32, 40, 10, 14, body);
            fill_ellipse(&mut px, 32, 24, 8, 8, body);
            fill_rect(&mut px, 26, 22, 12, 3, eye);
            fill_rect(&mut px, 20, 48, 8, 8, accent);
            fill_rect(&mut px, 36, 48, 8, 8, accent);
        }
        EnemyKind::Rusher | EnemyKind::Leaper => {
            fill_rect(&mut px, 24, 18, 16, 22, body);
            fill_ellipse(&mut px, 32, 14, 9, 8, body);
            fill_rect(&mut px, 26, 12, 12, 3, eye);
            fill_rect(&mut px, 18, 38, 10, 18, accent);
            fill_rect(&mut px, 36, 38, 10, 18, accent);
            fill_rect(&mut px, 22, 54, 8, 6, body);
            fill_rect(&mut px, 34, 54, 8, 6, body);
        }
        EnemyKind::Heavy | EnemyKind::Bruiser | EnemyKind::Goliath => {
            let fat = if kind == EnemyKind::Goliath { 6 } else { 0 };
            fill_rect(&mut px, 16 - fat / 2, 16, 32 + fat, 30, body);
            fill_rect(&mut px, 20, 8, 24, 12, body);
            fill_rect(&mut px, 22, 10, 20, 4, eye);
            fill_rect(&mut px, 10, 22, 10, 16, accent);
            fill_rect(&mut px, 44, 22, 10, 16, accent);
            fill_rect(&mut px, 18, 46, 12, 14, body);
            fill_rect(&mut px, 34, 46, 12, 14, body);
            if kind == EnemyKind::Goliath {
                fill_rect(&mut px, 26, 28, 12, 8, accent);
            }
        }
        EnemyKind::Marksman | EnemyKind::Sentry => {
            fill_rect(&mut px, 26, 16, 12, 28, body);
            fill_ellipse(&mut px, 32, 12, 7, 7, body);
            fill_rect(&mut px, 28, 10, 8, 2, eye);
            fill_rect(&mut px, 38, 24, 18, 5, accent);
            fill_rect(&mut px, 52, 22, 6, 9, eye);
            fill_rect(&mut px, 24, 44, 8, 14, body);
            fill_rect(&mut px, 34, 44, 8, 14, body);
            if kind == EnemyKind::Sentry {
                fill_rect(&mut px, 20, 50, 24, 8, accent);
            }
        }
        EnemyKind::Bomber => {
            fill_ellipse(&mut px, 32, 34, 16, 18, body);
            fill_ellipse(&mut px, 32, 16, 10, 10, body);
            fill_rect(&mut px, 26, 14, 12, 3, eye);
            fill_rect(&mut px, 24, 30, 16, 12, accent);
            put_cross(&mut px, 32, 36, 4, eye);
        }
        EnemyKind::Spitter => {
            fill_rect(&mut px, 22, 20, 20, 24, body);
            fill_ellipse(&mut px, 32, 16, 11, 9, body);
            fill_rect(&mut px, 24, 14, 16, 3, eye);
            fill_ellipse(&mut px, 32, 36, 12, 10, accent);
            fill_rect(&mut px, 20, 44, 10, 14, body);
            fill_rect(&mut px, 34, 44, 10, 14, body);
        }
        EnemyKind::Stalker | EnemyKind::Phantom | EnemyKind::Crawler => {
            fill_rect(&mut px, 28, 12, 8, 34, body);
            fill_ellipse(&mut px, 32, 10, 7, 7, body);
            fill_rect(&mut px, 28, 8, 8, 2, eye);
            fill_rect(&mut px, 16, 20, 12, 4, accent);
            fill_rect(&mut px, 36, 20, 12, 4, accent);
            fill_rect(&mut px, 18, 40, 8, 16, body);
            fill_rect(&mut px, 38, 40, 8, 16, body);
            if kind == EnemyKind::Crawler {
                fill_rect(&mut px, 12, 28, 8, 3, accent);
                fill_rect(&mut px, 44, 28, 8, 3, accent);
                fill_rect(&mut px, 14, 18, 6, 3, accent);
                fill_rect(&mut px, 44, 18, 6, 3, accent);
            }
        }
        EnemyKind::Berserker => {
            fill_rect(&mut px, 22, 16, 20, 26, body);
            fill_ellipse(&mut px, 32, 12, 10, 9, body);
            fill_rect(&mut px, 26, 10, 12, 3, eye);
            fill_rect(&mut px, 12, 22, 12, 6, accent);
            fill_rect(&mut px, 40, 22, 12, 6, accent);
            fill_rect(&mut px, 20, 42, 10, 16, body);
            fill_rect(&mut px, 34, 42, 10, 16, body);
        }
        EnemyKind::Shield => {
            fill_rect(&mut px, 24, 16, 16, 28, body);
            fill_ellipse(&mut px, 32, 12, 8, 8, body);
            fill_rect(&mut px, 28, 10, 8, 2, eye);
            fill_rect(&mut px, 14, 18, 12, 30, accent);
            fill_rect(&mut px, 22, 46, 8, 12, body);
            fill_rect(&mut px, 34, 46, 8, 12, body);
        }
        EnemyKind::Drone | EnemyKind::Flayer => {
            fill_ellipse(&mut px, 32, 30, 16, 12, body);
            fill_rect(&mut px, 24, 28, 16, 4, eye);
            fill_rect(&mut px, 10, 26, 12, 3, accent);
            fill_rect(&mut px, 42, 26, 12, 3, accent);
            fill_rect(&mut px, 28, 40, 8, 8, accent);
            if kind == EnemyKind::Flayer {
                fill_rect(&mut px, 18, 18, 6, 18, accent);
                fill_rect(&mut px, 40, 18, 6, 18, accent);
            }
        }
        EnemyKind::Cannon => {
            fill_ellipse(&mut px, 32, 28, 18, 16, body);
            fill_rect(&mut px, 24, 24, 16, 6, eye);
            fill_rect(&mut px, 20, 40, 24, 10, accent);
            fill_ellipse(&mut px, 32, 18, 8, 6, accent);
        }
        EnemyKind::Warden => {
            fill_rect(&mut px, 14, 14, 36, 32, body);
            fill_rect(&mut px, 20, 6, 24, 12, body);
            fill_rect(&mut px, 22, 8, 20, 4, eye);
            fill_rect(&mut px, 18, 46, 12, 14, accent);
            fill_rect(&mut px, 34, 46, 12, 14, accent);
            fill_rect(&mut px, 26, 28, 12, 10, accent);
        }
        EnemyKind::Virt => {
            fill_ellipse(&mut px, 32, 28, 14, 18, body);
            fill_rect(&mut px, 20, 12, 24, 6, accent);
            fill_rect(&mut px, 28, 6, 8, 8, eye);
            fill_rect(&mut px, 16, 30, 8, 20, accent);
            fill_rect(&mut px, 40, 30, 8, 20, accent);
            fill_rect(&mut px, 30, 46, 4, 12, eye);
        }
        EnemyKind::Grunt => {
            fill_rect(&mut px, 24, 18, 16, 24, body);
            fill_ellipse(&mut px, 32, 14, 8, 8, body);
            fill_rect(&mut px, 28, 12, 8, 2, eye);
            fill_rect(&mut px, 38, 26, 14, 4, accent);
            fill_rect(&mut px, 22, 42, 8, 14, body);
            fill_rect(&mut px, 34, 42, 8, 14, body);
        }
    }
    // Boots / ground contact shadow for readability.
    fill_rect(&mut px, 22, 58, 20, 3, [20, 18, 16, 180]);

    let mut image = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        px,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    image
}

fn palette(kind: EnemyKind) -> ([u8; 4], [u8; 4], [u8; 4]) {
    match kind {
        EnemyKind::Grunt => ([196, 92, 54, 255], [120, 78, 48, 255], [255, 220, 90, 255]),
        EnemyKind::Rusher => ([220, 70, 48, 255], [160, 40, 28, 255], [255, 80, 60, 255]),
        EnemyKind::Heavy => (
            [70, 110, 168, 255],
            [40, 70, 120, 255],
            [120, 220, 255, 255],
        ),
        EnemyKind::Marksman => ([56, 150, 110, 255], [30, 90, 70, 255], [255, 70, 90, 255]),
        EnemyKind::Bomber => ([210, 150, 40, 255], [170, 80, 20, 255], [255, 90, 20, 255]),
        EnemyKind::Swarm => (
            [200, 70, 150, 255],
            [140, 40, 110, 255],
            [255, 160, 220, 255],
        ),
        EnemyKind::Spitter => ([90, 180, 60, 255], [50, 120, 40, 255], [180, 255, 80, 255]),
        EnemyKind::Stalker => (
            [110, 80, 160, 255],
            [60, 40, 100, 255],
            [220, 120, 255, 255],
        ),
        EnemyKind::Berserker => ([200, 50, 40, 255], [130, 20, 20, 255], [255, 180, 40, 255]),
        EnemyKind::Shield => (
            [90, 120, 160, 255],
            [50, 180, 255, 255],
            [180, 230, 255, 255],
        ),
        EnemyKind::Drone => (
            [70, 150, 200, 255],
            [40, 100, 140, 255],
            [80, 255, 255, 255],
        ),
        EnemyKind::Bruiser => ([180, 100, 50, 255], [120, 60, 30, 255], [255, 140, 60, 255]),
        EnemyKind::Cannon => ([190, 70, 70, 255], [130, 40, 40, 255], [255, 120, 40, 255]),
        EnemyKind::Leaper => ([50, 180, 130, 255], [30, 120, 90, 255], [80, 255, 180, 255]),
        EnemyKind::Warden => ([150, 60, 180, 255], [90, 30, 120, 255], [255, 80, 200, 255]),
        EnemyKind::Phantom => (
            [90, 120, 180, 255],
            [50, 70, 120, 255],
            [140, 220, 255, 255],
        ),
        EnemyKind::Virt => (
            [240, 230, 180, 255],
            [210, 180, 90, 255],
            [255, 255, 160, 255],
        ),
        EnemyKind::Crawler => (
            [170, 140, 100, 255],
            [110, 80, 50, 255],
            [255, 200, 80, 255],
        ),
        EnemyKind::Sentry => ([130, 140, 120, 255], [80, 90, 70, 255], [255, 60, 60, 255]),
        EnemyKind::Flayer => (
            [180, 80, 200, 255],
            [100, 40, 140, 255],
            [255, 120, 255, 255],
        ),
        EnemyKind::Goliath => ([150, 90, 60, 255], [90, 50, 30, 255], [255, 160, 60, 255]),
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
