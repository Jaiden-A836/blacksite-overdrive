//! Procedurally synthesised sound effects and music, played through Bevy audio.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use bevy::prelude::*;
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::core::{GameCamera, PlaySfx, Settings};

const SR: f32 = 22050.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sfx {
    Pistol,
    Smg,
    Rifle,
    Shotgun,
    Sniper,
    Launcher,
    Minigun,
    Reload,
    Empty,
    Switch,
    HitMarker,
    HeadShot,
    EnemyHurt,
    EnemyDie,
    EnemyShoot,
    EnemyHeavy,
    Laser,
    Explosion,
    Jump,
    Land,
    Step,
    Slide,
    Dash,
    Melee,
    PlayerHurt,
    Pickup,
    LevelUp,
    UiMove,
    UiSelect,
    PortalOpen,
    Streak,
    Alert,
    BombBeep,
    Impact,
}

const ALL_SFX: [Sfx; 34] = [
    Sfx::Pistol,
    Sfx::Smg,
    Sfx::Rifle,
    Sfx::Shotgun,
    Sfx::Sniper,
    Sfx::Launcher,
    Sfx::Minigun,
    Sfx::Reload,
    Sfx::Empty,
    Sfx::Switch,
    Sfx::HitMarker,
    Sfx::HeadShot,
    Sfx::EnemyHurt,
    Sfx::EnemyDie,
    Sfx::EnemyShoot,
    Sfx::EnemyHeavy,
    Sfx::Laser,
    Sfx::Explosion,
    Sfx::Jump,
    Sfx::Land,
    Sfx::Step,
    Sfx::Slide,
    Sfx::Dash,
    Sfx::Melee,
    Sfx::PlayerHurt,
    Sfx::Pickup,
    Sfx::LevelUp,
    Sfx::UiMove,
    Sfx::UiSelect,
    Sfx::PortalOpen,
    Sfx::Streak,
    Sfx::Alert,
    Sfx::BombBeep,
    Sfx::Impact,
];

#[derive(Resource)]
pub struct SoundBank {
    sfx: HashMap<Sfx, Vec<Handle<AudioSource>>>,
    music: Vec<Handle<AudioSource>>,
}

#[derive(Component)]
struct SfxVoice;

#[derive(Component)]
pub struct Music(pub usize);

struct Synth {
    rng: StdRng,
}

impl Synth {
    fn noise(&mut self) -> f32 {
        self.rng.gen_range(-1.0..1.0)
    }

    fn buf(secs: f32) -> Vec<f32> {
        vec![0.0; (secs * SR) as usize]
    }

    /// Filtered noise burst with exponential decay. `cut` in 0..1 (1 = bright).
    fn burst(&mut self, secs: f32, decay: f32, cut: f32) -> Vec<f32> {
        let mut out = Self::buf(secs);
        let mut y = 0.0;
        let len = out.len() as f32;
        for (i, s) in out.iter_mut().enumerate() {
            let x = self.noise();
            y += cut * (x - y);
            *s = y * (-(i as f32 / len) * decay).exp();
        }
        out
    }

    /// Sine/square sweep from f0 to f1 with exponential decay.
    fn sweep(secs: f32, f0: f32, f1: f32, decay: f32, square: bool) -> Vec<f32> {
        let mut out = Self::buf(secs);
        let len = out.len() as f32;
        let mut phase = 0.0;
        for (i, s) in out.iter_mut().enumerate() {
            let k = i as f32 / len;
            let f = f0 + (f1 - f0) * k;
            phase += f / SR;
            let wave = (phase * TAU).sin();
            *s = if square { wave.signum() * 0.5 } else { wave } * (-k * decay).exp();
        }
        out
    }

    fn add(into: &mut Vec<f32>, other: &[f32], offset: usize, gain: f32) {
        if into.len() < offset + other.len() {
            into.resize(offset + other.len(), 0.0);
        }
        for (i, v) in other.iter().enumerate() {
            into[offset + i] += v * gain;
        }
    }

    fn secs(s: f32) -> usize {
        (s * SR) as usize
    }

