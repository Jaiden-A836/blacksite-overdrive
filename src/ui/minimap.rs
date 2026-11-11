//! In-run fog-of-war minimap texture + HUD panel and full-screen map.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

use crate::core::{DebugCheats, Phase, Player};
use crate::director::FloorState;
use crate::level::{cell_of, Level, Tile, GRID_H, GRID_W};

use super::style::{full_screen, glow_label, hud_panel, label, AMBER, DIM_GREEN, GREEN, MUTED};

/// On-screen panel size (pixels).
const MAP_PX: u32 = 156;
/// Cells shown across the zoomed window (odd so the player sits in the center).
const VIEW: i32 = 25;
/// Permanent fog reveal radius around the player.
const REVEAL_R: i32 = 8;
/// Pixels per cell inside the texture.
const CELL_PX: u32 = 6;

#[derive(Resource)]
pub struct Minimap {
    pub image: Handle<Image>,
    revealed: Vec<bool>,
    floor_idx: u32,
}

impl Minimap {
    pub fn reveal_all(&mut self) {
        self.revealed.fill(true);
    }
}

#[derive(Component)]
pub struct MinimapImage;

#[derive(Component)]
pub struct MapUi;

/// On-screen size of the full-map image (pixels).
const FULL_MAP_PX: f32 = 560.0;

fn map_extent() -> u32 {
    VIEW as u32 * CELL_PX
}

