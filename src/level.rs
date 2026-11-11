//! Procedural facility generation: tile grid, collision queries, themes and meshes.

use std::collections::VecDeque;

use bevy::prelude::*;
use rand::Rng;

use crate::core::{CELL, COVER_H, PLATFORM_H, WALL_H};

mod decorate;
mod generate;
mod mesh;
mod texture;
mod theme;

pub use generate::{generate, generate_shop};
pub use mesh::build_meshes;
#[allow(unused_imports)] // public API: crate::level::LevelMeshes
pub use mesh::LevelMeshes;
pub use texture::make_texture;
pub use theme::{Theme, THEMES};

pub const GRID_W: i32 = 44;
pub const GRID_H: i32 = 44;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Floor,
    Cover,
    /// Raised parkour ledge the player can stand on / wall-run past.
    Platform,
    /// Breakable door — walkable for path graphs, solid until smashed.
    Door,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Start,
    Combat,
    Arena,
    Storage,
    Cache,
    Elite,
    Exit,
    /// Optional hidden alcove sealed by a door; rewards only.
    Secret,
    /// Safe trading floor — no combat encounters.
    Shop,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub kind: RoomKind,
}

impl Room {
    pub fn center_cell(&self) -> (i32, i32) {
        ((self.x0 + self.x1) / 2, (self.z0 + self.z1) / 2)
    }

    pub fn center(&self) -> Vec3 {
        let (x, z) = self.center_cell();
        cell_center(x, z)
    }

    pub fn area(&self) -> i32 {
        (self.x1 - self.x0) * (self.z1 - self.z0)
    }

    pub fn contains(&self, p: Vec3) -> bool {
        let (x, z) = cell_of(p);
        x >= self.x0 && x < self.x1 && z >= self.z0 && z < self.z1
    }

    pub(crate) fn overlaps(&self, o: &Room, margin: i32) -> bool {
        self.x0 - margin < o.x1
            && self.x1 + margin > o.x0
            && self.z0 - margin < o.z1
            && self.z1 + margin > o.z0
    }
}

pub struct Level {
    pub w: i32,
    pub h: i32,
    pub tiles: Vec<Tile>,
    pub rooms: Vec<Room>,
    pub theme: usize,
    pub floor_idx: u32,
    pub start_room: usize,
    pub exit_room: usize,
    /// Door cells that seal secret alcoves.
    pub secret_doors: Vec<(i32, i32)>,
}

impl bevy::prelude::Resource for Level {}

pub fn cell_of(p: Vec3) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32)
}

pub fn cell_center(x: i32, z: i32) -> Vec3 {
    Vec3::new((x as f32 + 0.5) * CELL, 0.0, (z as f32 + 0.5) * CELL)
}

