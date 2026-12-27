//! Ship-select screen: a rotating 3D preview and stat bars for each hull.

use macroquad::prelude::*;

use crate::entities::player::ShipId;
use crate::input::Input;
use crate::render3d;
use crate::save::Progress;
use crate::ui;

/// Every hull, in picker order.
pub const SHIPS: [ShipId; 3] = [ShipId::Platypus, ShipId::Kilat, ShipId::Benteng];

/// What the screen decided this step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipChoice {
    /// Still browsing.
    None,
    /// The player confirmed `ship`.
    Pick(ShipId),
    /// Esc: back to the main menu.
    Back,
}

/// The ship picker.
pub struct ShipSelect {
    /// Highlighted hull.
    selected: usize,
    /// Seconds on screen, for the fade.
    age: f32,
}

impl Default for ShipSelect {
    fn default() -> Self {
        Self {
            selected: 0,
            age: 0.0,
        }
    }
}

impl ShipSelect {
    /// Preselects `ship`, clamped into the list.
    pub fn new(ship: ShipId) -> Self {
        let selected = SHIPS.iter().position(|hull| *hull == ship).unwrap_or(0);
        Self { selected, age: 0.0 }
    }

    /// Handles navigation, selection and escape.
    pub fn update(&mut self, dt: f32, input: &Input, progress: &Progress) -> ShipChoice {
        self.age += dt;

        if input.just_pressed(crate::input::Action::Pause) {
            return ShipChoice::Back;
        }

        if input.just_pressed(crate::input::Action::MoveLeft)
            || input.just_pressed(crate::input::Action::MoveUp)
        {
            self.selected = (self.selected + SHIPS.len() - 1) % SHIPS.len();
        }
        if input.just_pressed(crate::input::Action::MoveRight)
            || input.just_pressed(crate::input::Action::MoveDown)
        {
            self.selected = (self.selected + 1) % SHIPS.len();
        }

        let mouse = input.mouse_position();
        if input.mouse_moved() {
            for index in 0..SHIPS.len() {
                if card_rect(index).contains(mouse) {
                    self.selected = index;
                }
            }
        }
        let mut clicked = false;
        if input.left_pressed() {
            for index in 0..SHIPS.len() {
                if card_rect(index).contains(mouse) {
                    self.selected = index;
                    clicked = true;
                }
            }
        }

        if input.confirm_pressed() || clicked {
            let ship = SHIPS[self.selected];
            if progress.ship_unlocked(ship) {
                return ShipChoice::Pick(ship);
            }
        }

        ShipChoice::None
    }

    /// Draws the hull cards and the preview.
    pub fn draw(&self, progress: &Progress) {
        let time = get_time() as f32;
        render3d::draw_menu_backdrop(time);
        ui::screen_shade();
        let fade = ui::fade_in(self.age);

        ui::title("PILIH PESAWAT", 92.0, time);

        for (index, ship) in SHIPS.iter().enumerate() {
            let rect = card_rect(index);
            let ship = *ship;
            let unlocked = progress.ship_unlocked(ship);
            let selected = index == self.selected;

            ui::panel(rect, fade);
            if selected {
                draw_rectangle_lines(
                    rect.x - 2.0,
                    rect.y - 2.0,
                    rect.w + 4.0,
                    rect.h + 4.0,
                    3.0,
                    ui::ACCENT,
                );
            }

            let spec = ship.spec();
            let name_color = if !unlocked {
                ui::with_alpha(ui::MUTED, 0.6)
            } else if selected {
                ui::ACCENT
            } else {
                ui::TEXT
            };
            ui::text_center(
                spec.name,
                rect.x + rect.w * 0.5,
                rect.y + 42.0,
                ui::HEADING_SIZE,
                name_color,
            );

            if !unlocked {
                ui::text_center(
                    "TERKUNCI",
                    rect.x + rect.w * 0.5,
                    rect.y + rect.h * 0.5 + 60.0,
                    ui::BODY_SIZE,
                    ui::DANGER,
                );
                ui::text_center(
                    &lock_hint(ship),
                    rect.x + rect.w * 0.5,
                    rect.y + rect.h * 0.5 + 90.0,
                    ui::SMALL_SIZE,
                    ui::MUTED,
                );
                continue;
            }

            // Stat bars: speed, armour, firepower, each normalised to the best
            // hull so the differences are readable at a glance.
            let bars = [
                ("KECEPATAN", speed_ratio(ship)),
                ("ARMOR", armour_ratio(ship)),
                ("TEMBAK", firepower_ratio(ship)),
            ];
            for (row, (label, value)) in bars.iter().enumerate() {
                let y = rect.y + 96.0 + row as f32 * 54.0;
                draw_text(label, rect.x + 26.0, y, ui::SMALL_SIZE, ui::MUTED);
                ui::bar(
                    Rect::new(rect.x + 26.0, y + 10.0, rect.w - 52.0, 14.0),
                    *value,
                    ui::ACCENT,
                    0.0,
                );
            }
        }

        // Rotating preview of the highlighted hull.
        let preview = SHIPS[self.selected];
        let unlocked = progress.ship_unlocked(preview);
        render3d::begin_scene(0.0);
        if unlocked {
            render3d::draw_player_scaled(vec2(640.0, 560.0), preview, time, 0.0, 5.0);
        }
        render3d::end_scene();

        if unlocked {
            let spec = preview.spec();
            ui::centered(
                &format!(
                    "HP {}  |  Bom {}  |  Kecepatan tembak {:.2}x",
                    spec.max_health,
                    spec.starting_bombs,
                    1.0 / spec.fire_interval_multiplier
                ),
                606.0,
                ui::SMALL_SIZE,
                ui::MUTED,
            );
        }

        ui::footer("A/D: pilih  |  Enter: pakai  |  Esc: kembali");
    }
}

