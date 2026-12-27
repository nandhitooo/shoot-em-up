//! High score and campaign progress persistence (FR-24).
//!
//! Two plain-text files in the OS user-data directory (see `crate::paths`), both
//! written with std only: `highscore.txt` (one integer, unchanged since M1) and
//! `progress.txt`
//! (key=value lines for unlocked sectors, unlocked ships and best score per
//! sector). Missing or broken files simply fall back to a fresh campaign, so a
//! half-written save can never stop the game from starting.

use std::fs;

use crate::config;

/// File name of the high score save, inside the user-data directory.
pub const SAVE_FILE: &str = "highscore.txt";

/// File name of the campaign progress save.
pub const PROGRESS_FILE: &str = "progress.txt";

/// Reads the stored high score. Returns 0 when there is no usable save file.
pub fn load_high_score() -> u32 {
    let path = crate::paths::data_file(SAVE_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => parse_high_score(&text),
        Err(error) => {
            log::info!("no high score at {}: {error}", path.display());
            0
        }
    }
}

/// Writes `score` as the new high score. Failures are logged, never fatal.
pub fn save_high_score(score: u32) {
    let path = crate::paths::data_file(SAVE_FILE);
    if let Err(error) = fs::write(&path, format!("{score}\n")) {
        log::warn!("could not write high score to {}: {error}", path.display());
    }
}

/// Parses a save file body, tolerating whitespace and junk.
fn parse_high_score(text: &str) -> u32 {
    text.trim().parse().unwrap_or(0)
}

/// Campaign progress: what the player has unlocked and their best run per
/// sector. Sector 1 and the Platypus are always available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// One flag per sector, index 0 = sector 1.
    pub unlocked_sectors: [bool; config::SECTOR_COUNT],
    /// One flag per hull, in `ShipId` order: Platypus, Kilat, Benteng.
    pub unlocked_ships: [bool; 3],
    /// Best score reached in each sector, index 0 = sector 1.
    pub best_scores: [u32; config::SECTOR_COUNT],
}

impl Default for Progress {
    fn default() -> Self {
        let mut unlocked_sectors = [false; config::SECTOR_COUNT];
        unlocked_sectors[0] = true;
        Self {
            unlocked_sectors,
            unlocked_ships: [true, false, false],
            best_scores: [0; config::SECTOR_COUNT],
        }
    }
}

impl Progress {
    /// Loads the campaign, falling back to a fresh one when absent or broken.
    pub fn load() -> Self {
        let path = crate::paths::data_file(PROGRESS_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => parse_progress(&text),
            Err(error) => {
                log::info!("no campaign at {}: {error}", path.display());
                Self::default()
            }
        }
    }

    /// Writes the campaign. Failures are logged, never fatal.
    pub fn save(&self) {
        let path = crate::paths::data_file(PROGRESS_FILE);
        if let Err(error) = fs::write(&path, self.encode()) {
            log::warn!("could not write progress to {}: {error}", path.display());
        }
    }

    /// True when the sector may be picked on the sector-select screen.
    pub fn sector_unlocked(&self, index: usize) -> bool {
        self.unlocked_sectors.get(index).copied().unwrap_or(false)
    }

    /// True when the hull may be picked on the ship-select screen.
    ///
    /// Read through `get` so a future hull added without a save slot cannot
    /// panic here; a missing slot simply counts as locked.
    pub fn ship_unlocked(&self, ship: crate::entities::player::ShipId) -> bool {
        self.unlocked_ships
            .get(ship as usize)
            .copied()
            .unwrap_or(false)
    }

    /// Highest unlocked sector index, so "Mulai" can resume the campaign.
    pub fn highest_unlocked_sector(&self) -> usize {
        self.unlocked_sectors
            .iter()
            .rposition(|unlocked| *unlocked)
            .unwrap_or(0)
    }

    /// Records a cleared sector: best score, the next sector, and any hull
    /// unlocked by this clear. Returns true when something changed, so the
    /// caller only writes the file when needed.
    pub fn record_clear(&mut self, sector: usize, score: u32) -> bool {
        if sector >= config::SECTOR_COUNT {
            return false;
        }

        let mut changed = false;
        if score > self.best_scores[sector] {
            self.best_scores[sector] = score;
            changed = true;
        }

        if sector + 1 < config::SECTOR_COUNT && !self.unlocked_sectors[sector + 1] {
            self.unlocked_sectors[sector + 1] = true;
            changed = true;
        }

        if sector >= config::KILAT_UNLOCK_SECTOR && !self.unlocked_ships[1] {
            self.unlocked_ships[1] = true;
            changed = true;
        }
        if sector >= config::BENTENG_UNLOCK_SECTOR && !self.unlocked_ships[2] {
            self.unlocked_ships[2] = true;
            changed = true;
        }

        changed
    }

    /// Records a run score for `sector` without unlocking anything. Returns
    /// true when the stored best improved.
    pub fn record_score(&mut self, sector: usize, score: u32) -> bool {
        if sector >= config::SECTOR_COUNT || score <= self.best_scores[sector] {
            return false;
        }
        self.best_scores[sector] = score;
        true
    }

    /// Clears the campaign back to its initial state.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Serialises to the key=value body.
    fn encode(&self) -> String {
        let mut body = String::new();
        body.push_str("unlocked=");
        for unlocked in self.unlocked_sectors {
            body.push(if unlocked { '1' } else { '0' });
        }
        body.push('\n');
        body.push_str("ships=");
        for unlocked in self.unlocked_ships {
            body.push(if unlocked { '1' } else { '0' });
        }
        body.push('\n');
        for (index, best) in self.best_scores.iter().enumerate() {
            body.push_str(&format!("best{}={}\n", index + 1, best));
        }
        body
    }
}

