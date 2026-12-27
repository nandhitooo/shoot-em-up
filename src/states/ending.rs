//! Ending screen, shown after the last sector falls.

use macroquad::prelude::*;

use crate::input::{Action, Input};
use crate::render3d;
use crate::states::State;
use crate::ui;

/// Final screen of a won campaign.
pub struct Ending {
    /// Total run score.
    score: u32,
    /// Best score on record.
    high_score: u32,
    /// Seconds on screen, for the fade.
    age: f32,
}

impl Ending {
    /// Ending for a run that finished with `score` points.
    pub fn new(score: u32, high_score: u32) -> Self {
        Self {
            score,
            high_score,
            age: 0.0,
        }
    }

    /// Enter or Esc returns to the main menu.
    pub fn update(&mut self, dt: f32, input: &Input) -> Option<State> {
        self.age += dt;
        if input.confirm_pressed() || input.just_pressed(Action::Pause) || input.left_pressed() {
            return Some(State::MainMenu);
        }
        None
    }

    /// Draws the closing card.
    pub fn draw(&self) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("GERBANG TERTUTUP", 160.0, time);
        ui::centered(
            "Seluruh enam sektor telah dibersihkan.",
            210.0,
            ui::BODY_SIZE,
            ui::MUTED,
        );

        let panel = Rect::new(390.0, 258.0, 500.0, 200.0);
        ui::panel(panel, fade);

        ui::text_center(
            "SKOR AKHIR",
            panel.x + panel.w * 0.5,
            panel.y + 46.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        ui::text_center(
            &format!("{}", self.score),
            panel.x + panel.w * 0.5,
            panel.y + 104.0,
            56.0,
            ui::ACCENT,
        );
        ui::text_center(
            &format!("Skor tertinggi: {}", self.high_score),
            panel.x + panel.w * 0.5,
            panel.y + 150.0,
            ui::BODY_SIZE,
            ui::TEXT,
        );

        let pulse = 0.55 + ((time * 2.4).sin() * 0.5 + 0.5) * 0.45;
        ui::centered(
            "Terima kasih sudah bermain.",
            520.0,
            ui::BODY_SIZE,
            ui::with_alpha(ui::ACCENT, pulse),
        );
        ui::footer("Enter / Esc: kembali ke menu utama");
    }
}