    fn make(&mut self, sfx: Sfx) -> Vec<f32> {
        let mut o = Vec::new();
        match sfx {
            Sfx::Pistol => {
                Self::add(&mut o, &self.burst(0.14, 7.0, 0.7), 0, 0.9);
                Self::add(&mut o, &Self::sweep(0.12, 700.0, 120.0, 6.0, false), 0, 0.8);
            }
            Sfx::Smg => {
                Self::add(&mut o, &self.burst(0.09, 8.0, 0.8), 0, 0.8);
                Self::add(&mut o, &Self::sweep(0.08, 520.0, 140.0, 6.0, true), 0, 0.4);
            }
            Sfx::Rifle => {
                Self::add(&mut o, &self.burst(0.18, 6.0, 0.55), 0, 1.0);
                Self::add(&mut o, &Self::sweep(0.14, 380.0, 70.0, 5.0, false), 0, 0.9);
            }
            Sfx::Shotgun => {
                Self::add(&mut o, &self.burst(0.4, 5.0, 0.35), 0, 1.0);
                Self::add(&mut o, &Self::sweep(0.3, 160.0, 40.0, 4.0, false), 0, 1.0);
                Self::add(&mut o, &self.burst(0.06, 6.0, 0.9), 0, 0.7);
            }
            Sfx::Sniper => {
                Self::add(&mut o, &self.burst(0.9, 3.5, 0.5), 0, 0.9);
                Self::add(&mut o, &Self::sweep(0.5, 900.0, 50.0, 5.0, false), 0, 1.0);
                Self::add(&mut o, &self.burst(0.05, 5.0, 1.0), 0, 1.0);
            }
            Sfx::Launcher => {
                Self::add(&mut o, &self.burst(0.5, 3.0, 0.25), 0, 0.9);
                Self::add(&mut o, &Self::sweep(0.35, 220.0, 60.0, 3.0, true), 0, 0.6);
            }
            Sfx::Minigun => {
                Self::add(&mut o, &self.burst(0.07, 9.0, 0.6), 0, 0.8);
                Self::add(&mut o, &Self::sweep(0.06, 260.0, 90.0, 5.0, true), 0, 0.4);
            }
            Sfx::Reload => {
                Self::add(&mut o, &self.burst(0.04, 6.0, 0.9), 0, 0.8);
                Self::add(&mut o, &Self::sweep(0.05, 1200.0, 600.0, 6.0, true), 0, 0.3);
                Self::add(&mut o, &self.burst(0.05, 6.0, 0.7), Self::secs(0.18), 0.9);
                Self::add(
                    &mut o,
                    &Self::sweep(0.07, 300.0, 180.0, 5.0, true),
                    Self::secs(0.18),
                    0.5,
                );
            }
            Sfx::Empty => {
                Self::add(&mut o, &self.burst(0.03, 6.0, 0.9), 0, 0.7);
            }
            Sfx::Switch => {
                Self::add(&mut o, &self.burst(0.05, 6.0, 0.6), 0, 0.7);
                Self::add(
                    &mut o,
                    &Self::sweep(0.06, 800.0, 400.0, 6.0, true),
                    Self::secs(0.05),
                    0.3,
                );
            }
            Sfx::HitMarker => Self::add(
                &mut o,
                &Self::sweep(0.05, 1800.0, 1400.0, 5.0, false),
                0,
                0.6,
            ),
            Sfx::HeadShot => {
                Self::add(
                    &mut o,
                    &Self::sweep(0.18, 2400.0, 2200.0, 4.0, false),
                    0,
                    0.6,
                );
                Self::add(
                    &mut o,
                    &Self::sweep(0.14, 3600.0, 3400.0, 4.0, false),
                    Self::secs(0.03),
                    0.4,
                );
            }
            Sfx::EnemyHurt => {
                Self::add(&mut o, &self.burst(0.1, 6.0, 0.4), 0, 0.7);
                Self::add(&mut o, &Self::sweep(0.12, 240.0, 120.0, 5.0, true), 0, 0.5);
            }
            Sfx::EnemyDie => {
                Self::add(&mut o, &self.burst(0.35, 4.0, 0.3), 0, 0.8);
                Self::add(&mut o, &Self::sweep(0.4, 360.0, 50.0, 4.0, true), 0, 0.6);
            }
            Sfx::EnemyShoot => {
                Self::add(&mut o, &Self::sweep(0.16, 1100.0, 220.0, 5.0, true), 0, 0.5);
                Self::add(&mut o, &self.burst(0.08, 8.0, 0.8), 0, 0.4);
            }
            Sfx::EnemyHeavy => {
                Self::add(&mut o, &Self::sweep(0.3, 300.0, 60.0, 4.0, true), 0, 0.8);
                Self::add(&mut o, &self.burst(0.25, 5.0, 0.4), 0, 0.7);
            }
            Sfx::Laser => {
                let mut v = Self::sweep(1.1, 300.0, 2400.0, 0.0, false);
                let n = v.len() as f32;
                for (i, s) in v.iter_mut().enumerate() {
                    *s *= (i as f32 / n).min(1.0) * 0.5;
                }
                Self::add(&mut o, &v, 0, 0.8);
            }
            Sfx::Explosion => {
                Self::add(&mut o, &self.burst(1.3, 3.2, 0.18), 0, 1.3);
                Self::add(&mut o, &Self::sweep(0.9, 110.0, 25.0, 3.0, false), 0, 1.4);
                Self::add(&mut o, &self.burst(0.2, 5.0, 0.7), 0, 0.8);
            }
            Sfx::Jump => Self::add(&mut o, &Self::sweep(0.12, 200.0, 420.0, 4.0, false), 0, 0.5),
            Sfx::Land => {
                Self::add(&mut o, &self.burst(0.12, 6.0, 0.2), 0, 0.9);
                Self::add(&mut o, &Self::sweep(0.1, 100.0, 50.0, 5.0, false), 0, 0.8);
            }
            Sfx::Step => Self::add(&mut o, &self.burst(0.06, 7.0, 0.2), 0, 0.5),
            Sfx::Slide => {
                let mut v = self.burst(0.6, 2.2, 0.28);
                let n = v.len() as f32;
                for (i, s) in v.iter_mut().enumerate() {
                    *s *= (i as f32 / n * 8.0).min(1.0);
                }
                Self::add(&mut o, &v, 0, 0.8);
            }
            Sfx::Dash => {
                let mut v = self.burst(0.3, 3.0, 0.5);
                let n = v.len() as f32;
                for (i, s) in v.iter_mut().enumerate() {
                    *s *= (i as f32 / n * 5.0).min(1.0);
                }
                Self::add(&mut o, &v, 0, 0.8);
                Self::add(&mut o, &Self::sweep(0.25, 200.0, 900.0, 3.0, false), 0, 0.3);
            }
            Sfx::Melee => {
                Self::add(&mut o, &self.burst(0.2, 4.0, 0.5), 0, 0.6);
                Self::add(
                    &mut o,
                    &Self::sweep(0.14, 160.0, 60.0, 5.0, false),
                    Self::secs(0.05),
                    0.9,
                );
            }
            Sfx::PlayerHurt => {
                Self::add(&mut o, &Self::sweep(0.25, 140.0, 60.0, 4.0, true), 0, 0.8);
                Self::add(&mut o, &self.burst(0.2, 5.0, 0.35), 0, 0.7);
            }
            Sfx::Pickup => {
                Self::add(&mut o, &Self::sweep(0.1, 880.0, 880.0, 4.0, false), 0, 0.5);
                Self::add(
                    &mut o,
                    &Self::sweep(0.16, 1320.0, 1320.0, 4.0, false),
                    Self::secs(0.08),
                    0.5,
                );
            }
            Sfx::LevelUp => {
                for (k, f) in [523.0, 659.0, 784.0, 1046.0].iter().enumerate() {
                    Self::add(
                        &mut o,
                        &Self::sweep(0.3, *f, *f, 3.0, true),
                        Self::secs(0.09 * k as f32),
                        0.35,
                    );
                }
            }
            Sfx::UiMove => Self::add(&mut o, &Self::sweep(0.04, 700.0, 700.0, 4.0, true), 0, 0.35),
            Sfx::UiSelect => {
                Self::add(&mut o, &Self::sweep(0.07, 500.0, 500.0, 3.0, true), 0, 0.4);
                Self::add(
                    &mut o,
                    &Self::sweep(0.12, 900.0, 900.0, 3.0, true),
                    Self::secs(0.06),
                    0.4,
                );
            }
            Sfx::PortalOpen => {
                for f in [220.0, 330.0, 440.0, 660.0] {
                    Self::add(&mut o, &Self::sweep(0.9, f, f * 1.5, 2.5, false), 0, 0.3);
                }
            }
            Sfx::Streak => {
                Self::add(
                    &mut o,
                    &Self::sweep(0.25, 400.0, 1200.0, 2.0, true),
                    0,
                    0.35,
                );
                Self::add(
                    &mut o,
                    &Self::sweep(0.2, 800.0, 1600.0, 3.0, false),
                    Self::secs(0.1),
                    0.35,
                );
            }
            Sfx::Alert => Self::add(&mut o, &Self::sweep(0.12, 500.0, 750.0, 3.0, true), 0, 0.3),
            Sfx::BombBeep => Self::add(
                &mut o,
                &Self::sweep(0.07, 1500.0, 1500.0, 3.0, true),
                0,
                0.4,
            ),
            Sfx::Impact => {
                Self::add(&mut o, &self.burst(0.08, 8.0, 0.9), 0, 0.5);
                Self::add(&mut o, &Self::sweep(0.05, 2400.0, 800.0, 6.0, true), 0, 0.2);
            }
        }
        let peak = o.iter().fold(0.001_f32, |m, v| m.max(v.abs()));
        let norm = (0.9 / peak).min(1.6);
        for v in &mut o {
            *v = (*v * norm).clamp(-1.0, 1.0);
        }
        o
    }
}

