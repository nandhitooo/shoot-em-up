//! Sound effects (FR-32).
//!
//! The project has no audio assets yet, so the effects are synthesised into
//! WAV buffers at start-up and loaded with macroquad's audio backend. Replacing
//! them with real files later only touches this module.
//!
//! Everything degrades quietly: if a sound cannot be loaded (no audio device,
//! for example) the game keeps running silently.

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};

/// The effects the game can play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// The ship's weapon.
    Shoot,
    /// An enemy or the boss being destroyed.
    Explosion,
    /// A boss volley.
    BossVolley,
    /// A collected item.
    Pickup,
    /// The ship absorbing a hit.
    Damage,
    /// The ship being destroyed and respawning.
    LifeLost,
    /// The last life running out.
    GameOver,
    /// A bomb clearing the screen.
    Bomb,
    /// A boss flying in.
    BossWarning,
    /// A boss entering its next attack phase.
    PhaseChange,
    /// A sector cleared.
    LevelClear,
}

/// Which generated music track should be playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicTrack {
    /// Ambient loop for sector `n`, indexed from zero.
    Sector(usize),
    /// The shared boss fight theme.
    Boss,
}

impl MusicTrack {
    /// Track for a sector index, clamped to the shipped sectors.
    pub fn for_sector(index: usize) -> Self {
        Self::Sector(index.min(MUSIC_SECTORS - 1))
    }
}

/// Number of generated sector loops.
pub const MUSIC_SECTORS: usize = 6;
/// Mixing level of the music, relative to the player's music volume.
const MUSIC_LEVEL: f32 = 0.30;

/// Sample rate of every generated effect.
const SAMPLE_RATE: u32 = 22_050;

/// Gain for a music track at the player's `music_volume`, clamped to the range.
fn music_gain(master: f32) -> f32 {
    MUSIC_LEVEL * master.clamp(0.0, 1.0)
}

/// Loaded sound effects. Missing entries simply stay silent.
pub struct Audio {
    shoot: Option<Sound>,
    explosion: Option<Sound>,
    boss_volley: Option<Sound>,
    pickup: Option<Sound>,
    damage: Option<Sound>,
    life_lost: Option<Sound>,
    game_over: Option<Sound>,
    bomb: Option<Sound>,
    boss_warning: Option<Sound>,
    phase_change: Option<Sound>,
    level_clear: Option<Sound>,
    /// One ambient loop per sector.
    sector_music: [Option<Sound>; MUSIC_SECTORS],
    /// Shared boss theme.
    boss_music: Option<Sound>,
    /// Track currently looping, so a cue does not restart it.
    current: Option<MusicTrack>,
}

impl Audio {
    /// Synthesises and loads every effect. Must run after the window exists.
    pub async fn load() -> Self {
        let mut sector_music: [Option<Sound>; MUSIC_SECTORS] = Default::default();
        for (index, slot) in sector_music.iter_mut().enumerate() {
            *slot = load(&wav(&sector_loop(index))).await;
        }

        Self {
            shoot: load(&wav(&sweep(900.0, 500.0, 0.05, 0.25))).await,
            explosion: load(&wav(&noise_burst(0.18, 0.5))).await,
            boss_volley: load(&wav(&sweep(240.0, 120.0, 0.12, 0.35))).await,
            pickup: load(&wav(&pickup_chime())).await,
            damage: load(&wav(&sweep(340.0, 150.0, 0.09, 0.3))).await,
            life_lost: load(&wav(&sweep(480.0, 70.0, 0.4, 0.4))).await,
            game_over: load(&wav(&game_over_theme())).await,
            bomb: load(&wav(&bomb_blast())).await,
            boss_warning: load(&wav(&warning_theme())).await,
            phase_change: load(&wav(&sweep(300.0, 760.0, 0.22, 0.4))).await,
            level_clear: load(&wav(&level_clear_theme())).await,
            sector_music,
            boss_music: load(&wav(&boss_loop())).await,
            current: None,
        }
    }

