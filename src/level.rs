//! Procedural facility generation: tile grid, collision queries, themes and meshes.

use std::collections::VecDeque;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use rand::{rngs::StdRng, Rng};

use crate::core::{CELL, COVER_H, PLATFORM_H, WALL_H};

pub const GRID_W: i32 = 64;
pub const GRID_H: i32 = 64;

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

    fn overlaps(&self, o: &Room, margin: i32) -> bool {
        self.x0 - margin < o.x1
            && self.x1 + margin > o.x0
            && self.z0 - margin < o.z1
            && self.z1 + margin > o.z0
    }
}

pub struct Theme {
    pub name: &'static str,
    pub wall: [u8; 3],
    pub floor: [u8; 3],
    pub ceil: [u8; 3],
    pub fog: [f32; 3],
    pub ambient: [f32; 3],
    pub light: [f32; 3],
    pub lamp: [f32; 3],
    pub cover: [f32; 3],
    pub trim: [f32; 3],
    pub wall_style: u8,
    pub floor_style: u8,
    pub fog_end: f32,
}

pub const THEMES: [Theme; 6] = [
    Theme {
        name: "ABANDONED MILITARY BASE",
        wall: [86, 90, 68],
        floor: [58, 56, 46],
        ceil: [38, 40, 34],
        fog: [0.06, 0.07, 0.05],
        ambient: [0.55, 0.58, 0.48],
        light: [1.0, 0.92, 0.7],
        lamp: [1.0, 0.88, 0.55],
        cover: [0.28, 0.32, 0.18],
        trim: [0.85, 0.55, 0.15],
        wall_style: 0,
        floor_style: 3,
        fog_end: 72.0,
    },
    Theme {
        name: "UNDERGROUND RESEARCH FACILITY",
        wall: [92, 104, 110],
        floor: [62, 70, 76],
        ceil: [46, 52, 58],
        fog: [0.05, 0.07, 0.09],
        ambient: [0.48, 0.58, 0.65],
        light: [0.65, 0.9, 1.0],
        lamp: [0.7, 0.95, 1.0],
        cover: [0.45, 0.5, 0.55],
        trim: [0.1, 0.7, 0.8],
        wall_style: 1,
        floor_style: 3,
        fog_end: 78.0,
    },
    Theme {
        name: "INDUSTRIAL PROCESSING PLANT",
        wall: [102, 68, 48],
        floor: [54, 46, 40],
        ceil: [36, 30, 26],
        fog: [0.1, 0.05, 0.03],
        ambient: [0.62, 0.42, 0.3],
        light: [1.0, 0.62, 0.32],
        lamp: [1.0, 0.65, 0.28],
        cover: [0.4, 0.2, 0.1],
        trim: [0.95, 0.6, 0.1],
        wall_style: 2,
        floor_style: 2,
        fog_end: 68.0,
    },
    Theme {
        name: "SECRET GOVERNMENT BUNKER",
        wall: [78, 78, 82],
        floor: [48, 48, 52],
        ceil: [34, 34, 38],
        fog: [0.08, 0.04, 0.04],
        ambient: [0.55, 0.4, 0.4],
        light: [1.0, 0.42, 0.35],
        lamp: [1.0, 0.4, 0.3],
        cover: [0.22, 0.22, 0.24],
        trim: [0.9, 0.15, 0.12],
        wall_style: 2,
        floor_style: 3,
        fog_end: 66.0,
    },
    Theme {
        name: "MILITARY TRAINING COMPLEX",
        wall: [62, 72, 96],
        floor: [52, 56, 68],
        ceil: [38, 42, 54],
        fog: [0.04, 0.05, 0.1],
        ambient: [0.45, 0.52, 0.7],
        light: [0.72, 0.8, 1.0],
        lamp: [0.75, 0.85, 1.0],
        cover: [0.14, 0.22, 0.45],
        trim: [0.95, 0.75, 0.1],
        wall_style: 1,
        floor_style: 3,
        fog_end: 80.0,
    },
    Theme {
        name: "UNDERGROUND WEAPONS FACILITY",
        wall: [68, 48, 84],
        floor: [42, 36, 50],
        ceil: [30, 24, 38],
        fog: [0.08, 0.04, 0.1],
        ambient: [0.52, 0.36, 0.62],
        light: [0.85, 0.45, 0.95],
        lamp: [0.9, 0.42, 0.85],
        cover: [0.28, 0.14, 0.36],
        trim: [0.15, 0.85, 0.5],
        wall_style: 0,
        floor_style: 2,
        fog_end: 70.0,
    },
];

