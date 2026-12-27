//! Settings screen: volumes, screen shake, fullscreen, difficulty, reset.

use macroquad::prelude::*;

use crate::input::{Action, Input};
use crate::render3d;
use crate::settings::Settings;
use crate::ui;

/// Settings rows, in display order.
const ITEMS: [&str; 7] = [
    "VOLUME MUSIK",
    "VOLUME EFEK",
    "GETARAN LAYAR",
    "LAYAR PENUH",
    "KESULITAN",
    "ATUR ULANG PROGRES",
    "KEMBALI",
];

/// What the screen decided this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsChoice {
    /// Still editing.
    None,
    /// Esc or "Kembali".
    Back,
    /// The player confirmed wiping the campaign.
    ResetProgress,
}

/// Interactive settings page.
pub struct SettingsMenu {
    selected: usize,
    /// True while the reset dialog is open.
    confirming_reset: bool,
    /// Seconds on screen, for the fade.
    age: f32,
}

impl Default for SettingsMenu {
    fn default() -> Self {
        Self {
            selected: 0,
            confirming_reset: false,
            age: 0.0,
        }
    }
}

impl SettingsMenu {
    /// Applies navigation and edits to `settings`.
    pub fn update(&mut self, dt: f32, input: &Input, settings: &mut Settings) -> SettingsChoice {
        self.age += dt;

        if self.confirming_reset {
            if input.just_pressed(Action::Pause) {
                self.confirming_reset = false;
                return SettingsChoice::None;
            }
            if input.confirm_pressed() {
                self.confirming_reset = false;
                return SettingsChoice::ResetProgress;
            }
            return SettingsChoice::None;
        }

        if input.just_pressed(Action::Pause) {
            return SettingsChoice::Back;
        }

        if input.just_pressed(Action::MoveUp) {
            self.selected = (self.selected + ITEMS.len() - 1) % ITEMS.len();
        }
        if input.just_pressed(Action::MoveDown) {
            self.selected = (self.selected + 1) % ITEMS.len();
        }

        let mouse = input.mouse_position();
        if input.mouse_moved() {
            for index in 0..ITEMS.len() {
                if row_rect(index).contains(mouse) {
                    self.selected = index;
                }
            }
        }
        let clicked_row = if input.left_pressed() {
            (0..ITEMS.len()).find(|index| row_rect(*index).contains(mouse))
        } else {
            None
        };
        if let Some(index) = clicked_row {
            self.selected = index;
        }
        let clicked = clicked_row.is_some();
        let increase = input.just_pressed(Action::MoveRight) || clicked;
        let decrease = input.just_pressed(Action::MoveLeft);
        let confirm = input.confirm_pressed();

        match self.selected {
            0 => {
                if decrease {
                    settings.adjust_music_volume(-0.1);
                }
                if increase || confirm {
                    settings.adjust_music_volume(0.1);
                }
            }
            1 => {
                if decrease {
                    settings.adjust_volume(-0.1);
                }
                if increase || confirm {
                    settings.adjust_volume(0.1);
                }
            }
            2 => {
                if confirm || clicked || decrease || increase {
                    settings.screen_shake = !settings.screen_shake;
                }
            }
            3 => {
                if confirm || clicked || decrease || increase {
                    settings.fullscreen = !settings.fullscreen;
                }
            }
            4 => {
                if confirm || clicked || increase {
                    settings.adjust_difficulty(1);
                }
                if decrease {
                    settings.adjust_difficulty(-1);
                }
            }
            5 => {
                if confirm || clicked {
                    self.confirming_reset = true;
                }
            }
            _ => {
                if confirm || clicked {
                    return SettingsChoice::Back;
                }
            }
        }

        SettingsChoice::None
    }

    /// Draws the settings list with the current values.
    pub fn draw(&self, settings: &Settings) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("PENGATURAN", 92.0, time);

        let panel = Rect::new(300.0, 130.0, 680.0, 452.0);
        ui::panel(panel, fade);

        for (index, item) in ITEMS.iter().enumerate() {
            let rect = row_rect(index);
            let selected = index == self.selected;

            if selected {
                draw_rectangle(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    Color::new(0.08, 0.12, 0.20, 0.85),
                );
                draw_rectangle(rect.x, rect.y, 5.0, rect.h, ui::ACCENT);
            }

            let color = if selected { ui::ACCENT } else { ui::TEXT };
            draw_text(item, rect.x + 26.0, rect.y + 31.0, ui::BODY_SIZE, color);
            let value = value_for(index, settings);
            let width = ui::text_width(&value, ui::BODY_SIZE);
            draw_text(
                &value,
                rect.x + rect.w - 26.0 - width,
                rect.y + 31.0,
                ui::BODY_SIZE,
                if selected { ui::TEXT } else { ui::MUTED },
            );
        }

