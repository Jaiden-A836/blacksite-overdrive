//! Level geometry mesh construction.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::{CELL, WALL_H};

use super::{Level, Tile};

#[derive(Default)]
struct MeshBuilder {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    idx: Vec<u32>,
}

impl MeshBuilder {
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

    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.idx))
    }
}

pub struct LevelMeshes {
    pub walls: Mesh,
    pub floor: Mesh,
    pub ceiling: Mesh,
    pub lamps: Mesh,
}

pub fn build_meshes(level: &Level) -> LevelMeshes {
    let mut walls = MeshBuilder::default();
    let mut floor = MeshBuilder::default();
    let mut ceil = MeshBuilder::default();
    let mut lamps = MeshBuilder::default();
    let hh = WALL_H;
    for z in 0..level.h {
        for x in 0..level.w {
            if level.tile(x, z) == Tile::Wall {
                continue;
            }
            let (x0, x1) = (x as f32 * CELL, (x + 1) as f32 * CELL);
            let (z0, z1) = (z as f32 * CELL, (z + 1) as f32 * CELL);
            let (u0, u1, v0, v1) = (x as f32, (x + 1) as f32, z as f32, (z + 1) as f32);
            floor.quad(
                [
                    Vec3::new(x0, 0.0, z0),
                    Vec3::new(x0, 0.0, z1),
                    Vec3::new(x1, 0.0, z1),
                    Vec3::new(x1, 0.0, z0),
                ],
                Vec3::Y,
                [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
            );
            ceil.quad(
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
                walls.quad(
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
                walls.quad(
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
                walls.quad(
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
                walls.quad(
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
            // Sparse emissive panels aligned with fixture spacing.
            if (x * 7 + z * 13) % 11 == 0 {
                let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
                let (s, y) = (0.5, hh - 0.04);
                lamps.quad(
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
        }
    }
    LevelMeshes {
        walls: walls.build(),
        floor: floor.build(),
        ceiling: ceil.build(),
        lamps: lamps.build(),
    }
}
