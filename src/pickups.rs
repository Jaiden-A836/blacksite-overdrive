//! Floating billboard pickups: health, armor, ammo, boosts, weapons, grenades.

use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::audio::Sfx;
use crate::core::{CameraFx, LevelEntity, PlaySfx, Player, Sim, Vitals};
use crate::fx;
use crate::item_sprites::{attach_billboard, ItemBillboard, ItemIcon, ItemSprites};
use crate::progression::Upgrades;
use crate::weapons::{Arsenal, Chainsaw, GrenadeKind, GrenadeLoadout, WeaponKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickupKind {
    Health,
    Armor,
    Ammo,
    DamageBoost,
    SpeedBoost,
    Weapon(WeaponKind),
    Grenade(GrenadeKind),
    /// +1 chainsaw fuel charge.
    SawFuel,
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
            ItemBillboard,
            LevelEntity,
        ))
        .with_children(|p| {
            attach_billboard(p, assets, sprites, icon);
        });
}

#[allow(clippy::too_many_arguments)]
fn pickup_update(
    mut commands: Commands,
    mut fx: ResMut<crate::fx::FxPool>,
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
    for (e, mut tf, mut pk) in &mut pickups {
        pk.age += dt;
        let t = time.elapsed_secs();
        let to_player = center - tf.translation;
        let dist = to_player.length();
        let usable = match pk.kind {
            PickupKind::Health => vitals.hp < vitals.max_hp,
            PickupKind::Armor => vitals.armor < vitals.max_armor,
            PickupKind::SawFuel => saw.charges < saw.max_charges,
            _ => true,
        };
        let magnet = if matches!(pk.kind, PickupKind::Weapon(_)) {
            3.0
        } else {
            6.0
        };
        if usable && pk.age > 0.4 && dist < magnet {
            let pull = (1.0 - dist / magnet) * 26.0 + 4.0;
            tf.translation += to_player / dist.max(0.01) * pull * dt;
            pk.base_y = tf.translation.y;
        } else {
            tf.translation.y = pk.base_y + (t * 2.5 + pk.phase).sin() * 0.12;
        }
        if dist > 1.3 {
            continue;
        }
        let used = match pk.kind {
            PickupKind::Health => {
                if vitals.hp >= vitals.max_hp {
                    false
                } else {
                    vitals.hp = (vitals.hp + 30.0).min(vitals.max_hp);
                    cam_fx.heal = 0.6;
                    true
                }
            }
            PickupKind::Armor => {
                if vitals.armor >= vitals.max_armor {
                    false
                } else {
                    vitals.armor = (vitals.armor + 40.0).min(vitals.max_armor);
                    true
                }
            }
            PickupKind::Ammo => {
                arsenal.add_ammo_all(0.45, up.ammo);
                nades.add_ammo_all(0.4);
                cam_fx.say("AMMO RESUPPLY");
                true
            }
            PickupKind::DamageBoost => {
                vitals.dmg_boost = 14.0;
                cam_fx.say("DAMAGE BOOST");
                true
            }
            PickupKind::SpeedBoost => {
                vitals.speed_boost = 12.0;
                cam_fx.say("SPEED BOOST");
                true
            }
            PickupKind::Weapon(kind) => {
                arsenal.give(kind, up.ammo);
                cam_fx.say(format!("ACQUIRED: {}", kind.def().name));
                true
            }
            PickupKind::Grenade(kind) => {
                nades.give(kind);
                cam_fx.say(format!("ACQUIRED: {} NADE", kind.name()));
                true
            }
            PickupKind::SawFuel => {
                if saw.charges >= saw.max_charges {
                    false
                } else {
                    saw.add_charges(1);
                    cam_fx.say("SAW FUEL +1");
                    true
                }
            }
        };
        if used {
            sfx.write(PlaySfx::ui(Sfx::Pickup));
            fx::burst(
                &mut commands,
                &mut fx,
                &assets,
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
}

pub struct PickupPlugin;

impl Plugin for PickupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, pickup_update.in_set(Sim::Resolve));
    }
}
