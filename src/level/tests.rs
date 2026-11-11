//! Generation and collision invariants checked across many seeds.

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
                    let touches =
                        (x >= room.x0 - 1 && x <= room.x1) && (z >= room.z0 - 1 && z <= room.z1);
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
