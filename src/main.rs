//! Rustplatypus — a side-scrolling shoot 'em up with a 3D presentation.
//!
//! Entry point: window configuration, logging and the render loop. Game logic
//! lives in `game`/`states` and does not depend on the framework.

#![forbid(unsafe_code)]

mod audio;
mod config;
mod entities;
mod game;
mod input;
mod level;
mod paths;
mod render3d;
mod save;
mod settings;
mod states;
mod ui;
mod vfx;

use macroquad::prelude::*;

use crate::game::Game;
use crate::input::Input;

/// Window setup: fixed logical resolution. Fullscreen is a saved setting.
fn window_conf() -> Conf {
    Conf {
        window_title: config::WINDOW_TITLE.to_owned(),
        window_width: config::LOGICAL_WIDTH,
        window_height: config::LOGICAL_HEIGHT,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    env_logger::init();
    log::info!("{} starting", config::WINDOW_TITLE);

    let mut audio = audio::Audio::load().await;
    let mut game = Game::new();
    let mut fullscreen = game.settings().fullscreen;
    set_fullscreen(fullscreen);

    // Everything is drawn into this fixed 1280x720 surface, then blitted into
    // the window with its aspect ratio preserved. Fullscreen shows black bars
    // instead of stretching the game.
    let target = render_target(config::LOGICAL_WIDTH as u32, config::LOGICAL_HEIGHT as u32);
    target.texture.set_filter(FilterMode::Linear);
    render3d::set_render_target(Some(target.clone()));

    loop {
        // Settings can change while the game runs; apply the window mode once.
        let requested_fullscreen = game.settings().fullscreen;
        if requested_fullscreen != fullscreen {
            set_fullscreen(requested_fullscreen);
            fullscreen = requested_fullscreen;
        }

        // Sample input once per rendered frame so every fixed step in this
        // frame sees the same edge-triggered presses.
        let input = Input::poll();

        // Fixed-step logic; drawing happens once per frame with the leftover
        // fraction of a step as the interpolation factor.
        game.advance(get_frame_time(), &input);

        // Audio is an IO boundary: logic queues the effects, the host plays them.
        let volume = game.settings().sfx_volume;
        let music_volume = game.settings().music_volume;
        if let Some(track) = game.drain_music() {
            audio.play_music(track, music_volume);
        }
        audio.set_music_volume(music_volume);
        for sfx in game.drain_sfx() {
            audio.play(sfx, volume);
        }

        // Draw the game into the logical surface.
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            zoom: vec2(
                2.0 / config::LOGICAL_WIDTH as f32,
                -2.0 / config::LOGICAL_HEIGHT as f32,
            ),
            target: vec2(
                config::LOGICAL_WIDTH as f32 * 0.5,
                config::LOGICAL_HEIGHT as f32 * 0.5,
            ),
            ..Default::default()
        });
        clear_background(Color::from_rgba(8, 12, 24, 255));
        game.draw(game.alpha());

        // Blit it into the window, letterboxed and centred.
        set_default_camera();
        clear_background(BLACK);
        let view = ui::viewport();
        draw_texture_ex(
            &target.texture,
            view.x,
            view.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(view.width, view.height)),
                // Render targets are stored upside-down relative to window textures.
                // Flip the logical frame vertically when blitting it to the window.
                flip_y: true,
                ..Default::default()
            },
        );

        next_frame().await;
    }
}
