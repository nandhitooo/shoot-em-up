//! Shared UI theme, screen geometry and drawing helpers.
//!
//! Every screen draws through these helpers so the palette, spacing and panel
//! style stay identical. All coordinates are the fixed 1280x720 logical space;
//! `main` scales that surface to the window with letterboxing, and [`Viewport`]
//! maps the cursor back into logical space so mouse input keeps working.

use macroquad::prelude::*;

use crate::config;

/// Primary accent: titles, selection bars, highlights.
pub const ACCENT: Color = Color::new(1.0, 0.83, 0.26, 1.0);
/// Dimmer accent for borders and underlines.
pub const ACCENT_DIM: Color = Color::new(0.62, 0.48, 0.14, 1.0);
/// Body text.
pub const TEXT: Color = Color::new(0.94, 0.96, 1.0, 1.0);
/// Secondary text and hints.
pub const MUTED: Color = Color::new(0.63, 0.68, 0.77, 1.0);
/// Panel background.
pub const PANEL: Color = Color::new(0.035, 0.055, 0.10, 0.82);
/// Panel border.
pub const PANEL_EDGE: Color = Color::new(0.28, 0.38, 0.56, 0.55);
/// Warning / damage.
pub const DANGER: Color = Color::new(1.0, 0.34, 0.30, 1.0);
/// Positive state: health, unlocks.
pub const GOOD: Color = Color::new(0.36, 0.94, 0.56, 1.0);

/// Distance the HUD keeps from every screen edge, in logical pixels.
pub const SAFE_MARGIN: f32 = 28.0;
/// Title size.
pub const TITLE_SIZE: f32 = 62.0;
/// Section heading size.
pub const HEADING_SIZE: f32 = 34.0;
/// Body line size.
pub const BODY_SIZE: f32 = 24.0;
/// Fine print size.
pub const SMALL_SIZE: f32 = 18.0;

/// Width of the logical surface.
pub fn width() -> f32 {
    config::LOGICAL_WIDTH as f32
}

/// Height of the logical surface.
pub fn height() -> f32 {
    config::LOGICAL_HEIGHT as f32
}

/// Destination rectangle of the logical surface inside the window, plus the
/// uniform scale between them. The aspect ratio is always preserved, so a
/// fullscreen window shows black bars instead of stretching the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Left edge of the drawn surface, in window pixels.
    pub x: f32,
    /// Top edge of the drawn surface, in window pixels.
    pub y: f32,
    /// Drawn width, in window pixels.
    pub width: f32,
    /// Drawn height, in window pixels.
    pub height: f32,
    /// Window pixels per logical pixel.
    pub scale: f32,
}

impl Viewport {
    /// Maps a window-space point (mouse) into logical coordinates.
    pub fn to_logical(self, point: Vec2) -> Vec2 {
        let scale = self.scale.max(0.000_1);
        vec2((point.x - self.x) / scale, (point.y - self.y) / scale)
    }
}

/// Letterboxes the logical surface into a window of `window` pixels, centred.
pub fn viewport_for(window: Vec2) -> Viewport {
    if window.x <= 0.0 || window.y <= 0.0 {
        return Viewport {
            x: 0.0,
            y: 0.0,
            width: window.x.max(0.0),
            height: window.y.max(0.0),
            scale: 0.000_1,
        };
    }

    let scale = (window.x / width()).min(window.y / height());
    let drawn = vec2(width() * scale, height() * scale);
    Viewport {
        x: (window.x - drawn.x) * 0.5,
        y: (window.y - drawn.y) * 0.5,
        width: drawn.x,
        height: drawn.y,
        scale,
    }
}

/// Letterbox of the current window.
pub fn viewport() -> Viewport {
    viewport_for(vec2(screen_width(), screen_height()))
}

/// Eased fade amount for a screen that has been visible for `age` seconds.
pub fn fade_in(age: f32) -> f32 {
    (age / 0.28).clamp(0.0, 1.0)
}

