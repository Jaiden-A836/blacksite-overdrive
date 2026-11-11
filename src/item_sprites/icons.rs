//! Painted HUD / world item icons.

use bevy::prelude::*;

use super::{ItemIcon, USAGE};
use crate::sprite::Canvas;

const ICON_SIZE: usize = 48;

pub(super) fn paint_icon(icon: ItemIcon) -> Image {
    let mut px = Canvas::new(ICON_SIZE);
    match icon {
        ItemIcon::Medkit => {
            px.rect(10, 14, 28, 22, [40, 120, 55, 255]);
            px.rect(12, 16, 24, 18, [55, 200, 90, 255]);
            px.rect(20, 18, 8, 14, [240, 240, 230, 255]);
            px.rect(14, 22, 20, 6, [240, 240, 230, 255]);
            px.hatch(10, 14, 28, 22, [25, 80, 40, 255], 4);
        }
        ItemIcon::Armor => {
            px.rect(12, 12, 24, 26, [30, 90, 110, 255]);
            px.rect(14, 14, 20, 10, [80, 220, 240, 255]);
            px.rect(16, 26, 16, 10, [50, 160, 190, 255]);
            px.rect(18, 16, 4, 4, [20, 40, 50, 255]);
            px.rect(26, 16, 4, 4, [20, 40, 50, 255]);
        }
        ItemIcon::Ammo => {
            px.rect(14, 10, 8, 28, [180, 150, 40, 255]);
            px.rect(24, 14, 8, 24, [210, 175, 50, 255]);
            px.rect(34, 18, 6, 20, [150, 120, 30, 255]);
            px.rect(14, 10, 8, 4, [240, 220, 120, 255]);
            px.rect(24, 14, 8, 4, [240, 220, 120, 255]);
        }
        ItemIcon::Damage => {
            px.ellipse(24, 24, 14, 14, [160, 30, 25, 255]);
            px.ellipse(24, 24, 9, 9, [240, 70, 40, 255]);
            px.cross(24, 24, 6, [255, 220, 80, 255]);
        }
        ItemIcon::Speed => {
            px.rect(8, 20, 32, 8, [200, 200, 210, 255]);
            px.rect(28, 14, 12, 20, [240, 240, 245, 255]);
            px.rect(4, 18, 8, 4, [120, 200, 255, 255]);
            px.rect(4, 24, 10, 4, [80, 160, 220, 255]);
        }
        ItemIcon::MaxHp => {
            px.rect(10, 12, 28, 24, [35, 100, 50, 255]);
            px.rect(18, 8, 12, 8, [55, 180, 80, 255]);
            px.rect(20, 16, 8, 14, [230, 240, 220, 255]);
            px.rect(14, 20, 20, 6, [230, 240, 220, 255]);
            px.rect(22, 30, 4, 6, [255, 210, 60, 255]);
        }
        ItemIcon::Chip => {
            px.rect(12, 14, 24, 20, [40, 20, 55, 255]);
            px.rect(14, 16, 20, 16, [180, 60, 220, 255]);
            px.hatch(14, 16, 20, 16, [90, 20, 120, 255], 3);
            px.rect(10, 18, 4, 3, [220, 180, 255, 255]);
            px.rect(34, 22, 4, 3, [220, 180, 255, 255]);
            px.rect(10, 26, 4, 3, [220, 180, 255, 255]);
        }
        ItemIcon::Sidearm => {
            px.rect(10, 22, 26, 8, [70, 70, 80, 255]);
            px.rect(30, 20, 10, 6, [50, 50, 58, 255]);
            px.rect(12, 28, 8, 10, [90, 70, 50, 255]);
            px.rect(34, 18, 4, 4, [200, 200, 120, 255]);
        }
        ItemIcon::Scatter => {
            px.rect(8, 20, 30, 10, [60, 60, 70, 255]);
            px.rect(6, 18, 8, 14, [80, 80, 90, 255]);
            px.rect(10, 28, 8, 10, [70, 55, 40, 255]);
            px.rect(32, 16, 10, 6, [40, 40, 48, 255]);
            px.rect(34, 22, 8, 4, [40, 40, 48, 255]);
        }
        ItemIcon::Assault => {
            px.rect(6, 22, 34, 6, [55, 60, 70, 255]);
            px.rect(28, 16, 6, 8, [90, 100, 80, 255]);
            px.rect(8, 26, 8, 10, [70, 55, 40, 255]);
            px.rect(36, 20, 8, 4, [180, 200, 120, 255]);
        }
        ItemIcon::Heavy => {
            px.rect(6, 18, 32, 12, [50, 52, 60, 255]);
            px.rect(10, 12, 14, 10, [70, 72, 80, 255]);
            px.rect(30, 14, 12, 16, [40, 42, 50, 255]);
            px.hatch(6, 18, 32, 12, [30, 30, 36, 255], 3);
            px.rect(8, 28, 10, 8, [65, 50, 35, 255]);
            px.ellipse(38, 22, 6, 6, [120, 70, 35, 255]);
        }
        ItemIcon::NadeFrag => {
            px.ellipse(24, 26, 12, 12, [70, 90, 40, 255]);
            px.rect(20, 12, 8, 8, [120, 120, 80, 255]);
            px.rect(26, 10, 6, 4, [200, 180, 60, 255]);
            px.hatch(14, 18, 20, 18, [40, 55, 25, 255], 3);
        }
        ItemIcon::NadeSticky => {
            px.ellipse(24, 26, 12, 12, [140, 40, 150, 255]);
            px.rect(20, 12, 8, 8, [90, 30, 100, 255]);
            px.ellipse(18, 30, 3, 3, [220, 120, 240, 255]);
            px.ellipse(30, 22, 3, 3, [220, 120, 240, 255]);
        }
        ItemIcon::NadeCluster => {
            px.ellipse(24, 24, 11, 11, [180, 80, 30, 255]);
            px.ellipse(16, 18, 5, 5, [220, 120, 40, 255]);
            px.ellipse(32, 18, 5, 5, [220, 120, 40, 255]);
            px.ellipse(24, 34, 5, 5, [220, 120, 40, 255]);
        }
        ItemIcon::NadeConc => {
            px.ellipse(24, 26, 12, 12, [40, 120, 150, 255]);
            px.rect(20, 12, 8, 8, [80, 180, 210, 255]);
            px.ellipse(24, 26, 5, 5, [200, 240, 255, 255]);
        }
        ItemIcon::Terminal => {
            // CRT chassis
            px.rect(6, 6, 36, 30, [35, 40, 38, 255]);
            px.rect(8, 8, 32, 24, [10, 18, 14, 255]);
            // Screen glow + scan
            px.rect(10, 10, 28, 20, [20, 60, 35, 255]);
            px.hatch(10, 10, 28, 20, [30, 120, 70, 255], 2);
            px.rect(12, 12, 24, 3, [60, 220, 120, 255]);
            px.rect(12, 17, 18, 2, [40, 160, 90, 255]);
            px.rect(12, 21, 14, 2, [40, 160, 90, 255]);
            px.rect(12, 25, 20, 2, [255, 180, 50, 255]);
            // Bezel lights
            px.rect(10, 32, 3, 2, [80, 255, 120, 255]);
            px.rect(15, 32, 3, 2, [255, 80, 60, 255]);
            // Neck + base
            px.rect(20, 36, 8, 4, [45, 50, 48, 255]);
            px.rect(12, 40, 24, 5, [30, 34, 32, 255]);
        }
        ItemIcon::Chainsaw => paint_chainsaw(&mut px),
        ItemIcon::Fist => paint_fist(&mut px),
        ItemIcon::Coin => {
            px.ellipse(24, 24, 14, 14, [140, 100, 20, 255]);
            px.ellipse(24, 24, 11, 11, [230, 190, 50, 255]);
            px.ellipse(24, 24, 6, 6, [255, 230, 120, 255]);
            px.rect(22, 18, 4, 12, [140, 100, 20, 255]);
        }
        ItemIcon::Xp => {
            px.rect(22, 8, 4, 32, [200, 150, 30, 255]);
            px.rect(8, 22, 32, 4, [200, 150, 30, 255]);
            px.ellipse(24, 24, 10, 10, [255, 200, 60, 255]);
            px.ellipse(24, 24, 5, 5, [40, 30, 10, 255]);
        }
        ItemIcon::Dash => {
            px.rect(8, 18, 10, 4, [60, 180, 220, 255]);
            px.rect(14, 22, 10, 4, [80, 210, 240, 255]);
            px.rect(20, 26, 10, 4, [120, 230, 255, 255]);
            px.rect(28, 16, 12, 16, [40, 100, 130, 255]);
            px.rect(30, 18, 8, 12, [100, 220, 255, 255]);
        }
        ItemIcon::Skull => {
            px.ellipse(24, 20, 12, 12, [210, 220, 200, 255]);
            px.rect(16, 28, 16, 10, [180, 190, 170, 255]);
            px.ellipse(18, 20, 3, 4, [20, 25, 20, 255]);
            px.ellipse(30, 20, 3, 4, [20, 25, 20, 255]);
            px.rect(22, 26, 4, 3, [20, 25, 20, 255]);
            px.rect(18, 34, 3, 4, [20, 25, 20, 255]);
            px.rect(23, 34, 3, 4, [20, 25, 20, 255]);
            px.rect(28, 34, 3, 4, [20, 25, 20, 255]);
        }
        ItemIcon::Clock => {
            px.ellipse(24, 24, 14, 14, [50, 80, 70, 255]);
            px.ellipse(24, 24, 11, 11, [20, 40, 35, 255]);
            px.rect(23, 14, 2, 10, [80, 220, 140, 255]);
            px.rect(23, 23, 8, 2, [200, 240, 180, 255]);
            px.rect(22, 8, 4, 4, [180, 200, 160, 255]);
        }
        ItemIcon::Life => {
            // 1-up heart
            px.ellipse(16, 18, 8, 8, [160, 30, 50, 255]);
            px.ellipse(32, 18, 8, 8, [160, 30, 50, 255]);
            px.rect(10, 20, 28, 10, [180, 40, 55, 255]);
            for (dx, c) in [
                (0, [220, 60, 70, 255]),
                (4, [240, 90, 90, 255]),
                (8, [255, 140, 130, 255]),
            ] {
                px.rect(18 + dx, 22, 12 - dx, 8, c);
            }
            px.rect(20, 28, 8, 8, [200, 50, 65, 255]);
            px.rect(22, 34, 4, 6, [180, 40, 55, 255]);
            px.ellipse(14, 16, 3, 3, [255, 200, 200, 255]);
        }
    }
    px.into_image(USAGE)
}

