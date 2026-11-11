//! Facility floor generation and connectivity helpers.

use std::collections::VecDeque;

use rand::{rngs::StdRng, Rng};

use super::decorate::{decorate, place_doors, place_secrets, place_start_airlock};
use super::{Level, Room, RoomKind, Tile, GRID_H, GRID_W};

pub(super) fn reachable(tiles: &[Tile], start: (i32, i32)) -> usize {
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

pub(super) fn is_open(tile: Tile) -> bool {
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
    let rw = 14;
    let rh = 10;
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
    // Compact arenas, short connectors — arena-FPS footprint, not sprawling sims.
    let target = 4 + floor_idx.min(3) as usize;

    for attempt in 0..1100 {
        if rooms.len() >= target {
            break;
        }
        let first = rooms.is_empty();
        let roll = rng.gen::<f32>();
        let (rw, rh) = if first {
            // Floor 1: compact airlock spawn. Later floors keep a mid pad.
            if floor_idx <= 1 {
                (6, 6)
            } else {
                (9, 9)
            }
        } else if roll < 0.36 {
            // Open arenas (varied, but no warehouse-scale boxes).
            (rng.gen_range(11..=15), rng.gen_range(10..=13))
        } else if roll < 0.62 {
            // Mid combat chambers.
            (rng.gen_range(8..=11), rng.gen_range(8..=11))
        } else if roll < 0.78 {
            // Compact vertical pits for parkour fights.
            (rng.gen_range(7..=9), rng.gen_range(7..=9))
        } else if rng.gen_bool(0.5) {
            // Wide bridge galleries (still walkable chambers, not tunnels).
            (rng.gen_range(12..=16), rng.gen_range(5..=7))
        } else {
            (rng.gen_range(5..=7), rng.gen_range(12..=16))
        };

        // Prefer packing near an existing room so connectors stay short.
        let (x0, z0) = if first {
            (w / 2 - rw / 2, h / 2 - rh / 2)
        } else {
            let anchor = &rooms[rng.gen_range(0..rooms.len())];
            let side = rng.gen_range(0..4);
            let gap = rng.gen_range(1..=3);
            let (ax, az) = match side {
                0 => (
                    anchor.x0 - rw - gap + rng.gen_range(0..2),
                    anchor.z0 + rng.gen_range(-2..3),
                ),
                1 => (
                    anchor.x1 + gap - rng.gen_range(0..2),
                    anchor.z0 + rng.gen_range(-2..3),
                ),
                2 => (
                    anchor.x0 + rng.gen_range(-2..3),
                    anchor.z0 - rh - gap + rng.gen_range(0..2),
                ),
                _ => (
                    anchor.x0 + rng.gen_range(-2..3),
                    anchor.z1 + gap - rng.gen_range(0..2),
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
        // Short connectors; insert a mid chamber only on longer spans.
        let width = if dist <= 8 {
            rng.gen_range(3..=4)
        } else if dist <= 14 {
            3
        } else {
            2
        };
        let a = rooms[i].center_cell();
        let b = rooms[j].center_cell();
        if dist > 12 {
            let mid = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            let jw = rng.gen_range(4..=6);
            let jh = rng.gen_range(4..=6);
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
    for _ in 0..2 {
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
                rng.gen_range(2..=4),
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
        let gallery = rw.max(rh) >= 12 && rw.min(rh) <= 7;
        let kind = if i == 0 {
            RoomKind::Start
        } else if i == exit_room {
            RoomKind::Exit
        } else if area >= 95 || gallery || (area >= 72 && rng.gen_bool(0.55)) {
            RoomKind::Arena
        } else if !cache_done && area <= 55 {
            cache_done = true;
            RoomKind::Cache
        } else if !elite_done && area <= 80 && rng.gen_bool(0.6) {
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
    place_start_airlock(&mut level, rng);
    place_doors(&mut level, rng);
    place_secrets(&mut level, rng);
    level
}

pub(super) fn try_place(
    level: &mut Level,
    start: (i32, i32),
    cells: &[(i32, i32)],
    kind: Tile,
) -> bool {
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