pub struct Level {
    pub w: i32,
    pub h: i32,
    pub tiles: Vec<Tile>,
    pub rooms: Vec<Room>,
    pub theme: usize,
    #[allow(dead_code)]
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

    /// Distance along a ray to the first solid point, or `max` if clear.
    pub fn ray(&self, origin: Vec3, dir: Vec3, max: f32) -> f32 {
        let step = 0.25;
        let mut t = 0.0;
        while t < max {
            let next = (t + step).min(max);
            if self.point_solid(origin + dir * next) {
                let (mut lo, mut hi) = (t, next);
                for _ in 0..6 {
                    let mid = (lo + hi) * 0.5;
                    if self.point_solid(origin + dir * mid) {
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
        let mut dist = vec![u16::MAX; (self.w * self.h) as usize];
        let Some(start) = self.idx(target.0, target.1) else {
            return dist;
        };
        let mut queue = VecDeque::new();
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
        dist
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

fn reachable(tiles: &[Tile], start: (i32, i32)) -> usize {
    let idx = |x: i32, z: i32| (z * GRID_W + x) as usize;
    let mut seen = vec![false; tiles.len()];
    let mut queue = VecDeque::new();
    if tiles[idx(start.0, start.1)] != Tile::Floor {
        return 0;
    }
    seen[idx(start.0, start.1)] = true;
    queue.push_back(start);
    let mut count = 0;
    while let Some((x, z)) = queue.pop_front() {
        count += 1;
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0 || nz < 0 || nx >= GRID_W || nz >= GRID_H {
                continue;
            }
            let i = idx(nx, nz);
            if !seen[i] && matches!(tiles[i], Tile::Floor | Tile::Door) {
                seen[i] = true;
                queue.push_back((nx, nz));
            }
        }
    }
    count
}

fn is_open(tile: Tile) -> bool {
    matches!(tile, Tile::Floor | Tile::Door)
}

fn carve_corridor(
    tiles: &mut [Tile],
    a: (i32, i32),
    b: (i32, i32),
    width: i32,
    horizontal_first: bool,
) {
    let mut carve = |x: i32, z: i32| {
        for dz in 0..width {
            for dx in 0..width {
                let (cx, cz) = (x + dx, z + dz);
                if cx > 0 && cz > 0 && cx < GRID_W - 1 && cz < GRID_H - 1 {
                    tiles[(cz * GRID_W + cx) as usize] = Tile::Floor;
                }
            }
        }
    };
    let corner = if horizontal_first {
        (b.0, a.1)
    } else {
        (a.0, b.1)
    };
    for (from, to) in [(a, corner), (corner, b)] {
        let (mut x, mut z) = from;
        loop {
            carve(x, z);
            if (x, z) == to {
                break;
            }
            x += (to.0 - x).signum();
            z += (to.1 - z).signum();
        }
    }
}

/// Compact safe trading floor: one hall with a counter and an exit alcove.
pub fn generate_shop(floor_idx: u32, theme: usize, rng: &mut StdRng) -> Level {
    let (w, h) = (GRID_W, GRID_H);
    let mut tiles = vec![Tile::Wall; (w * h) as usize];
    let rw = 18;
    let rh = 12;
    let x0 = w / 2 - rw / 2;
    let z0 = h / 2 - rh / 2;
    let hall = Room {
        x0,
        z0,
        x1: x0 + rw,
        z1: z0 + rh,
        kind: RoomKind::Shop,
    };
    for z in hall.z0..hall.z1 {
        for x in hall.x0..hall.x1 {
            tiles[(z * w + x) as usize] = Tile::Floor;
        }
    }
    let exit = Room {
        x0: x0 + rw / 2 - 2,
        z0: z0 + rh + 1,
        x1: x0 + rw / 2 + 2,
        z1: z0 + rh + 5,
        kind: RoomKind::Exit,
    };
    for z in exit.z0..exit.z1 {
        for x in exit.x0..exit.x1 {
            tiles[(z * w + x) as usize] = Tile::Floor;
        }
    }
    // Short corridor between hall and exit.
    carve_corridor(&mut tiles, hall.center_cell(), exit.center_cell(), 3, true);
    let _ = rng; // keep signature consistent / future props
    Level {
        w,
        h,
        tiles,
        rooms: vec![hall, exit],
        theme,
        floor_idx,
        start_room: 0,
        exit_room: 1,
        secret_doors: Vec::new(),
    }
}

/// Generate a new facility floor — Ultrakill-style hubs, arenas, and short connectors.
pub fn generate(floor_idx: u32, theme: usize, rng: &mut StdRng) -> Level {
    let (w, h) = (GRID_W, GRID_H);
    let mut tiles = vec![Tile::Wall; (w * h) as usize];
    let mut rooms: Vec<Room> = Vec::new();
    // Fewer rooms, bigger volumes — less hallway sprawl.
    let target = 5 + floor_idx.min(4) as usize;

    for attempt in 0..1100 {
        if rooms.len() >= target {
            break;
        }
        let first = rooms.is_empty();
        let roll = rng.gen::<f32>();
        let (rw, rh) = if first {
            (11, 11)
        } else if roll < 0.38 {
            // Big open arenas.
            (rng.gen_range(16..=22), rng.gen_range(14..=20))
        } else if roll < 0.62 {
            // Mid combat chambers.
            (rng.gen_range(11..=15), rng.gen_range(10..=14))
        } else if roll < 0.78 {
            // Compact vertical pits for parkour fights.
            (rng.gen_range(8..=11), rng.gen_range(8..=11))
        } else if rng.gen_bool(0.5) {
            // Wide bridge galleries (still walkable chambers, not tunnels).
            (rng.gen_range(16..=22), rng.gen_range(6..=8))
        } else {
            (rng.gen_range(6..=8), rng.gen_range(16..=22))
        };

        // Prefer packing near an existing room so connectors stay short.
        let (x0, z0) = if first {
            (w / 2 - rw / 2, h / 2 - rh / 2)
        } else {
            let anchor = &rooms[rng.gen_range(0..rooms.len())];
            let side = rng.gen_range(0..4);
            let gap = rng.gen_range(2..=5);
            let (ax, az) = match side {
                0 => (
                    anchor.x0 - rw - gap + rng.gen_range(0..3),
                    anchor.z0 + rng.gen_range(-2..3),
                ),
                1 => (
                    anchor.x1 + gap - rng.gen_range(0..3),
                    anchor.z0 + rng.gen_range(-2..3),
                ),
                2 => (
                    anchor.x0 + rng.gen_range(-2..3),
                    anchor.z0 - rh - gap + rng.gen_range(0..3),
                ),
                _ => (
                    anchor.x0 + rng.gen_range(-2..3),
                    anchor.z1 + gap - rng.gen_range(0..3),
                ),
            };
            (ax.clamp(2, w - rw - 2), az.clamp(2, h - rh - 2))
        };
        let room = Room {
            x0,
            z0,
            x1: x0 + rw,
            z1: z0 + rh,
            kind: RoomKind::Combat,
        };
        let margin = if attempt > 600 { 0 } else { 1 };
        if rooms.iter().any(|r| r.overlaps(&room, margin)) {
            continue;
        }
        for z in room.z0..room.z1 {
            for x in room.x0..room.x1 {
                tiles[(z * w + x) as usize] = Tile::Floor;
            }
        }
        rooms.push(room);
    }

    let center_dist = |a: &Room, b: &Room| {
        let (ax, az) = a.center_cell();
        let (bx, bz) = b.center_cell();
        (ax - bx).abs() + (az - bz).abs()
    };
    for i in 1..rooms.len() {
        let j = (0..i)
            .min_by_key(|&j| center_dist(&rooms[i], &rooms[j]))
            .unwrap_or(0);
        let dist = center_dist(&rooms[i], &rooms[j]);
        // Wide short connectors; insert a mid chamber on long spans.
        let width = if dist <= 10 {
            rng.gen_range(4..=5)
        } else if dist <= 18 {
            4
        } else {
            3
        };
        let a = rooms[i].center_cell();
        let b = rooms[j].center_cell();
        if dist > 16 {
            let mid = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            let jw = rng.gen_range(5..=7);
            let jh = rng.gen_range(5..=7);
            let jx0 = (mid.0 - jw / 2).clamp(2, w - jw - 2);
            let jz0 = (mid.1 - jh / 2).clamp(2, h - jh - 2);
            for z in jz0..jz0 + jh {
                for x in jx0..jx0 + jw {
                    tiles[(z * w + x) as usize] = Tile::Floor;
                }
            }
            let junction = (jx0 + jw / 2, jz0 + jh / 2);
            carve_corridor(&mut tiles, a, junction, width, rng.gen_bool(0.5));
            carve_corridor(&mut tiles, junction, b, width, rng.gen_bool(0.5));
        } else {
            carve_corridor(&mut tiles, a, b, width, rng.gen_bool(0.5));
        }
    }
    // A couple of extra loops so arenas interconnect like Ultrakill hubs.
    for _ in 0..3 {
        if rooms.len() < 2 {
            break;
        }
        let a = rng.gen_range(0..rooms.len());
        let b = rng.gen_range(0..rooms.len());
        if a != b {
            carve_corridor(
                &mut tiles,
                rooms[a].center_cell(),
                rooms[b].center_cell(),
                rng.gen_range(3..=5),
                rng.gen_bool(0.5),
            );
        }
    }

    // Classify rooms.
    let start_center = rooms[0].center_cell();
    let mut level = Level {
        w,
        h,
        tiles,
        rooms,
        theme,
        floor_idx,
        start_room: 0,
        exit_room: 0,
        secret_doors: Vec::new(),
    };
    let field = level.flow_field(start_center);
    let mut exit_room = 1.min(level.rooms.len() - 1);
    let mut far = 0;
    for (i, room) in level.rooms.iter().enumerate().skip(1) {
        let (cx, cz) = room.center_cell();
        let d = level.idx(cx, cz).map_or(0, |k| field[k]);
        if d != u16::MAX && d > far {
            far = d;
            exit_room = i;
        }
    }
    level.exit_room = exit_room;
    let count = level.rooms.len();
    let mut cache_done = false;
    let mut elite_done = floor_idx < 2;
    for i in 0..count {
        let area = level.rooms[i].area();
        let (rw, rh) = (
            level.rooms[i].x1 - level.rooms[i].x0,
            level.rooms[i].z1 - level.rooms[i].z0,
        );
        let gallery = rw.max(rh) >= 14 && rw.min(rh) <= 8;
        let kind = if i == 0 {
            RoomKind::Start
        } else if i == exit_room {
            RoomKind::Exit
        } else if area >= 140 || gallery || (area >= 100 && rng.gen_bool(0.55)) {
            RoomKind::Arena
        } else if !cache_done && area <= 80 {
            cache_done = true;
            RoomKind::Cache
        } else if !elite_done && area <= 110 && rng.gen_bool(0.6) {
            elite_done = true;
            RoomKind::Elite
        } else if rng.gen_bool(0.18) {
            RoomKind::Storage
        } else {
            RoomKind::Combat
        };
        level.rooms[i].kind = kind;
    }
    if !cache_done {
        if let Some(i) = (1..count).find(|&i| level.rooms[i].kind == RoomKind::Combat) {
            level.rooms[i].kind = RoomKind::Cache;
        }
    }

    decorate(&mut level, rng);
    place_doors(&mut level, rng);
    place_secrets(&mut level, rng);
    level
}

fn try_place(level: &mut Level, start: (i32, i32), cells: &[(i32, i32)], kind: Tile) -> bool {
    if cells.is_empty() {
        return false;
    }
    let bad = cells.iter().any(|&(cx, cz)| {
        if (cx - start.0).abs() < 2 && (cz - start.1).abs() < 2 {
            return true;
        }
        if level.tile(cx, cz) != Tile::Floor {
            return true;
        }
        (-1..=1).any(|dz| {
            (-1..=1).any(|dx| {
                (dx != 0 || dz != 0)
                    && matches!(level.tile(cx + dx, cz + dz), Tile::Cover | Tile::Platform)
            })
        })
    });
    if bad {
        return false;
    }
    let previous: Vec<_> = cells
        .iter()
        .map(|&(cx, cz)| level.tiles[(cz * GRID_W + cx) as usize])
        .collect();
    for &(cx, cz) in cells {
        level.tiles[(cz * GRID_W + cx) as usize] = kind;
    }
    let floor_count = level.tiles.iter().filter(|&&t| t == Tile::Floor).count();
    if reachable(&level.tiles, start) != floor_count {
        for (&(cx, cz), &t) in cells.iter().zip(&previous) {
            level.tiles[(cz * GRID_W + cx) as usize] = t;
        }
        return false;
    }
    true
}

/// Place pillars, crates and raised platforms without sealing the floor graph.
fn decorate(level: &mut Level, rng: &mut StdRng) {
    let start = level.rooms[0].center_cell();
    for room_idx in 0..level.rooms.len() {
        let room = level.rooms[room_idx].clone();
        if matches!(
            room.kind,
            RoomKind::Start | RoomKind::Cache | RoomKind::Exit | RoomKind::Shop | RoomKind::Secret
        ) {
            continue;
        }
        let (rw, rh) = (room.x1 - room.x0, room.z1 - room.z0);
        if rw < 6 || rh < 6 {
            continue;
        }

        // Perimeter catwalks / ledges for wall-run and air routes.
        if matches!(
            room.kind,
            RoomKind::Arena | RoomKind::Combat | RoomKind::Elite
        ) && rw >= 8
            && rh >= 8
        {
            let ledge_runs = if room.kind == RoomKind::Arena { 7 } else { 3 };
            for _ in 0..ledge_runs {
                let along_x = rng.gen_bool(0.5);
                let len = rng.gen_range(3..=6);
                let mut cells = Vec::new();
                if along_x {
                    let z = if rng.gen_bool(0.5) {
                        room.z0 + 1
                    } else {
                        room.z1 - 2
                    };
                    let lo = room.x0 + 2;
                    let hi = room.x1 - 2;
                    if lo >= hi {
                        continue;
                    }
                    let x = rng.gen_range(lo..hi);
                    for k in 0..len {
                        let cx = x + k;
                        if cx >= room.x1 - 1 {
                            break;
                        }
                        cells.push((cx, z));
                    }
                } else {
                    let x = if rng.gen_bool(0.5) {
                        room.x0 + 1
                    } else {
                        room.x1 - 2
                    };
                    let lo = room.z0 + 2;
                    let hi = room.z1 - 2;
                    if lo >= hi {
                        continue;
                    }
                    let z = rng.gen_range(lo..hi);
                    for k in 0..len {
                        let cz = z + k;
                        if cz >= room.z1 - 1 {
                            break;
                        }
                        cells.push((x, cz));
                    }
                }
                try_place(level, start, &cells, Tile::Platform);
            }
        }

        // Stepping stones / islands — denser in arenas for Ultrakill parkour.
        if matches!(
            room.kind,
            RoomKind::Arena | RoomKind::Combat | RoomKind::Elite
        ) && rw >= 9
            && rh >= 9
        {
            let islands = if room.kind == RoomKind::Arena {
                rng.gen_range(4..=7)
            } else {
                rng.gen_range(2..=4)
            };
            for _ in 0..islands {
                let x = rng.gen_range(room.x0 + 3..room.x1 - 3);
                let z = rng.gen_range(room.z0 + 3..room.z1 - 3);
                let cells = if rng.gen_bool(0.55) {
                    vec![(x, z), (x + 1, z)]
                } else {
                    vec![(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)]
                };
                try_place(level, start, &cells, Tile::Platform);
            }
            // Stair-step runs into the room for vertical approach routes.
            if room.kind == RoomKind::Arena {
                for _ in 0..2 {
                    let along_x = rng.gen_bool(0.5);
                    let steps = rng.gen_range(3..=5);
                    let mut cells = Vec::new();
                    if along_x {
                        let z = rng.gen_range(room.z0 + 3..room.z1 - 3);
                        let x = room.x0 + 2;
                        for k in 0..steps {
                            cells.push((x + k, z));
                        }
                    } else {
                        let x = rng.gen_range(room.x0 + 3..room.x1 - 3);
                        let z = room.z0 + 2;
                        for k in 0..steps {
                            cells.push((x, z + k));
                        }
                    }
                    try_place(level, start, &cells, Tile::Platform);
                }
            }
        }

        let clusters = match room.kind {
            RoomKind::Arena => 5,
            RoomKind::Storage => 7,
            _ => 2 + rng.gen_range(0..3),
        };
        if rw < 6 || rh < 6 {
            continue;
        }
        for _ in 0..clusters {
            let x_lo = room.x0 + 2;
            let x_hi = room.x1 - 2;
            let z_lo = room.z0 + 2;
            let z_hi = room.z1 - 2;
            if x_lo >= x_hi || z_lo >= z_hi {
                break;
            }
            let x = rng.gen_range(x_lo..x_hi);
            let z = rng.gen_range(z_lo..z_hi);
            let pillar = room.kind == RoomKind::Arena && rng.gen_bool(0.4);
            let horizontal = rng.gen_bool(0.5);
            let len = if pillar { 1 } else { rng.gen_range(1..=3) };
            let mut cells = Vec::new();
            for k in 0..len {
                let (cx, cz) = if horizontal { (x + k, z) } else { (x, z + k) };
                if cx >= room.x1 - 2 || cz >= room.z1 - 2 {
                    break;
                }
                cells.push((cx, cz));
            }
            let kind = if pillar { Tile::Wall } else { Tile::Cover };
            try_place(level, start, &cells, kind);
        }
    }
}

/// Seal Storage / Elite / Cache rooms with a smashable door at one entrance.
fn place_doors(level: &mut Level, rng: &mut StdRng) {
    let start = level.rooms[level.start_room].center_cell();
    let sealed: Vec<usize> = level
        .rooms
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            matches!(
                r.kind,
                RoomKind::Storage | RoomKind::Elite | RoomKind::Cache
            )
        })
        .map(|(i, _)| i)
        .collect();
    for room_idx in sealed {
        let room = level.rooms[room_idx].clone();
        let mut candidates = Vec::new();
        for z in room.z0..room.z1 {
            for x in room.x0..room.x1 {
                if level.tile(x, z) != Tile::Floor {
                    continue;
                }
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, nz) = (x + dx, z + dz);
                    if room.contains(cell_center(nx, nz)) {
                        continue;
                    }
                    if level.tile(nx, nz) == Tile::Floor {
                        // Prefer the corridor cell just outside the room.
                        candidates.push((nx, nz));
                    }
                }
            }
        }
        if candidates.is_empty() {
            continue;
        }
        let pick = candidates[rng.gen_range(0..candidates.len())];
        // Don't door-block the start pad or trap the exit path if no alternate route.
        if (pick.0 - start.0).abs() < 2 && (pick.1 - start.1).abs() < 2 {
            continue;
        }
        let i = (pick.1 * GRID_W + pick.0) as usize;
        level.tiles[i] = Tile::Door;
        let open_count = level.tiles.iter().filter(|&&t| is_open(t)).count();
        if reachable(&level.tiles, start) != open_count {
            level.tiles[i] = Tile::Floor;
        }
    }
}

/// Carve optional hidden alcoves into solid walls, sealed by a door.
fn place_secrets(level: &mut Level, rng: &mut StdRng) {
    let start = level.rooms[level.start_room].center_cell();
    let secret_count = 1 + rng.gen_range(0..2);
    let mut placed = 0;
    for _ in 0..40 {
        if placed >= secret_count {
            break;
        }
        let hosts: Vec<usize> = level
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                matches!(
                    r.kind,
                    RoomKind::Combat | RoomKind::Arena | RoomKind::Storage | RoomKind::Elite
                )
            })
            .map(|(i, _)| i)
            .collect();
        if hosts.is_empty() {
            break;
        }
        let host = &level.rooms[hosts[rng.gen_range(0..hosts.len())]];
        if host.x1 - host.x0 < 4 || host.z1 - host.z0 < 4 {
            continue;
        }
        let along_x = rng.gen_bool(0.5);
        let (door_x, door_z, inward_x, inward_z) = if along_x {
            let lo = host.x0 + 1;
            let hi = host.x1 - 1;
            if lo >= hi {
                continue;
            }
            let x = rng.gen_range(lo..hi);
            let outward = if rng.gen_bool(0.5) { -1 } else { 1 };
            let z = if outward < 0 { host.z0 } else { host.z1 - 1 };
            if level.tile(x, z) != Tile::Floor {
                continue;
            }
            (x, z + outward, 0, outward)
        } else {
            let lo = host.z0 + 1;
            let hi = host.z1 - 1;
            if lo >= hi {
                continue;
            }
            let z = rng.gen_range(lo..hi);
            let outward = if rng.gen_bool(0.5) { -1 } else { 1 };
            let x = if outward < 0 { host.x0 } else { host.x1 - 1 };
            if level.tile(x, z) != Tile::Floor {
                continue;
            }
            (x + outward, z, outward, 0)
        };
        // Door sits in the wall ring; alcove digs further out.
        if door_x <= 1 || door_z <= 1 || door_x >= GRID_W - 2 || door_z >= GRID_H - 2 {
            continue;
        }
        if level.tile(door_x, door_z) != Tile::Wall {
            continue;
        }
        let depth = rng.gen_range(3..=4);
        let width = rng.gen_range(2..=3);
        let mut cells = Vec::new();
        let mut ok = true;
        for d in 1..=depth {
            for w in 0..width {
                let (cx, cz) = if inward_x != 0 {
                    (door_x + inward_x * d, door_z - (width / 2) + w)
                } else {
                    (door_x - (width / 2) + w, door_z + inward_z * d)
                };
                if cx <= 1 || cz <= 1 || cx >= GRID_W - 2 || cz >= GRID_H - 2 {
                    ok = false;
                    break;
                }
                if level.tile(cx, cz) != Tile::Wall {
                    ok = false;
                    break;
                }
                // Keep a wall buffer from existing open space (except the door face).
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, nz) = (cx + dx, cz + dz);
                    if (nx, nz) == (door_x, door_z) {
                        continue;
                    }
                    if is_open(level.tile(nx, nz)) {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
                cells.push((cx, cz));
            }
            if !ok {
                break;
            }
        }
        if !ok || cells.len() < 4 {
            continue;
        }
        let previous: Vec<_> = cells
            .iter()
            .map(|&(cx, cz)| level.tiles[(cz * GRID_W + cx) as usize])
            .collect();
        let door_prev = level.tiles[(door_z * GRID_W + door_x) as usize];
        for &(cx, cz) in &cells {
            level.tiles[(cz * GRID_W + cx) as usize] = Tile::Floor;
        }
        level.tiles[(door_z * GRID_W + door_x) as usize] = Tile::Door;
        let open_count = level.tiles.iter().filter(|&&t| is_open(t)).count();
        if reachable(&level.tiles, start) != open_count {
            for (&(cx, cz), &t) in cells.iter().zip(&previous) {
                level.tiles[(cz * GRID_W + cx) as usize] = t;
            }
            level.tiles[(door_z * GRID_W + door_x) as usize] = door_prev;
            continue;
        }
        let (mut x0, mut z0, mut x1, mut z1) = (cells[0].0, cells[0].1, cells[0].0, cells[0].1);
        for &(cx, cz) in &cells {
            x0 = x0.min(cx);
            z0 = z0.min(cz);
            x1 = x1.max(cx + 1);
            z1 = z1.max(cz + 1);
        }
        level.rooms.push(Room {
            x0,
            z0,
            x1,
            z1,
            kind: RoomKind::Secret,
        });
        level.secret_doors.push((door_x, door_z));
        placed += 1;
    }
}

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
            RenderAssetUsages::default(),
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
            // Dense ceiling panels so rooms read clearly without pure darkness.
            if (x * 7 + z * 13) % 3 == 0 {
                let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
                let (s, y) = (0.85, hh - 0.04);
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

/// 32x32 pixel-art style texture for a surface.
pub fn make_texture(base: [u8; 3], style: u8, rng: &mut StdRng) -> Image {
    const N: usize = 32;
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let mut shade = 1.0 + rng.gen_range(-0.09..0.09);
            match style {
                0 => {
                    let row = y / 8;
                    let off = if row % 2 == 0 { 0 } else { 8 };
                    if y % 8 == 0 || (x + off) % 16 == 0 {
                        shade *= 0.55;
                    }
                }
                1 => {
                    let (lx, ly) = (x % 16, y % 16);
                    if lx == 0 || ly == 0 {
                        shade *= 0.6;
                    } else if lx == 1 || ly == 1 {
                        shade *= 1.15;
                    }
                    if (lx == 3 || lx == 12) && (ly == 3 || ly == 12) {
                        shade *= 0.5;
                    }
                }
                2 => {
                    if y % 11 == 0 {
                        shade *= 0.6;
                    }
                    if x % 16 == 0 {
                        shade *= 0.75;
                    }
                    if (x + y) % 16 < 2 {
                        shade *= 0.88;
                    }
                }
                _ => {
                    let check = ((x / 16) + (y / 16)) % 2 == 0;
                    shade *= if check { 1.08 } else { 0.86 };
                    if x % 16 == 0 || y % 16 == 0 {
                        shade *= 0.7;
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

#[cfg(test)]
mod tests {
    use rand::SeedableRng;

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
}
