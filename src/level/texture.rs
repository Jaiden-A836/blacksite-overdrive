//! Procedural surface textures (retro nearest-neighbor panels, high micro-detail).

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rand::{rngs::StdRng, Rng};

/// 64x64 pixel-art texture with dense weathering, seams, and micro-noise.
pub fn make_texture(base: [u8; 3], style: u8, rng: &mut StdRng) -> Image {
    const N: usize = 64;
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let mut shade = 1.0 + rng.gen_range(-0.06..0.06);
            // Fine film grain / paint noise.
            shade *= 1.0 + (((x * 17 + y * 31) % 11) as f32 / 11.0 - 0.5) * 0.04;
            if rng.gen_bool(0.035) {
                shade *= rng.gen_range(0.5..0.78);
            }
            if rng.gen_bool(0.012) {
                shade *= rng.gen_range(1.12..1.35);
            }
            match style {
                // Brick / blockwork with mortar, chips, and soot.
                0 => {
                    let row = y / 16;
                    let off = if row % 2 == 0 { 0 } else { 12 };
                    let bx = (x + off) % 24;
                    let by = y % 16;
                    if by == 0 || bx == 0 {
                        shade *= 0.42;
                    } else if by == 1 || bx == 1 {
                        shade *= 1.16;
                    } else if by == 15 || bx == 23 {
                        shade *= 0.88;
                    }
                    // Edge chips.
                    if (bx == 2 || bx == 22) && (by == 3 || by == 12) {
                        shade *= 0.55;
                    }
                    // Bolt / stain speck.
                    if bx == 11 && by == 8 {
                        shade *= 0.48;
                    }
                    if ((x * 3 + y * 5) % 47) == 0 {
                        shade *= 0.68;
                    }
                    // Vertical soot streak.
                    if x % 37 == 9 && y > 20 {
                        shade *= 0.82;
                    }
                }
                // Riveted metal plating with brushed grain.
                1 => {
                    let (lx, ly) = (x % 32, y % 32);
                    if lx == 0 || ly == 0 {
                        shade *= 0.45;
                    } else if lx == 1 || ly == 1 {
                        shade *= 1.22;
                    }
                    // Rivets.
                    for (rx, ry) in [(5, 5), (5, 26), (26, 5), (26, 26), (16, 16)] {
                        let dx = lx as i32 - rx;
                        let dy = ly as i32 - ry;
                        let d2 = dx * dx + dy * dy;
                        if d2 <= 2 {
                            shade *= 0.28;
                        } else if d2 <= 5 {
                            shade *= 1.3;
                        }
                    }
                    // Brushed lines.
                    if y % 3 == 0 {
                        shade *= 0.94;
                    }
                    if lx > 3 && ly > 3 && ((lx + ly) % 11 == 0) {
                        shade *= 0.86;
                    }
                    // Scratches.
                    if (x + y * 2) % 53 == 0 {
                        shade *= 1.2;
                    }
                }
                // Hazard / grated industrial striping.
                2 => {
                    let band = (x + y) % 18;
                    if band < 6 {
                        shade *= 1.18;
                    } else if band < 9 {
                        shade *= 0.48;
                    }
                    if y % 20 == 0 {
                        shade *= 0.4;
                    } else if y % 20 == 1 {
                        shade *= 1.15;
                    }
                    // Grate holes.
                    if x % 10 == 4 && y % 10 == 4 {
                        shade *= 0.25;
                    } else if x % 10 == 5 && y % 10 == 5 {
                        shade *= 0.55;
                    }
                    if x % 12 == 0 {
                        shade *= 0.7;
                    }
                    if (x % 12 == 3 || x % 12 == 8) && y % 2 == 0 {
                        shade *= 0.78;
                    }
                }
                // Checker tiles with worn grout, cracks, and stains.
                _ => {
                    let check = ((x / 24) + (y / 24)) % 2 == 0;
                    shade *= if check { 1.12 } else { 0.8 };
                    if x % 24 == 0 || y % 24 == 0 {
                        shade *= 0.5;
                    } else if x % 24 == 1 || y % 24 == 1 {
                        shade *= 1.1;
                    }
                    // Crack.
                    if (x as i32 - y as i32).abs() % 41 == 0 {
                        shade *= 0.62;
                    }
                    let stain = ((x as i32 - 32).pow(2) + (y as i32 - 20).pow(2)) as f32;
                    if stain < 280.0 {
                        shade *= 0.72 + stain / 1200.0;
                    }
                    // Tile corner wear.
                    let tx = x % 24;
                    let ty = y % 24;
                    if !(2..=21).contains(&tx) && !(2..=21).contains(&ty) {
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
        RenderAssetUsages::RENDER_WORLD,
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
