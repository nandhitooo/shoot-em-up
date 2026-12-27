//! Fixed-timestep game loop and the top-level state machine.
//!
//! This module contains no rendering or engine calls: [`Game::update`] is pure
//! logic, [`Game::draw`] is presentation, and `main` glues them together.

use macroquad::prelude::{Color, Rect, draw_rectangle, draw_text, get_fps};

use crate::audio::{MusicTrack, Sfx};
use crate::config::{FIXED_DT, MAX_FRAMES_PER_TICK};
use crate::entities::player::ShipId;
use crate::input::Input;
use crate::save::{self, Progress};
use crate::settings::Settings;
use crate::states::game_over::RunSummary;
use crate::states::{
    Boot, Ending, GameOver, LevelComplete, MainMenu, Paused, Playing, SectorSelect, SettingsMenu,
    ShipSelect, State,
};
use crate::ui;

/// Converts variable frame times into a whole number of fixed logic steps.
///
/// Leftover time carries over to the next frame; a single long frame is capped
/// so the loop cannot fall further and further behind (spiral of death).
#[derive(Default)]
pub struct FixedStep {
    /// Time not yet consumed by a fixed step, in seconds.
    accumulator: f32,
}

impl FixedStep {
    /// Adds `frame_time` seconds and returns how many fixed updates to run.
    pub fn advance(&mut self, frame_time: f32) -> u32 {
        if !frame_time.is_finite() {
            return 0;
        }

        let max_frame_time = FIXED_DT * MAX_FRAMES_PER_TICK as f32;
        self.accumulator += frame_time.clamp(0.0, max_frame_time);

        let mut steps = 0;
        while self.accumulator >= FIXED_DT && steps < MAX_FRAMES_PER_TICK {
            self.accumulator -= FIXED_DT;
            steps += 1;
        }
        steps
    }

    /// Fraction of the next fixed step already elapsed, in `0.0..=1.0`.
    /// Rendering interpolates between the previous and current fixed state.
    pub fn alpha(&self) -> f32 {
        (self.accumulator / FIXED_DT).clamp(0.0, 1.0)
    }
}

/// Root object: owns the loop timing and every state instance.
pub struct Game {
    fixed_step: FixedStep,
    state: State,
    boot: Boot,
    main_menu: MainMenu,
    ship_select: ShipSelect,
    sector_select: SectorSelect,
    settings_menu: SettingsMenu,
    playing: Playing,
    paused: Paused,
    level_complete: LevelComplete,
    ending: Ending,
    game_over: GameOver,
    /// Best score ever recorded, loaded from disk at start-up.
    high_score: u32,
    /// User options, loaded from disk at start-up.
    settings: Settings,
    /// Campaign progress: unlocked sectors, hulls and per-sector bests.
    progress: Progress,
    /// Hull the next run is flown with.
    ship: ShipId,
    /// Sector the current run started in, for "Coba Lagi".
    start_sector: usize,
    /// Where the settings screen returns to.
    settings_return: State,
    /// Screen fade, `0.0` just after a transition, `1.0` fully visible.
    fade: f32,
    /// True while the F3 debug overlay (FPS and entity counts) is on.
    show_debug: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            fixed_step: FixedStep::default(),
            state: State::Boot,
            boot: Boot::default(),
            main_menu: MainMenu::default(),
            ship_select: ShipSelect::default(),
            sector_select: SectorSelect::default(),
            settings_menu: SettingsMenu::default(),
            playing: Playing::default(),
            paused: Paused::default(),
            level_complete: LevelComplete::new(crate::states::level_complete::LevelResult {
                sector: 0,
                name: "",
                score: 0,
                kills: 0,
                damage: 0,
                time: 0.0,
                last: false,
            }),
            ending: Ending::new(0, 0),
            game_over: GameOver::new(0, 0, RunSummary::default()),
            high_score: save::load_high_score(),
            settings: crate::settings::load_settings(),
            progress: Progress::load(),
            ship: ShipId::default(),
            start_sector: 0,
            settings_return: State::MainMenu,
            fade: 0.0,
            show_debug: false,
        }
    }
}

impl Game {
    /// Fresh game, starting in the boot state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs the fixed-step loop for one rendered frame and returns the number
    /// of logic updates performed.
    pub fn advance(&mut self, frame_time: f32, input: &Input) -> u32 {
        let steps = self.fixed_step.advance(frame_time);
        for _ in 0..steps {
            let before = self.state;
            self.update(FIXED_DT, input);
            if self.state != before {
                // One frame's key press must not drive two state changes (for
                // example pausing and immediately resuming in the same frame).
                break;
            }
        }
        steps
    }