/// Smoothstep easing, for pulsing elements.
pub fn smooth(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

/// A colour with its alpha replaced.
pub fn with_alpha(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, alpha.clamp(0.0, 1.0))
}

/// Width of `text` at `size`.
pub fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

/// A translucent panel with a thin border and highlighted corners.
pub fn panel(rect: Rect, alpha: f32) {
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        with_alpha(PANEL, PANEL.a * alpha),
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        2.0,
        with_alpha(PANEL_EDGE, alpha),
    );

    let corner = 14.0;
    let mark = with_alpha(ACCENT, alpha * 0.8);
    for (x, y, dx, dy) in [
        (rect.x, rect.y, 1.0, 1.0),
        (rect.x + rect.w, rect.y, -1.0, 1.0),
        (rect.x, rect.y + rect.h, 1.0, -1.0),
        (rect.x + rect.w, rect.y + rect.h, -1.0, -1.0),
    ] {
        draw_line(x, y, x + corner * dx, y, 2.0, mark);
        draw_line(x, y, x, y + corner * dy, 2.0, mark);
    }
}

/// Draws `text` centred on `x`, with its baseline at `y`.
pub fn text_center(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let dims = text_width(text, size);
    draw_text(text, x - dims * 0.5, y, size, color);
}

/// Draws `text` centred horizontally on the logical screen.
pub fn centered(text: &str, y: f32, size: f32, color: Color) {
    text_center(text, width() * 0.5, y, size, color);
}

/// The animated screen title: a soft glow, a slow bob and a pulsing underline.
pub fn title(text: &str, y: f32, time: f32) {
    let bob = (time * 1.6).sin() * 2.0;
    let glow = 0.18 + ((time * 2.2).sin() * 0.5 + 0.5) * 0.16;

    text_center(
        text,
        width() * 0.5,
        y + bob,
        TITLE_SIZE,
        with_alpha(ACCENT, glow),
    );
    text_center(text, width() * 0.5, y + bob, TITLE_SIZE, ACCENT);
    text_center(
        text,
        width() * 0.5,
        y + bob,
        TITLE_SIZE,
        with_alpha(Color::new(1.0, 0.97, 0.86, 1.0), 0.35),
    );

    let underline = 220.0 + (time * 1.8).sin() * 30.0;
    let x = width() * 0.5 - underline * 0.5;
    draw_rectangle(x, y + 16.0, underline, 3.0, with_alpha(ACCENT_DIM, 0.9));
}

/// A section heading with a short accent rule underneath.
pub fn heading(text: &str, y: f32, color: Color) {
    centered(text, y, HEADING_SIZE, color);
}

/// One selectable menu row: panel, accent bar and centred label.
pub fn menu_row(rect: Rect, label: &str, selected: bool, enabled: bool, time: f32) {
    let pulse = 0.55 + ((time * 4.0).sin() * 0.5 + 0.5) * 0.45;

    if selected {
        panel(rect, 1.0);
        draw_rectangle(rect.x, rect.y, 5.0, rect.h, ACCENT);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            1.5,
            with_alpha(ACCENT, pulse * 0.55),
        );
    } else {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.02, 0.03, 0.06, 0.45),
        );
    }

    let color = if !enabled {
        with_alpha(MUTED, 0.55)
    } else if selected {
        ACCENT
    } else {
        TEXT
    };
    text_center(
        label,
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.5 + BODY_SIZE * 0.36,
        BODY_SIZE,
        color,
    );
}

