//! Procedural Doom-style pixel sprites for enemy billboards.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::assets::matte;
use crate::core::EnemyKind;
use crate::sprite::{cutout_material, Canvas, Rgba};

const SPRITE_SIZE: usize = 64;

#[derive(Resource)]
pub struct EnemySprites {
    textures: Vec<(EnemyKind, Handle<Image>)>,
    elite: Handle<StandardMaterial>,
}

impl EnemySprites {
    /// A fresh material for one enemy, so hit flashes and tints stay per-instance.
    pub fn material(&self, kind: EnemyKind, tint: Color, emissive: LinearRgba) -> StandardMaterial {
        let texture = self
            .textures
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or_else(|| self.textures[0].1.clone(), |(_, h)| h.clone());
        cutout_material(texture, tint, emissive)
    }

    pub fn elite_mat(&self) -> Handle<StandardMaterial> {
        self.elite.clone()
    }
}

pub fn setup_enemy_sprites(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let textures = EnemyKind::ALL
        .into_iter()
        .map(|kind| (kind, images.add(paint_sprite(kind))))
        .collect();
    let elite = matte(&mut materials, Color::srgb(1.0, 0.82, 0.2));
    commands.insert_resource(EnemySprites { textures, elite });
}

fn paint_sprite(kind: EnemyKind) -> Image {
    let mut px = Canvas::new(SPRITE_SIZE);
    let (body, accent, eye, shade) = palette(kind);
    match kind {
        EnemyKind::Grunt => {
            // Classic soldier: rifle + helmet ridge.
            px.rect(24, 18, 16, 24, body);
            px.hatch(24, 18, 16, 24, shade, 3);
            px.ellipse(32, 14, 8, 8, body);
            px.rect(24, 10, 16, 3, accent);
            px.rect(28, 12, 8, 2, eye);
            px.rect(38, 26, 16, 4, accent);
            px.rect(50, 24, 4, 8, shade);
            px.rect(22, 42, 8, 14, body);
            px.rect(34, 42, 8, 14, body);
        }
        EnemyKind::Rusher => {
            // Forward-leaning sprinter with trailing cape streak.
            px.rect(26, 16, 14, 20, body);
            px.ellipse(34, 12, 8, 7, body);
            px.rect(30, 10, 10, 2, eye);
            px.rect(12, 22, 14, 6, accent);
            px.rect(8, 28, 10, 4, shade);
            px.rect(20, 36, 10, 16, body);
            px.rect(34, 34, 12, 18, body);
            px.rect(40, 20, 6, 10, accent);
        }
        EnemyKind::Heavy => {
            // Bulky armor block with chest plate + shoulder pads.
            px.rect(16, 16, 32, 30, body);
            px.hatch(16, 16, 32, 30, shade, 4);
            px.rect(20, 8, 24, 12, body);
            px.rect(22, 10, 20, 4, eye);
            px.rect(8, 18, 12, 14, accent);
            px.rect(44, 18, 12, 14, accent);
            px.rect(24, 28, 16, 10, accent);
            px.rect(18, 46, 12, 14, body);
            px.rect(34, 46, 12, 14, body);
        }
        EnemyKind::Marksman => {
            // Slim sniper with long barrel and scope.
            px.rect(27, 14, 10, 30, body);
            px.ellipse(32, 11, 6, 6, body);
            px.rect(29, 9, 6, 2, eye);
            px.rect(36, 22, 22, 3, accent);
            px.rect(52, 19, 5, 9, eye);
            px.rect(40, 18, 6, 4, shade);
            px.rect(24, 44, 7, 14, body);
            px.rect(35, 44, 7, 14, body);
        }
        EnemyKind::Bomber => {
            // Round fuse-bomb body with X marking.
            px.ellipse(32, 34, 17, 18, body);
            px.ellipse(32, 34, 12, 12, shade);
            px.ellipse(32, 16, 10, 10, body);
            px.rect(26, 14, 12, 3, eye);
            px.rect(30, 6, 4, 8, accent);
            px.cross(32, 36, 5, eye);
            px.rect(20, 48, 8, 6, accent);
            px.rect(36, 48, 8, 6, accent);
        }
        EnemyKind::Swarm => {
            // Small twin-blob insectoid.
            px.ellipse(32, 38, 11, 12, body);
            px.ellipse(32, 24, 9, 8, body);
            px.rect(26, 22, 12, 3, eye);
            px.rect(22, 18, 3, 8, accent);
            px.rect(39, 18, 3, 8, accent);
            px.rect(18, 42, 8, 10, accent);
            px.rect(38, 42, 8, 10, accent);
            px.speck(24, 30, 16, 14, shade);
        }
        EnemyKind::Spitter => {
            // Fat gut sack + open maw.
            px.rect(22, 18, 20, 22, body);
            px.hatch(22, 18, 20, 22, shade, 3);
            px.ellipse(32, 14, 11, 9, body);
            px.rect(24, 12, 16, 4, eye);
            px.ellipse(32, 34, 13, 11, accent);
            px.ellipse(32, 34, 7, 6, eye);
            px.rect(18, 44, 10, 14, body);
            px.rect(36, 44, 10, 14, body);
        }
        EnemyKind::Stalker => {
            // Tall thin assassin with blade arms.
            px.rect(29, 10, 6, 36, body);
            px.ellipse(32, 8, 6, 6, body);
            px.rect(29, 6, 6, 2, eye);
            px.rect(12, 18, 16, 3, accent);
            px.rect(36, 18, 16, 3, accent);
            px.rect(10, 16, 4, 10, eye);
            px.rect(50, 16, 4, 10, eye);
            px.rect(20, 42, 6, 16, shade);
            px.rect(38, 42, 6, 16, shade);
        }
        EnemyKind::Berserker => {
            // Broad rage unit with dual cleavers.
            px.rect(22, 16, 20, 26, body);
            px.hatch(22, 16, 20, 26, shade, 3);
            px.ellipse(32, 12, 10, 9, body);
            px.rect(26, 10, 12, 3, eye);
            px.rect(8, 20, 14, 5, accent);
            px.rect(42, 20, 14, 5, accent);
            px.rect(6, 16, 4, 14, eye);
            px.rect(54, 16, 4, 14, eye);
            px.rect(20, 42, 10, 16, body);
            px.rect(34, 42, 10, 16, body);
        }
        EnemyKind::Shield => {
            // Body behind a tall kite shield.
            px.rect(28, 16, 14, 28, body);
            px.ellipse(35, 12, 7, 7, body);
            px.rect(32, 10, 6, 2, eye);
            px.rect(10, 14, 16, 34, accent);
            px.hatch(10, 14, 16, 34, shade, 4);
            px.rect(14, 28, 8, 8, eye);
            px.rect(30, 46, 8, 12, body);
            px.rect(40, 46, 8, 12, body);
        }
        EnemyKind::Drone => {
            // Flying saucer with rotor bars.
            px.ellipse(32, 30, 18, 10, body);
            px.ellipse(32, 30, 10, 6, shade);
            px.rect(24, 28, 16, 4, eye);
            px.rect(6, 26, 14, 3, accent);
            px.rect(44, 26, 14, 3, accent);
            px.rect(28, 38, 8, 6, accent);
            px.cross(32, 22, 3, eye);
        }
        EnemyKind::Bruiser => {
            // Boxer stance, oversized fists.
            px.rect(22, 18, 20, 24, body);
            px.ellipse(32, 14, 9, 8, body);
            px.rect(28, 12, 8, 2, eye);
            px.ellipse(12, 28, 8, 8, accent);
            px.ellipse(52, 28, 8, 8, accent);
            px.rect(8, 26, 4, 4, shade);
            px.rect(52, 26, 4, 4, shade);
            px.rect(22, 42, 9, 16, body);
            px.rect(33, 42, 9, 16, body);
        }
        EnemyKind::Cannon => {
            // Turret torso with barrel muzzle.
            px.ellipse(32, 30, 16, 14, body);
            px.hatch(20, 22, 24, 20, shade, 4);
            px.rect(24, 24, 16, 6, eye);
            px.rect(28, 10, 8, 14, accent);
            px.ellipse(32, 10, 6, 5, eye);
            px.rect(18, 42, 28, 10, accent);
            px.rect(22, 50, 8, 6, body);
            px.rect(34, 50, 8, 6, body);
        }
        EnemyKind::Leaper => {
            // Frog-legged crouch with spring thighs.
            px.rect(24, 20, 16, 16, body);
            px.ellipse(32, 16, 9, 8, body);
            px.rect(26, 14, 12, 2, eye);
            px.rect(10, 30, 14, 6, accent);
            px.rect(40, 30, 14, 6, accent);
            px.rect(12, 36, 8, 16, body);
            px.rect(44, 36, 8, 16, body);
            px.rect(8, 50, 12, 4, shade);
            px.rect(44, 50, 12, 4, shade);
        }
        EnemyKind::Warden => {
            // Crown + ornate chest + cape-like body.
            px.rect(14, 14, 36, 32, body);
            px.hatch(14, 14, 36, 32, shade, 5);
            px.rect(20, 4, 24, 12, body);
            px.rect(18, 2, 4, 8, accent);
            px.rect(30, 0, 4, 8, accent);
            px.rect(42, 2, 4, 8, accent);
            px.rect(22, 8, 20, 4, eye);
            px.rect(26, 26, 12, 12, accent);
            px.rect(18, 46, 12, 14, shade);
            px.rect(34, 46, 12, 14, shade);
        }
        EnemyKind::Phantom => {
            // Ghostly tapered cloak with hollow eyes.
            px.ellipse(32, 18, 12, 14, body);
            px.rect(22, 24, 20, 28, body);
            for i in 0..5 {
                px.rect(22 + i * 4, 48, 3, 8 + (i % 2) * 4, shade);
            }
            px.rect(26, 16, 4, 4, eye);
            px.rect(34, 16, 4, 4, eye);
            px.rect(28, 24, 8, 3, accent);
            px.speck(24, 30, 16, 20, shade);
        }
        EnemyKind::Virt => {
            // Angelic oval with halo and wing blades.
            px.ellipse(32, 30, 12, 18, body);
            px.rect(20, 10, 24, 4, accent);
            px.ellipse(32, 8, 10, 4, eye);
            px.rect(28, 6, 8, 6, shade);
            px.rect(8, 22, 14, 4, accent);
            px.rect(42, 22, 14, 4, accent);
            px.rect(10, 28, 8, 16, accent);
            px.rect(46, 28, 8, 16, accent);
            px.rect(30, 46, 4, 12, eye);
        }
        EnemyKind::Crawler => {
            // Low wide body with many legs (wall-crawler).
            px.ellipse(32, 34, 20, 10, body);
            px.hatch(16, 28, 32, 14, shade, 3);
            px.ellipse(32, 24, 10, 8, body);
            px.rect(26, 22, 12, 3, eye);
            for i in 0..4 {
                let x = 14 + i * 10;
                px.rect(x, 40, 4, 12, accent);
                px.rect(x - 2, 50, 8, 3, shade);
            }
            px.rect(12, 20, 8, 3, accent);
            px.rect(44, 20, 8, 3, accent);
        }
        EnemyKind::Sentry => {
            // Tripod turret with wide base.
            px.rect(26, 14, 12, 22, body);
            px.ellipse(32, 12, 8, 7, body);
            px.rect(28, 10, 8, 2, eye);
            px.rect(38, 20, 16, 4, accent);
            px.rect(50, 18, 5, 8, eye);
            px.rect(16, 42, 32, 8, accent);
            px.rect(18, 50, 6, 8, shade);
            px.rect(29, 50, 6, 8, shade);
            px.rect(40, 50, 6, 8, shade);
        }
        EnemyKind::Flayer => {
            // Spined flyer with hanging blade tendrils.
            px.ellipse(32, 24, 16, 12, body);
            px.rect(24, 22, 16, 4, eye);
            px.rect(8, 20, 14, 4, accent);
            px.rect(42, 20, 14, 4, accent);
            for i in 0..3 {
                px.rect(22 + i * 8, 34, 4, 18 + i * 2, accent);
                px.rect(22 + i * 8, 50 + i * 2, 4, 4, eye);
            }
            px.speck(20, 16, 24, 12, shade);
        }
        EnemyKind::Goliath => {
            // Massive armored hulk with glowing core.
            px.rect(10, 14, 44, 34, body);
            px.hatch(10, 14, 44, 34, shade, 5);
            px.rect(18, 4, 28, 14, body);
            px.rect(20, 8, 24, 5, eye);
            px.rect(4, 20, 12, 18, accent);
            px.rect(48, 20, 12, 18, accent);
            px.ellipse(32, 30, 10, 8, eye);
            px.rect(26, 28, 12, 4, accent);
            px.rect(16, 48, 14, 12, shade);
            px.rect(34, 48, 14, 12, shade);
        }
    }
    // Boots / ground contact shadow for readability.
    px.rect(20, 58, 24, 3, [18, 16, 14, 200]);
    px.into_image(RenderAssetUsages::RENDER_WORLD)
}