    /// One fixed logic step.
    pub fn update(&mut self, dt: f32, input: &Input) {
        self.fade = (self.fade + dt / 0.22).min(1.0);

        // F3 toggles the debug overlay from any screen.
        if input.debug_overlay_toggled() {
            self.show_debug = !self.show_debug;
        }

        let mut next: Option<State> = None;
        let mut start_sector: Option<usize> = None;

        match self.state {
            State::Boot => next = self.boot.update(dt),
            State::MainMenu => {
                // Debug-only hull picker: 1/2/3 flips the hull that the next run
                // uses. The ship-select screen is the real picker, so this block
                // never exists in a release build.
                #[cfg(debug_assertions)]
                if let Some(slot) = input.debug_hull() {
                    let ship = match slot {
                        1 => ShipId::Kilat,
                        2 => ShipId::Benteng,
                        _ => ShipId::Platypus,
                    };
                    self.select_ship(ship);
                }
                match self.main_menu.update(dt, input) {
                    crate::states::main_menu::MainMenuChoice::Start => {
                        start_sector = Some(self.progress.highest_unlocked_sector());
                        next = Some(State::Playing);
                    }
                    crate::states::main_menu::MainMenuChoice::SectorSelect => {
                        next = Some(State::SectorSelect);
                    }
                    crate::states::main_menu::MainMenuChoice::ShipSelect => {
                        next = Some(State::ShipSelect);
                    }
                    crate::states::main_menu::MainMenuChoice::Settings => {
                        self.settings_return = State::MainMenu;
                        next = Some(State::Settings);
                    }
                    crate::states::main_menu::MainMenuChoice::Quit => std::process::exit(0),
                    crate::states::main_menu::MainMenuChoice::None => {}
                }
            }
            State::ShipSelect => match self.ship_select.update(dt, input, &self.progress) {
                crate::states::ship_select::ShipChoice::Pick(ship) => {
                    self.select_ship(ship);
                    next = Some(State::MainMenu);
                }
                crate::states::ship_select::ShipChoice::Back => next = Some(State::MainMenu),
                crate::states::ship_select::ShipChoice::None => {}
            },
            State::SectorSelect => match self.sector_select.update(dt, input, &self.progress) {
                crate::states::sector_select::SectorChoice::Start(index) => {
                    start_sector = Some(index);
                    next = Some(State::Playing);
                }
                crate::states::sector_select::SectorChoice::Back => next = Some(State::MainMenu),
                crate::states::sector_select::SectorChoice::None => {}
            },
            State::Settings => {
                let before = self.settings;
                let choice = self.settings_menu.update(dt, input, &mut self.settings);
                if self.settings != before {
                    crate::settings::save_settings(&self.settings);
                }
                match choice {
                    crate::states::settings_screen::SettingsChoice::Back => {
                        next = Some(self.settings_return);
                    }
                    crate::states::settings_screen::SettingsChoice::ResetProgress => {
                        self.progress.reset();
                        self.progress.save();
                    }
                    crate::states::settings_screen::SettingsChoice::None => {}
                }
            }
            State::Playing => {
                next = self.playing.update(dt, input);
                if next.is_none()
                    && let Some(result) = self.playing.take_level_result()
                {
                    if self.progress.record_clear(result.sector, result.score) {
                        self.progress.save();
                    }
                    if result.score > self.high_score {
                        self.high_score = result.score;
                    }
                    self.level_complete = LevelComplete::new(result);
                    next = Some(State::LevelComplete);
                }
            }
            State::Paused => match self.paused.update(input) {
                crate::states::paused::PauseChoice::Resume => next = Some(State::Playing),
                crate::states::paused::PauseChoice::RestartSector => {
                    self.playing.restart_sector();
                    next = Some(State::Playing);
                }
                crate::states::paused::PauseChoice::Settings => {
                    self.settings_return = State::Paused;
                    next = Some(State::Settings);
                }
                crate::states::paused::PauseChoice::Quit => next = Some(State::MainMenu),
                crate::states::paused::PauseChoice::None => {}
            },
            State::LevelComplete => match self.level_complete.update(dt, input) {
                Some(State::Playing) => {
                    self.playing.start_next_sector();
                    next = Some(State::Playing);
                }
                Some(other) => next = Some(other),
                None => {}
            },
            State::Ending => next = self.ending.update(dt, input),
            State::GameOver => next = self.game_over.update(dt, input),
        }

        if let Some(next) = next {
            self.enter(next, start_sector);
        }
    }