        ui::footer("W/S: pilih  |  A/D ubah  |  Enter: konfirmasi  |  Esc: kembali");

        if self.confirming_reset {
            draw_rectangle(
                0.0,
                0.0,
                ui::width(),
                ui::height(),
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            let dialog = Rect::new(390.0, 258.0, 500.0, 204.0);
            ui::panel(dialog, 1.0);
            ui::text_center(
                "ATUR ULANG PROGRES?",
                dialog.x + dialog.w * 0.5,
                dialog.y + 58.0,
                ui::HEADING_SIZE,
                ui::DANGER,
            );
            ui::text_center(
                "Semua sektor dan pesawat terkunci lagi.",
                dialog.x + dialog.w * 0.5,
                dialog.y + 104.0,
                ui::SMALL_SIZE,
                ui::TEXT,
            );
            ui::text_center(
                "Enter: ya  |  Esc: batal",
                dialog.x + dialog.w * 0.5,
                dialog.y + 158.0,
                ui::SMALL_SIZE,
                ui::MUTED,
            );
        }
    }
}

/// Clickable area of a settings row, shared by hit-testing and drawing.
fn row_rect(index: usize) -> Rect {
    Rect::new(320.0, 142.0 + index as f32 * 60.0, 640.0, 50.0)
}

fn value_for(index: usize, settings: &Settings) -> String {
    match index {
        0 => format!("{:.0}%", settings.music_volume * 100.0),
        1 => format!("{:.0}%", settings.sfx_volume * 100.0),
        2 => on_off(settings.screen_shake),
        3 => on_off(settings.fullscreen),
        4 => settings.difficulty.label().to_owned(),
        5 => String::from(">"),
        _ => String::new(),
    }
}

fn on_off(value: bool) -> String {
    if value {
        "AKTIF".to_owned()
    } else {
        "NONAKTIF".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{ITEMS, SettingsChoice, SettingsMenu};
    use crate::input::{Action, Input};
    use crate::settings::{Difficulty, Settings};

    #[test]
    fn escape_leaves_the_page() {
        let mut menu = SettingsMenu::default();
        let mut settings = Settings::default();

        assert_eq!(
            menu.update(0.0, &Input::with_pressed(&[Action::Pause]), &mut settings),
            SettingsChoice::Back
        );
    }

    #[test]
    fn the_right_key_raises_the_music_volume() {
        let mut menu = SettingsMenu::default();
        let mut settings = Settings::default();
        let before = settings.music_volume;

        menu.update(
            0.0,
            &Input::with_pressed(&[Action::MoveRight]),
            &mut settings,
        );

        assert!(settings.music_volume > before);
    }

    #[test]
    fn the_left_key_lowers_the_sfx_volume() {
        let mut menu = SettingsMenu {
            selected: 1,
            ..Default::default()
        };
        let mut settings = Settings::default();
        let before = settings.sfx_volume;

        menu.update(
            0.0,
            &Input::with_pressed(&[Action::MoveLeft]),
            &mut settings,
        );

        assert!(settings.sfx_volume < before);
    }

    #[test]
    fn the_difficulty_row_cycles_through_all_three() {
        let mut menu = SettingsMenu {
            selected: 4,
            ..Default::default()
        };
        let mut settings = Settings::default();
        assert_eq!(settings.difficulty, Difficulty::Normal);

        menu.update(
            0.0,
            &Input::with_pressed(&[Action::MoveRight]),
            &mut settings,
        );
        assert_eq!(settings.difficulty, Difficulty::Hard);

        menu.update(
            0.0,
            &Input::with_pressed(&[Action::MoveLeft]),
            &mut settings,
        );
        assert_eq!(settings.difficulty, Difficulty::Normal);
    }

    #[test]
    fn resetting_the_campaign_asks_first() {
        let mut menu = SettingsMenu {
            selected: 5,
            ..Default::default()
        };
        let mut settings = Settings::default();

        assert_eq!(
            menu.update(0.0, &Input::default().with_confirm(), &mut settings),
            SettingsChoice::None
        );
        assert!(menu.confirming_reset);

        assert_eq!(
            menu.update(0.0, &Input::default().with_confirm(), &mut settings),
            SettingsChoice::ResetProgress
        );
        assert!(!menu.confirming_reset);
    }

    #[test]
    fn every_row_is_listed() {
        assert_eq!(ITEMS.len(), 7);
        assert_eq!(ITEMS[6], "KEMBALI");
    }
}
