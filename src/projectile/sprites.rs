//! Painted bolt, rocket and BFG sprites.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::sprite::{cutout_material, Canvas};

const SPRITE_SIZE: usize = 24;

/// Colour of a glowing bolt sprite.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bolt {
    Red,
    Cyan,
    Green,
    Fire,
    Magenta,
    Gold,
}

impl Bolt {
    const ALL: [Bolt; 6] = [
        Self::Red,
        Self::Cyan,
        Self::Green,
        Self::Fire,
        Self::Magenta,
        Self::Gold,
    ];

    fn rgb(self) -> [u8; 3] {
        match self {
            Self::Red => [255, 60, 50],
            Self::Cyan => [60, 220, 255],
            Self::Green => [70, 255, 110],
            Self::Fire => [255, 140, 40],
            Self::Magenta => [255, 50, 220],
            Self::Gold => [255, 210, 60],
        }
    }
}

#[derive(Resource)]
pub struct ProjectileSprites {
    bolts: [Handle<StandardMaterial>; 6],
    pub(super) rocket: Handle<StandardMaterial>,
    pub(super) bfg: Handle<StandardMaterial>,
}

impl ProjectileSprites {
    pub fn bolt(&self, bolt: Bolt) -> Handle<StandardMaterial> {
        self.bolts[bolt as usize].clone()
    }
}

pub(super) fn setup_projectile_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut material = |canvas: Canvas| {
        let image = images.add(canvas.into_image(RenderAssetUsages::RENDER_WORLD));
        materials.add(cutout_material(
            image,
            Color::WHITE,
            LinearRgba::rgb(1.2, 1.1, 0.9),
        ))
    };
    commands.insert_resource(ProjectileSprites {
        bolts: Bolt::ALL.map(|bolt| material(paint_bolt(bolt.rgb()))),
        rocket: material(paint_rocket()),
        bfg: material(paint_bfg()),
    });
}

fn paint_bolt([r, g, b]: [u8; 3]) -> Canvas {
    let mut px = Canvas::new(SPRITE_SIZE);
    let dim = |c: u8| (c as u16 * 2 / 3) as u8;
    let core = [255, 255, 240, 255];
    let mid = [r, g, b, 255];
    let rim = [dim(r), dim(g), dim(b), 255];
    // Soft outer glow
    px.ellipse(12, 11, 9, 9, rim);
    px.ellipse(12, 11, 6, 6, mid);
    px.ellipse(12, 11, 3, 3, core);
    // Short motion streak (reads as a flying bolt)
    px.rect(3, 10, 7, 3, mid);
    px.rect(1, 11, 4, 1, rim);
    px
}

fn paint_rocket() -> Canvas {
    let mut px = Canvas::new(SPRITE_SIZE);
    let body = [190, 175, 140, 255];
    let fin = [90, 85, 75, 255];
    // Nose up — upright Doom rocket billboard
    px.rect(10, 3, 4, 12, body);
    px.rect(11, 2, 2, 2, [220, 210, 180, 255]);
    px.rect(10, 8, 4, 2, [200, 60, 40, 255]);
    px.rect(7, 12, 3, 4, fin);
    px.rect(14, 12, 3, 4, fin);
    px.rect(10, 15, 4, 3, [255, 170, 40, 255]);
    px.rect(11, 18, 2, 3, [255, 240, 180, 255]);
    px
}

fn paint_bfg() -> Canvas {
    let mut px = Canvas::new(SPRITE_SIZE);
    let mid = [60, 230, 110, 255];
    px.ellipse(12, 12, 10, 10, [30, 140, 70, 255]);
    px.ellipse(12, 12, 7, 7, mid);
    px.ellipse(12, 12, 3, 3, [210, 255, 200, 255]);
    // Corona ticks
    for (x, y) in [
        (12, 1),
        (12, 22),
        (1, 12),
        (22, 12),
        (4, 4),
        (19, 4),
        (4, 19),
        (19, 19),
    ] {
        px.put(x, y, mid);
    }
    px
}
