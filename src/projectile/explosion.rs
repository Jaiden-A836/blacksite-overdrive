//! Explosion damage: falloff, cover and knockback for everything in the blast.

use bevy::prelude::*;

use crate::core::{Explode, Hit, HitKind, Noise, Player, PlayerHit};
use crate::doors::Door;
use crate::enemy::Enemy;
use crate::level::Level;
use crate::progression::Upgrades;
use crate::props::Prop;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn resolve_explosions(
    mut events: EventReader<Explode>,
    level: Res<Level>,
    up: Res<Upgrades>,
    mut hits: EventWriter<Hit>,
    mut player_hits: EventWriter<PlayerHit>,
    mut noise: EventWriter<Noise>,
    enemies: Query<(Entity, &Transform, &Enemy)>,
    props: Query<(Entity, &Transform, &Prop)>,
    doors: Query<(Entity, &Transform, &Door)>,
    mut player: Query<(&Transform, &mut Player), (Without<Enemy>, Without<Prop>)>,
) {
    for ev in events.read() {
        let (damage, radius) = if ev.by_player {
            (
                ev.damage * up.explosive,
                ev.radius * (1.0 + 0.4 * (up.explosive - 1.0)),
            )
        } else {
            (ev.damage, ev.radius)
        };
        noise.write(Noise {
            pos: ev.pos,
            radius: 40.0,
        });
        let friendly = if ev.by_player { 1.0 } else { 0.5 };
        for (entity, tf, enemy) in &enemies {
            let chest = tf.translation + Vec3::Y * enemy.height * 0.5;
            let offset = chest - ev.pos;
            let d = offset.length();
            if d > radius + enemy.radius {
                continue;
            }
            let falloff = (1.0 - (d / (radius + enemy.radius)).min(1.0) * 0.7).max(0.2);
            let cover = if level.los(ev.pos + Vec3::Y * 0.4, chest) {
                1.0
            } else {
                0.45
            };
            let dir = (offset + Vec3::Y * 0.6).normalize_or_zero();
            hits.write(Hit {
                target: entity,
                damage: damage * falloff * cover * friendly,
                dir,
                knockback: ev.force * falloff,
                headshot: false,
                point: chest,
                kind: HitKind::Explosion,
            });
        }
        for (entity, tf, prop) in &props {
            let offset = tf.translation - ev.pos;
            let d = offset.length();
            if d > radius + prop.radius {
                continue;
            }
            let falloff = (1.0 - d / (radius + prop.radius)).max(0.2);
            hits.write(Hit {
                target: entity,
                damage: damage * falloff,
                dir: (offset + Vec3::Y).normalize_or_zero(),
                knockback: ev.force * falloff * 1.5,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Explosion,
            });
        }
        for (entity, tf, door) in &doors {
            let offset = tf.translation - ev.pos;
            let d = offset.length();
            if d > radius + door.radius {
                continue;
            }
            let falloff = (1.0 - d / (radius + door.radius)).max(0.25);
            hits.write(Hit {
                target: entity,
                damage: damage * falloff * 1.15,
                dir: (offset + Vec3::Y).normalize_or_zero(),
                knockback: 0.0,
                headshot: false,
                point: tf.translation,
                kind: HitKind::Explosion,
            });
        }
        if let Ok((tf, mut pl)) = player.single_mut() {
            let chest = tf.translation + Vec3::Y * 1.0;
            let offset = chest - ev.pos;
            let d = offset.length();
            if d < radius + 0.5 {
                let falloff = (1.0 - d / (radius + 0.5)).max(0.0);
                let cover = if level.los(ev.pos + Vec3::Y * 0.4, chest) {
                    1.0
                } else {
                    0.4
                };
                let self_scale = if ev.by_player { 0.22 } else { 1.0 };
                if falloff * cover > 0.05 {
                    player_hits.write(PlayerHit {
                        damage: damage * falloff * cover * self_scale,
                        from: ev.pos,
                        knock: 0.0,
                    });
                }
                let dir = (offset + Vec3::Y * 0.8).normalize_or_zero();
                pl.vel += dir * ev.force * falloff * 0.9;
                pl.grounded = false;
            }
        }
    }
}
