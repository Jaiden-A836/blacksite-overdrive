//! Level geometry mesh construction.
//!
//! Open space is split into chunks so the renderer can cull rooms outside the view,
//! and cover / platforms are baked into those chunks instead of one entity per tile.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::{CELL, COVER_H, PLATFORM_H, WALL_H};

use super::{Level, Tile};

const CHUNK: i32 = 16;

#[derive(Default)]
struct MeshBuilder {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    idx: Vec<u32>,
}

impl MeshBuilder {
    fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }

    fn quad(&mut self, c: [Vec3; 4], normal: Vec3, uv: [[f32; 2]; 4]) {
        let base = self.pos.len() as u32;
        for k in 0..4 {
            self.pos.push(c[k].to_array());
            self.nrm.push(normal.to_array());
            self.uv.push(uv[k]);
        }
        self.idx
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn add_box(&mut self, min: Vec3, max: Vec3) {
        let (x0, y0, z0) = (min.x, min.y, min.z);
        let (x1, y1, z1) = (max.x, max.y, max.z);
        let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        self.quad(
            [
                Vec3::new(x0, y1, z0),
                Vec3::new(x0, y1, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x1, y1, z0),
            ],
            Vec3::Y,
            uv,
        );
        self.quad(
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y0, z1),
                Vec3::new(x0, y0, z1),
            ],
            Vec3::NEG_Y,
            uv,
        );
        self.quad(
            [
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y1, z0),
                Vec3::new(x1, y1, z1),
            ],
            Vec3::X,
            uv,
        );
        self.quad(
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, z1),
                Vec3::new(x0, y1, z1),
                Vec3::new(x0, y1, z0),
            ],
            Vec3::NEG_X,
            uv,
        );
        self.quad(
            [
                Vec3::new(x0, y0, z1),
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x0, y1, z1),
            ],
            Vec3::Z,
            uv,
        );
        self.quad(
            [
                Vec3::new(x1, y0, z0),
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y1, z0),
                Vec3::new(x1, y1, z0),
            ],
            Vec3::NEG_Z,
            uv,
        );
    }

    fn build(self) -> Option<Mesh> {
        if self.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_indices(Indices::U32(self.idx)),
        )
    }
}

#[derive(Default)]
struct ChunkBuild {
    walls: MeshBuilder,
    floor: MeshBuilder,
    ceiling: MeshBuilder,
    lamps: MeshBuilder,
    cover: MeshBuilder,
    trim: MeshBuilder,
    platform: MeshBuilder,
}

pub struct LevelChunk {
    pub walls: Option<Mesh>,
    pub floor: Option<Mesh>,
    pub ceiling: Option<Mesh>,
    pub lamps: Option<Mesh>,
    pub cover: Option<Mesh>,
    pub trim: Option<Mesh>,
    pub platform: Option<Mesh>,
}

pub struct LevelMeshes {
    pub chunks: Vec<LevelChunk>,
}