fn to_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes());
    }
    out
}

fn midi_hz(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

/// A looping synth track: driving bass, arpeggio, kick/snare/hat.
fn make_music(variant: usize) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(900 + variant as u64);
    let (bpm, roots, minor): (f32, [i32; 4], bool) = match variant {
        0 => (146.0, [33, 29, 31, 28], true),
        _ => (132.0, [31, 31, 26, 29], true),
    };
    let step = 60.0 / bpm / 4.0;
    let bars = 8;
    let steps = bars * 16;
    let total = (steps as f32 * step * SR) as usize;
    let mut mix = vec![0.0f32; total + 8000];
    let chord = |root: i32| -> [i32; 4] {
        if minor {
            [root + 12, root + 15, root + 19, root + 24]
        } else {
            [root + 12, root + 16, root + 19, root + 24]
        }
    };
    let mut lp = 0.0f32;
    for s in 0..steps {
        let bar = s / 16;
        let in_bar = s % 16;
        let root = roots[(bar / 2) % 4];
        let start = (s as f32 * step * SR) as usize;
        let len = (step * SR) as usize;

        // Bass: pumping sixteenths with an octave accent.
        let bass_note = if matches!(in_bar, 3 | 7 | 11 | 14) {
            root + 12
        } else {
            root
        };
        let f = midi_hz(bass_note);
        for i in 0..(len * 9 / 10) {
            let t = i as f32 / SR;
            let env = (-(i as f32 / len as f32) * 2.5).exp();
            let saw = ((t * f) % 1.0) * 2.0 - 1.0;
            lp += 0.18 * (saw - lp);
            mix[start + i] += lp * env * 0.55;
        }

        // Arpeggio in pulse wave, bar-dependent pattern.
        if in_bar % 2 == 0 || bar % 4 == 3 {
            let notes = chord(root);
            let note = notes[(in_bar / 2 + bar) % 4];
            let f = midi_hz(note);
            for i in 0..len {
                let t = i as f32 / SR;
                let env = (-(i as f32 / len as f32) * 3.5).exp();
                let pulse = if (t * f) % 1.0 < 0.25 { 1.0 } else { -1.0 };
                mix[start + i] += pulse * env * 0.11;
            }
        }

        // Drums.
        if in_bar % 4 == 0 {
            let klen = (0.16 * SR) as usize;
            let mut phase = 0.0;
            for i in 0..klen {
                let k = i as f32 / klen as f32;
                phase += (130.0 * (1.0 - k) + 38.0) / SR;
                mix[start + i] += (phase * TAU).sin() * (-k * 4.0).exp() * 0.9;
            }
        }
        if in_bar % 8 == 4 {
            let slen = (0.14 * SR) as usize;
            for i in 0..slen {
                let k = i as f32 / slen as f32;
                let n: f32 = rng.gen_range(-1.0..1.0);
                mix[start + i] +=
                    (n * 0.6 + (k * 180.0 * TAU).sin() * 0.3) * (-k * 5.0).exp() * 0.5;
            }
        }
        if in_bar % 2 == 0 {
            let hlen = (0.04 * SR) as usize;
            for i in 0..hlen {
                let k = i as f32 / hlen as f32;
                let n: f32 = rng.gen_range(-1.0..1.0);
                mix[start + i] += n * (-k * 6.0).exp() * if in_bar % 4 == 2 { 0.22 } else { 0.12 };
            }
        }
    }
    mix.truncate(total);
    let peak = mix.iter().fold(0.001_f32, |m, v| m.max(v.abs()));
    for v in &mut mix {
        *v = (*v / peak * 0.8).clamp(-1.0, 1.0);
    }
    mix
}