    /// Draws the current state. `alpha` is the interpolation factor for the
    /// frame, so M1 entities can render between fixed states.
    pub fn draw(&self, alpha: f32) {
        match self.state {
            State::Boot => self.boot.draw(alpha),
            State::MainMenu => self
                .main_menu
                .draw(self.high_score, self.ship(), self.progress()),
            State::ShipSelect => self.ship_select.draw(&self.progress),
            State::SectorSelect => self.sector_select.draw(&self.progress),
            State::Settings => self.settings_menu.draw(&self.settings),
            State::Playing => self.playing.draw(alpha, self.settings.screen_shake),
            // Pause is an overlay: the frozen run stays visible behind it.
            State::Paused => {
                self.playing.draw(alpha, self.settings.screen_shake);
                self.paused.draw();
            }
            State::LevelComplete => self.level_complete.draw(),
            State::Ending => self.ending.draw(),
            State::GameOver => self.game_over.draw(),
        }

        // Fade in from black after every screen change.
        if self.fade < 1.0 {
            draw_rectangle(
                0.0,
                0.0,
                ui::width(),
                ui::height(),
                Color::new(0.0, 0.0, 0.0, 1.0 - ui::smooth(self.fade)),
            );
        }

        if self.show_debug {
            self.draw_debug_overlay();
        }
    }

