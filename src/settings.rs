//! Player settings (FR-29), stored next to the high score in the OS user-data
//! directory (see `crate::paths`).
//!
//! The file is deliberately simple key=value text so it needs no serialisation
//! dependency yet. Unreadable or missing files fall back to sensible defaults.

use std::fs;

use crate::config;

/// File name of the settings save, inside the user-data directory.
pub const SETTINGS_FILE: &str = "settings.txt";

/// Difficulty setting. It only changes the tuning values listed in
/// [`crate::config`], never the rules themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Difficulty {
    /// Slower enemy bullets, softer bosses.
    Easy,
    /// The reference tuning.
    #[default]
    Normal,
    /// Faster enemy bullets, tougher bosses.
    Hard,
}

impl Difficulty {
    /// Every difficulty, easiest first.
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];

    /// Bahasa Indonesia label for the settings screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "MUDAH",
            Self::Normal => "NORMAL",
            Self::Hard => "SULIT",
        }
    }

    /// Position in [`Self::ALL`], which also indexes the config tables.
    pub fn index(self) -> usize {
        match self {
            Self::Easy => 0,
            Self::Normal => 1,
            Self::Hard => 2,
        }
    }

    /// Difficulty `steps` entries further along the list, wrapping around.
    pub fn step(self, steps: i32) -> Self {
        let length = Self::ALL.len() as i32;
        let index = (self.index() as i32 + steps).rem_euclid(length);
        Self::ALL[index as usize]
    }

    /// Stable key used in the settings file.
    pub fn key(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }

    /// Parses the settings-file key, falling back to Normal.
    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|difficulty| difficulty.key() == key.trim().to_ascii_lowercase())
            .unwrap_or(Self::Normal)
    }

    /// Multiplier on every enemy bullet's speed.
    pub fn bullet_speed_multiplier(self) -> f32 {
        config::DIFFICULTY_BULLET_SPEED[self.index()]
    }

    /// Multiplier on every boss's health.
    pub fn boss_health_multiplier(self) -> f32 {
        config::DIFFICULTY_BOSS_HEALTH[self.index()]
    }
}

/// User-configurable options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Master volume for sound effects, `0.0..=1.0`.
    pub sfx_volume: f32,
    /// Music volume, `0.0..=1.0`. Files saved before Task 5 have no key and
    /// fall back to the default.
    pub music_volume: f32,
    /// Shake the camera on hits and explosions.
    pub screen_shake: bool,
    /// Run the game fullscreen.
    pub fullscreen: bool,
    /// Chosen difficulty; files saved before it existed load as Normal.
    pub difficulty: Difficulty,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sfx_volume: 0.8,
            music_volume: 0.6,
            screen_shake: true,
            fullscreen: false,
            difficulty: Difficulty::Normal,
        }
    }
}

impl Settings {
    /// Raises or lowers the volume in 10% steps.
    pub fn adjust_volume(&mut self, step: f32) {
        self.sfx_volume = (self.sfx_volume + step).clamp(0.0, 1.0);
    }

    /// Raises or lowers the music volume in 10% steps.
    pub fn adjust_music_volume(&mut self, step: f32) {
        self.music_volume = (self.music_volume + step).clamp(0.0, 1.0);
    }

    /// Moves the difficulty one step up or down.
    pub fn adjust_difficulty(&mut self, step: i32) {
        self.difficulty = self.difficulty.step(step);
    }
}

/// Loads the saved settings, falling back to defaults when absent or broken.
pub fn load_settings() -> Settings {
    let path = crate::paths::data_file(SETTINGS_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => parse_settings(&text),
        Err(error) => {
            log::info!("no settings at {}: {error}", path.display());
            Settings::default()
        }
    }
}

/// Writes the current settings. Failures are logged, never fatal.
pub fn save_settings(settings: &Settings) {
    let body = format!(
        "volume={:.2}\nmusic={:.2}\nshake={}\nfullscreen={}\ndifficulty={}\n",
        settings.sfx_volume,
        settings.music_volume,
        u8::from(settings.screen_shake),
        u8::from(settings.fullscreen),
        settings.difficulty.key()
    );
    let path = crate::paths::data_file(SETTINGS_FILE);
    if let Err(error) = fs::write(&path, body) {
        log::warn!("could not write settings to {}: {error}", path.display());
    }
}

