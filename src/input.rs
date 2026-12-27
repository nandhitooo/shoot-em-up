//! Keyboard and mouse input abstraction.
//!
//! Game logic talks to [`Action`]s and mouse state, never to raw key codes, so
//! bindings can later move to a configurable table (PRD section 5, P1) or gain
//! a gamepad backend without touching the states.

use macroquad::prelude::{
    KeyCode, MouseButton, is_mouse_button_down, is_mouse_button_pressed, mouse_delta_position,
    mouse_position, mouse_wheel, vec2,
};

/// Gameplay actions (PRD section 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Shoot,
    Bomb,
    /// Switch between primary and secondary weapon modes.
    CycleWeapon,
    Pause,
}

/// Every key bound to a gameplay action, per PRD section 5 defaults.
/// Keyboard state can only be queried per key, so polling walks this list.
const BOUND_KEYS: [KeyCode; 16] = [
    KeyCode::W,
    KeyCode::Up,
    KeyCode::S,
    KeyCode::Down,
    KeyCode::A,
    KeyCode::Left,
    KeyCode::D,
    KeyCode::Right,
    KeyCode::Space,
    KeyCode::J,
    KeyCode::B,
    KeyCode::K,
    KeyCode::Q,
    KeyCode::E,
    KeyCode::Escape,
    KeyCode::P,
];

/// Menu confirmation key. Not an [`Action`]: PRD section 5 has no "confirm"
/// binding, and menus are not part of the gameplay action set.
const CONFIRM_KEY: KeyCode = KeyCode::Enter;

/// Maps a key to the action it triggers, using the default bindings:
/// WASD/arrows = move, Space/J = shoot, B/K = bomb, Esc/P = pause.
pub fn action_for(key: KeyCode) -> Option<Action> {
    let action = match key {
        KeyCode::W | KeyCode::Up => Action::MoveUp,
        KeyCode::S | KeyCode::Down => Action::MoveDown,
        KeyCode::A | KeyCode::Left => Action::MoveLeft,
        KeyCode::D | KeyCode::Right => Action::MoveRight,
        KeyCode::Space | KeyCode::J => Action::Shoot,
        KeyCode::B | KeyCode::K => Action::Bomb,
        KeyCode::Q | KeyCode::E => Action::CycleWeapon,
        KeyCode::Escape | KeyCode::P => Action::Pause,
        _ => return None,
    };
    Some(action)
}

/// Input state for a single rendered frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Bitset of actions currently held down.
    down: u16,
    /// Bitset of actions pressed on this frame (edge-triggered).
    just_pressed: u16,
    /// Enter pressed on this frame, used by menu screens.
    confirm: bool,
    /// Cursor position in the fixed logical resolution (y down).
    mouse_position: macroquad::prelude::Vec2,
    /// Cursor movement since the previous frame, for deciding when the player
    /// has taken over with the mouse.
    mouse_delta: macroquad::prelude::Vec2,
    /// Left mouse button currently held.
    left_down: bool,
    /// Left mouse button pressed on this frame.
    left_pressed: bool,
    /// Right mouse button pressed on this frame (bomb).
    right_pressed: bool,
    /// Vertical wheel movement this frame (weapon cycle).
    wheel: f32,
    /// True on the frame F3 was pressed, which toggles the debug overlay.
    debug_overlay: bool,
    /// Digit 1, 2 or 3 pressed this frame, for the debug-only hull picker.
    /// Dropped from release builds together with the picker itself.
    #[cfg(debug_assertions)]
    debug_hull: Option<u8>,
}

impl Input {
    /// Samples the keyboard once per rendered frame.
    pub fn poll() -> Self {
        let mut input = Self::default();

        // The window shows a letterboxed logical surface, so the cursor has to
        // travel back through the same transform the renderer used.
        let view = crate::ui::viewport();
        let (mouse_x, mouse_y) = mouse_position();
        input.mouse_position = view.to_logical(vec2(mouse_x, mouse_y));
        input.mouse_delta = mouse_delta_position() * view.scale;
        input.left_down = is_mouse_button_down(MouseButton::Left);
        input.left_pressed = is_mouse_button_pressed(MouseButton::Left);
        input.right_pressed = is_mouse_button_pressed(MouseButton::Right);
        input.wheel = mouse_wheel().1;

        for key in BOUND_KEYS {
            let Some(action) = action_for(key) else {
                continue;
            };
            if macroquad::input::is_key_down(key) {
                input.down |= action_bit(action);
            }
            if macroquad::input::is_key_pressed(key) {
                input.just_pressed |= action_bit(action);
            }
        }

        input.confirm = macroquad::input::is_key_pressed(CONFIRM_KEY);
        input.debug_overlay = macroquad::input::is_key_pressed(KeyCode::F3);

        #[cfg(debug_assertions)]
        {
            const HULL_KEYS: [KeyCode; 3] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
            input.debug_hull = HULL_KEYS
                .iter()
                .position(|key| macroquad::input::is_key_pressed(*key))
                .map(|slot| slot as u8);
        }

        input
    }

