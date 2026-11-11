//! Procedurally synthesised sound effects and music, played through Bevy audio.

mod synth;

use std::collections::HashMap;

use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use bevy::prelude::*;
use rand::Rng;

use crate::core::{AppState, GameCamera, PlaySfx, Settings};
use synth::{make_music, to_wav, Synth};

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
    let mut synth = Synth::new(1337);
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