fn build_bank(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut synth = Synth {
        rng: StdRng::seed_from_u64(1337),
    };
    let mut sfx = HashMap::new();
    for kind in ALL_SFX {
        let variants = (0..3)
            .map(|_| {
                let wav = to_wav(&synth.make(kind));
                sources.add(AudioSource { bytes: wav.into() })
            })
            .collect();
        sfx.insert(kind, variants);
    }
    let music = (0..2)
        .map(|v| {
            sources.add(AudioSource {
                bytes: to_wav(&make_music(v)).into(),
            })
        })
        .collect();
    commands.insert_resource(SoundBank { sfx, music });
}

fn start_music(mut commands: Commands, bank: Res<SoundBank>, settings: Res<Settings>) {
    commands.spawn((
        AudioPlayer::<AudioSource>(bank.music[0].clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(settings.music * 0.6)),
        Music(0),
    ));
}

fn play_sfx(
    mut commands: Commands,
    mut events: EventReader<PlaySfx>,
    bank: Res<SoundBank>,
    settings: Res<Settings>,
    voices: Query<(), With<SfxVoice>>,
    camera: Query<&Transform, With<GameCamera>>,
) {
    let mut active = voices.iter().count();
    let listener = camera.single().map(|t| t.translation).ok();
    let mut rng = rand::thread_rng();
    for ev in events.read() {
        if active >= 40 {
            break;
        }
        let Some(variants) = bank.sfx.get(&ev.sfx) else {
            continue;
        };
        let mut volume = ev.volume * settings.sfx;
        if let (Some(pos), Some(ear)) = (ev.pos, listener) {
            let d = pos.distance(ear);
            if d > 70.0 {
                continue;
            }
            volume *= 1.0 / (1.0 + d * 0.07);
        }
        if volume < 0.02 {
            continue;
        }
        let handle = variants[rng.gen_range(0..variants.len())].clone();
        let speed = rng.gen_range(0.92..1.08);
        commands.spawn((
            AudioPlayer::<AudioSource>(handle),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume))
                .with_speed(speed),
            SfxVoice,
        ));
        active += 1;
    }
}

