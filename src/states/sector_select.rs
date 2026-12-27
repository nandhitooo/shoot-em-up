//! Sector-select screen: shows locked/unlocked sectors and the best score
//! reached in each.

use macroquad::prelude::*;

use crate::config;
use crate::input::{Action, Input};
use crate::level;
use crate::render3d;
use crate::save::Progress;
use crate::ui;

/// What the screen decided this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectorChoice {
    /// Still browsing.
    None,
    /// Start sector `index`.
    Start(usize),
    /// Esc: back to the main menu.
    Back,
}

/// The sector picker.
pub struct SectorSelect {
    /// Highlighted sector index.
    selected: usize,
    /// Seconds on screen, for the fade.
    age: f32,
}

impl Default for SectorSelect {
    fn default() -> Self {
        Self {
            selected: 0,
            age: 0.0,
        }
    }
}

impl SectorSelect {
    /// Opens the picker on `sector`.
    pub fn new(sector: usize) -> Self {
        Self {
            selected: sector.min(config::SECTOR_COUNT - 1),
            age: 0.0,
        }
    }

    /// Handles navigation and selection.
    pub fn update(&mut self, dt: f32, input: &Input, progress: &Progress) -> SectorChoice {
        self.age += dt;

        if input.just_pressed(Action::Pause) {
            return SectorChoice::Back;
        }

        let previous = self.selected;
        if input.just_pressed(Action::MoveLeft) {
            self.selected = step(self.selected, -1);
        }
        if input.just_pressed(Action::MoveRight) {
            self.selected = step(self.selected, 1);
        }
        if input.just_pressed(Action::MoveUp) {
            self.selected = step(self.selected, -3);
        }
        if input.just_pressed(Action::MoveDown) {
            self.selected = step(self.selected, 3);
        }
        let _ = previous;

        let mouse = input.mouse_position();
        if input.mouse_moved() {
            for index in 0..config::SECTOR_COUNT {
                if card_rect(index).contains(mouse) {
                    self.selected = index;
                }
            }
        }

        let mut clicked = false;
        if input.left_pressed() {
            for index in 0..config::SECTOR_COUNT {
                if card_rect(index).contains(mouse) {
                    self.selected = index;
                    clicked = true;
                }
            }
        }

        if (input.confirm_pressed() || clicked) && progress.sector_unlocked(self.selected) {
            return SectorChoice::Start(self.selected);
        }

        SectorChoice::None
    }

    /// Draws the six sector cards.
    pub fn draw(&self, progress: &Progress) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("PILIH SEKTOR", 92.0, time);

        for index in 0..config::SECTOR_COUNT {
            let rect = card_rect(index);
            let sector = level::level(index);
            let unlocked = progress.sector_unlocked(index);
            let selected = index == self.selected;
            let best = progress.best_scores[index];

            ui::panel(rect, fade);
            if selected {
                draw_rectangle_lines(
                    rect.x - 2.0,
                    rect.y - 2.0,
                    rect.w + 4.0,
                    rect.h + 4.0,
                    3.0,
                    if unlocked { ui::ACCENT } else { ui::DANGER },
                );
            }

            let number_color = if unlocked { ui::ACCENT } else { ui::DANGER };
            draw_text(
                format!("{}", index + 1),
                rect.x + 20.0,
                rect.y + 48.0,
                40.0,
                number_color,
            );
            draw_text(
                sector.name,
                rect.x + 20.0,
                rect.y + 86.0,
                ui::BODY_SIZE,
                if unlocked {
                    ui::TEXT
                } else {
                    ui::with_alpha(ui::MUTED, 0.7)
                },
            );

            if unlocked {
                draw_text(
                    "Skor terbaik",
                    rect.x + 20.0,
                    rect.y + 132.0,
                    ui::SMALL_SIZE,
                    ui::MUTED,
                );
                draw_text(
                    format!("{best}"),
                    rect.x + 20.0,
                    rect.y + 162.0,
                    ui::BODY_SIZE,
                    ui::TEXT,
                );
            } else {
                draw_text(
                    "TERKUNCI",
                    rect.x + 20.0,
                    rect.y + 138.0,
                    ui::BODY_SIZE,
                    ui::DANGER,
                );
                draw_text(
                    format!("Selesaikan sektor {}", index),
                    rect.x + 20.0,
                    rect.y + 166.0,
                    ui::SMALL_SIZE,
                    ui::MUTED,
                );
            }

            // Short palette swatch so the sectors are visually distinct.
            let tint = sector.theme.background;
            draw_rectangle(
                rect.x + rect.w - 74.0,
                rect.y + 22.0,
                52.0,
                52.0,
                Color::new(
                    tint[0] as f32 / 255.0,
                    tint[1] as f32 / 255.0,
                    tint[2] as f32 / 255.0,
                    1.0,
                ),
            );
            draw_rectangle_lines(
                rect.x + rect.w - 74.0,
                rect.y + 22.0,
                52.0,
                52.0,
                2.0,
                ui::PANEL_EDGE,
            );
            draw_text(
                format!("{} musuh", sector.waves.len()),
                rect.x + 20.0,
                rect.y + 200.0,
                ui::SMALL_SIZE,
                ui::MUTED,
            );
        }

        ui::footer("Panah/WASD: pilih  |  Enter: mulai  |  Esc: kembali");
    }
}

/// Moves `selected` by `delta` through the six-entry list, wrapping.
fn step(selected: usize, delta: i32) -> usize {
    let length = config::SECTOR_COUNT as i32;
    (selected as i32 + delta).rem_euclid(length) as usize
}

/// Card rectangle for sector `index`, in a 3x2 grid.
fn card_rect(index: usize) -> Rect {
    let column = (index % 3) as f32;
    let row = (index / 3) as f32;
    Rect::new(100.0 + column * 366.0, 150.0 + row * 236.0, 330.0, 210.0)
}

#[cfg(test)]
mod tests {
    use super::step;
    use crate::config;

    #[test]
    fn navigation_wraps_at_both_ends() {
        assert_eq!(step(0, -1), config::SECTOR_COUNT - 1);
        assert_eq!(step(config::SECTOR_COUNT - 1, 1), 0);
        assert_eq!(step(2, 1), 3);
        assert_eq!(step(3, -3), 0);
    }
}