/// Compact HUD fist glyph (not foreshortened).
fn paint_fist(px: &mut Canvas) {
    let skin = [220, 170, 125, 255];
    let mid = [185, 125, 90, 255];
    let dark = [115, 70, 50, 255];
    let knuckle = [245, 210, 175, 255];
    let cuff = [50, 48, 44, 255];
    px.rect(16, 34, 18, 12, cuff);
    px.rect(18, 32, 14, 4, dark);
    px.rect(12, 16, 26, 18, skin);
    px.rect(14, 18, 22, 14, mid);
    px.rect(6, 18, 8, 14, skin);
    px.rect(7, 20, 6, 10, mid);
    // Four clear knuckle columns
    for (i, x) in [14, 21, 28, 35].iter().enumerate() {
        let h = 12 + (i % 2) as i32;
        px.rect(*x, 8, 6, h, skin);
        px.rect(*x + 1, 8, 4, 3, knuckle);
        px.rect(*x + 1, 14, 4, 1, dark);
    }
    px.rect(18, 24, 14, 2, dark);
    px.hatch(12, 16, 26, 18, dark, 6);
}

/// Compact HUD chainsaw glyph (side silhouette).
fn paint_chainsaw(px: &mut Canvas) {
    let body = [220, 80, 35, 255];
    let body_hi = [255, 140, 55, 255];
    let bar = [55, 60, 55, 255];
    let bar_hi = [140, 145, 130, 255];
    let tooth = [245, 235, 190, 255];
    let grip = [35, 35, 34, 255];
    px.rect(1, 17, 32, 12, bar);
    px.rect(3, 19, 28, 8, bar_hi);
    for i in 0..10 {
        let x = 3 + i * 3;
        px.rect(x, 14, 2, 4, tooth);
        px.rect(x + 1, 28, 2, 4, tooth);
    }
    px.rect(26, 10, 18, 26, body);
    px.rect(28, 12, 14, 12, body_hi);
    px.rect(30, 14, 8, 5, [25, 25, 24, 255]);
    px.rect(34, 30, 9, 12, grip);
    px.rect(22, 26, 7, 10, grip);
    px.rect(38, 12, 5, 7, [255, 210, 50, 255]);
    px.hatch(26, 10, 18, 26, [150, 45, 20, 255], 5);
}
