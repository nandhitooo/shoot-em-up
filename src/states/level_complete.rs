//! Level-complete screen: the sector just cleared, its stats, an animated
//! score tally and a rank from S to C.

use macroquad::prelude::*;

use crate::input::{Action, Input};
use crate::render3d;
use crate::states::State;
use crate::ui;

/// Summary of one cleared sector, handed over by the playing state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelResult {
    /// Zero-based sector index.
    pub sector: usize,
    /// Sector name, as shown on the HUD.
    pub name: &'static str,
    /// Points earned inside this sector.
    pub score: u32,
    /// Enemies destroyed in this sector.
    pub kills: u32,
    /// Damage the ship took in this sector.
    pub damage: u32,
    /// Seconds spent in this sector.
    pub time: f32,
    /// True when this was the last sector of the campaign.
    pub last: bool,
}

/// Campaign rank for a cleared sector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank {
    /// Outstanding.
    S,
    /// Good.
    A,
    /// Fair.
    B,
    /// Just made it.
    C,
}

impl Rank {
    /// Letter shown on the screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        }
    }

    /// Badge colour.
    pub fn color(self) -> Color {
        match self {
            Self::S => Color::new(1.0, 0.84, 0.22, 1.0),
            Self::A => ui::GOOD,
            Self::B => ui::TEXT,
            Self::C => ui::DANGER,
        }
    }

    /// One step worse, floor at C. Used for the damage penalty.
    fn worse(self) -> Self {
        match self {
            Self::S => Self::A,
            Self::A => Self::B,
            _ => Self::C,
        }
    }
}

/// Target score for an S rank in `sector`; ranks scale down from it.
pub fn par_score(sector: usize) -> u32 {
    3_000 + sector as u32 * 1_200
}

/// Rank for a run: score against par, then one step down for heavy damage.
pub fn rank_for(score: u32, damage: u32, sector: usize) -> Rank {
    let par = par_score(sector);
    let base = if score >= par * 5 / 4 {
        Rank::S
    } else if score >= par {
        Rank::A
    } else if score >= par * 7 / 10 {
        Rank::B
    } else {
        Rank::C
    };

    if damage >= 60 { base.worse() } else { base }
}

/// Results screen for the sector just cleared.
pub struct LevelComplete {
    result: LevelResult,
    rank: Rank,
    /// Options: continue, main menu.
    selected: usize,
    /// Seconds on screen; drives the fade and the tally.
    age: f32,
    /// Score counted up so far.
    tally: f32,
}

const OPTIONS: [&str; 2] = ["LANJUT", "MENU UTAMA"];

impl LevelComplete {
    /// Builds the screen for `result`.
    pub fn new(result: LevelResult) -> Self {
        let rank = rank_for(result.score, result.damage, result.sector);
        Self {
            result,
            rank,
            selected: 0,
            age: 0.0,
            tally: 0.0,
        }
    }

    /// Advances the tally and handles navigation.
    pub fn update(&mut self, dt: f32, input: &Input) -> Option<State> {
        self.age += dt;
        self.tally = (self.tally + self.result.score as f32 * dt / 1.1)
            .min(self.result.score as f32);

        if input.just_pressed(Action::Pause) {
            return Some(State::MainMenu);
        }

        if input.just_pressed(Action::MoveUp) {
            self.selected = (self.selected + OPTIONS.len() - 1) % OPTIONS.len();
        }
        if input.just_pressed(Action::MoveDown) {
            self.selected = (self.selected + 1) % OPTIONS.len();
        }

        let mouse = input.mouse_position();
        if input.mouse_moved() {
            for index in 0..OPTIONS.len() {
                if option_rect(index).contains(mouse) {
                    self.selected = index;
                }
            }
        }

        let clicked = if input.left_pressed() {
            (0..OPTIONS.len()).find(|index| option_rect(*index).contains(mouse))
        } else {
            None
        };
        if let Some(index) = clicked {
            self.selected = index;
        }
        if !input.confirm_pressed() && clicked.is_none() {
            return None;
        }

        match self.selected {
            0 if self.result.last => Some(State::Ending),
            0 => Some(State::Playing),
            _ => Some(State::MainMenu),
        }
    }