pub fn build_meshes(level: &Level) -> LevelMeshes {
    let nx = (level.w + CHUNK - 1) / CHUNK;
    let nz = (level.h + CHUNK - 1) / CHUNK;
    let mut chunks = Vec::with_capacity((nx * nz) as usize);
    for _ in 0..nx * nz {
        chunks.push(ChunkBuild::default());
    }
    let hh = WALL_H;
    for z in 0..level.h {
        for x in 0..level.w {
            let tile = level.tile(x, z);
            if tile == Tile::Wall {
                continue;
            }
            let chunk = &mut chunks[((z / CHUNK) * nx + (x / CHUNK)) as usize];
            let (x0, x1) = (x as f32 * CELL, (x + 1) as f32 * CELL);
            let (z0, z1) = (z as f32 * CELL, (z + 1) as f32 * CELL);
            let (u0, u1, v0, v1) = (x as f32, (x + 1) as f32, z as f32, (z + 1) as f32);
            chunk.floor.quad(
                [
                    Vec3::new(x0, 0.0, z0),
                    Vec3::new(x0, 0.0, z1),
                    Vec3::new(x1, 0.0, z1),
                    Vec3::new(x1, 0.0, z0),
                ],
                Vec3::Y,
                [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
            );
            chunk.ceiling.quad(
                [
                    Vec3::new(x0, hh, z0),
                    Vec3::new(x1, hh, z0),
                    Vec3::new(x1, hh, z1),
                    Vec3::new(x0, hh, z1),
                ],
                Vec3::NEG_Y,
                [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            );
            let vt = hh / CELL;
            if level.tile(x - 1, z) == Tile::Wall {
                chunk.walls.quad(
                    [
                        Vec3::new(x0, 0.0, z1),
                        Vec3::new(x0, 0.0, z0),
                        Vec3::new(x0, hh, z0),
                        Vec3::new(x0, hh, z1),
                    ],
                    Vec3::X,
                    [[v1, 0.0], [v0, 0.0], [v0, vt], [v1, vt]],
                );
            }
            if level.tile(x + 1, z) == Tile::Wall {
                chunk.walls.quad(
                    [
                        Vec3::new(x1, 0.0, z0),
                        Vec3::new(x1, 0.0, z1),
                        Vec3::new(x1, hh, z1),
                        Vec3::new(x1, hh, z0),
                    ],
                    Vec3::NEG_X,
                    [[v0, 0.0], [v1, 0.0], [v1, vt], [v0, vt]],
                );
            }
            if level.tile(x, z - 1) == Tile::Wall {
                chunk.walls.quad(
                    [
                        Vec3::new(x0, 0.0, z0),
                        Vec3::new(x1, 0.0, z0),
                        Vec3::new(x1, hh, z0),
                        Vec3::new(x0, hh, z0),
                    ],
                    Vec3::Z,
                    [[u0, 0.0], [u1, 0.0], [u1, vt], [u0, vt]],
                );
            }
            if level.tile(x, z + 1) == Tile::Wall {
                chunk.walls.quad(
                    [
                        Vec3::new(x1, 0.0, z1),
                        Vec3::new(x0, 0.0, z1),
                        Vec3::new(x0, hh, z1),
                        Vec3::new(x1, hh, z1),
                    ],
                    Vec3::NEG_Z,
                    [[u1, 0.0], [u0, 0.0], [u0, vt], [u1, vt]],
                );
            }
            if (x * 7 + z * 13) % 11 == 0 {
                let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
                let (s, y) = (0.5, hh - 0.04);
                chunk.lamps.quad(
                    [
                        Vec3::new(cx - s, y, cz - s),
                        Vec3::new(cx + s, y, cz - s),
                        Vec3::new(cx + s, y, cz + s),
                        Vec3::new(cx - s, y, cz + s),
                    ],
                    Vec3::NEG_Y,
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                );
            }
            if tile == Tile::Cover {
                let c = super::cell_center(x, z);
                let hx = (CELL - 0.4) * 0.5;
                chunk.cover.add_box(
                    Vec3::new(c.x - hx, 0.0, c.z - hx),
                    Vec3::new(c.x + hx, COVER_H, c.z + hx),
                );
                let tx = (CELL - 0.4) * 1.02 * 0.5;
                let ty = COVER_H * 0.06 * 0.5;
                chunk.trim.add_box(
                    Vec3::new(c.x - tx, COVER_H - ty, c.z - tx),
                    Vec3::new(c.x + tx, COVER_H + ty, c.z + tx),
                );
            } else if tile == Tile::Platform {
                let c = super::cell_center(x, z);
                let hx = (CELL - 0.15) * 0.5;
                chunk.platform.add_box(
                    Vec3::new(c.x - hx, 0.0, c.z - hx),
                    Vec3::new(c.x + hx, PLATFORM_H, c.z + hx),
                );
                let tx = (CELL - 0.15) * 1.04 * 0.5;
                let ty = PLATFORM_H * 0.05 * 0.5;
                let cy = PLATFORM_H * 0.5 + 0.48 * PLATFORM_H;
                chunk.trim.add_box(
                    Vec3::new(c.x - tx, cy - ty, c.z - tx),
                    Vec3::new(c.x + tx, cy + ty, c.z + tx),
                );
            }
        }
    }
    LevelMeshes {
        chunks: chunks
            .into_iter()
            .map(|c| LevelChunk {
                walls: c.walls.build(),
                floor: c.floor.build(),
                ceiling: c.ceiling.build(),
                lamps: c.lamps.build(),
                cover: c.cover.build(),
                trim: c.trim.build(),
                platform: c.platform.build(),
            })
            .filter(|c| {
                c.walls.is_some()
                    || c.floor.is_some()
                    || c.ceiling.is_some()
                    || c.lamps.is_some()
                    || c.cover.is_some()
                    || c.trim.is_some()
                    || c.platform.is_some()
            })
            .collect(),
    }
}