/// Parses the progress body, tolerating missing keys, junk and short bitmaps.
fn parse_progress(text: &str) -> Progress {
    let mut progress = Progress::default();

    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "unlocked" => read_flags(value, &mut progress.unlocked_sectors),
            "ships" => read_flags(value, &mut progress.unlocked_ships),
            other => {
                if let Some(number) = other.strip_prefix("best")
                    && let Ok(index) = number.parse::<usize>()
                    && (1..=config::SECTOR_COUNT).contains(&index)
                    && let Ok(score) = value.parse::<u32>()
                {
                    progress.best_scores[index - 1] = score;
                }
            }
        }
    }

    progress
}

/// Reads a `1010` style bitmap into `flags`, leaving missing entries alone.
fn read_flags<const N: usize>(value: &str, flags: &mut [bool; N]) {
    for (slot, character) in flags.iter_mut().zip(value.chars()) {
        match character {
            '1' => *slot = true,
            '0' => *slot = false,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Progress, parse_high_score, parse_progress};
    use crate::entities::player::ShipId;

    #[test]
    fn parses_a_stored_score() {
        assert_eq!(parse_high_score("1234\n"), 1234);
        assert_eq!(parse_high_score(" 42 "), 42);
    }

    #[test]
    fn missing_or_broken_saves_count_as_zero() {
        assert_eq!(parse_high_score(""), 0);
        assert_eq!(parse_high_score("not a score"), 0);
        assert_eq!(parse_high_score("-5"), 0);
    }

    #[test]
    fn a_fresh_campaign_unlocks_only_the_first_sector_and_hull() {
        let progress = Progress::default();

        assert!(progress.sector_unlocked(0));
        assert!(!progress.sector_unlocked(1));
        assert!(progress.ship_unlocked(ShipId::Platypus));
        assert!(!progress.ship_unlocked(ShipId::Kilat));
        assert!(!progress.ship_unlocked(ShipId::Benteng));
    }

    #[test]
    fn progress_survives_a_save_and_load_round_trip() {
        let mut progress = Progress::default();
        progress.record_clear(0, 4321);
        progress.record_clear(1, 9876);

        let parsed = parse_progress(&progress.encode());

        assert_eq!(parsed, progress);
        assert_eq!(parsed.best_scores[0], 4321);
        assert_eq!(parsed.best_scores[1], 9876);
    }

    #[test]
    fn a_broken_progress_file_falls_back_to_a_fresh_campaign() {
        let parsed = parse_progress("unlocked=zzz\nships=\nbest1=abc\nbest9=50\nnonsense\n");

        assert_eq!(parsed, Progress::default());
    }

    #[test]
    fn a_short_or_missing_bitmap_keeps_the_defaults() {
        let parsed = parse_progress("unlocked=1\nbest2=300\n");

        assert!(parsed.sector_unlocked(0));
        assert!(!parsed.sector_unlocked(1));
        assert_eq!(parsed.best_scores[1], 300);
    }

    #[test]
    fn clearing_a_sector_unlocks_the_next_one() {
        let mut progress = Progress::default();
        assert_eq!(progress.highest_unlocked_sector(), 0);

        progress.record_clear(0, 500);
        assert!(progress.sector_unlocked(1));
        assert_eq!(progress.highest_unlocked_sector(), 1);
    }

    #[test]
    fn clearing_sector_two_unlocks_the_kilat() {
        let mut progress = Progress::default();
        assert!(!progress.ship_unlocked(ShipId::Kilat));

        progress.record_clear(1, 500);

        assert!(progress.ship_unlocked(ShipId::Kilat));
        assert!(!progress.ship_unlocked(ShipId::Benteng));
    }

    #[test]
    fn clearing_sector_four_unlocks_the_benteng() {
        let mut progress = Progress::default();

        progress.record_clear(3, 500);

        assert!(progress.ship_unlocked(ShipId::Kilat));
        assert!(progress.ship_unlocked(ShipId::Benteng));
    }

    #[test]
    fn the_best_score_per_sector_only_rises() {
        let mut progress = Progress::default();

        assert!(progress.record_clear(0, 900));
        assert!(
            !progress.record_clear(0, 400),
            "a worse run changes nothing"
        );
        assert!(progress.record_clear(0, 1200));

        assert_eq!(progress.best_scores[0], 1200);
    }

    #[test]
    fn clearing_the_last_sector_does_not_unlock_a_seventh() {
        let mut progress = Progress::default();
        // The last sector can only be played once it has been reached.
        progress.unlocked_sectors[5] = true;

        progress.record_clear(5, 100);

        assert_eq!(progress.unlocked_sectors.len(), 6);
        assert!(
            progress.sector_unlocked(5),
            "the last sector stays open after its clear"
        );
    }

    #[test]
    fn reset_returns_to_a_fresh_campaign() {
        let mut progress = Progress::default();
        progress.record_clear(3, 500);

        progress.reset();

        assert_eq!(progress, Progress::default());
    }

    #[test]
    fn a_sector_out_of_range_cannot_be_recorded() {
        let mut progress = Progress::default();

        assert!(!progress.record_clear(9, 100));
        assert_eq!(progress, Progress::default());
    }
}
