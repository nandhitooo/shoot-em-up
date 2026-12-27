//! Pause overlay (FR-27). The frozen run stays visible behind a dimmed menu.

use macroquad::prelude::*;

use crate::input::{Action, Input};
use crate::ui;

/// Pause entries, in display order.
const OPTIONS: [&str; 4] = ["LANJUT", "ULANGI SEKTOR", "PENGATURAN", "MENU UTAMA"];
/// Entries that throw work away and therefore ask for confirmation.
const DESTRUCTIVE: [usize; 2] = [1, 3];

/// What the overlay decided this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseChoice {
    /// Stay paused.
    None,
    /// Resume the run.
    Resume,
    /// Restart the current sector.
    RestartSector,
    /// Open the settings page.
    Settings,
    /// Abandon the run.
    Quit,
}

/// Pause overlay.
#[derive(Default)]
pub struct Paused {
    pub(crate) selected: usize,
    /// Option waiting for a yes/no answer.
    confirm: Option<usize>,
}

impl Paused {
    /// Esc/P resumes immediately; the menu offers the rest.
    pub fn update(&mut self, input: &Input) -> PauseChoice {
        if let Some(option) = self.confirm {
            if input.just_pressed(Action::Pause) {
                self.confirm = None;
                return PauseChoice::None;
            }
            if input.confirm_pressed() {
                self.confirm = None;
                return choice_for(option);
            }
            return PauseChoice::None;
        }

        if input.just_pressed(Action::Pause) {
            return PauseChoice::Resume;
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
            return PauseChoice::None;
        }

        if DESTRUCTIVE.contains(&self.selected) {
            self.confirm = Some(self.selected);
            return PauseChoice::None;
        }

        choice_for(self.selected)
    }

    /// Dims the frozen game and draws the pause menu, or the confirmation.
    pub fn draw(&self) {
        let time = get_time() as f32;
        draw_rectangle(
            0.0,
            0.0,
            ui::width(),
            ui::height(),
            Color::new(0.0, 0.0, 0.0, 0.7),
        );

        ui::heading("JEDA", 170.0, ui::ACCENT);
        draw_rectangle(ui::width() * 0.5 - 90.0, 182.0, 180.0, 2.0, ui::ACCENT_DIM);

        for (index, option) in OPTIONS.iter().enumerate() {
            ui::menu_row(
                option_rect(index),
                option,
                index == self.selected,
                true,
                time,
            );
        }

        ui::footer("W/S: pilih  |  Enter: konfirmasi  |  Esc/P: lanjut");

        if let Some(option) = self.confirm {
            let dialog = Rect::new(390.0, 250.0, 500.0, 210.0);
            draw_rectangle(
                0.0,
                0.0,
                ui::width(),
                ui::height(),
                Color::new(0.0, 0.0, 0.0, 0.55),
            );
            ui::panel(dialog, 1.0);
            ui::text_center(
                "YAKIN?",
                dialog.x + dialog.w * 0.5,
                dialog.y + 62.0,
                ui::HEADING_SIZE,
                ui::DANGER,
            );
            ui::text_center(
                confirmation_text(option),
                dialog.x + dialog.w * 0.5,
                dialog.y + 112.0,
                ui::BODY_SIZE,
                ui::TEXT,
            );
            ui::text_center(
                "Enter: ya  |  Esc: batal",
                dialog.x + dialog.w * 0.5,
                dialog.y + 166.0,
                ui::SMALL_SIZE,
                ui::MUTED,
            );
        }
    }
}

/// The choice an option maps to.
fn choice_for(option: usize) -> PauseChoice {
    match option {
        0 => PauseChoice::Resume,
        1 => PauseChoice::RestartSector,
        2 => PauseChoice::Settings,
        _ => PauseChoice::Quit,
    }
}

/// Warning line for the confirmation dialog.
fn confirmation_text(option: usize) -> &'static str {
    match option {
        1 => "Skor sektor ini akan hilang.",
        _ => "Progres sektor ini tidak disimpan.",
    }
}

/// Clickable area of a pause-menu row.
fn option_rect(index: usize) -> Rect {
    Rect::new(440.0, 226.0 + index as f32 * 58.0, 400.0, 46.0)
}

#[cfg(test)]
mod tests {
    use super::{DESTRUCTIVE, OPTIONS, PauseChoice, Paused};
    use crate::input::{Action, Input};

    #[test]
    fn escape_resumes_the_run() {
        let mut paused = Paused::default();

        assert_eq!(
            paused.update(&Input::with_pressed(&[Action::Pause])),
            PauseChoice::Resume
        );
    }

    #[test]
    fn destructive_options_ask_before_acting() {
        let mut paused = Paused {
            selected: DESTRUCTIVE[0],
            ..Default::default()
        };

        assert_eq!(
            paused.update(&Input::default().with_confirm()),
            PauseChoice::None,
            "the first Enter only opens the question"
        );
        assert!(paused.confirm.is_some());

        // Escape cancels instead of acting.
        assert_eq!(
            paused.update(&Input::with_pressed(&[Action::Pause])),
            PauseChoice::None
        );
        assert!(paused.confirm.is_none());
    }

    #[test]
    fn confirming_a_destructive_option_acts() {
        let mut paused = Paused {
            selected: DESTRUCTIVE[1],
            ..Default::default()
        };

        paused.update(&Input::default().with_confirm());
        let choice = paused.update(&Input::default().with_confirm());

        assert_eq!(choice, PauseChoice::Quit);
    }

    #[test]
    fn every_entry_has_a_choice() {
        assert_eq!(OPTIONS.len(), 4);
        assert_eq!(super::choice_for(0), PauseChoice::Resume);
        assert_eq!(super::choice_for(2), PauseChoice::Settings);
    }
}