    /// Switches to `track`, looping. Repeats of the same track are ignored so
    /// the loop keeps its place.
    pub fn play_music(&mut self, track: MusicTrack, master: f32) {
        let volume = music_gain(master);
        if self.current == Some(track)
            && let Some(sound) = self.sound(track)
        {
            set_sound_volume(sound, volume);
            return;
        }

        if let Some(previous) = self.current.take()
            && let Some(sound) = self.sound(previous)
        {
            stop_sound(sound);
        }

        if let Some(sound) = self.sound(track) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume,
                },
            );
            self.current = Some(track);
        }
    }

    /// Keeps the playing music in step with the volume setting.
    pub fn set_music_volume(&mut self, master: f32) {
        let volume = music_gain(master);
        if let Some(track) = self.current
            && let Some(sound) = self.sound(track)
        {
            set_sound_volume(sound, volume);
        }
    }

    /// The loaded buffer for `track`, if it generated successfully.
    fn sound(&self, track: MusicTrack) -> Option<&Sound> {
        match track {
            MusicTrack::Sector(index) => self.sector_music.get(index)?.as_ref(),
            MusicTrack::Boss => self.boss_music.as_ref(),
        }
    }

    /// Plays one effect, if it loaded successfully. `master` is the player's
    /// volume setting from `0.0` to `1.0`.
    pub fn play(&self, sfx: Sfx, master: f32) {
        let (sound, volume) = match sfx {
            Sfx::Shoot => (&self.shoot, 0.35),
            Sfx::Explosion => (&self.explosion, 0.5),
            Sfx::BossVolley => (&self.boss_volley, 0.45),
            Sfx::Pickup => (&self.pickup, 0.4),
            Sfx::Damage => (&self.damage, 0.4),
            Sfx::LifeLost => (&self.life_lost, 0.5),
            Sfx::GameOver => (&self.game_over, 0.45),
            Sfx::Bomb => (&self.bomb, 0.7),
            Sfx::BossWarning => (&self.boss_warning, 0.55),
            Sfx::PhaseChange => (&self.phase_change, 0.5),
            Sfx::LevelClear => (&self.level_clear, 0.55),
        };

        if let Some(sound) = sound {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: volume * master.clamp(0.0, 1.0),
                },
            );
        }
    }
}

/// Decodes a WAV buffer into a playable sound, logging and swallowing failures.
async fn load(bytes: &[u8]) -> Option<Sound> {
    match load_sound_from_bytes(bytes).await {
        Ok(sound) => Some(sound),
        Err(error) => {
            log::warn!("sound effect disabled: {error:?}");
            None
        }
    }
}

/// Two rising notes, for picking something up.
fn pickup_chime() -> Vec<f32> {
    let mut samples = sweep(660.0, 880.0, 0.06, 0.25);
    samples.extend(sweep(880.0, 1200.0, 0.07, 0.25));
    samples
}

/// Three descending notes, for the end of a run.
fn game_over_theme() -> Vec<f32> {
    let mut samples = sweep(392.0, 392.0, 0.18, 0.28);
    samples.extend(sweep(330.0, 330.0, 0.18, 0.28));
    samples.extend(sweep(262.0, 175.0, 0.5, 0.28));
    samples
}

/// Deep burst mixed with noise, for the screen-clearing bomb.
fn bomb_blast() -> Vec<f32> {
    let mut samples = noise_burst(0.45, 0.75);
    let low = sweep(170.0, 38.0, 0.45, 0.65);
    for (sample, thump) in samples.iter_mut().zip(low) {
        *sample = (*sample + thump).clamp(-1.0, 1.0);
    }
    samples
}

/// Two low warning tones before a boss appears.
fn warning_theme() -> Vec<f32> {
    let mut samples = sweep(180.0, 180.0, 0.22, 0.35);
    samples.extend(sweep(120.0, 120.0, 0.22, 0.42));
    samples.extend(sweep(90.0, 70.0, 0.35, 0.45));
    samples
}