fn blank_map_image() -> Image {
    let side = map_extent();
    let mut img = Image::new(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![0u8; (side * side * 4) as usize],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

pub fn setup_minimap(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let handle = images.add(blank_map_image());
    commands.insert_resource(Minimap {
        image: handle,
        revealed: vec![false; (GRID_W * GRID_H) as usize],
        floor_idx: u32::MAX,
    });
}

pub fn spawn_minimap_panel(parent: &mut ChildSpawnerCommands, map: &Minimap) {
    parent
        .spawn(hud_panel(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            top: Val::Px(108.0),
            width: Val::Px(MAP_PX as f32 + 18.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            border: UiRect::all(Val::Px(3.0)),
            ..default()
        }))
        .with_children(|p| {
            p.spawn(label("MAP", 10.0, DIM_GREEN));
            p.spawn((
                Node {
                    width: Val::Px(MAP_PX as f32),
                    height: Val::Px(MAP_PX as f32),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.02, 0.05, 0.03)),
                BorderColor(DIM_GREEN),
            ))
            .with_children(|frame| {
                frame.spawn((
                    ImageNode {
                        image: map.image.clone(),
                        color: Color::WHITE,
                        ..default()
                    },
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    MinimapImage,
                ));
            });
            p.spawn(label("M full map  ·  scout clears fog", 9.0, MUTED));
        });
}

pub fn spawn_full_map(mut commands: Commands, map: Res<Minimap>) {
    commands
        .spawn((full_screen(Color::srgba(0.0, 0.02, 0.0, 0.92)), MapUi))
        .with_children(|root| {
            root.spawn((
                glow_label("SECTOR MAP", 36.0, GREEN),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            root.spawn((
                Node {
                    width: Val::Px(FULL_MAP_PX + 16.0),
                    height: Val::Px(FULL_MAP_PX + 16.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    border: UiRect::all(Val::Px(3.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.02, 0.05, 0.03)),
                BorderColor(DIM_GREEN),
            ))
            .with_children(|frame| {
                frame.spawn((
                    ImageNode {
                        image: map.image.clone(),
                        color: Color::WHITE,
                        ..default()
                    },
                    Node {
                        width: Val::Px(FULL_MAP_PX),
                        height: Val::Px(FULL_MAP_PX),
                        ..default()
                    },
                ));
            });
            root.spawn((
                label("M / ESC close  ·  gold = you  ·  green exit when open", 14.0, MUTED),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            root.spawn((
                label("GAME PAUSED", 12.0, AMBER),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
}

pub fn map_toggle(keys: Res<ButtonInput<KeyCode>>, debug: Res<DebugCheats>, mut next: ResMut<NextState<Phase>>) {
    if debug.open {
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        next.set(Phase::Map);
    }
}

pub fn map_input(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<Phase>>) {
    if keys.just_pressed(KeyCode::KeyM) || keys.just_pressed(KeyCode::Escape) {
        next.set(Phase::Playing);
    }
}

fn put_px(px: &mut [u8], side: u32, x: i32, y: i32, rgba: [u8; 4]) {
    if x < 0 || y < 0 || x >= side as i32 || y >= side as i32 {
        return;
    }
    let i = ((y as u32 * side + x as u32) * 4) as usize;
    px[i..i + 4].copy_from_slice(&rgba);
}

fn fill_cell(px: &mut [u8], side: u32, cx: i32, cy: i32, rgba: [u8; 4]) {
    let x0 = cx * CELL_PX as i32;
    let y0 = cy * CELL_PX as i32;
    for y in 0..CELL_PX as i32 {
        for x in 0..CELL_PX as i32 {
            put_px(px, side, x0 + x, y0 + y, rgba);
        }
    }
}

fn tile_color(tile: Tile) -> [u8; 4] {
    match tile {
        Tile::Wall => [22, 40, 28, 255],
        Tile::Floor => [48, 110, 62, 255],
        Tile::Door => [180, 140, 55, 255],
        Tile::Cover => [58, 85, 50, 255],
        Tile::Platform => [70, 120, 95, 255],
    }
}

#[allow(clippy::too_many_arguments)]
pub fn minimap_update(
    level: Res<Level>,
    floor: Res<FloorState>,
    mut map: ResMut<Minimap>,
    mut images: ResMut<Assets<Image>>,
    player: Query<(&Transform, &Player)>,
) {
    let Ok((ptf, pl)) = player.single() else {
        return;
    };
    if map.floor_idx != level.floor_idx || map.revealed.len() != (GRID_W * GRID_H) as usize {
        map.floor_idx = level.floor_idx;
        map.revealed = vec![false; (GRID_W * GRID_H) as usize];
        if let Some(img) = images.get_mut(&map.image) {
            *img = blank_map_image();
        }
    }

    let (px, pz) = cell_of(ptf.translation);
    for dz in -REVEAL_R..=REVEAL_R {
        for dx in -REVEAL_R..=REVEAL_R {
            if dx * dx + dz * dz > REVEAL_R * REVEAL_R {
                continue;
            }
            let x = px + dx;
            let z = pz + dz;
            if x < 0 || z < 0 || x >= GRID_W || z >= GRID_H {
                continue;
            }
            map.revealed[(z * GRID_W + x) as usize] = true;
        }
    }

    let Some(img) = images.get_mut(&map.image) else {
        return;
    };
    let Some(data) = img.data.as_mut() else {
        return;
    };
    let side = map_extent();
    data.fill(0);

    let half = VIEW / 2;
    let origin_x = px - half;
    let origin_z = pz - half;

    for vy in 0..VIEW {
        for vx in 0..VIEW {
            let wx = origin_x + vx;
            let wz = origin_z + vy;
            if wx < 0 || wz < 0 || wx >= GRID_W || wz >= GRID_H {
                fill_cell(data, side, vx, vy, [4, 6, 5, 255]);
                continue;
            }
            if !map.revealed[(wz * GRID_W + wx) as usize] {
                fill_cell(data, side, vx, vy, [8, 10, 9, 255]);
                continue;
            }
            fill_cell(data, side, vx, vy, tile_color(level.tile(wx, wz)));
        }
    }

    let (ex, ez) = cell_of(floor.exit_pos);
    let exit_known =
        floor.exit_open || map.revealed.get((ez * GRID_W + ex) as usize) == Some(&true);
    if exit_known {
        let vx = ex - origin_x;
        let vy = ez - origin_z;
        if (0..VIEW).contains(&vx) && (0..VIEW).contains(&vy) {
            let col = if floor.exit_open {
                [50, 255, 100, 255]
            } else {
                [230, 55, 45, 255]
            };
            for dz in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx.abs() + dz.abs() <= 1 {
                        let x = vx + dx;
                        let y = vy + dz;
                        if (0..VIEW).contains(&x) && (0..VIEW).contains(&y) {
                            fill_cell(data, side, x, y, col);
                        }
                    }
                }
            }
        }
    }

    // Player + facing notch at view center.
    let cx = half;
    let cy = half;
    fill_cell(data, side, cx, cy, [255, 215, 70, 255]);
    let fx = (-pl.yaw.sin()).round() as i32;
    let fz = (-pl.yaw.cos()).round() as i32;
    let nx = cx + fx;
    let ny = cy + fz;
    if (0..VIEW).contains(&nx) && (0..VIEW).contains(&ny) {
        fill_cell(data, side, nx, ny, [255, 245, 150, 255]);
    }
}
