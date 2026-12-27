//! Boot state: engine start-up, then hand over to the main menu.
//!
//! Asset loading and the save-file read will land here in later milestones.

use macroquad::prelude::*;

use crate::config;
use crate::states::State;

/// Brief start-up screen before the menu appears.
#[derive(Default)]
pub struct Boot {
    /// Seconds elapsed in this state.
    elapsed: f32,
}

impl Boot {
    /// Advances the boot timer and asks for the main menu once it expires.
    pub fn update(&mut self, dt: f32) -> Option<State> {
        self.elapsed += dt;
        (self.elapsed >= config::BOOT_DURATION).then_some(State::MainMenu)
    }

    /// Draws the loading line. `alpha` is unused: nothing is interpolated yet.
    pub fn draw(&self, _alpha: f32) {
        let text = "Memuat...";
        let dims = measure_text(text, None, config::TEXT_FONT_SIZE as u16, 1.0);
        draw_text(
            text,
            (screen_width() - dims.width) / 2.0,
            screen_height() / 2.0,
            config::TEXT_FONT_SIZE,
            LIGHTGRAY,
        );
    }
}