/// Rising fanfare when a sector is cleared.
fn level_clear_theme() -> Vec<f32> {
    let mut samples = sweep(392.0, 392.0, 0.16, 0.3);
    samples.extend(sweep(523.0, 523.0, 0.16, 0.3));
    samples.extend(sweep(659.0, 784.0, 0.4, 0.36));
    samples
}

/// Root note of each sector loop: a different key per sector.
const SECTOR_ROOTS: [f32; MUSIC_SECTORS] = [110.0, 130.81, 146.83, 164.81, 196.0, 98.0];
/// Tempo of each sector loop, in beats per minute: rising sector to sector.
const SECTOR_BPM: [f32; MUSIC_SECTORS] = [84.0, 92.0, 100.0, 112.0, 120.0, 128.0];

/// Ambient loop for sector `index`: a bass pulse, a held pad and a short
/// arpeggio in that sector's key and tempo.
fn sector_loop(index: usize) -> Vec<f32> {
    let slot = index.min(MUSIC_SECTORS - 1);
    music_loop(SECTOR_ROOTS[slot], SECTOR_BPM[slot], slot)
}

/// The boss theme: lower, faster and more insistent than any sector loop.
fn boss_loop() -> Vec<f32> {
    music_loop(82.41, 150.0, MUSIC_SECTORS)
}

/// Eight-beat loop in the key of `root`. Both ends fade over 25 ms, so the wrap
/// point is inaudible and the start and end amplitudes match.
fn music_loop(root: f32, bpm: f32, flavour: usize) -> Vec<f32> {
    const FADE: f32 = 0.025;
    let tau = std::f32::consts::TAU;
    let beat = 60.0 / bpm;
    let duration = beat * 8.0;
    let count = sample_count(duration);
    let arp: [f32; 4] = match flavour % 3 {
        0 => [1.0, 1.5, 2.0, 1.5],
        1 => [1.0, 1.25, 1.5, 2.0],
        _ => [2.0, 1.5, 1.25, 1.0],
    };

    (0..count)
        .map(|index| {
            let t = index as f32 / SAMPLE_RATE as f32;
            let since_beat = (t % beat) / beat;
            let env = (1.0 - since_beat).powi(2);

            let bass = (t * tau * root * 0.5).sin() * 0.10 * env;
            let pad = (t * tau * root).sin() * 0.045
                + (t * tau * root * 1.5).sin() * 0.030
                + (t * tau * root * 2.0).sin() * 0.020;
            let note = arp[((t / beat) as usize) % arp.len()];
            let arp_wave = (t * tau * root * 2.0 * note).sin() * 0.035 * env;

            let edge = (t / FADE).min((duration - t) / FADE).clamp(0.0, 1.0);
            (bass + pad + arp_wave) * edge
        })
        .collect()
}

/// Square-wave sweep from `start_hz` to `end_hz` with a linear decay.
fn sweep(start_hz: f32, end_hz: f32, duration: f32, amplitude: f32) -> Vec<f32> {
    let count = sample_count(duration);
    let mut phase: f32 = 0.0;

    (0..count)
        .map(|index| {
            let progress = index as f32 / count.max(1) as f32;
            let frequency = start_hz + (end_hz - start_hz) * progress;
            phase += frequency / SAMPLE_RATE as f32;

            let wave = if phase.fract() < 0.5 { 1.0 } else { -1.0 };
            wave * (1.0 - progress) * amplitude
        })
        .collect()
}

/// Deterministic white noise burst with a cubic decay, for explosions.
fn noise_burst(duration: f32, amplitude: f32) -> Vec<f32> {
    let count = sample_count(duration);
    let mut state: u32 = 0x1234_5678;

    (0..count)
        .map(|index| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (state >> 16) as f32 / 32_768.0 - 1.0;
            let progress = index as f32 / count.max(1) as f32;

            noise * (1.0 - progress).powi(3) * amplitude
        })
        .collect()
}