fn ray_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3, t0: f32, t1: f32) -> Option<f32> {
    let mut near = t0;
    let mut far = t1;
    for i in 0..3 {
        let o = origin[i];
        let d = dir[i];
        if d.abs() < 1e-8 {
            if o < min[i] || o > max[i] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t_near = (min[i] - o) * inv;
        let mut t_far = (max[i] - o) * inv;
        if t_near > t_far {
            std::mem::swap(&mut t_near, &mut t_far);
        }
        near = near.max(t_near);
        far = far.min(t_far);
        if near > far {
            return None;
        }
    }
    (near <= t1 && far >= t0).then_some(near.max(t0))
}

const COVER_INSET: f32 = 0.2;

impl Level {
    fn idx(&self, x: i32, z: i32) -> Option<usize> {
        (x >= 0 && z >= 0 && x < self.w && z < self.h).then(|| (z * self.w + x) as usize)
    }

    pub fn tile(&self, x: i32, z: i32) -> Tile {
        self.idx(x, z).map_or(Tile::Wall, |i| self.tiles[i])
    }

    pub fn walkable(&self, x: i32, z: i32) -> bool {
        matches!(self.tile(x, z), Tile::Floor | Tile::Door)
    }

    pub fn set_tile(&mut self, x: i32, z: i32, tile: Tile) {
        if let Some(i) = self.idx(x, z) {
            self.tiles[i] = tile;
        }
    }

    fn obstacle_inset(tile: Tile) -> Option<(f32, f32)> {
        match tile {
            Tile::Cover => Some((COVER_H, COVER_INSET)),
            Tile::Platform => Some((PLATFORM_H, 0.08)),
            _ => None,
        }
    }

    /// Does a square footprint of half-size `r` at (x, z) with feet at height `feet` intersect geometry?
    pub fn solid_at(&self, x: f32, z: f32, r: f32, feet: f32) -> bool {
        let (cx0, cz0) = cell_of(Vec3::new(x - r, 0.0, z - r));
        let (cx1, cz1) = cell_of(Vec3::new(x + r, 0.0, z + r));
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                match self.tile(cx, cz) {
                    Tile::Wall | Tile::Door => return true,
                    t @ (Tile::Cover | Tile::Platform) => {
                        let Some((top, inset)) = Self::obstacle_inset(t) else {
                            continue;
                        };
                        if feet >= top - 0.05 {
                            continue;
                        }
                        let lo_x = cx as f32 * CELL + inset;
                        let hi_x = (cx + 1) as f32 * CELL - inset;
                        let lo_z = cz as f32 * CELL + inset;
                        let hi_z = (cz + 1) as f32 * CELL - inset;
                        if x + r > lo_x && x - r < hi_x && z + r > lo_z && z - r < hi_z {
                            return true;
                        }
                    }
                    _ => {}
                }
            }
        }
        false
    }

    /// Height of the floor under a footprint (cover / platform tops can be stood on).
    pub fn ground_at(&self, x: f32, z: f32, r: f32, feet: f32) -> f32 {
        let r = r * 0.9;
        let (cx0, cz0) = cell_of(Vec3::new(x - r, 0.0, z - r));
        let (cx1, cz1) = cell_of(Vec3::new(x + r, 0.0, z + r));
        let mut best: f32 = 0.0;
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                let Some((top, inset)) = Self::obstacle_inset(self.tile(cx, cz)) else {
                    continue;
                };
                if feet < top - 0.45 {
                    continue;
                }
                let lo_x = cx as f32 * CELL + inset;
                let hi_x = (cx + 1) as f32 * CELL - inset;
                let lo_z = cz as f32 * CELL + inset;
                let hi_z = (cz + 1) as f32 * CELL - inset;
                if x + r > lo_x && x - r < hi_x && z + r > lo_z && z - r < hi_z {
                    best = best.max(top);
                }
            }
        }
        best
    }

    pub fn point_solid(&self, p: Vec3) -> bool {
        if p.y < 0.0 || p.y > WALL_H {
            return true;
        }
        let (cx, cz) = cell_of(p);
        match self.tile(cx, cz) {
            Tile::Wall | Tile::Door => true,
            t @ (Tile::Cover | Tile::Platform) => {
                let Some((top, inset)) = Self::obstacle_inset(t) else {
                    return false;
                };
                if p.y >= top {
                    return false;
                }
                let lx = p.x - cx as f32 * CELL;
                let lz = p.z - cz as f32 * CELL;
                lx > inset && lx < CELL - inset && lz > inset && lz < CELL - inset
            }
            _ => false,
        }
    }

    /// Outward normal of the nearest vertical wall beside the player, if any.
    pub fn wall_normal_at(&self, pos: Vec3, r: f32) -> Option<Vec3> {
        let probe = r + 0.22;
        let feet = pos.y.max(0.2);
        let dirs = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
        for dir in dirs {
            let hit = pos + dir * probe;
            if self.solid_at(hit.x, hit.z, 0.08, feet)
                && !self.solid_at(pos.x - dir.x * 0.05, pos.z - dir.z * 0.05, r * 0.85, feet)
            {
                return Some(-dir);
            }
        }
        None
    }

    /// Distance along a unit ray to the first solid point, or `max` if clear.
    /// Grid DDA: one test per crossed cell instead of a fixed world-space step.
    pub fn ray(&self, origin: Vec3, dir: Vec3, max: f32) -> f32 {
        if max <= 0.0 || self.point_solid(origin) {
            return 0.0;
        }
        let mut limit = max;
        if dir.y > 1e-8 {
            let t_ceil = (WALL_H - origin.y) / dir.y;
            if t_ceil >= 0.0 {
                limit = limit.min(t_ceil);
            }
        } else if dir.y < -1e-8 {
            let t_floor = (0.0 - origin.y) / dir.y;
            if t_floor >= 0.0 {
                limit = limit.min(t_floor);
            }
        } else if origin.y <= 0.0 || origin.y >= WALL_H {
            return 0.0;
        }
        if limit <= 0.0 {
            return 0.0;
        }

        let mut cx = (origin.x / CELL).floor() as i32;
        let mut cz = (origin.z / CELL).floor() as i32;
        let step_x: i32 = if dir.x >= 0.0 { 1 } else { -1 };
        let step_z: i32 = if dir.z >= 0.0 { 1 } else { -1 };
        let inv_x = if dir.x.abs() > 1e-8 {
            1.0 / dir.x.abs()
        } else {
            f32::INFINITY
        };
        let inv_z = if dir.z.abs() > 1e-8 {
            1.0 / dir.z.abs()
        } else {
            f32::INFINITY
        };
        let mut t_max_x = if dir.x.abs() <= 1e-8 {
            f32::INFINITY
        } else if dir.x > 0.0 {
            ((cx + 1) as f32 * CELL - origin.x) * inv_x
        } else {
            (origin.x - cx as f32 * CELL) * inv_x
        };
        let mut t_max_z = if dir.z.abs() <= 1e-8 {
            f32::INFINITY
        } else if dir.z > 0.0 {
            ((cz + 1) as f32 * CELL - origin.z) * inv_z
        } else {
            (origin.z - cz as f32 * CELL) * inv_z
        };
        let t_delta_x = CELL * inv_x;
        let t_delta_z = CELL * inv_z;

        let mut t_enter = 0.0;
        for _ in 0..128 {
            let t_exit = t_max_x.min(t_max_z).min(limit);
            if t_exit >= t_enter {
                if let Some(hit) = self.cell_span_hit(origin, dir, cx, cz, t_enter, t_exit) {
                    return hit;
                }
            }
            if t_exit >= limit - 1e-4 {
                return limit;
            }
            if t_max_x <= t_max_z {
                cx += step_x;
                t_enter = t_max_x;
                t_max_x += t_delta_x;
            } else {
                cz += step_z;
                t_enter = t_max_z;
                t_max_z += t_delta_z;
            }
        }
        limit
    }

    fn cell_span_hit(
        &self,
        origin: Vec3,
        dir: Vec3,
        cx: i32,
        cz: i32,
        t0: f32,
        t1: f32,
    ) -> Option<f32> {
        match self.tile(cx, cz) {
            Tile::Wall | Tile::Door => Some(t0.max(0.0)),
            t @ (Tile::Cover | Tile::Platform) => {
                let (top, inset) = Self::obstacle_inset(t)?;
                let min = Vec3::new(cx as f32 * CELL + inset, 0.0, cz as f32 * CELL + inset);
                let max = Vec3::new(
                    (cx + 1) as f32 * CELL - inset,
                    top,
                    (cz + 1) as f32 * CELL - inset,
                );
                ray_aabb(origin, dir, min, max, t0, t1)
            }
            _ => None,
        }
    }

    pub fn los(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let len = d.length();
        len < 0.01 || self.ray(a, d / len, len) >= len - 0.05
    }

    /// Slide-move on the horizontal plane. Returns the new position and whether a cover/wall blocked each axis.
    pub fn slide_move(&self, pos: Vec3, delta: Vec3, r: f32) -> (Vec3, bool) {
        let mut p = pos;
        let mut blocked = false;
        if delta.x != 0.0 {
            if self.solid_at(p.x + delta.x, p.z, r, p.y) {
                blocked = true;
            } else {
                p.x += delta.x;
            }
        }
        if delta.z != 0.0 {
            if self.solid_at(p.x, p.z + delta.z, r, p.y) {
                blocked = true;
            } else {
                p.z += delta.z;
            }
        }
        (p, blocked)
    }

    /// Breadth-first distance (in cells) from `target` over walkable tiles. `u16::MAX` means unreachable.
    pub fn flow_field(&self, target: (i32, i32)) -> Vec<u16> {
        let mut dist = Vec::new();
        let mut queue = VecDeque::new();
        self.flow_field_into(target, &mut dist, &mut queue);
        dist
    }

    /// Same as [`Self::flow_field`], writing into caller-owned buffers.
    pub fn flow_field_into(
        &self,
        target: (i32, i32),
        dist: &mut Vec<u16>,
        queue: &mut VecDeque<(i32, i32)>,
    ) {
        let n = (self.w * self.h) as usize;
        dist.clear();
        dist.resize(n, u16::MAX);
        queue.clear();
        let Some(start) = self.idx(target.0, target.1) else {
            return;
        };
        dist[start] = 0;
        queue.push_back(target);
        while let Some((x, z)) = queue.pop_front() {
            let d = dist[(z * self.w + x) as usize];
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let (nx, nz) = (x + dx, z + dz);
                    if !self.walkable(nx, nz) {
                        continue;
                    }
                    if dx != 0
                        && dz != 0
                        && (!self.walkable(x + dx, z) || !self.walkable(x, z + dz))
                    {
                        continue;
                    }
                    let i = (nz * self.w + nx) as usize;
                    if dist[i] == u16::MAX {
                        dist[i] = d + 1;
                        queue.push_back((nx, nz));
                    }
                }
            }
        }
    }

    /// Best neighbouring cell to step toward the field's target.
    pub fn flow_step(&self, field: &[u16], from: (i32, i32)) -> Option<(i32, i32)> {
        let here = *field.get(self.idx(from.0, from.1)?)?;
        let mut best = None;
        let mut best_d = here;
        for dz in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let (nx, nz) = (from.0 + dx, from.1 + dz);
                if !self.walkable(nx, nz) {
                    continue;
                }
                if dx != 0
                    && dz != 0
                    && (!self.walkable(from.0 + dx, from.1) || !self.walkable(from.0, from.1 + dz))
                {
                    continue;
                }
                let d = field[(nz * self.w + nx) as usize];
                if d < best_d {
                    best_d = d;
                    best = Some((nx, nz));
                }
            }
        }
        best
    }

    #[allow(dead_code)]
    pub fn field_at(&self, field: &[u16], p: Vec3) -> u16 {
        let (x, z) = cell_of(p);
        self.idx(x, z).map_or(u16::MAX, |i| field[i])
    }

    pub fn random_floor_in(&self, room: &Room, rng: &mut impl Rng, margin: i32) -> Option<Vec3> {
        for _ in 0..30 {
            let lo_x = (room.x0 + margin).min(room.x1 - 1);
            let hi_x = (room.x1 - margin).max(lo_x + 1);
            let lo_z = (room.z0 + margin).min(room.z1 - 1);
            let hi_z = (room.z1 - margin).max(lo_z + 1);
            let x = rng.gen_range(lo_x..hi_x);
            let z = rng.gen_range(lo_z..hi_z);
            if self.walkable(x, z) {
                return Some(cell_center(x, z));
            }
        }
        None
    }

    pub fn room_at(&self, p: Vec3) -> Option<usize> {
        self.rooms.iter().position(|r| r.contains(p))
    }
}