/// Points needed to unlock a hull, as a hint under the lock.
fn lock_hint(ship: ShipId) -> String {
    match ship {
        ShipId::Kilat => format!(
            "Selesaikan sektor {}",
            crate::config::KILAT_UNLOCK_SECTOR + 1
        ),
        ShipId::Benteng => format!(
            "Selesaikan sektor {}",
            crate::config::BENTENG_UNLOCK_SECTOR + 1
        ),
        ShipId::Platypus => "Selalu tersedia".to_owned(),
    }
}

/// Speed relative to the fastest hull.
fn speed_ratio(ship: ShipId) -> f32 {
    let fastest = SHIPS
        .iter()
        .map(|hull| hull.spec().speed)
        .fold(0.0, f32::max);
    ship.spec().speed / fastest
}

/// Armour relative to the toughest hull.
fn armour_ratio(ship: ShipId) -> f32 {
    let toughest = SHIPS
        .iter()
        .map(|hull| hull.spec().max_health)
        .max()
        .unwrap_or(1);
    ship.spec().max_health as f32 / toughest as f32
}

/// Firepower relative to the fastest-firing hull.
fn firepower_ratio(ship: ShipId) -> f32 {
    let fastest = SHIPS
        .iter()
        .map(|hull| 1.0 / hull.spec().fire_interval_multiplier)
        .fold(0.0_f32, f32::max);
    (1.0 / ship.spec().fire_interval_multiplier) / fastest
}

/// Card rectangle for hull `index`.
fn card_rect(index: usize) -> Rect {
    Rect::new(120.0 + index as f32 * 360.0, 150.0, 320.0, 260.0)
}

#[cfg(test)]
mod tests {
    use super::{SHIPS, armour_ratio, firepower_ratio, speed_ratio};
    use crate::entities::player::ShipId;

    #[test]
    fn every_hull_is_in_the_picker_and_distinct() {
        assert_eq!(SHIPS.len(), 3);
        for (index, ship) in SHIPS.iter().enumerate() {
            assert!(
                !SHIPS.iter().skip(index + 1).any(|other| other == ship),
                "duplicate hull in the picker"
            );
        }
    }

    #[test]
    fn stat_bars_are_normalised_to_the_best_hull() {
        let fastest = SHIPS
            .iter()
            .map(|ship| speed_ratio(*ship))
            .fold(0.0_f32, f32::max);
        assert!((fastest - 1.0).abs() < 0.001);

        assert!(armour_ratio(ShipId::Benteng) > armour_ratio(ShipId::Kilat));
        assert!(speed_ratio(ShipId::Kilat) > speed_ratio(ShipId::Benteng));
        assert!(firepower_ratio(ShipId::Kilat) >= firepower_ratio(ShipId::Platypus));
    }
}
