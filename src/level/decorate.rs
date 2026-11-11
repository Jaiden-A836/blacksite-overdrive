//! Cover, platforms, doors, and secret alcoves.

use rand::{rngs::StdRng, Rng};

use super::generate::{is_open, reachable, try_place};
use super::{Level, Room, RoomKind, Tile, GRID_H, GRID_W};

/// Place pillars, crates and raised platforms without sealing the floor graph.
pub(super) fn decorate(level: &mut Level, rng: &mut StdRng) {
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

/// Contiguous floor openings just outside a room edge (corridor throats).
fn entrance_throats(level: &Level, room: &Room) -> Vec<Vec<(i32, i32)>> {
    let mut throats = Vec::new();

    let mut collect_edge = |outside: &[(i32, i32)], inward: &[(i32, i32)]| {
        let mut run = Vec::new();
        for (&out, &inn) in outside.iter().zip(inward) {
            let linked = level.tile(out.0, out.1) == Tile::Floor
                && matches!(level.tile(inn.0, inn.1), Tile::Floor | Tile::Door);
            if linked {
                run.push(out);
            } else if !run.is_empty() {
                throats.push(std::mem::take(&mut run));
            }
        }
        if !run.is_empty() {
            throats.push(run);
        }
    };

    // North / south edges (outside, spanning X).
    for &(z, inward_z) in &[(room.z0 - 1, 1), (room.z1, -1)] {
        if z <= 0 || z >= GRID_H - 1 {
            continue;
        }
        let outside: Vec<_> = (room.x0..room.x1).map(|x| (x, z)).collect();
        let inward: Vec<_> = (room.x0..room.x1).map(|x| (x, z + inward_z)).collect();
        collect_edge(&outside, &inward);
    }
    // West / east edges (outside, spanning Z).
    for &(x, inward_x) in &[(room.x0 - 1, 1), (room.x1, -1)] {
        if x <= 0 || x >= GRID_W - 1 {
            continue;
        }
        let outside: Vec<_> = (room.z0..room.z1).map(|z| (x, z)).collect();
        let inward: Vec<_> = (room.z0..room.z1).map(|z| (x + inward_x, z)).collect();
        collect_edge(&outside, &inward);
    }
    throats
}

fn seal_throat_door(level: &mut Level, start: (i32, i32), throat: &[(i32, i32)]) -> bool {
    if throat.is_empty() {
        return false;
    }
    if throat
        .iter()
        .any(|&(x, z)| (x - start.0).abs() < 2 && (z - start.1).abs() < 2)
    {
        return false;
    }
    // Width scales with the opening: 1-wide stays 1, wider mouths get a 2-cell door.
    let door_w = if throat.len() >= 2 { 2 } else { 1 };
    let start_i = (throat.len() - door_w) / 2;
    let previous: Vec<_> = throat
        .iter()
        .map(|&(x, z)| level.tiles[(z * GRID_W + x) as usize])
        .collect();
    for (i, &(x, z)) in throat.iter().enumerate() {
        let tile = if i >= start_i && i < start_i + door_w {
            Tile::Door
        } else {
            Tile::Wall
        };
        level.tiles[(z * GRID_W + x) as usize] = tile;
    }
    let open_count = level.tiles.iter().filter(|&&t| is_open(t)).count();
    if reachable(&level.tiles, start) != open_count {
        for (&(x, z), &t) in throat.iter().zip(&previous) {
            level.tiles[(z * GRID_W + x) as usize] = t;
        }
        return false;
    }
    true
}

/// Floor-1 only: empty start pad sealed by a door on every corridor mouth.
pub(super) fn place_start_airlock(level: &mut Level, _rng: &mut StdRng) {
    if level.floor_idx != 1 {
        return;
    }
    let start = level.rooms[level.start_room].center_cell();
    let room = level.rooms[level.start_room].clone();
    let mut throats = entrance_throats(level, &room);
    throats.retain(|t| (1..=5).contains(&t.len()));
    for throat in throats {
        seal_throat_door(level, start, &throat);
    }
}

/// Seal Storage / Elite / Cache rooms with 1–2 smashable doorways (not whole throats).
pub(super) fn place_doors(level: &mut Level, rng: &mut StdRng) {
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
        let mut throats = entrance_throats(level, &room);
        // Skip gallery-scale merges; only seal compact doorway mouths.
        throats.retain(|t| (1..=5).contains(&t.len()));
        if throats.is_empty() {
            continue;
        }
        // Narrowest first so true doorways win over wide openings.
        throats.sort_by_key(|t| t.len());
        // At most two smashable entrances; wall the rest shut.
        let door_slots = if throats.len() > 1 && rng.gen_bool(0.4) {
            2
        } else {
            1
        };
        let (door_throats, wall_throats) = throats.split_at(door_slots.min(throats.len()));

        for throat in wall_throats {
            if throat
                .iter()
                .any(|&(x, z)| (x - start.0).abs() < 2 && (z - start.1).abs() < 2)
            {
                continue;
            }
            let previous: Vec<_> = throat
                .iter()
                .map(|&(x, z)| level.tiles[(z * GRID_W + x) as usize])
                .collect();
            for &(x, z) in throat {
                level.tiles[(z * GRID_W + x) as usize] = Tile::Wall;
            }
            let open_count = level.tiles.iter().filter(|&&t| is_open(t)).count();
            if reachable(&level.tiles, start) != open_count {
                for (&(x, z), &t) in throat.iter().zip(&previous) {
                    level.tiles[(z * GRID_W + x) as usize] = t;
                }
            }
        }

        for throat in door_throats {
            seal_throat_door(level, start, throat);
        }
    }
}

/// Carve optional hidden alcoves into solid walls, sealed by a door.
pub(super) fn place_secrets(level: &mut Level, rng: &mut StdRng) {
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
