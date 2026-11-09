//! Procedurally synthesised sound effects and music, played through Bevy audio.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use bevy::prelude::*;
use rand::{rngs::StdRng, Rng, SeedableRng};

use crate::core::{AppState, GameCamera, PlaySfx, Settings};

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
    KillConfirm,
    Finisher,
    Gib,
}

const ALL_SFX: [Sfx; 37] = [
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
    Sfx::KillConfirm,
    Sfx::Finisher,
    Sfx::Gib,
];

const MUSIC_TRACKS: usize = 4;
const SFX_VARIANTS: usize = 2;

#[derive(Resource)]
pub struct SoundBank {
    sfx: HashMap<Sfx, Vec<Handle<AudioSource>>>,
    /// Lazily filled: menu track is built at startup, combat tracks on first use.
    music: Vec<Option<Handle<AudioSource>>>,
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
                Self::add(&mut o, &self.burst(0.16, 8.0, 0.75), 0, 1.15);
                Self::add(&mut o, &Self::sweep(0.14, 820.0, 90.0, 6.5, false), 0, 1.1);
                Self::add(&mut o, &Self::sweep(0.08, 180.0, 55.0, 7.0, false), 0, 0.7);
            }
            Sfx::Smg => {
                Self::add(&mut o, &self.burst(0.1, 9.0, 0.85), 0, 1.05);
                Self::add(&mut o, &Self::sweep(0.09, 620.0, 110.0, 7.0, true), 0, 0.65);
            }
            Sfx::Rifle => {
                Self::add(&mut o, &self.burst(0.22, 6.5, 0.6), 0, 1.25);
                Self::add(&mut o, &Self::sweep(0.16, 420.0, 55.0, 5.5, false), 0, 1.15);
                Self::add(&mut o, &self.burst(0.05, 8.0, 1.0), 0, 0.7);
            }
            Sfx::Shotgun => {
                Self::add(&mut o, &self.burst(0.48, 4.5, 0.4), 0, 1.35);
                Self::add(&mut o, &Self::sweep(0.35, 180.0, 32.0, 3.8, false), 0, 1.3);
                Self::add(&mut o, &self.burst(0.08, 7.0, 0.95), 0, 0.95);
            }
            Sfx::Sniper => {
                Self::add(&mut o, &self.burst(1.0, 3.2, 0.55), 0, 1.2);
                Self::add(
                    &mut o,
                    &Self::sweep(0.55, 1100.0, 40.0, 4.5, false),
                    0,
                    1.25,
                );
                Self::add(&mut o, &self.burst(0.06, 5.0, 1.0), 0, 1.2);
            }
            Sfx::Launcher => {
                Self::add(&mut o, &self.burst(0.55, 2.8, 0.28), 0, 1.2);
                Self::add(&mut o, &Self::sweep(0.4, 240.0, 45.0, 3.0, true), 0, 0.85);
                Self::add(&mut o, &Self::sweep(0.2, 90.0, 35.0, 4.0, false), 0, 0.7);
            }
            Sfx::Minigun => {
                Self::add(&mut o, &self.burst(0.08, 10.0, 0.7), 0, 1.05);
                Self::add(&mut o, &Self::sweep(0.07, 300.0, 70.0, 5.5, true), 0, 0.55);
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
            Sfx::HitMarker => {
                Self::add(
                    &mut o,
                    &Self::sweep(0.06, 2100.0, 1500.0, 5.5, false),
                    0,
                    0.85,
                );
                Self::add(&mut o, &self.burst(0.03, 10.0, 1.0), 0, 0.35);
            }
            Sfx::HeadShot => {
                Self::add(
                    &mut o,
                    &Self::sweep(0.2, 2600.0, 2100.0, 3.5, false),
                    0,
                    0.9,
                );
                Self::add(
                    &mut o,
                    &Self::sweep(0.16, 3800.0, 3200.0, 3.5, false),
                    Self::secs(0.03),
                    0.65,
                );
                Self::add(&mut o, &self.burst(0.12, 6.0, 0.5), 0, 0.55);
            }
            Sfx::EnemyHurt => {
                Self::add(&mut o, &self.burst(0.12, 6.5, 0.45), 0, 0.9);
                Self::add(&mut o, &Self::sweep(0.14, 280.0, 90.0, 5.0, true), 0, 0.7);
            }
            Sfx::EnemyDie => {
                Self::add(&mut o, &self.burst(0.45, 3.5, 0.35), 0, 1.15);
                Self::add(&mut o, &Self::sweep(0.48, 420.0, 40.0, 3.5, true), 0, 0.95);
                Self::add(&mut o, &Self::sweep(0.2, 90.0, 30.0, 4.0, false), 0, 0.7);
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
                Self::add(&mut o, &self.burst(1.45, 2.8, 0.2), 0, 1.55);
                Self::add(&mut o, &Self::sweep(1.0, 130.0, 20.0, 2.6, false), 0, 1.6);
                Self::add(&mut o, &self.burst(0.25, 5.0, 0.75), 0, 1.0);
                Self::add(&mut o, &Self::sweep(0.35, 70.0, 28.0, 3.0, false), 0, 0.9);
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
                Self::add(&mut o, &self.burst(0.24, 4.0, 0.55), 0, 0.9);
                Self::add(
                    &mut o,
                    &Self::sweep(0.16, 190.0, 45.0, 4.5, false),
                    Self::secs(0.04),
                    1.15,
                );
                Self::add(&mut o, &self.burst(0.06, 8.0, 0.9), Self::secs(0.05), 0.6);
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
                    &Self::sweep(0.28, 380.0, 1400.0, 2.0, true),
                    0,
                    0.55,
                );
                Self::add(
                    &mut o,
                    &Self::sweep(0.22, 900.0, 1800.0, 2.8, false),
                    Self::secs(0.08),
                    0.55,
                );
                Self::add(&mut o, &self.burst(0.1, 6.0, 0.7), 0, 0.4);
            }
            Sfx::Alert => Self::add(&mut o, &Self::sweep(0.12, 500.0, 750.0, 3.0, true), 0, 0.3),
            Sfx::BombBeep => Self::add(
                &mut o,
                &Self::sweep(0.07, 1500.0, 1500.0, 3.0, true),
                0,
                0.4,
            ),
            Sfx::Impact => {
                Self::add(&mut o, &self.burst(0.1, 8.0, 0.95), 0, 0.75);
                Self::add(
                    &mut o,
                    &Self::sweep(0.06, 2600.0, 700.0, 6.0, true),
                    0,
                    0.35,
                );
            }
            Sfx::KillConfirm => {
                Self::add(&mut o, &Self::sweep(0.12, 900.0, 1400.0, 4.0, true), 0, 0.7);
                Self::add(
                    &mut o,
                    &Self::sweep(0.16, 1600.0, 2200.0, 3.5, false),
                    Self::secs(0.04),
                    0.65,
                );
                Self::add(&mut o, &self.burst(0.08, 7.0, 0.8), 0, 0.45);
            }
            Sfx::Finisher => {
                Self::add(&mut o, &self.burst(0.35, 3.5, 0.45), 0, 1.2);
                Self::add(&mut o, &Self::sweep(0.3, 220.0, 70.0, 3.5, false), 0, 1.1);
                Self::add(
                    &mut o,
                    &Self::sweep(0.25, 1200.0, 2800.0, 2.5, true),
                    Self::secs(0.08),
                    0.7,
                );
                Self::add(
                    &mut o,
                    &Self::sweep(0.2, 60.0, 30.0, 3.0, false),
                    Self::secs(0.05),
                    0.9,
                );
            }
            Sfx::Gib => {
                Self::add(&mut o, &self.burst(0.4, 3.8, 0.5), 0, 1.1);
                Self::add(&mut o, &Self::sweep(0.28, 500.0, 80.0, 4.0, true), 0, 0.75);
                Self::add(&mut o, &self.burst(0.15, 5.0, 0.85), Self::secs(0.05), 0.7);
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

/// Track 0 = menu; 1+ = distinct combat loops with different groove identities.
fn make_music(variant: usize) -> Vec<f32> {
    let mut rng = StdRng::seed_from_u64(1400 + variant as u64 * 97);
    // bpm, chord roots, mode (0 minor / 1 dorian color / 2 phrygian), drive, swing
    let (bpm, roots, mode, drive, swing): (f32, [i32; 4], u8, f32, f32) = match variant {
        0 => (78.0, [38, 36, 41, 33], 0, 0.28, 0.0), // menu: cold facility hum
        1 => (148.0, [33, 36, 31, 28], 0, 1.2, 0.08), // combat: chase pulse
        2 => (126.0, [26, 29, 24, 31], 2, 1.1, 0.12), // combat: industrial doom
        _ => (164.0, [35, 38, 31, 33], 1, 1.35, 0.05), // combat: overdrive
    };
    let step = 60.0 / bpm / 4.0;
    let bars = 8;
    let steps = bars * 16;
    let total = (steps as f32 * step * SR) as usize;
    let mut mix = vec![0.0f32; total + 12_000];
    let chord = |root: i32| -> [i32; 4] {
        match mode {
            1 => [root + 12, root + 15, root + 19, root + 22], // minor7-ish
            2 => [root + 12, root + 13, root + 19, root + 24], // phrygian color
            _ => [root + 12, root + 15, root + 19, root + 24],
        }
    };
    let mut lp = 0.0f32;
    let mut hp = 0.0f32;
    let menu = variant == 0;
    for s in 0..steps {
        let bar = s / 16;
        let in_bar = s % 16;
        let root = roots[(bar / 2) % 4];
        let swing_off = if in_bar % 2 == 1 {
            (step * swing * SR) as usize
        } else {
            0
        };
        let start = (s as f32 * step * SR) as usize + swing_off;
        let len = (step * SR) as usize;

        // Sub / bass bed.
        let play_bass = if menu {
            matches!(in_bar, 0 | 8)
        } else {
            matches!(in_bar, 0 | 3 | 4 | 7 | 8 | 10 | 12 | 14)
        };
        if play_bass {
            let bass_note = if !menu && matches!(in_bar, 3 | 10 | 14) {
                root + if mode == 2 { 1 } else { 12 }
            } else {
                root
            };
            let f = midi_hz(bass_note);
            let cut = if menu { 0.1 } else { 0.18 + drive * 0.04 };
            let gain = if menu { 0.34 } else { 0.48 * drive };
            for i in 0..(len * 9 / 10).min(mix.len().saturating_sub(start)) {
                let t = i as f32 / SR;
                let env = (-(i as f32 / len as f32) * if menu { 1.4 } else { 2.4 }).exp();
                let saw = ((t * f) % 1.0) * 2.0 - 1.0;
                let sq = if (t * f * 0.5) % 1.0 < 0.45 {
                    1.0
                } else {
                    -1.0
                };
                lp += cut * ((saw * 0.7 + sq * 0.3) - lp);
                mix[start + i] += lp * env * gain;
            }
        }

        // Pads / leads.
        if menu {
            if in_bar % 8 == 0 {
                let notes = chord(root);
                let note = notes[bar % 4];
                let f = midi_hz(note);
                let plen = (len as f32 * 4.2) as usize;
                for i in 0..plen.min(mix.len().saturating_sub(start)) {
                    let k = i as f32 / plen as f32;
                    let env = (k * std::f32::consts::PI).sin().max(0.0) * (-k * 0.9).exp();
                    let a = ((i as f32 / SR) * f * TAU).sin();
                    let b = ((i as f32 / SR) * f * 1.01 * TAU).sin() * 0.45;
                    mix[start + i] += (a + b) * env * 0.18;
                }
            }
            // Soft noise bed.
            if in_bar == 0 {
                let nlen = (len * 8).min(mix.len().saturating_sub(start));
                for i in 0..nlen {
                    let k = i as f32 / nlen as f32;
                    let n: f32 = rng.gen_range(-1.0..1.0);
                    hp += 0.04 * (n - hp);
                    mix[start + i] += hp * (1.0 - k) * 0.05;
                }
            }
        } else {
            let stab = match variant {
                1 => in_bar % 2 == 0 || matches!(in_bar, 5 | 13),
                2 => matches!(in_bar, 0 | 4 | 8 | 11 | 14),
                _ => in_bar % 2 == 0 || bar % 2 == 1,
            };
            if stab {
                let notes = chord(root);
                let note = notes[(in_bar / 2 + bar) % 4] + if drive > 1.2 { 12 } else { 0 };
                let f = midi_hz(note);
                let plen = if variant == 2 { len * 2 / 3 } else { len };
                for i in 0..plen.min(mix.len().saturating_sub(start)) {
                    let t = i as f32 / SR;
                    let env = (-(i as f32 / plen as f32) * (3.2 + drive)).exp();
                    let pulse = if (t * f) % 1.0 < (0.18 + drive * 0.04) {
                        1.0
                    } else {
                        -1.0
                    };
                    let saw = ((t * f * 0.5) % 1.0) * 2.0 - 1.0;
                    mix[start + i] += (pulse * 0.7 + saw * 0.3) * env * (0.12 * drive);
                }
            }
            // Arp glitter on odd bars.
            if bar % 2 == 1 && matches!(in_bar, 2 | 6 | 10 | 14) {
                let f = midi_hz(root + 24 + (in_bar as i32 % 3) * 3);
                for i in 0..(len / 2).min(mix.len().saturating_sub(start)) {
                    let k = i as f32 / (len as f32 * 0.5);
                    let wave = ((i as f32 / SR) * f * TAU).sin();
                    mix[start + i] += wave * (-k * 6.0).exp() * 0.08 * drive;
                }
            }
        }

        // Drums.
        let kick_on = if menu {
            in_bar == 0 || in_bar == 8
        } else {
            match variant {
                1 => in_bar % 4 == 0 || in_bar == 6 || in_bar == 14,
                2 => matches!(in_bar, 0 | 6 | 8 | 11),
                _ => in_bar % 4 == 0 || in_bar % 8 == 3 || in_bar == 13,
            }
        };
        if kick_on {
            let klen = ((if menu { 0.22 } else { 0.14 }) * SR) as usize;
            let mut phase = 0.0;
            for i in 0..klen.min(mix.len().saturating_sub(start)) {
                let k = i as f32 / klen as f32;
                phase += (155.0 * (1.0 - k).powi(2) + 32.0) / SR;
                mix[start + i] += (phase * TAU).sin()
                    * (-k * 4.5).exp()
                    * (if menu { 0.55 } else { 0.82 * drive });
            }
        }
        if !menu && (in_bar == 4 || in_bar == 12 || (variant == 3 && in_bar == 10)) {
            let slen = (0.13 * SR) as usize;
            for i in 0..slen.min(mix.len().saturating_sub(start)) {
                let k = i as f32 / slen as f32;
                let n: f32 = rng.gen_range(-1.0..1.0);
                mix[start + i] +=
                    (n * 0.75 + (k * 220.0 * TAU).sin() * 0.3) * (-k * 5.2).exp() * 0.7;
            }
        }
        let hat = if menu {
            in_bar % 4 == 2
        } else {
            in_bar % 2 == 0 || (variant == 3 && in_bar % 2 == 1)
        };
        if hat {
            let hlen = ((if menu { 0.03 } else { 0.035 }) * SR) as usize;
            for i in 0..hlen.min(mix.len().saturating_sub(start)) {
                let k = i as f32 / hlen as f32;
                let n: f32 = rng.gen_range(-1.0..1.0);
                let g = if menu {
                    0.07
                } else if in_bar % 4 == 2 {
                    0.3
                } else {
                    0.16
                };
                mix[start + i] += n * (-k * 7.0).exp() * g;
            }
        }
    }
    mix.truncate(total);
    // Soft limiter + fade edges for seamless loop.
    let fade = (SR * 0.02) as usize;
    for i in 0..fade.min(mix.len()) {
        let k = i as f32 / fade as f32;
        mix[i] *= k;
        let j = mix.len() - 1 - i;
        mix[j] *= k;
    }
    let peak = mix.iter().fold(0.001_f32, |m, v| m.max(v.abs()));
    let target = if menu { 0.7 } else { 0.86 };
    for v in &mut mix {
        *v = (*v / peak * target).clamp(-1.0, 1.0);
    }
    mix
}

fn ensure_music(
    bank: &mut SoundBank,
    sources: &mut Assets<AudioSource>,
    idx: usize,
) -> Option<Handle<AudioSource>> {
    if idx >= bank.music.len() {
        return None;
    }
    if bank.music[idx].is_none() {
        bank.music[idx] = Some(sources.add(AudioSource {
            bytes: to_wav(&make_music(idx)).into(),
        }));
    }
    bank.music[idx].clone()
}

fn build_bank(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut synth = Synth {
        rng: StdRng::seed_from_u64(1337),
    };
    let mut sfx = HashMap::new();
    for kind in ALL_SFX {
        let variants = (0..SFX_VARIANTS)
            .map(|_| {
                let wav = to_wav(&synth.make(kind));
                sources.add(AudioSource { bytes: wav.into() })
            })
            .collect();
        sfx.insert(kind, variants);
    }
    // Only the menu loop is required before the first frame; combat tracks load on demand.
    let mut music = vec![None; MUSIC_TRACKS];
    music[0] = Some(sources.add(AudioSource {
        bytes: to_wav(&make_music(0)).into(),
    }));
    commands.insert_resource(SoundBank { sfx, music });
}

fn start_music(mut commands: Commands, bank: Res<SoundBank>, settings: Res<Settings>) {
    let Some(track) = bank.music[0].clone() else {
        return;
    };
    commands.spawn((
        AudioPlayer::<AudioSource>(track),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(settings.music * 0.55)),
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
        if active >= 24 {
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
                .with_volume(Volume::Linear(volume.clamp(0.0, 1.6)))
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
        sink.set_volume(Volume::Linear(settings.music * 0.55));
    }
}

fn spawn_track(
    commands: &mut Commands,
    bank: &mut SoundBank,
    sources: &mut Assets<AudioSource>,
    settings: &Settings,
    current: &Query<(Entity, &Music)>,
    want: usize,
) {
    let want = want.min(bank.music.len().saturating_sub(1));
    for (entity, music) in current {
        if music.0 == want {
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some(track) = ensure_music(bank, sources, want) else {
        return;
    };
    commands.spawn((
        AudioPlayer::<AudioSource>(track),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(settings.music * 0.55)),
        Music(want),
    ));
}

/// Menu ambience (track 0).
pub fn switch_menu_track(
    commands: &mut Commands,
    bank: &mut SoundBank,
    sources: &mut Assets<AudioSource>,
    settings: &Settings,
    current: &Query<(Entity, &Music)>,
) {
    spawn_track(commands, bank, sources, settings, current, 0);
}

/// Combat track for the current floor (never the menu track).
pub fn switch_track(
    commands: &mut Commands,
    bank: &mut SoundBank,
    sources: &mut Assets<AudioSource>,
    settings: &Settings,
    current: &Query<(Entity, &Music)>,
    floor: u32,
) {
    let combat_count = bank.music.len().saturating_sub(1).max(1);
    let want = 1 + ((floor.saturating_sub(1) as usize) % combat_count);
    spawn_track(commands, bank, sources, settings, current, want);
}

fn resume_menu_music(
    mut commands: Commands,
    mut bank: ResMut<SoundBank>,
    mut sources: ResMut<Assets<AudioSource>>,
    settings: Res<Settings>,
    music: Query<(Entity, &Music)>,
) {
    switch_menu_track(&mut commands, &mut bank, &mut sources, &settings, &music);
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (build_bank, start_music).chain())
            .add_systems(
                OnEnter(AppState::Menu),
                resume_menu_music.run_if(resource_exists::<SoundBank>),
            )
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
