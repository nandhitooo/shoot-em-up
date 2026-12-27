//! Game states. Each state owns its logic and its rendering.

pub mod boot;
pub mod ending;
pub mod game_over;
pub mod level_complete;
pub mod main_menu;
pub mod paused;
pub mod playing;
pub mod sector_select;
pub mod settings_screen;
pub mod ship_select;

pub use boot::Boot;
pub use ending::Ending;
pub use game_over::GameOver;
pub use level_complete::LevelComplete;
pub use main_menu::MainMenu;
pub use paused::Paused;
pub use playing::Playing;
pub use sector_select::SectorSelect;
pub use settings_screen::SettingsMenu;
pub use ship_select::ShipSelect;

/// Every screen the game can be in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Boot,
    MainMenu,
    ShipSelect,
    SectorSelect,
    Settings,
    Playing,
    Paused,
    LevelComplete,
    Ending,
    GameOver,
}