/// Number of samples for `duration` seconds.
fn sample_count(duration: f32) -> usize {
    (SAMPLE_RATE as f32 * duration).max(1.0) as usize
}

/// Wraps mono samples in `-1.0..=1.0` into a 16-bit PCM WAV buffer.
fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());

    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes
}

#[cfg(test)]
mod tests {
    use super::{
        MUSIC_LEVEL, MUSIC_SECTORS, SAMPLE_RATE, SECTOR_BPM, SECTOR_ROOTS, boss_loop,
        game_over_theme, music_gain, sample_count, sector_loop, sweep, wav,
    };

    #[test]
    fn wav_header_describes_the_samples() {
        let samples = vec![0.0_f32; 100];
        let bytes = wav(&samples);

        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(bytes.len(), 44 + samples.len() * 2);

        let data_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap_or([0; 4]));
        assert_eq!(data_len as usize, samples.len() * 2);
    }

    #[test]
    fn sweeps_have_the_expected_length() {
        let samples = sweep(900.0, 500.0, 0.05, 0.25);
        assert_eq!(samples.len(), sample_count(0.05));
        assert_eq!(samples.len(), (SAMPLE_RATE as f32 * 0.05) as usize);
    }

    #[test]
    fn game_over_theme_chains_its_notes() {
        let samples = game_over_theme();
        let expected = sample_count(0.18) * 2 + sample_count(0.5);
        assert_eq!(samples.len(), expected);
    }

    /// A loop must be audible, in range, and end where it starts.
    fn assert_loop(samples: &[f32], label: &str) {
        assert!(!samples.is_empty(), "{label} is empty");

        let first = samples[0].abs();
        let last = samples[samples.len() - 1].abs();
        assert!(first < 1e-3, "{label} starts at {first}");
        assert!(last < 1e-3, "{label} ends at {last}");
        assert!(
            (first - last).abs() < 1e-4,
            "{label} start and end amplitudes differ: {first} vs {last}"
        );

        let energy = samples.iter().map(|sample| sample.abs()).sum::<f32>() / samples.len() as f32;
        assert!(energy > 0.004, "{label} is effectively silent ({energy})");

        for sample in samples {
            assert!(
                (-1.0..=1.0).contains(sample),
                "{label} sample out of range: {sample}"
            );
        }
    }

    #[test]
    fn every_music_track_is_non_empty_and_loops_cleanly() {
        for index in 0..MUSIC_SECTORS {
            assert_loop(&sector_loop(index), &format!("sector {index}"));
        }
        assert_loop(&boss_loop(), "boss theme");
    }

    #[test]
    fn music_volume_scales_the_track_and_clamps() {
        assert_eq!(music_gain(0.0), 0.0, "zero volume is silent");
        assert_eq!(music_gain(1.0), MUSIC_LEVEL);
        assert_eq!(music_gain(4.0), MUSIC_LEVEL, "values above one are clamped");
        assert_eq!(music_gain(-1.0), 0.0, "negative volume is clamped");
        assert!(music_gain(0.5) < music_gain(1.0));
    }

    #[test]
    fn each_sector_uses_its_own_key_and_growing_tempo() {
        for (index, root) in SECTOR_ROOTS.iter().enumerate() {
            assert!(
                !SECTOR_ROOTS
                    .iter()
                    .skip(index + 1)
                    .any(|other| other == root),
                "two sectors share the root {root}"
            );
        }
        for pair in SECTOR_BPM.windows(2) {
            assert!(pair[1] > pair[0], "sector tempo should rise");
        }
    }

    #[test]
    fn generated_samples_stay_inside_the_valid_range() {
        for sample in sweep(240.0, 120.0, 0.2, 1.0) {
            assert!(
                (-1.0..=1.0).contains(&sample),
                "sample out of range: {sample}"
            );
        }
    }
}