/// Parses the settings file, tolerating missing keys and malformed values.
fn parse_settings(text: &str) -> Settings {
    let mut settings = Settings::default();

    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "volume" => {
                if let Ok(volume) = value.parse::<f32>() {
                    settings.sfx_volume = volume.clamp(0.0, 1.0);
                }
            }
            "music" => {
                if let Ok(volume) = value.parse::<f32>() {
                    settings.music_volume = volume.clamp(0.0, 1.0);
                }
            }
            "difficulty" => settings.difficulty = Difficulty::from_key(value),
            "shake" => settings.screen_shake = value != "0",
            "fullscreen" => settings.fullscreen = value == "1",
            _ => {}
        }
    }

    settings
}

#[cfg(test)]
mod tests {
    use super::{Difficulty, Settings, parse_settings};

    #[test]
    fn missing_settings_are_the_defaults() {
        assert_eq!(parse_settings(""), Settings::default());
    }

    #[test]
    fn values_are_read_and_clamped() {
        let settings = parse_settings("volume=1.7\nshake=0\nfullscreen=1\n");
        assert_eq!(settings.sfx_volume, 1.0);
        assert!(!settings.screen_shake);
        assert!(settings.fullscreen);
    }

    #[test]
    fn files_saved_before_music_volume_use_the_default() {
        let settings = parse_settings("volume=0.35\nshake=1\nfullscreen=0\n");

        assert_eq!(settings.sfx_volume, 0.35);
        assert_eq!(
            settings.music_volume,
            Settings::default().music_volume,
            "a missing music key keeps the default"
        );
        assert_eq!(Settings::default().music_volume, 0.6);
    }

    #[test]
    fn files_saved_before_difficulty_use_normal() {
        let settings = parse_settings("volume=0.5\nmusic=0.5\nshake=1\nfullscreen=0\n");

        assert_eq!(settings.difficulty, Difficulty::Normal);
    }

    #[test]
    fn the_difficulty_key_round_trips() {
        for difficulty in Difficulty::ALL {
            let text = format!("difficulty={}\n", difficulty.key());
            assert_eq!(parse_settings(&text).difficulty, difficulty);
        }

        assert_eq!(
            parse_settings("difficulty=nonsense\n").difficulty,
            Difficulty::Normal,
            "a broken value falls back to Normal"
        );
    }

    #[test]
    fn difficulty_multipliers_are_ordered_and_normal_is_neutral() {
        assert_eq!(Difficulty::Normal.bullet_speed_multiplier(), 1.0);
        assert_eq!(Difficulty::Normal.boss_health_multiplier(), 1.0);
        assert!(
            Difficulty::Easy.bullet_speed_multiplier()
                < Difficulty::Normal.bullet_speed_multiplier()
        );
        assert!(
            Difficulty::Hard.bullet_speed_multiplier()
                > Difficulty::Normal.bullet_speed_multiplier()
        );
        assert_eq!(
            Difficulty::Easy.boss_health_multiplier(),
            0.8,
            "easy bosses are softer"
        );
        assert_eq!(Difficulty::Hard.boss_health_multiplier(), 1.3);
    }

    #[test]
    fn difficulty_steps_wrap_around_the_list() {
        assert_eq!(Difficulty::Easy.step(-1), Difficulty::Hard);
        assert_eq!(Difficulty::Hard.step(1), Difficulty::Easy);
        assert_eq!(Difficulty::Normal.step(0), Difficulty::Normal);
    }

    #[test]
    fn junk_lines_are_ignored() {
        let settings = parse_settings("nonsense\nvolume=not a number\nshake=1\n");
        assert_eq!(settings.sfx_volume, Settings::default().sfx_volume);
        assert!(settings.screen_shake);
    }
}