    /// True while the action is held. Two keys bound to the same action are
    /// independent: releasing one keeps the action down if the other is held.
    pub fn is_down(&self, action: Action) -> bool {
        self.down & action_bit(action) != 0
    }

    /// True only on the frame the action was pressed.
    pub fn just_pressed(&self, action: Action) -> bool {
        self.just_pressed & action_bit(action) != 0
    }

    /// True on the frame the menu confirm key (Enter) was pressed.
    pub fn confirm_pressed(&self) -> bool {
        self.confirm
    }

    /// True on the frame F3 was pressed: toggles the debug overlay.
    pub fn debug_overlay_toggled(&self) -> bool {
        self.debug_overlay
    }

    /// Zero-based hull slot from the debug-only 1/2/3 keys, if one was pressed.
    /// The real picker is the ship-select screen; this shortcut exists only in
    /// debug builds.
    #[cfg(debug_assertions)]
    pub fn debug_hull(&self) -> Option<u8> {
        self.debug_hull
    }

    /// Cursor position in logical screen coordinates.
    pub fn mouse_position(&self) -> macroquad::prelude::Vec2 {
        self.mouse_position
    }

    /// True when the cursor moved since the previous frame.
    pub fn mouse_moved(&self) -> bool {
        self.mouse_delta.length_squared() > 0.0
    }

    /// True while the left mouse button is held (fire).
    pub fn left_down(&self) -> bool {
        self.left_down
    }

    /// True on the frame the left mouse button was pressed (menu clicks).
    pub fn left_pressed(&self) -> bool {
        self.left_pressed
    }

    /// True on the frame the weapon should cycle, from Q/E or the mouse wheel.
    pub fn cycle_weapon_pressed(&self) -> bool {
        self.just_pressed(Action::CycleWeapon) || self.wheel.abs() > 0.0
    }

    /// True on the frame a bomb should be used, from B/K or right click.
    pub fn bomb_pressed(&self) -> bool {
        self.just_pressed(Action::Bomb) || self.right_pressed
    }

    /// Builds input with the given actions held, for logic tests.
    #[cfg(test)]
    pub fn with_down(actions: &[Action]) -> Self {
        let mut input = Self::default();
        for action in actions {
            input.down |= action_bit(*action);
        }
        input
    }

    /// Builds input with the given actions pressed this frame, for tests.
    #[cfg(test)]
    pub fn with_pressed(actions: &[Action]) -> Self {
        let mut input = Self::default();
        for action in actions {
            input.just_pressed |= action_bit(*action);
        }
        input
    }

    /// Builds input with the menu confirm key pressed, for menu tests.
    #[cfg(test)]
    pub fn with_confirm(mut self) -> Self {
        self.confirm = true;
        self
    }

    /// Builds input for a cursor state, for mouse-control tests.
    #[cfg(test)]
    pub fn with_mouse(position: macroquad::prelude::Vec2, moved: bool, left_down: bool) -> Self {
        Self {
            mouse_position: position,
            mouse_delta: if moved {
                macroquad::prelude::vec2(1.0, 0.0)
            } else {
                macroquad::prelude::Vec2::ZERO
            },
            left_down,
            ..Self::default()
        }
    }
}

/// One bit per [`Action`], for the bitsets above.
fn action_bit(action: Action) -> u16 {
    1 << action as u16
}

#[cfg(test)]
mod tests {
    use super::Input;

    #[test]
    fn wheel_and_buttons_map_to_gameplay_actions() {
        let wheel = Input {
            wheel: 1.0,
            ..Default::default()
        };
        assert!(wheel.cycle_weapon_pressed(), "wheel cycles weapons");

        let right = Input {
            right_pressed: true,
            ..Default::default()
        };
        assert!(right.bomb_pressed(), "right click drops a bomb");

        let left = Input {
            left_down: true,
            ..Default::default()
        };
        assert!(left.left_down(), "left click is the fire button");
    }
}