#[cfg(test)]
mod tests {
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    use super::generate::{is_open, reachable};
    use super::*;

    #[test]
    fn generated_floors_are_connected() {
        for floor in 1..12 {
            for seed in 0..20u64 {
                let mut rng = StdRng::seed_from_u64(seed * 31 + floor as u64);
                let level = generate(floor, (seed % 6) as usize, &mut rng);
                let start = level.rooms[level.start_room].center_cell();
                let open_count = level.tiles.iter().filter(|&&t| is_open(t)).count();
                assert_eq!(reachable(&level.tiles, start), open_count);
                let field = level.flow_field(start);
                let (ex, ez) = level.rooms[level.exit_room].center_cell();
                assert_ne!(level.field_at(&field, cell_center(ex, ez)), u16::MAX);
            }
        }
    }

    #[test]
    fn ray_stops_at_walls() {
        let mut rng = StdRng::seed_from_u64(7);
        let level = generate(1, 0, &mut rng);
        let start = level.rooms[0].center() + Vec3::Y * 1.5;
        assert!(level.ray(start, Vec3::X, 500.0) < 500.0);
        assert!(!level.point_solid(start));
    }

    #[test]
    fn dda_matches_marched_rays() {
        fn march(level: &Level, origin: Vec3, dir: Vec3, max: f32) -> f32 {
            let step = 0.25;
            let mut t = 0.0;
            while t < max {
                let next = (t + step).min(max);
                if level.point_solid(origin + dir * next) {
                    let (mut lo, mut hi) = (t, next);
                    for _ in 0..6 {
                        let mid = (lo + hi) * 0.5;
                        if level.point_solid(origin + dir * mid) {
                            hi = mid;
                        } else {
                            lo = mid;
                        }
                    }
                    return lo;
                }
                t = next;
            }
            max
        }

        let mut rng = StdRng::seed_from_u64(11);
        let level = generate(4, 2, &mut rng);
        let origin = level.rooms[0].center() + Vec3::Y * 1.6;
        let dirs = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Z,
            Vec3::NEG_Z,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::new(1.0, 0.2, 0.4).normalize(),
            Vec3::new(-0.6, -0.15, 0.8).normalize(),
            Vec3::new(0.2, 0.0, -1.0).normalize(),
        ];
        for dir in dirs {
            let a = level.ray(origin, dir, 40.0);
            let b = march(&level, origin, dir, 40.0);
            assert!((a - b).abs() < 0.45, "ray {a} vs march {b} along {dir:?}");
        }
    }

    #[test]
    fn floor_one_start_is_empty_airlock() {
        for seed in 0..30u64 {
            let mut rng = StdRng::seed_from_u64(seed * 19 + 5);
            let level = generate(1, (seed % 6) as usize, &mut rng);
            let start = &level.rooms[level.start_room];
            assert_eq!(start.kind, RoomKind::Start);
            assert!(
                start.area() <= 49,
                "floor-1 start should be compact, got area {} seed {seed}",
                start.area()
            );
            let mut door_runs = 0;
            for z in start.z0 - 1..=start.z1 {
                for x in start.x0 - 1..=start.x1 {
                    if level.tile(x, z) != Tile::Door {
                        continue;
                    }
                    let outside =
                        x == start.x0 - 1 || x == start.x1 || z == start.z0 - 1 || z == start.z1;
                    if outside {
                        door_runs += 1;
                    }
                }
            }
            assert!(
                door_runs >= 1,
                "floor-1 start needs at least one exit door (seed {seed})"
            );
            for z in start.z0..start.z1 {
                for x in start.x0..start.x1 {
                    assert_eq!(
                        level.tile(x, z),
                        Tile::Floor,
                        "start interior must stay empty floor at ({x},{z}) seed {seed}"
                    );
                }
            }
        }
    }

    #[test]
    fn sealed_room_doors_sit_on_outside_throats() {
        for seed in 0..40u64 {
            let mut rng = StdRng::seed_from_u64(seed * 17 + 3);
            let level = generate(3, (seed % 6) as usize, &mut rng);
            let sealed: Vec<_> = level
                .rooms
                .iter()
                .filter(|r| {
                    matches!(
                        r.kind,
                        RoomKind::Storage | RoomKind::Elite | RoomKind::Cache
                    )
                })
                .collect();
            for room in sealed {
                let mut door_cells = Vec::new();
                for z in 0..level.h {
                    for x in 0..level.w {
                        if level.tile(x, z) != Tile::Door {
                            continue;
                        }
                        if level.secret_doors.contains(&(x, z)) {
                            continue;
                        }
                        // Door must touch this room from just outside its bounds.
                        let outside =
                            x == room.x0 - 1 || x == room.x1 || z == room.z0 - 1 || z == room.z1;
                        let touches = (x >= room.x0 - 1 && x <= room.x1)
                            && (z >= room.z0 - 1 && z <= room.z1);
                        if !touches {
                            continue;
                        }
                        assert!(
                            outside,
                            "door ({x},{z}) should sit on room perimeter for seed {seed}"
                        );
                        assert!(
                            !room.contains(cell_center(x, z)),
                            "door ({x},{z}) should be outside room interior for seed {seed}"
                        );
                        door_cells.push((x, z));
                    }
                }
                // Group into runs; sealed rooms get at most two doorways, each ≤2 cells.
                let mut runs = 0;
                let mut seen = std::collections::HashSet::new();
                for &(x, z) in &door_cells {
                    if !seen.insert((x, z)) {
                        continue;
                    }
                    runs += 1;
                    let mut len = 1;
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (mut cx, mut cz) = (x + dx, z + dz);
                        while door_cells.contains(&(cx, cz)) && seen.insert((cx, cz)) {
                            len += 1;
                            cx += dx;
                            cz += dz;
                        }
                    }
                    assert!(
                        len <= 2,
                        "doorway wider than 2 cells ({len}) for seed {seed}"
                    );
                }
                assert!(runs <= 2, "sealed room has {runs} doorways for seed {seed}");
            }
        }
    }
}
