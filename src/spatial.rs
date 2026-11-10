//! Reused uniform grid for broad-phase neighbour queries.

use bevy::prelude::*;

use crate::core::CELL;

#[derive(Default)]
pub struct SpatialGrid {
    origin_x: i32,
    origin_z: i32,
    stride: i32,
    height: i32,
    heads: Vec<i32>,
    next: Vec<i32>,
    pos: Vec<Vec3>,
    radius: Vec<f32>,
}

impl SpatialGrid {
    pub fn build(&mut self, points: &[(Vec3, f32)]) {
        self.pos.clear();
        self.radius.clear();
        self.next.clear();
        self.heads.clear();
        if points.is_empty() {
            self.stride = 0;
            self.height = 0;
            return;
        }
        let mut min_x = i32::MAX;
        let mut min_z = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_z = i32::MIN;
        for (p, _) in points {
            let x = (p.x / CELL).floor() as i32;
            let z = (p.z / CELL).floor() as i32;
            min_x = min_x.min(x);
            min_z = min_z.min(z);
            max_x = max_x.max(x);
            max_z = max_z.max(z);
        }
        min_x -= 1;
        min_z -= 1;
        max_x += 1;
        max_z += 1;
        let w = (max_x - min_x + 1).max(1);
        let h = (max_z - min_z + 1).max(1);
        self.origin_x = min_x;
        self.origin_z = min_z;
        self.stride = w;
        self.height = h;
        self.heads.resize((w * h) as usize, -1);
        self.pos.reserve(points.len());
        self.radius.reserve(points.len());
        self.next.reserve(points.len());
        for (p, r) in points {
            let i = self.pos.len() as i32;
            self.pos.push(*p);
            self.radius.push(*r);
            let x = (p.x / CELL).floor() as i32;
            let z = (p.z / CELL).floor() as i32;
            let idx = ((z - min_z) * w + (x - min_x)) as usize;
            self.next.push(self.heads[idx]);
            self.heads[idx] = i;
        }
    }

    /// Visit entries whose cells are within `reach` (Chebyshev) of `p`.
    pub fn for_neighbors(&self, p: Vec3, reach: i32, mut f: impl FnMut(usize, Vec3, f32)) {
        if self.stride <= 0 {
            return;
        }
        let x = (p.x / CELL).floor() as i32;
        let z = (p.z / CELL).floor() as i32;
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let cx = x + dx - self.origin_x;
                let cz = z + dz - self.origin_z;
                if cx < 0 || cz < 0 || cx >= self.stride || cz >= self.height {
                    continue;
                }
                let mut i = self.heads[(cz * self.stride + cx) as usize];
                while i >= 0 {
                    let ui = i as usize;
                    f(ui, self.pos[ui], self.radius[ui]);
                    i = self.next[ui];
                }
            }
        }
    }
}
