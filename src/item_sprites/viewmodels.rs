//! First-person viewmodel sprites, painted with Doom-style foreshortening
//! (grip near the camera, barrel tapering into the scene).

use bevy::prelude::*;

use super::USAGE;
use crate::sprite::Canvas;
use crate::weapons::WeaponKind;

/// Larger canvas than the icons so foreshortened shapes keep their detail.
const VIEW_SIZE: usize = 64;

/// Camera-local barrel tip on the gun quad (matches `paint_gun` tip pixels).
pub fn gun_barrel_offset(kind: WeaponKind) -> Vec3 {
    let size = gun_view_size(kind);
    let (tx, ty) = gun_tip_px(kind);
    let n = VIEW_SIZE as f32;
    let lx = ((tx as f32 + 0.5) / n - 0.5) * size.x;
    let ly = (0.5 - (ty as f32 + 0.5) / n) * size.y;
    // Slightly forward of the card so shots clear the sprite face.
    Vec3::new(lx, ly, -0.05)
}

pub(super) fn gun_view_size(kind: WeaponKind) -> Vec2 {
    match kind {
        WeaponKind::Pistol => Vec2::new(0.52, 0.54),
        WeaponKind::Revolver => Vec2::new(0.58, 0.56),
        WeaponKind::HandCannon => Vec2::new(0.68, 0.62),
        WeaponKind::Smg => Vec2::new(0.72, 0.60),
        WeaponKind::Rifle => Vec2::new(0.88, 0.58),
        WeaponKind::Shotgun => Vec2::new(0.82, 0.60),
        WeaponKind::SuperShotgun => Vec2::new(0.84, 0.62),
        WeaponKind::Plasma => Vec2::new(0.78, 0.66),
        WeaponKind::Flamethrower => Vec2::new(0.80, 0.70),
        WeaponKind::Sniper => Vec2::new(0.98, 0.54),
        WeaponKind::Launcher => Vec2::new(0.80, 0.68),
        WeaponKind::Minigun => Vec2::new(0.90, 0.72),
        WeaponKind::Bfg => Vec2::new(0.96, 0.76),
        WeaponKind::Nailgun => Vec2::new(0.78, 0.58),
        WeaponKind::ArcCaster => Vec2::new(0.86, 0.64),
    }
}

/// Painted muzzle / tip pixel (top-left origin on the viewmodel canvas).
fn gun_tip_px(kind: WeaponKind) -> (i32, i32) {
    match kind {
        WeaponKind::Pistol => (10, 14),
        WeaponKind::Revolver => (8, 16),
        WeaponKind::HandCannon => (6, 12),
        WeaponKind::Smg => (6, 18),
        WeaponKind::Rifle => (2, 14),
        WeaponKind::Shotgun => (4, 16),
        WeaponKind::SuperShotgun => (4, 14),
        WeaponKind::Plasma => (8, 14),
        WeaponKind::Flamethrower => (6, 14),
        WeaponKind::Sniper => (1, 12),
        WeaponKind::Launcher => (6, 14),
        WeaponKind::Minigun => (4, 14),
        WeaponKind::Bfg => (6, 12),
        WeaponKind::Nailgun => (5, 16),
        WeaponKind::ArcCaster => (6, 14),
    }
}

/// Doom 2 FP fist: chunky wrist near camera, clear knuckles tapering into the scene.
pub(super) fn paint_view_fist() -> Image {
    let mut px = Canvas::new(VIEW_SIZE);
    let skin = [220, 170, 125, 255];
    let mid = [185, 125, 90, 255];
    let dark = [110, 70, 50, 255];
    let knuckle = [245, 210, 175, 255];
    let cuff = [48, 46, 42, 255];
    let cuff_hi = [75, 72, 66, 255];
    // Oversized near cuff / wrist
    px.taper(12, 60, 26, 40, 22.0, 16.0, cuff);
    px.taper(14, 58, 24, 42, 10.0, 8.0, cuff_hi);
    px.taper(18, 52, 28, 38, 16.0, 13.0, dark);
    // Palm mass
    px.taper(22, 44, 40, 20, 18.0, 12.0, skin);
    px.taper(24, 42, 38, 22, 14.0, 9.0, mid);
    px.taper(28, 38, 36, 26, 3.0, 2.0, dark);
    // Thumb along near edge
    px.taper(10, 42, 22, 26, 9.0, 5.0, skin);
    px.taper(12, 40, 20, 28, 5.0, 3.0, mid);
    // Four readable knuckles (far / smaller)
    for (i, (ox, oy)) in [(0, 0), (6, -3), (12, -4), (18, -2)].iter().enumerate() {
        let cx = 32 + ox;
        let cy = 16 + oy;
        let r = 5 - (i as i32 / 2);
        px.ellipse(cx, cy, r + 1, r, skin);
        px.ellipse(cx, cy - 1, 3, 2, knuckle);
        px.ellipse(cx + 1, cy + 1, 2, 1, dark);
    }
    px.into_image(USAGE)
}

