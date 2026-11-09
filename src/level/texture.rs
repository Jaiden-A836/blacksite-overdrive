//! Procedural surface textures (retro nearest-neighbor panels).

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rand::{rngs::StdRng, Rng};

/// 64x64 pixel-art texture with style-specific weathering.
pub fn make_texture(base: [u8; 3], style: u8, rng: &mut StdRng) -> Image {
    const N: usize = 64;
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let mut shade = 1.0 + rng.gen_range(-0.08..0.08);
            // Sparse dirt speckles on every surface.
            if rng.gen_bool(0.03) {
                shade *= rng.gen_range(0.55..0.8);
            }
            match style {
                // Brick / blockwork with mortar and occasional chips.
                0 => {
                    let row = y / 10;
                    let off = if row % 2 == 0 { 0 } else { 8 };
                    let bx = (x + off) % 16;
                    let by = y % 10;
                    if by == 0 || bx == 0 {
                        shade *= 0.48;
                    } else if by == 1 || bx == 1 {
                        shade *= 1.12;
                    }
                    if bx == 7 && by == 5 {
                        shade *= 0.62;
                    }
                    if (x + y * 3) % 29 == 0 {
                        shade *= 0.7;
                    }
                }
                // Riveted metal panels.
                1 => {
                    let (lx, ly) = (x % 20, y % 20);
                    if lx == 0 || ly == 0 {
                        shade *= 0.52;
                    } else if lx == 1 || ly == 1 {
                        shade *= 1.18;
                    }
                    if (lx == 4 || lx == 16) && (ly == 4 || ly == 16) {
                        shade *= 0.35;
                    } else if (lx == 5 || lx == 15) && (ly == 5 || ly == 15) {
                        shade *= 1.25;
                    }
                    if lx > 2 && ly > 2 && ((lx + ly) % 9 == 0) {
                        shade *= 0.9;
                    }
                }
                // Hazard / grated industrial striping.
                2 => {
                    if (x + y) % 12 < 4 {
                        shade *= 1.15;
                    } else if (x + y) % 12 < 6 {
                        shade *= 0.55;
                    }
                    if y % 14 == 0 {
                        shade *= 0.45;
                    }
                    if x % 8 == 0 {
                        shade *= 0.72;
                    }
                    if (x % 8 == 3 || x % 8 == 5) && y % 2 == 0 {
                        shade *= 0.8;
                    }
                }
                // Checker tiles with worn grout and stains.
                _ => {
                    let check = ((x / 16) + (y / 16)) % 2 == 0;
                    shade *= if check { 1.1 } else { 0.82 };
                    if x % 16 == 0 || y % 16 == 0 {
                        shade *= 0.58;
                    }
                    if (x % 16 == 1 || y % 16 == 1) && rng.gen_bool(0.4) {
                        shade *= 1.08;
                    }
                    let stain = ((x as i32 - 32).pow(2) + (y as i32 - 20).pow(2)) as f32;
                    if stain < 90.0 {
                        shade *= 0.75;
                    }
                }
            }
            for c in base {
                data.push((c as f32 * shade).clamp(0.0, 255.0) as u8);
            }
            data.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    image
}
