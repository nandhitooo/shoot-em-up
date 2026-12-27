//! Main menu: animated title, five entries, high score and a controls hint.

use macroquad::prelude::*;

use crate::entities::player::ShipId;
use crate::input::{Action, Input};
use crate::render3d;
use crate::save::Progress;
use crate::ui;

/// Menu entries, in display order.
const OPTIONS: [&str; 5] = [
    "MULAI",
    "PILIH SEKTOR",
    "PILIH PESAWAT",
    "PENGATURAN",
    "KELUAR",
];

/// What the menu decided this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainMenuChoice {
    /// Nothing yet.
    None,
    /// Start the campaign at the furthest unlocked sector.
    Start,
    /// Open the sector picker.
    SectorSelect,
    /// Open the ship picker.
    ShipSelect,
    /// Open the settings page.
    Settings,
    /// Leave the game.
    Quit,
}

/// Title screen.
pub struct MainMenu {
    /// Highlighted option.
    selected: usize,
    /// Seconds on screen, for the fade.
    age: f32,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self {
            selected: 0,
            age: 0.0,
        }
    }
}

impl MainMenu {
    /// Handles menu navigation and selection.
    pub fn update(&mut self, dt: f32, input: &Input) -> MainMenuChoice {
        self.age += dt;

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
            return MainMenuChoice::None;
        }

        match self.selected {
            0 => MainMenuChoice::Start,
            1 => MainMenuChoice::SectorSelect,
            2 => MainMenuChoice::ShipSelect,
            3 => MainMenuChoice::Settings,
            _ => MainMenuChoice::Quit,
        }
    }

    /// Draws the animated backdrop, title, entries and footer.
    pub fn draw(&self, high_score: u32, ship: ShipId, progress: &Progress) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("RUSTPLATYPUS", 150.0, time);
        ui::centered(
            "SHOOT 'EM UP ANTARIKSA",
            186.0,
            ui::BODY_SIZE,
            ui::with_alpha(ui::MUTED, fade),
        );

        // High score, top right, inside the safe margin.
        let best = format!("SKOR TERTINGGI  {high_score}");
        let width = ui::text_width(&best, ui::SMALL_SIZE);
        draw_text(
            &best,
            ui::width() - ui::SAFE_MARGIN - width,
            ui::SAFE_MARGIN + 18.0,
            ui::SMALL_SIZE,
            ui::ACCENT,
        );

        // Campaign state, top left.
        let campaign = format!(
            "SEKTOR TERBUKA  {}/{}",
            progress.highest_unlocked_sector() + 1,
            crate::config::SECTOR_COUNT
        );
        ui::hint(&campaign, ui::SAFE_MARGIN, ui::SAFE_MARGIN + 18.0);

        for (index, option) in OPTIONS.iter().enumerate() {
            ui::menu_row(
                option_rect(index),
                option,
                index == self.selected,
                true,
                time,
            );
        }

        ui::centered(
            &format!("Pesawat: {}", ship.spec().name),
            512.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );

        ui::footer("W/S: pilih  |  Enter: konfirmasi  |  Mouse: klik");
        ui::centered(
            "Bergerak: WASD/Panah  |  Tembak: Spasi/J  |  Bom: B/K  |  Senjata: Q/E  |  Jeda: Esc/P",
            ui::height() - 58.0,
            ui::SMALL_SIZE,
            ui::with_alpha(ui::MUTED, 0.85),
        );
    }
}

/// Clickable area of a menu row, shared by mouse hit-testing and drawing.
fn option_rect(index: usize) -> Rect {
    Rect::new(440.0, 222.0 + index as f32 * 56.0, 400.0, 46.0)
}

#[cfg(test)]
mod tests {
    use super::MainMenu;
    use crate::input::Action;

    #[test]
    fn keyboard_navigation_wraps_in_both_directions() {
        let mut menu = MainMenu::default();

        // Up from the first entry lands on the last.
        menu.update(0.0, &crate::input::Input::with_pressed(&[Action::MoveUp]));
        assert_eq!(menu.selected, super::OPTIONS.len() - 1);

        // Down from the last entry lands back on the first.
        menu.update(0.0, &crate::input::Input::with_pressed(&[Action::MoveDown]));
        assert_eq!(menu.selected, 0);
    }

    #[test]
    fn enter_confirms_the_highlighted_entry() {
        let mut menu = MainMenu {
            selected: 2,
            ..Default::default()
        };

        let choice = menu.update(0.0, &crate::input::Input::default().with_confirm());

        assert_eq!(choice, super::MainMenuChoice::ShipSelect);
    }

    #[test]
    fn with_no_input_the_menu_does_nothing() {
        let mut menu = MainMenu::default();

        assert_eq!(
            menu.update(0.0, &crate::input::Input::default()),
            super::MainMenuChoice::None
        );
        assert_eq!(menu.selected, 0);
    }
}