/// Doom 2 FP chainsaw: big orange housing + long toothed bar pointing into the scene.
pub(super) fn paint_view_chainsaw() -> Image {
    let mut px = Canvas::new(VIEW_SIZE);
    let body = [220, 80, 35, 255];
    let body_hi = [255, 145, 55, 255];
    let body_lo = [140, 40, 20, 255];
    let bar = [55, 60, 55, 255];
    let bar_hi = [145, 150, 135, 255];
    let tooth = [245, 235, 190, 255];
    let grip = [35, 35, 34, 255];
    // Long guide bar (far tip upper-left)
    px.taper(4, 12, 34, 34, 4.0, 12.0, bar);
    px.taper(6, 10, 32, 32, 2.0, 7.0, bar_hi);
    for i in 0..10 {
        let t = i as f32 / 9.0;
        let x = (4.0 + 30.0 * t).round() as i32;
        let y = (12.0 + 22.0 * t).round() as i32;
        let s = (2.0 + t * 2.0).round() as i32;
        px.rect(x, y - s - 1, s.max(2), 2, tooth);
        px.rect(x + 1, y + s, s.max(2), 2, tooth);
    }
    // Engine housing (near / large) with clear orange read
    px.taper(30, 26, 52, 52, 18.0, 22.0, body);
    px.taper(32, 24, 50, 44, 9.0, 14.0, body_hi);
    px.taper(36, 40, 52, 56, 7.0, 9.0, body_lo);
    px.rect(38, 30, 8, 5, [25, 25, 24, 255]);
    px.rect(52, 26, 5, 6, [255, 210, 50, 255]);
    px.rect(36, 36, 10, 2, [255, 200, 80, 255]);
    // Grips
    px.taper(44, 50, 56, 60, 7.0, 8.0, grip);
    px.taper(26, 38, 34, 52, 6.0, 7.0, grip);
    px.into_image(USAGE)
}