    /// Draws the summary card.
    pub fn draw(&self) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();

        let fade = ui::fade_in(self.age);
        ui::title("SEKTOR SELESAI", 112.0, time);

        let panel = Rect::new(240.0, 168.0, 800.0, 336.0);
        ui::panel(panel, fade);

        ui::centered(
            &format!("{} - {}", self.result.sector + 1, self.result.name),
            212.0,
            ui::HEADING_SIZE,
            ui::ACCENT,
        );

        let rows = [
            ("Skor Sektor", format!("{}", self.tally as u32)),
            ("Musuh Hancur", format!("{}", self.result.kills)),
            ("Kerusakan", format!("{}", self.result.damage)),
            ("Waktu", format_time(self.result.time)),
        ];
        for (index, (label, value)) in rows.iter().enumerate() {
            let y = 268.0 + index as f32 * 40.0;
            draw_text(label, panel.x + 60.0, y, ui::BODY_SIZE, ui::MUTED);
            let width = ui::text_width(value, ui::BODY_SIZE);
            draw_text(
                value,
                panel.x + panel.w - 60.0 - width,
                y,
                ui::BODY_SIZE,
                ui::TEXT,
            );
        }

        // Rank badge.
        let badge = Rect::new(panel.x + panel.w - 190.0, panel.y + 150.0, 130.0, 130.0);
        ui::panel(badge, fade);
        ui::text_center(
            self.rank.label(),
            badge.x + badge.w * 0.5,
            badge.y + 96.0,
            96.0,
            self.rank.color(),
        );
        ui::text_center(
            "PERINGKAT",
            badge.x + badge.w * 0.5,
            badge.y + 120.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );

        for index in 0..OPTIONS.len() {
            let selected = index == self.selected;
            ui::menu_row(option_rect(index), OPTIONS[index], selected, true, time);
        }

        ui::footer("W/S: pilih  |  Enter: konfirmasi  |  Esc: menu utama");
    }
}

/// Formats seconds as `m:ss`.
pub fn format_time(seconds: f32) -> String {
    let total = seconds.max(0.0) as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

/// Clickable area of one option row.
fn option_rect(index: usize) -> Rect {
    Rect::new(
        440.0,
        536.0 + index as f32 * 58.0,
        400.0,
        46.0,
    )
}

#[cfg(test)]
mod tests {
    use super::{Rank, format_time, par_score, rank_for};

    #[test]
    fn rank_follows_the_score_bands() {
        let par = par_score(0);

        assert_eq!(rank_for(par * 2, 0, 1), Rank::S);
        assert_eq!(rank_for(par, 0, 0), Rank::A);
        assert_eq!(rank_for(par * 7 / 10, 0, 0), Rank::B);
        assert_eq!(rank_for(par / 2, 0, 0), Rank::C);
    }

    #[test]
    fn just_below_a_band_drops_one_rank() {
        let par = par_score(2);

        assert_eq!(rank_for(par - 1, 0, 2), Rank::B);
        assert_eq!(rank_for(par * 7 / 10 - 1, 0, 2), Rank::C);
    }

    #[test]
    fn heavy_damage_costs_one_rank_but_never_below_c() {
        let par = par_score(0);

        assert_eq!(rank_for(par * 2, 60, 0), Rank::A);
        assert_eq!(rank_for(par / 2, 200, 0), Rank::C);
        assert_eq!(rank_for(par * 2, 59, 0), Rank::S, "light damage is free");
    }

    #[test]
    fn later_sectors_require_more_points() {
        assert!(par_score(5) > par_score(0));
    }

    #[test]
    fn time_is_formatted_as_minutes_and_seconds() {
        assert_eq!(format_time(0.0), "0:00");
        assert_eq!(format_time(65.4), "1:05");
        assert_eq!(format_time(600.0), "10:00");
    }
}
