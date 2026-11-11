//! Shared building blocks for procedural pixel sprites: a square paint canvas,
//! the unlit cutout material, and yaw-locked billboards.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::core::GameCamera;

pub type Rgba = [u8; 4];

/// Square RGBA pixel buffer with clipped drawing primitives (top-left origin).
pub struct Canvas {
    size: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            pixels: vec![0; size * size * 4],
        }
    }

    pub fn put(&mut self, x: i32, y: i32, rgba: Rgba) {
        let side = self.size as i32;
        if (0..side).contains(&x) && (0..side).contains(&y) {
            let i = (y as usize * self.size + x as usize) * 4;
            self.pixels[i..i + 4].copy_from_slice(&rgba);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: Rgba) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, rgba);
            }
        }
    }

    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, rgba: Rgba) {
        let rx2 = (rx * rx).max(1);
        let ry2 = (ry * ry).max(1);
        for yy in (cy - ry)..=(cy + ry) {
            for xx in (cx - rx)..=(cx + rx) {
                let dx = xx - cx;
                let dy = yy - cy;
                if dx * dx * ry2 + dy * dy * rx2 <= rx2 * ry2 {
                    self.put(xx, yy, rgba);
                }
            }
        }
    }

    /// Stroke from `(x0, y0)` to `(x1, y1)` whose width runs from `w0` to `w1`.
    /// Used for foreshortened first-person shapes (far end narrow, near end wide).
    #[allow(clippy::too_many_arguments)]
    pub fn taper(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, w0: f32, w1: f32, rgba: Rgba) {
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
            let half = (w0 + (w1 - w0) * t) * 0.5;
            let samples = (half * 2.0).ceil() as i32 + 1;
            for s in -samples..=samples {
                let f = s as f32;
                if f.abs() <= half {
                    self.put(
                        (cx + nx * f).round() as i32,
                        (cy + ny * f).round() as i32,
                        rgba,
                    );
                }
            }
        }
    }

    pub fn cross(&mut self, cx: i32, cy: i32, r: i32, rgba: Rgba) {
        for i in -r..=r {
            self.put(cx + i, cy, rgba);
            self.put(cx, cy + i, rgba);
        }
    }

    /// Diagonal hatching every `step` pixels inside a rectangle.
    pub fn hatch(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: Rgba, step: i32) {
        let step = step.max(2);
        for yy in y..y + h {
            for xx in x..x + w {
                if (xx + yy) % step == 0 {
                    self.put(xx, yy, rgba);
                }
            }
        }
    }

    /// Sparse deterministic speckle inside a rectangle.
    pub fn speck(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: Rgba) {
        for yy in y..y + h {
            for xx in x..x + w {
                if ((xx * 17 + yy * 31) & 7) == 0 {
                    self.put(xx, yy, rgba);
                }
            }
        }
    }

    /// Finish painting as a nearest-filtered sRGB texture.
    pub fn into_image(self, usage: RenderAssetUsages) -> Image {
        let side = self.size as u32;
        let mut image = Image::new(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.pixels,
            TextureFormat::Rgba8UnormSrgb,
            usage,
        );
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            mag_filter: ImageFilterMode::Nearest,
            min_filter: ImageFilterMode::Nearest,
            mipmap_filter: ImageFilterMode::Nearest,
            ..default()
        });
        image
    }
}

/// Unlit alpha-cutout material for a painted sprite.
pub fn cutout_material(
    texture: Handle<Image>,
    tint: Color,
    emissive: LinearRgba,
) -> StandardMaterial {
    StandardMaterial {
        base_color: tint,
        base_color_texture: Some(texture),
        emissive,
        alpha_mode: AlphaMode::Mask(0.35),
        unlit: true,
        cull_mode: None,
        reflectance: 0.0,
        perceptual_roughness: 1.0,
        ..default()
    }
}

/// Root entity that stays upright and yaw-faces the game camera.
#[derive(Component)]
pub struct Billboard;

fn face_camera(
    cameras: Query<&GlobalTransform, With<GameCamera>>,
    mut billboards: Query<&mut Transform, With<Billboard>>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let eye = camera.translation();
    for mut tf in &mut billboards {
        let to = eye - tf.translation;
        if to.length_squared() > 0.0001 {
            tf.rotation = Quat::from_rotation_y(to.x.atan2(to.z));
        }
    }
}

pub struct SpritePlugin;

impl Plugin for SpritePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, face_camera);
    }
}
