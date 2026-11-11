//! Floating billboard pickups: health, armor, ammo, boosts, weapons, grenades.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, LevelEntity, PlaySfx, Player, Sim, Vitals};
use crate::fx::Fx;
use crate::item_sprites::{attach_billboard, ItemIcon, ItemSprites};
use crate::progression::Upgrades;
use crate::sprite::Billboard;
use crate::weapons::{Arsenal, Chainsaw, GrenadeLoadout, WeaponKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickupKind {
    Health,
    Armor,
    Ammo,
    DamageBoost,
    SpeedBoost,
    RapidBoost,
    ResistBoost,
    MagnetBoost,
    JumpBoost,
    CoinBoost,
    Weapon(WeaponKind),
    Grenade,
    /// +1 chainsaw fuel charge.
    SawFuel,
    /// +1 extra life (up to max).
    Life,
}

#[derive(Component)]
pub struct Pickup {
    pub kind: PickupKind,
    pub phase: f32,
    pub age: f32,
    pub base_y: f32,
}

pub fn spawn_pickup(
    commands: &mut Commands,
    assets: &GameAssets,
    sprites: &ItemSprites,
    kind: PickupKind,
    pos: Vec3,
) {
    let icon = ItemIcon::from_pickup(kind);
    let base_y = pos.y + 0.55;
    commands
        .spawn((
            Transform::from_translation(Vec3::new(pos.x, base_y, pos.z)),
            Visibility::default(),
            Pickup {
                kind,
                phase: pos.x * 1.7 + pos.z,
                age: 0.0,
                base_y,
            },
            Billboard,
            LevelEntity,
        ))
        .with_children(|p| {
            attach_billboard(p, assets, sprites, icon);
        });
}

#[allow(clippy::too_many_arguments)]
fn pickup_update(
    mut commands: Commands,
    mut fx: Fx,
    time: Res<Time>,
    assets: Res<GameAssets>,
    up: Res<Upgrades>,
    mut vitals: ResMut<Vitals>,
    mut arsenal: ResMut<Arsenal>,
    mut saw: ResMut<Chainsaw>,
    mut nades: ResMut<GrenadeLoadout>,
    mut cam_fx: ResMut<CameraFx>,
    mut sfx: EventWriter<PlaySfx>,
    player: Query<&Transform, With<Player>>,
    mut pickups: Query<(Entity, &mut Transform, &mut Pickup), Without<Player>>,
) {
    let Ok(ptf) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    let center = ptf.translation + Vec3::Y * 0.9;
    let magnet_base =
        (if vitals.magnet_boost > 0.0 { 10.0 } else { 6.0 }) * up.magnet;
    for (e, mut tf, mut pk) in &mut pickups {
        pk.age += dt;
        let t = time.elapsed_secs();
        let to_player = center - tf.translation;
        let dist = to_player.length();
        // Pickups that would be wasted stay on the floor for later.
        let usable = match pk.kind {
            PickupKind::Health => vitals.hp < vitals.max_hp,
            PickupKind::Armor => vitals.armor < vitals.max_armor,
            PickupKind::SawFuel => saw.charges < saw.max_charges,
            PickupKind::Life => vitals.lives < vitals.max_lives,
            _ => true,
        };
        let magnet = if matches!(pk.kind, PickupKind::Weapon(_)) {
            3.0
        } else {
            magnet_base
        };
        if usable && pk.age > 0.4 && dist < magnet {
            let pull = (1.0 - dist / magnet) * 26.0 + 4.0;
            tf.translation += to_player / dist.max(0.01) * pull * dt;
            pk.base_y = tf.translation.y;
        } else {
            tf.translation.y = pk.base_y + (t * 2.5 + pk.phase).sin() * 0.12;
        }
        if dist > 1.3 || !usable {
            continue;
        }
        match pk.kind {
            PickupKind::Health => {
                let heal = 30.0 * up.med_boost;
                vitals.hp = (vitals.hp + heal).min(vitals.max_hp);
                cam_fx.heal = 0.6;
            }
            PickupKind::Armor => vitals.armor = (vitals.armor + 40.0).min(vitals.max_armor),
            PickupKind::Ammo => {
                arsenal.add_ammo_all(0.45, up.ammo);
                nades.add_ammo(0.4, &up);
                cam_fx.say("AMMO RESUPPLY");
            }
            PickupKind::DamageBoost => {
                vitals.dmg_boost = 14.0;
                cam_fx.say("DAMAGE BOOST");
            }
            PickupKind::SpeedBoost => {
                vitals.speed_boost = 12.0;
                cam_fx.say("SPEED BOOST");
            }
            PickupKind::RapidBoost => {
                vitals.rapid_boost = 10.0;
                cam_fx.say("RAPID FIRE");
            }
            PickupKind::ResistBoost => {
                vitals.resist_boost = 12.0;
                cam_fx.say("HARDENED");
            }
            PickupKind::MagnetBoost => {
                vitals.magnet_boost = 16.0;
                cam_fx.say("MAGNET FIELD");
            }
            PickupKind::JumpBoost => {
                vitals.jump_boost = 14.0;
                cam_fx.say("SPRING LEGS");
            }
            PickupKind::CoinBoost => {
                vitals.coin_boost = 20.0;
                cam_fx.say("GREED SURGE");
            }
            PickupKind::Weapon(kind) => {
                arsenal.give(kind, up.ammo);
                cam_fx.say(format!("ACQUIRED: {}", kind.def().name));
            }
            PickupKind::Grenade => {
                nades.give(&up);
                cam_fx.say("GRENADES +");
            }
            PickupKind::SawFuel => {
                saw.add_charges(1);
                cam_fx.say("SAW FUEL +1");
            }
            PickupKind::Life => {
                if vitals.add_life() {
                    cam_fx.say(format!("EXTRA LIFE  ×{}", vitals.lives));
                    cam_fx.heal = 0.5;
                }
            }
        }
        sfx.write(PlaySfx::ui(Sfx::Pickup));
        fx.burst(
            &assets.white,
            tf.translation,
            Vec3::Y,
            8,
            4.0,
            0.12,
            0.5,
            4.0,
            false,
        );
        commands.entity(e).despawn();
    }
}

pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, pickup_update.in_set(Sim::Resolve));
    }
}