fn sync_music_volume(settings: Res<Settings>, mut sinks: Query<&mut AudioSink, With<Music>>) {
    if !settings.is_changed() {
        return;
    }
    for mut sink in &mut sinks {
        sink.set_volume(Volume::Linear(settings.music * 0.6));
    }
}

/// Swap the looping track (called when a new floor starts).
pub fn switch_track(
    commands: &mut Commands,
    bank: &SoundBank,
    settings: &Settings,
    current: &Query<(Entity, &Music)>,
    floor: u32,
) {
    let want = (floor as usize / 2) % bank.music.len();
    for (entity, music) in current {
        if music.0 == want {
            return;
        }
        commands.entity(entity).despawn();
    }
    commands.spawn((
        AudioPlayer::<AudioSource>(bank.music[want].clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(settings.music * 0.6)),
        Music(want),
    ));
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (build_bank, start_music).chain())
            .add_systems(Update, (play_sfx, sync_music_volume));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sfx_synthesises_valid_audio() {
        let mut synth = Synth {
            rng: StdRng::seed_from_u64(1),
        };
        for kind in ALL_SFX {
            let samples = synth.make(kind);
            assert!(!samples.is_empty(), "{kind:?} is empty");
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
            assert!(samples.iter().any(|s| s.abs() > 0.05), "{kind:?} is silent");
        }
    }

    #[test]
    fn music_loops_have_expected_length() {
        let track = make_music(0);
        assert!(track.len() > (SR as usize) * 10);
        assert!(to_wav(&track).len() > 44);
    }
}