/// Doom 2 FP gun: grip near (bottom-right), barrel tapers up-left into the scene.
pub(super) fn paint_gun(kind: WeaponKind) -> Image {
    let mut px = Canvas::new(VIEW_SIZE);
    let dark = [28, 32, 30, 255];
    let mid = [85, 95, 88, 255];
    let light = [175, 185, 170, 255];
    let shade = [48, 55, 50, 255];
    let accent = [240, 195, 55, 255];
    let glow = [90, 240, 150, 255];
    let hand = [210, 155, 115, 255];
    let hand_d = [145, 95, 70, 255];
    let hole = [12, 12, 14, 255];
    let (tx, ty) = gun_tip_px(kind);

    // Unique skeleton per weapon so silhouettes don't collide.
    let (gx, gy, body_w0, body_w1, grip_len) = match kind {
        WeaponKind::Pistol => (44, 42, 3.5, 9.0, 14),
        WeaponKind::Revolver => (46, 44, 4.0, 11.0, 15),
        WeaponKind::HandCannon => (48, 46, 6.5, 14.0, 17),
        WeaponKind::Smg => (48, 42, 5.0, 13.0, 14),
        WeaponKind::Rifle => (50, 44, 3.5, 11.0, 15),
        WeaponKind::Shotgun => (50, 44, 5.5, 13.0, 16),
        WeaponKind::SuperShotgun => (50, 46, 7.0, 15.0, 16),
        WeaponKind::Plasma => (48, 44, 7.5, 15.0, 15),
        WeaponKind::Flamethrower => (48, 46, 8.0, 16.0, 15),
        WeaponKind::Sniper => (52, 42, 2.5, 10.0, 14),
        WeaponKind::Launcher => (48, 46, 9.0, 16.0, 16),
        WeaponKind::Minigun => (50, 48, 10.0, 18.0, 15),
        WeaponKind::Bfg => (50, 48, 12.0, 20.0, 17),
        WeaponKind::Nailgun => (48, 42, 4.5, 12.0, 14),
        WeaponKind::ArcCaster => (49, 44, 6.5, 14.0, 15),
    };

    // Underside + body + top highlight (shared depth cue, per-weapon widths).
    px.taper(
        tx + 2,
        ty + 3,
        gx + 1,
        gy + 3,
        body_w0 * 0.7,
        body_w1 * 0.85,
        shade,
    );
    px.taper(tx, ty, gx, gy, body_w0, body_w1, mid);
    px.taper(
        tx,
        ty - 2,
        gx - 2,
        gy - 3,
        body_w0 * 0.45,
        body_w1 * 0.4,
        light,
    );

    match kind {
        WeaponKind::Pistol => {
            // Short slide + thin barrel + block sight.
            px.taper(tx, ty, tx + 14, ty + 8, 2.0, 5.0, light);
            px.rect(gx - 14, gy - 6, 14, 6, mid);
            px.rect(gx - 12, gy - 8, 4, 3, accent);
            px.ellipse(tx, ty, 2, 2, hole);
        }
        WeaponKind::Revolver => {
            // Fat cylinder mid-frame, short tube.
            px.ellipse(gx - 12, gy - 4, 8, 8, light);
            px.ellipse(gx - 12, gy - 4, 5, 5, shade);
            px.ellipse(gx - 12, gy - 4, 2, 2, dark);
            px.taper(tx, ty, gx - 16, gy - 2, 2.5, 4.0, light);
            px.ellipse(tx, ty, 2, 2, hole);
            px.rect(gx - 2, gy - 2, 4, 8, [120, 80, 45, 255]);
        }
        WeaponKind::HandCannon => {
            // Oversized blocky slide + huge bore.
            px.taper(tx, ty, gx - 8, gy - 2, 5.0, 10.0, light);
            px.rect(gx - 18, gy - 10, 18, 10, mid);
            px.rect(gx - 16, gy - 12, 6, 4, accent);
            px.ellipse(tx, ty, 4, 3, hole);
            px.ellipse(tx, ty, 2, 1, light);
        }
        WeaponKind::Smg => {
            // Boxy receiver, hanging mag, short compensator.
            px.rect(gx - 22, gy - 10, 22, 12, mid);
            px.rect(gx - 18, gy - 12, 10, 3, accent);
            px.taper(gx - 8, gy + 2, gx - 4, gy + 18, 4.0, 5.0, dark);
            px.taper(tx, ty, tx + 10, ty + 4, 2.0, 4.5, light);
            px.rect(tx, ty - 1, 5, 3, shade);
            px.ellipse(tx, ty, 2, 2, hole);
        }
        WeaponKind::Rifle => {
            // Long thin barrel + stock + carry handle.
            px.taper(tx, ty, gx - 10, gy - 2, 2.0, 5.0, light);
            px.rect(gx - 14, gy - 12, 12, 5, accent);
            px.rect(gx - 12, gy - 16, 6, 5, mid);
            px.taper(gx - 4, gy + 2, gx + 6, gy + 14, 3.0, 5.0, dark);
            px.ellipse(tx, ty, 2, 1, hole);
        }
        WeaponKind::Shotgun => {
            // Pump tube under barrel + thick receiver.
            px.taper(tx, ty - 2, gx - 6, gy - 2, 2.5, 5.0, light);
            px.taper(tx + 2, ty + 4, gx - 8, gy + 4, 2.5, 4.5, shade);
            px.rect(gx - 16, gy - 8, 12, 8, mid);
            px.rect(gx - 20, gy - 2, 8, 5, dark);
            px.rect(gx - 10, gy - 12, 8, 4, accent);
            px.ellipse(tx, ty, 3, 2, hole);
        }
        WeaponKind::SuperShotgun => {
            // Clear side-by-side double barrels.
            px.taper(tx, ty - 5, gx - 6, gy - 4, 2.5, 5.5, light);
            px.taper(tx, ty + 5, gx - 6, gy + 5, 2.5, 5.5, mid);
            px.ellipse(tx, ty - 5, 3, 2, hole);
            px.ellipse(tx, ty + 5, 3, 2, hole);
            px.rect(gx - 14, gy - 8, 12, 10, shade);
            px.rect(gx - 8, gy - 14, 8, 5, accent);
            px.taper(
                gx - 2,
                gy + 2,
                gx + 4,
                gy + 14,
                4.0,
                6.0,
                [110, 70, 40, 255],
            );
        }
        WeaponKind::Plasma => {
            // Glowing energy muzzle + curved tech body.
            px.ellipse(tx + 2, ty + 1, 7, 6, glow);
            px.ellipse(tx + 2, ty + 1, 3, 3, [200, 255, 220, 255]);
            px.taper(tx + 6, ty, gx - 4, gy - 2, 5.0, 11.0, light);
            px.rect(gx - 16, gy - 12, 12, 6, accent);
            px.hatch(gx - 18, gy - 6, 14, 10, glow, 4);
            px.ellipse(tx, ty, 2, 2, hole);
        }
        WeaponKind::Flamethrower => {
            // Fuel tank + hose + orange nozzle.
            let flame = [255, 140, 40, 255];
            px.ellipse(gx - 6, gy - 2, 10, 12, mid);
            px.ellipse(gx - 6, gy - 2, 6, 8, shade);
            px.taper(gx - 14, gy + 6, gx - 22, gy + 2, 2.0, 2.0, dark);
            px.taper(tx, ty, gx - 16, gy, 4.0, 8.0, mid);
            px.ellipse(tx + 2, ty + 1, 6, 5, flame);
            px.ellipse(tx, ty, 3, 2, [255, 220, 80, 255]);
            px.rect(gx - 10, gy - 14, 8, 5, accent);
        }
        WeaponKind::Sniper => {
            // Very long thin barrel + large scope tube.
            px.taper(tx, ty, gx - 8, gy - 2, 1.8, 4.5, light);
            px.rect(gx - 22, gy - 16, 16, 6, accent);
            px.rect(gx - 20, gy - 14, 12, 3, light);
            px.ellipse(gx - 22, gy - 13, 3, 3, shade);
            px.ellipse(gx - 6, gy - 13, 3, 3, shade);
            px.taper(gx - 2, gy + 2, gx + 4, gy + 14, 2.5, 4.0, dark);
            px.ellipse(tx, ty, 2, 1, hole);
        }
        WeaponKind::Launcher => {
            // Open tube muzzle + shoulder stock.
            px.ellipse(tx + 3, ty + 2, 8, 7, light);
            px.ellipse(tx + 3, ty + 2, 5, 4, shade);
            px.ellipse(tx + 3, ty + 2, 2, 2, hole);
            px.taper(tx + 8, ty + 2, gx - 2, gy, 8.0, 12.0, mid);
            px.rect(gx - 4, gy - 10, 10, 8, dark);
            px.rect(gx - 12, gy - 14, 9, 5, accent);
        }
        WeaponKind::Minigun => {
            // Multi-barrel cluster + ammo box.
            for i in 0..5 {
                let oy = -6 + i * 3;
                px.taper(
                    tx,
                    ty + oy,
                    tx + 18,
                    ty + 6 + oy,
                    1.4,
                    2.4,
                    if i % 2 == 0 { light } else { mid },
                );
            }
            px.rect(gx - 18, gy - 8, 14, 12, shade);
            px.rect(gx - 16, gy - 6, 10, 8, dark);
            px.rect(gx - 10, gy - 14, 9, 5, accent);
            px.ellipse(tx, ty, 3, 3, hole);
        }
        WeaponKind::Bfg => {
            // Huge glowing orb muzzle + vented chassis.
            px.ellipse(tx + 6, ty + 2, 10, 9, glow);
            px.ellipse(tx + 6, ty + 2, 5, 5, [180, 255, 210, 255]);
            px.ellipse(tx + 6, ty + 2, 2, 2, hole);
            px.taper(tx + 10, ty, gx - 2, gy - 2, 7.0, 14.0, mid);
            px.rect(gx - 14, gy - 14, 12, 7, accent);
            px.hatch(gx - 22, gy - 8, 20, 16, glow, 4);
            px.rect(gx - 20, gy + 2, 6, 10, shade);
        }
        WeaponKind::Nailgun => {
            px.taper(tx, ty, gx - 2, gy, 2.0, 6.0, light);
            px.rect(gx - 16, gy - 8, 14, 10, mid);
            px.rect(gx - 14, gy - 6, 10, 6, dark);
            px.rect(gx - 8, gy - 12, 8, 4, accent);
            px.ellipse(tx, ty, 2, 2, hole);
            for i in 0..3 {
                px.rect(tx + 4 + i * 4, ty - 2, 2, 2, light);
            }
        }
        WeaponKind::ArcCaster => {
            px.ellipse(tx + 2, ty, 5, 5, glow);
            px.ellipse(tx + 2, ty, 2, 2, [200, 255, 255, 255]);
            px.taper(tx + 6, ty, gx - 2, gy, 4.0, 10.0, mid);
            px.rect(gx - 12, gy - 10, 12, 8, shade);
            px.hatch(gx - 18, gy - 6, 16, 12, glow, 3);
            px.rect(gx - 6, gy - 14, 8, 4, accent);
            px.ellipse(tx, ty, 2, 2, hole);
        }
    }

    // Near grip + holding hand (depth cue).
    px.taper(
        gx - 2,
        gy,
        gx + 3,
        gy + grip_len,
        body_w1 * 0.55,
        body_w1 * 0.75,
        dark,
    );
    px.taper(gx - 8, gy + 3, gx + 8, gy + grip_len + 5, 10.0, 13.0, hand);
    px.taper(gx - 5, gy + 5, gx + 5, gy + grip_len + 2, 6.0, 8.0, hand_d);
    px.ellipse(gx - 4, gy + 8, 2, 2, light);
    px.ellipse(gx + 1, gy + 10, 2, 2, light);
    px.ellipse(gx + 5, gy + 8, 2, 2, light);
    px.into_image(USAGE)
}