    /// FPS and entity counts, drawn on top of everything while F3 is on.
    fn draw_debug_overlay(&self) {
        let [enemies, bullets, enemy_bullets, particles] = self.playing.debug_counts();
        let mut rows = vec![format!("FPS {}", get_fps())];
        rows.push(format!("MUSUH {enemies}"));
        rows.push(format!("PELURU {bullets}  PELURU MUSUH {enemy_bullets}"));
        rows.push(format!("PARTIKEL {particles}"));

        let panel = Rect::new(
            ui::width() - 300.0,
            ui::height() - 30.0 - rows.len() as f32 * 20.0,
            272.0,
            rows.len() as f32 * 20.0 + 16.0,
        );
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::new(0.02, 0.03, 0.06, 0.82),
        );
        for (index, row) in rows.iter().enumerate() {
            draw_text(
                row,
                panel.x + 10.0,
                panel.y + 22.0 + index as f32 * 20.0,
                crate::config::HUD_FONT_SIZE,
                Color::new(0.75, 0.95, 1.0, 0.9),
            );
        }
    }

    /// Current user settings, also read by the host for volume and fullscreen.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Hull the next run will be flown with.
    pub fn ship(&self) -> ShipId {
        self.ship
    }

    /// Picks the hull for the next run (ship-select screen and tests).
    pub fn select_ship(&mut self, ship: ShipId) {
        self.ship = ship;
    }

    /// Campaign progress, for tests and the menus.
    pub fn progress(&self) -> &Progress {
        &self.progress
    }

    /// Interpolation factor for the frame about to be rendered.
    pub fn alpha(&self) -> f32 {
        self.fixed_step.alpha()
    }

    /// Sounds queued by the logic this frame. Played by the host in `main`.
    pub fn drain_sfx(&mut self) -> Vec<Sfx> {
        self.playing.drain_sfx()
    }

    /// Takes the music cue queued by the sector or boss, if any. Only a live
    /// run cues music, so the menus stay quiet.
    pub fn drain_music(&mut self) -> Option<MusicTrack> {
        if self.state != State::Playing {
            return None;
        }

        self.playing.drain_music()
    }

    /// Switches state and resets the target so it starts clean, except when
    /// resuming or continuing an existing run.
    fn enter(&mut self, next: State, start_sector: Option<usize>) {
        let previous = self.state;
        log::info!("state: {previous:?} -> {next:?}");
        if next != previous {
            self.fade = 0.0;
        }
        self.state = next;

        match next {
            State::Boot => self.boot = Boot::default(),
            State::MainMenu => self.main_menu = MainMenu::default(),
            State::ShipSelect => self.ship_select = ShipSelect::new(self.ship),
            State::SectorSelect => {
                self.sector_select = SectorSelect::new(self.progress.highest_unlocked_sector());
            }
            State::Settings => self.settings_menu = SettingsMenu::default(),
            State::Playing => match previous {
                // Resuming keeps the run exactly as it was.
                State::Paused => {}
                // The sector was already advanced by the results screen.
                State::LevelComplete => {}
                // Retry or a new run: a fresh run from the starting sector.
                State::GameOver => {
                    self.playing =
                        Playing::at_level(self.start_sector, self.ship, self.settings.difficulty);
                }
                _ => {
                    let sector =
                        start_sector.unwrap_or_else(|| self.progress.highest_unlocked_sector());
                    self.start_sector = sector;
                    self.playing = Playing::at_level(sector, self.ship, self.settings.difficulty);
                }
            },
            State::Paused => self.paused = Paused::default(),
            State::LevelComplete => {}
            State::Ending => {
                self.ending = Ending::new(self.playing.score(), self.high_score);
                self.record_run_best();
            }
            State::GameOver => {
                let score = self.playing.score();
                if score > self.high_score {
                    self.high_score = score;
                    save::save_high_score(score);
                }
                self.record_run_best();
                let summary = RunSummary {
                    sector: self.playing.sector(),
                    kills: self.playing.kills(),
                    damage: self.playing.damage_taken(),
                    time: self.playing.total_elapsed(),
                };
                self.game_over = GameOver::new(score, self.high_score, summary);
            }
        }
    }

    /// Records the current sector's score, unlocking nothing by itself.
    fn record_run_best(&mut self) {
        let sector = self.playing.sector();
        let score = self.playing.score();
        if self.progress.record_score(sector, score) {
            self.progress.save();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FixedStep, Game};
    use crate::config::{FIXED_DT, MAX_FRAMES_PER_TICK};
    use crate::entities::player::ShipId;
    use crate::input::{Action, Input};
    use crate::states::State;

    #[test]
    fn one_second_of_frame_time_produces_sixty_updates() {
        let mut fixed_step = FixedStep::default();
        let mut updates = 0;

        for _ in 0..60 {
            updates += fixed_step.advance(1.0 / 60.0);
        }

        assert_eq!(updates, 60);
        assert!(fixed_step.alpha() < 1.0);
    }

    #[test]
    fn long_frame_is_clamped_to_max_updates() {
        let mut fixed_step = FixedStep::default();

        // A one second stall must not queue 60 catch-up updates.
        assert_eq!(fixed_step.advance(1.0), MAX_FRAMES_PER_TICK);
        assert!(fixed_step.alpha() < 1.0, "backlog must not carry over");

        // A normal frame straight after the stall runs one step, not a burst.
        assert_eq!(fixed_step.advance(FIXED_DT), 1);
    }

    #[test]
    fn pause_and_resume_keep_the_state_machine_in_step() {
        let mut game = Game {
            state: State::Playing,
            ..Game::default()
        };
        let pause = Input::with_pressed(&[Action::Pause]);

        game.update(FIXED_DT, &pause);
        assert_eq!(game.state, State::Paused);

        // With no input the paused run stays paused.
        game.update(FIXED_DT, &Input::default());
        assert_eq!(game.state, State::Paused);

        game.update(FIXED_DT, &pause);
        assert_eq!(game.state, State::Playing);
    }

    #[test]
    fn the_default_hull_is_the_platypus() {
        assert_eq!(Game::default().ship(), ShipId::Platypus);
    }

    #[test]
    fn the_next_run_uses_the_selected_hull() {
        let mut game = Game {
            state: State::MainMenu,
            ..Game::default()
        };

        game.select_ship(ShipId::Benteng);
        game.enter(State::Playing, Some(0));

        assert_eq!(game.ship(), ShipId::Benteng);
        assert_eq!(game.playing.ship(), ShipId::Benteng);
    }

    #[test]
    fn a_single_frame_cannot_pause_and_resume() {
        let mut game = Game {
            state: State::Playing,
            ..Game::default()
        };
        let pause = Input::with_pressed(&[Action::Pause]);

        // Two fixed steps in one frame: the pause press must only count once.
        game.advance(FIXED_DT * 2.0, &pause);

        assert_eq!(game.state, State::Paused);
    }

    #[test]
    fn a_new_run_starts_in_the_furthest_unlocked_sector() {
        let mut game = Game {
            state: State::MainMenu,
            ..Game::default()
        };
        game.progress.unlocked_sectors[2] = true;

        game.update(FIXED_DT, &Input::default().with_confirm());

        assert_eq!(game.state, State::Playing);
        assert_eq!(game.playing.sector(), 2);
    }

    #[test]
    fn the_pause_menu_can_open_the_settings_page_and_return() {
        let mut game = Game {
            state: State::Paused,
            ..Game::default()
        };
        game.paused.selected = 2;

        game.update(FIXED_DT, &Input::default().with_confirm());
        assert_eq!(game.state, State::Settings);

        game.update(FIXED_DT, &Input::with_pressed(&[Action::Pause]));
        assert_eq!(
            game.state,
            State::Paused,
            "settings return to the pause menu"
        );
    }

    #[test]
    fn finishing_a_level_shows_the_results_screen() {
        use crate::states::level_complete::LevelResult;

        let mut game = Game {
            state: State::Playing,
            ..Game::default()
        };
        game.playing = crate::states::Playing::at_level(
            0,
            ShipId::Platypus,
            crate::settings::Difficulty::Normal,
        );
        game.playing.queue_level_result_for_test(LevelResult {
            sector: 0,
            name: "NEBULA FAJAR",
            score: 900,
            kills: 4,
            damage: 10,
            time: 30.0,
            last: false,
        });

        game.update(FIXED_DT, &Input::default());

        assert_eq!(game.state, State::LevelComplete);
        assert!(
            game.progress.sector_unlocked(1),
            "clearing unlocks the next sector"
        );
    }
}