/// A progress bar: dark track, coloured fill, thin outline. `pulse` brightens
/// the fill, used for the low-health warning.
pub fn bar(rect: Rect, ratio: f32, fill: Color, pulse: f32) {
    let ratio = ratio.clamp(0.0, 1.0);
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.02, 0.03, 0.06, 0.9),
    );
    if ratio > 0.0 {
        let lit = Color::new(
            (fill.r * (1.0 + pulse * 0.4)).min(1.0),
            (fill.g * (1.0 + pulse * 0.4)).min(1.0),
            (fill.b * (1.0 + pulse * 0.4)).min(1.0),
            fill.a,
        );
        draw_rectangle(rect.x, rect.y, rect.w * ratio, rect.h, lit);
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w * ratio,
            2.0,
            with_alpha(Color::new(1.0, 1.0, 1.0, 1.0), 0.25),
        );
    }
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        with_alpha(PANEL_EDGE, 1.0),
    );
}

/// Footer hint line, centred near the bottom safe margin.
pub fn footer(text: &str) {
    centered(text, height() - SAFE_MARGIN, SMALL_SIZE, MUTED);
}

/// Input hint pill, used for the control hints on the menus.
pub fn hint(text: &str, x: f32, y: f32) {
    draw_text(text, x, y, SMALL_SIZE, MUTED);
}

/// Fills the whole logical surface with the menu backdrop gradient.
pub fn screen_shade() {
    draw_rectangle(
        0.0,
        0.0,
        width(),
        height(),
        Color::new(0.01, 0.015, 0.035, 0.72),
    );
}

#[cfg(test)]
mod tests {
    use super::{Viewport, viewport_for};
    use macroquad::prelude::{Vec2, vec2};

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn the_logical_size_maps_one_to_one() {
        let view = viewport_for(vec2(1280.0, 720.0));

        assert!(close(view.scale, 1.0));
        assert!(close(view.x, 0.0) && close(view.y, 0.0));
        assert!(close(view.width, 1280.0) && close(view.height, 720.0));
    }

    #[test]
    fn a_larger_sixteen_by_nine_window_scales_uniformly() {
        let view = viewport_for(vec2(1920.0, 1080.0));

        assert!(close(view.scale, 1.5));
        assert!(close(view.x, 0.0) && close(view.y, 0.0));
        assert!(close(view.width, 1920.0) && close(view.height, 1080.0));
    }

    #[test]
    fn a_square_window_letterboxes_top_and_bottom() {
        let view = viewport_for(vec2(1000.0, 1000.0));

        assert!(close(view.scale, 1000.0 / 1280.0));
        assert!(close(view.x, 0.0));
        assert!(close(view.y, (1000.0 - 562.5) * 0.5));
        assert!(close(view.width, 1000.0) && close(view.height, 562.5));
    }

    #[test]
    fn an_ultrawide_window_letterboxes_left_and_right() {
        let view = viewport_for(vec2(2560.0, 1080.0));

        assert!(close(view.scale, 1.5));
        assert!(close(view.x, (2560.0 - 1920.0) * 0.5));
        assert!(close(view.y, 0.0));
    }

    #[test]
    fn the_cursor_maps_back_into_logical_space() {
        let view = viewport_for(vec2(1000.0, 1000.0));

        let top_left = view.to_logical(vec2(view.x, view.y));
        assert!(close(top_left.x, 0.0) && close(top_left.y, 0.0));

        let bottom_right = view.to_logical(vec2(view.x + view.width, view.y + view.height));
        assert!(close(bottom_right.x, 1280.0) && close(bottom_right.y, 720.0));

        let centre = view.to_logical(vec2(500.0, 500.0));
        assert!(close(centre.x, 640.0) && close(centre.y, 360.0));
    }

    #[test]
    fn a_collapsed_window_never_divides_by_zero() {
        let view: Viewport = viewport_for(Vec2::ZERO);
        let mapped = view.to_logical(vec2(10.0, 10.0));

        assert!(mapped.x.is_finite() && mapped.y.is_finite());
    }

    #[test]
    fn fade_in_reaches_full_after_its_ramp() {
        assert!(super::fade_in(0.0) < 0.001);
        assert!(super::fade_in(0.14) < 0.6);
        assert_eq!(super::fade_in(1.0), 1.0);
    }
}