fn palette(kind: EnemyKind) -> (Rgba, Rgba, Rgba, Rgba) {
    match kind {
        EnemyKind::Grunt => (
            [196, 92, 54, 255],
            [120, 78, 48, 255],
            [255, 220, 90, 255],
            [140, 60, 36, 255],
        ),
        EnemyKind::Rusher => (
            [230, 64, 42, 255],
            [160, 28, 22, 255],
            [255, 120, 70, 255],
            [170, 40, 28, 255],
        ),
        EnemyKind::Heavy => (
            [70, 110, 168, 255],
            [40, 70, 120, 255],
            [120, 220, 255, 255],
            [45, 75, 120, 255],
        ),
        EnemyKind::Marksman => (
            [40, 150, 105, 255],
            [24, 90, 68, 255],
            [255, 70, 90, 255],
            [28, 100, 70, 255],
        ),
        EnemyKind::Bomber => (
            [220, 150, 36, 255],
            [180, 70, 18, 255],
            [255, 90, 20, 255],
            [160, 100, 24, 255],
        ),
        EnemyKind::Swarm => (
            [210, 60, 150, 255],
            [140, 30, 110, 255],
            [255, 170, 230, 255],
            [150, 40, 110, 255],
        ),
        EnemyKind::Spitter => (
            [80, 190, 50, 255],
            [45, 120, 30, 255],
            [190, 255, 70, 255],
            [50, 120, 30, 255],
        ),
        EnemyKind::Stalker => (
            [110, 70, 170, 255],
            [55, 30, 105, 255],
            [230, 120, 255, 255],
            [70, 40, 110, 255],
        ),
        EnemyKind::Berserker => (
            [210, 42, 34, 255],
            [130, 16, 16, 255],
            [255, 190, 40, 255],
            [150, 28, 22, 255],
        ),
        EnemyKind::Shield => (
            [85, 125, 170, 255],
            [40, 190, 255, 255],
            [190, 235, 255, 255],
            [55, 85, 120, 255],
        ),
        EnemyKind::Drone => (
            [55, 155, 210, 255],
            [30, 95, 140, 255],
            [70, 255, 255, 255],
            [35, 100, 145, 255],
        ),
        EnemyKind::Bruiser => (
            [190, 95, 42, 255],
            [125, 55, 24, 255],
            [255, 150, 55, 255],
            [135, 65, 28, 255],
        ),
        EnemyKind::Cannon => (
            [200, 60, 55, 255],
            [130, 30, 30, 255],
            [255, 140, 35, 255],
            [140, 40, 36, 255],
        ),
        EnemyKind::Leaper => (
            [35, 185, 125, 255],
            [22, 120, 85, 255],
            [70, 255, 180, 255],
            [24, 120, 85, 255],
        ),
        EnemyKind::Warden => (
            [155, 55, 190, 255],
            [90, 25, 125, 255],
            [255, 80, 210, 255],
            [100, 35, 130, 255],
        ),
        EnemyKind::Phantom => (
            [95, 130, 195, 255],
            [50, 75, 130, 255],
            [150, 230, 255, 255],
            [60, 85, 140, 200],
        ),
        EnemyKind::Virt => (
            [245, 235, 175, 255],
            [215, 180, 80, 255],
            [255, 255, 150, 255],
            [200, 185, 120, 255],
        ),
        EnemyKind::Crawler => (
            [175, 140, 90, 255],
            [110, 75, 40, 255],
            [255, 205, 70, 255],
            [120, 90, 55, 255],
        ),
        EnemyKind::Sentry => (
            [130, 145, 115, 255],
            [75, 90, 65, 255],
            [255, 55, 55, 255],
            [90, 100, 75, 255],
        ),
        EnemyKind::Flayer => (
            [185, 70, 210, 255],
            [100, 30, 145, 255],
            [255, 120, 255, 255],
            [125, 45, 150, 255],
        ),
        EnemyKind::Goliath => (
            [155, 90, 55, 255],
            [95, 50, 28, 255],
            [255, 165, 55, 255],
            [105, 60, 35, 255],
        ),
    }
}
