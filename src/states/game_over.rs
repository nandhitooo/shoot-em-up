//! Run-over screen after the last life is lost (FR-28).

use macroquad::prelude::*;

use crate::input::{Action, Input};
use crate::render3d;
use crate::states::{State, level_complete::format_time};
use crate::ui;

/// What a finished run did, shown on the results screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunSummary {
    /// Zero-based sector the run ended in.
    pub sector: usize,
    /// Enemies destroyed in the whole run.
    pub kills: u32,
    /// Damage the ship took in the whole run.
    pub damage: u32,
    /// Seconds played.
    pub time: f32,
}

const OPTIONS: [&str; 2] = ["COBA LAGI", "MENU UTAMA"];

/// Run-over screen with the final score, the best score and run stats.
pub struct GameOver {
    score: u32,
    high_score: u32,
    summary: RunSummary,
    selected: usize,
    /// Seconds on screen, for the fade in.
    age: f32,
}

impl GameOver {
    /// Game over screen for a run that scored `score` points.
    pub fn new(score: u32, high_score: u32, summary: RunSummary) -> Self {
        Self {
            score,
            high_score,
            summary,
            selected: 0,
            age: 0.0,
        }
    }

    /// Enter starts the highlighted option, Esc returns to the menu.
    pub fn update(&mut self, dt: f32, input: &Input) -> Option<State> {
        self.age += dt;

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
            0 => Some(State::Playing),
            _ => Some(State::MainMenu),
        }
    }

    /// Draws the result, score summary and retry/menu choices.
    pub fn draw(&self) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("GAME OVER", 108.0, time);

        let panel = Rect::new(340.0, 150.0, 600.0, 300.0);
        ui::panel(panel, fade);

        ui::text_center(
            &format!("{}", self.score),
            panel.x + panel.w * 0.5,
            panel.y + 92.0,
            64.0,
            ui::ACCENT,
        );
        ui::text_center(
            "SKOR",
            panel.x + panel.w * 0.5,
            panel.y + 118.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        ui::text_center(
            &format!("Skor tertinggi: {}", self.high_score),
            panel.x + panel.w * 0.5,
            panel.y + 152.0,
            ui::BODY_SIZE,
            ui::TEXT,
        );

        let stats = [
            (
                "Sektor",
                format!(
                    "{} / {}",
                    self.summary.sector + 1,
                    crate::config::SECTOR_COUNT
                ),
            ),
            ("Musuh Hancur", format!("{}", self.summary.kills)),
            ("Kerusakan", format!("{}", self.summary.damage)),
            ("Waktu", format_time(self.summary.time)),
        ];
        for (index, (label, value)) in stats.iter().enumerate() {
            let y = panel.y + 190.0 + index as f32 * 28.0;
            draw_text(label, panel.x + 60.0, y, ui::SMALL_SIZE, ui::MUTED);
            let width = ui::text_width(value, ui::SMALL_SIZE);
            draw_text(
                value,
                panel.x + panel.w - 60.0 - width,
                y,
                ui::SMALL_SIZE,
                ui::TEXT,
            );
        }

        for (index, option) in OPTIONS.iter().enumerate() {
            ui::menu_row(
                option_rect(index),
                option,
                index == self.selected,
                true,
                time,
            );
        }

        ui::footer("W/S: pilih  |  Enter: konfirmasi  |  Esc: menu");
    }
}

/// Clickable area of a game-over row.
fn option_rect(index: usize) -> Rect {
    Rect::new(440.0, 494.0 + index as f32 * 58.0, 400.0, 46.0)
}
