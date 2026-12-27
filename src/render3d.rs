//! 3D presentation layer for the gameplay screen.
//!
//! The simulation still runs on the original flat 2D plane: positions, hitboxes
//! and wave scripts are unchanged. This module only maps those positions into a
//! perspective scene and turns every placeholder rectangle into faceted 3D
//! geometry (ships, orbs, rings and crystals).
//!
//! Keeping every draw here means the entity modules stay small and the whole
//! look can be swapped without touching gameplay code.

use std::sync::{Mutex, OnceLock};

use macroquad::prelude::*;

use crate::config;
use crate::entities::boss::{Boss, BossBeam, BossModel};
use crate::entities::bullet::BulletKind;
use crate::entities::enemy::EnemyKind;
use crate::entities::enemy_bullet::EnemyBulletKind;
use crate::entities::obstacle::{BeamPhase, Obstacle, ObstacleKind};
use crate::entities::pickup::PickupKind;
use crate::entities::player::ShipId;
use crate::level::{Backdrop, SpaceTheme};
use crate::vfx::{ParticleKind, Particles};

/// Camera stands behind the play plane and looks slightly down on it.
const CAMERA_HEIGHT: f32 = 140.0;
const CAMERA_DISTANCE: f32 = 780.0;
const FOV_Y: f32 = 50.0 * std::f32::consts::PI / 180.0;

/// Maps a gameplay position (logical pixels, y down) to the 3D play plane.
pub fn world(position: Vec2, depth: f32) -> Vec3 {
    vec3(
        position.x - config::LOGICAL_WIDTH as f32 * 0.5,
        config::LOGICAL_HEIGHT as f32 * 0.5 - position.y,
        depth,
    )
}

/// Render target the whole scene is drawn into. The host sets it once so the
/// finished 1280x720 frame can be letterboxed onto any window size.
static RENDER_TARGET: OnceLock<Mutex<Option<RenderTarget>>> = OnceLock::new();

/// Points every scene camera at `target`, or back at the window for `None`.
pub fn set_render_target(target: Option<RenderTarget>) {
    let slot = RENDER_TARGET.get_or_init(|| Mutex::new(None));
    if let Ok(mut slot) = slot.lock() {
        *slot = target;
    }
}

/// The configured render target, if any.
fn render_target() -> Option<RenderTarget> {
    RENDER_TARGET
        .get_or_init(|| Mutex::new(None))
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
}

/// Camera used for the whole gameplay scene.
pub fn camera() -> Camera3D {
    Camera3D {
        render_target: render_target(),
        // The camera sits in front of the play plane looking towards -Z. This
        // keeps world +X on the right of the screen (the default look-at basis
        // would mirror the whole battlefield).
        position: vec3(0.0, CAMERA_HEIGHT, CAMERA_DISTANCE),
        target: vec3(0.0, 0.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        fovy: FOV_Y,
        projection: Projection::Perspective,
        z_near: 1.0,
        z_far: 3200.0,
        ..Default::default()
    }
}

/// Switches the renderer to the 3D gameplay camera. `shake` offsets the
/// camera slightly when hits and explosions are happening.
pub fn begin_scene(shake: f32) {
    let mut camera = camera();
    if shake > 0.0 {
        let time = get_time() as f32;
        camera.position.x += (time * 57.0).sin() * shake;
        camera.position.y += (time * 43.0).cos() * shake * 0.7;
        camera.position.z += (time * 71.0).sin() * shake * 0.4;
    }
    set_camera(&camera);
}

/// Restores the 2D camera so the HUD and overlays can be drawn. It targets the
/// same render target as the scene, so overlays are letterboxed too.
pub fn end_scene() {
    set_camera(&Camera2D {
        render_target: render_target(),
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
}

/// World point that projects onto `screen` at the given depth, used to give
/// background stars parallax without squeezing the field towards the centre.
pub fn at_screen_depth(screen: Vec2, depth: f32) -> Vec3 {
    let camera = camera();
    let forward = (camera.target - camera.position).normalize();
    let along = (depth - camera.position.z) / forward.z;
    let centre = camera.position + forward * along;
    let half_height = along * (camera.fovy * 0.5).tan();
    let half_width = half_height * (config::LOGICAL_WIDTH as f32 / config::LOGICAL_HEIGHT as f32);
    let ndc = vec2(
        screen.x / config::LOGICAL_WIDTH as f32 * 2.0 - 1.0,
        1.0 - screen.y / config::LOGICAL_HEIGHT as f32 * 2.0,
    );

    vec3(
        centre.x + ndc.x * half_width,
        centre.y + ndc.y * half_height,
        depth,
    )
}

/// Draws an expanding 3D explosion the player can read at a glance.
pub fn draw_explosion(position: Vec2, progress: f32, radius: f32, tint: [u8; 3]) {
    let progress = progress.clamp(0.0, 1.0);
    let fade = 1.0 - progress;
    let centre = world(position, -4.0);
    let ring_radius = radius * (0.25 + progress * 0.95);
    let color = rgb8(tint, fade);
    let hot = Color::new(1.0, 0.92, 0.65, fade);

    for index in 0..12 {
        let angle = index as f32 * std::f32::consts::TAU / 12.0 + progress * 1.7;
        draw_orb(
            centre + vec3(angle.cos() * ring_radius, angle.sin() * ring_radius, 0.0),
            3.2 * fade + 1.0,
            color,
        );
    }

    draw_orb(centre, radius * 0.42 * fade + 2.0, color);
    draw_orb(centre, radius * 0.24 * fade + 1.0, hot);

    // Shockwave: a thin ring racing ahead of the fireball, scaled by the victim.
    let shock_fade = fade * fade;
    if shock_fade > 0.01 {
        let shock_radius = radius * (0.35 + progress * 1.45);
        let shock = rgb8([255, 238, 196], shock_fade * 0.8);
        let thickness = 1.6 + fade * 1.8;
        for index in 0..28 {
            let angle = index as f32 * std::f32::consts::TAU / 28.0;
            draw_orb(
                centre + vec3(angle.cos() * shock_radius, angle.sin() * shock_radius, 0.0),
                thickness,
                shock,
            );
        }
    }

    // Debris shards: bright slivers thrown out past the fireball.
    let mut shards = MeshBuilder::default();
    for index in 0..10 {
        let angle = index as f32 * std::f32::consts::TAU / 10.0 + 0.4;
        let dir = vec3(angle.cos(), angle.sin(), 0.0);
        let side = vec3(-dir.y, dir.x, 0.0);
        let reach = radius * (0.5 + progress * 1.7);
        let tip = centre + dir * reach;
        let base = tip - dir * (radius * 0.16).max(6.0);
        let colour = rgb8([232, 226, 208], fade * 0.9);
        shards.tri(base + side * 2.6, base - side * 2.6, tip, colour);
    }
    shards.draw();
}

/// Draws the whole particle pool as one mesh: a single draw call per frame.
pub fn draw_particles(particles: &Particles) {
    let mut mesh = MeshBuilder::with_capacity(particles.len() * 12);
    for particle in particles.iter() {
        let life = (particle.age / particle.lifetime).clamp(0.0, 1.0);
        let fade = (1.0 - life).powf(1.4);
        if fade <= 0.01 {
            continue;
        }

        let centre = world(particle.position, -8.0);
        match particle.kind {
            ParticleKind::Debris => {
                let dir = vec3(particle.spin.cos(), particle.spin.sin(), 0.0);
                let side = vec3(-dir.y, dir.x, 0.0);
                let half = particle.size;
                mesh.tri(
                    centre + dir * half,
                    centre - dir * half * 0.6 + side * half * 0.5,
                    centre - dir * half * 0.6 - side * half * 0.5,
                    rgb8(particle.tint, fade),
                );
            }
            ParticleKind::Smoke => {
                // Two stacked translucent quads read as a soft puff.
                let radius = particle.size * (1.0 + life * 1.4);
                particle_quad(&mut mesh, centre, radius, rgb8(particle.tint, fade * 0.12));
                particle_quad(
                    &mut mesh,
                    centre,
                    radius * 0.6,
                    rgb8(particle.tint, fade * 0.18),
                );
            }
            _ => {
                let radius = (particle.size * (0.45 + fade * 0.75)).max(0.8);
                particle_quad(&mut mesh, centre, radius, rgb8(particle.tint, fade));
                if particle.kind == ParticleKind::Flash {
                    particle_quad(
                        &mut mesh,
                        centre + vec3(0.0, 0.0, 1.0),
                        radius * 0.5,
                        Color::new(1.0, 1.0, 1.0, fade),
                    );
                }
            }
        }
    }

    mesh.draw();
}

/// One camera-facing quad, the building block of every round particle.
fn particle_quad(mesh: &mut MeshBuilder, centre: Vec3, radius: f32, color: Color) {
    mesh.quad(
        centre + vec3(-radius, -radius, 0.0),
        centre + vec3(radius, -radius, 0.0),
        centre + vec3(radius, radius, 0.0),
        centre + vec3(-radius, radius, 0.0),
        color,
    );
}

/// Mixes two colours: `t = 0` is `from`, `t = 1` is `to`.
fn blend(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        from.r + (to.r - from.r) * t,
        from.g + (to.g - from.g) * t,
        from.b + (to.b - from.b) * t,
        from.a + (to.a - from.a) * t,
    )
}

/// Converts the palette bytes used by gameplay effects into a colour.
fn rgb8(rgb: [u8; 3], alpha: f32) -> Color {
    Color::new(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
        alpha.clamp(0.0, 1.0),
    )
}

/// Animated 3D space backdrop for the menus: a drifting starfield with the
/// player's ship as a showcase model.
pub fn draw_menu_backdrop(time: f32) {
    let width = config::LOGICAL_WIDTH as f32;
    let height = config::LOGICAL_HEIGHT as f32;
    draw_rectangle(
        0.0,
        0.0,
        width,
        height,
        Color::new(0.015, 0.022, 0.055, 1.0),
    );

    for (x, y, radius, tint) in [
        (
            width * 0.25,
            height * 0.32,
            300.0,
            Color::new(0.20, 0.12, 0.42, 0.12),
        ),
        (
            width * 0.78,
            height * 0.58,
            260.0,
            Color::new(0.10, 0.32, 0.42, 0.10),
        ),
    ] {
        draw_circle(x, y, radius, tint);
        draw_circle(x, y, radius * 0.65, tint);
    }

    begin_scene(0.0);
    for index in 0..80 {
        let x = (index as f32 * 197.0 + time * (12.0 + index as f32 % 17.0)).rem_euclid(width);
        let y = (index as f32 * 131.0 + index as f32 * index as f32 * 1.7) % height;
        let depth = -140.0 - (index % 3) as f32 * 190.0;
        let radius = 1.1 + (index % 3) as f32 * 0.7;
        draw_star(
            vec2(x, y),
            depth,
            radius,
            Color::new(0.82, 0.90, 1.0, 1.0),
            3,
        );
    }
    // Showcase the three hulls in rotation, so the menu shows the roster.
    let hulls = [ShipId::Platypus, ShipId::Kilat, ShipId::Benteng];
    let hull = hulls[(time / 4.0) as usize % hulls.len()];
    draw_player(vec2(width * 0.5, height * 0.71), hull, time, 0.0);
    end_scene();
}

/// Draws the sector's signature backdrop in the sky pass, behind the stars.
///
/// Everything here is deliberately dim: backdrop art must never outshine a
/// bullet, a pickup or a ship. `scroll` is the background's pixel offset so
/// the feature drifts with the same parallax as the starfield.
pub fn draw_backdrop(backdrop: Backdrop, theme: &SpaceTheme, scroll: f32, time: f32) {
    let width = config::LOGICAL_WIDTH as f32;
    let height = config::LOGICAL_HEIGHT as f32;
    let cloud = theme.nebula[0];
    let accent = theme.nebula[1];

    match backdrop {
        Backdrop::Nebula => {
            // Extra soft cloud banks, on top of the base sky.
            for (index, tint) in [(0usize, cloud), (1usize, accent)] {
                let drift =
                    (scroll * 0.22 + index as f32 * 260.0).rem_euclid(width + 420.0) - 210.0;
                let y = height * (0.28 + index as f32 * 0.34);
                for band in 0..3 {
                    let radius = 210.0 - band as f32 * 48.0;
                    let x = drift + band as f32 * 58.0;
                    draw_circle(x, y, radius, rgb8(tint, 0.10));
                }
            }
        }
        Backdrop::AsteroidBelt => {
            // Distant rocks: dark silhouettes drifting far behind the play plane.
            for index in 0..7u32 {
                let speed = 0.10 + (index % 3) as f32 * 0.06;
                let span = width + 300.0;
                let x =
                    (index as f32 * 211.0 + scroll * speed + time * 5.0).rem_euclid(span) - 150.0;
                let y = 60.0 + (index as f32 * 97.0) % (height - 120.0);
                let radius = 16.0 + (index % 4) as f32 * 9.0;
                let spin = time * 0.15 + index as f32;
                draw_poly(x, y, 7, radius, spin, rgb8([70, 74, 92], 0.5));
                draw_poly(x, y, 5, radius * 0.55, -spin, rgb8([36, 38, 52], 0.65));
            }
        }
        Backdrop::GalaxyCore => {
            // A bright core burning low on the horizon, pulsing slowly.
            let cx = width * 0.74;
            let cy = height * 0.42;
            let pulse = 0.9 + (time * 0.5).sin() * 0.1;
            for step in 0..7 {
                let t = step as f32 / 6.0;
                let radius = (150.0 - t * 128.0) * pulse;
                draw_circle(cx, cy, radius, rgb8(accent, 0.04 + t * 0.09));
            }
            draw_circle(cx, cy, 15.0 * pulse, rgb8([255, 246, 214], 0.5));
        }
        Backdrop::IonStorm => {
            // Jagged bolts that flare for a moment, then fade out.
            for index in 0..3u32 {
                let phase = (time * 0.45 + index as f32 * 0.37).fract();
                let life = (1.0 - phase * 2.4).max(0.0);
                if life <= 0.02 {
                    continue;
                }

                let base_x = (index as f32 * 421.0 + scroll * 0.3 + time * 8.0)
                    .rem_euclid(width + 160.0)
                    - 80.0;
                let top = 40.0;
                let bottom = height * (0.46 + index as f32 * 0.12);
                let steps = 7;
                let mut previous = vec2(base_x, top);
                for step in 1..=steps {
                    let t = step as f32 / steps as f32;
                    let jitter = (step as f32 * 12.7 + index as f32).sin() * 34.0;
                    let next = vec2(base_x + jitter, top + (bottom - top) * t);
                    draw_line(
                        previous.x,
                        previous.y,
                        next.x,
                        next.y,
                        2.0,
                        rgb8([168, 204, 255], life * 0.42),
                    );
                    previous = next;
                }
            }
        }
        Backdrop::ShipGraveyard => {
            // Derelict hulls drifting past, dark against the stars.
            for index in 0..4u32 {
                let span = width + 440.0;
                let x =
                    (index as f32 * 331.0 + scroll * 0.18 + time * 4.0).rem_euclid(span) - 220.0;
                let y = 70.0 + (index as f32 * 143.0) % (height - 170.0);
                let length = 130.0 + (index % 3) as f32 * 46.0;
                let tilt = (index as f32 * 0.8).sin() * 0.18;
                let dir = vec2(tilt.cos(), tilt.sin());
                let side = vec2(-dir.y, dir.x);
                let centre = vec2(x, y);
                let nose = centre + dir * length * 0.5;
                let tail = centre - dir * length * 0.5;
                let top = centre + side * length * 0.16;
                let bottom = centre - side * length * 0.16;
                draw_triangle(nose, top, tail, rgb8([46, 52, 64], 0.7));
                draw_triangle(nose, bottom, tail, rgb8([26, 30, 40], 0.75));
                draw_rectangle(x - 7.0, y - 7.0, 14.0, 14.0, rgb8([30, 34, 44], 0.8));
            }
        }
        Backdrop::BlackGate => {
            // A black disc with a thin lensing ring bending the light around it.
            let cx = width * 0.5;
            let cy = height * 0.46;
            let radius = 150.0;
            for ring_index in 0..3 {
                let wobble = (time * 0.4 + ring_index as f32).sin() * 6.0;
                draw_circle_lines(
                    cx,
                    cy,
                    radius * 1.03 + ring_index as f32 * 10.0 + wobble,
                    2.0,
                    rgb8(accent, 0.30 - ring_index as f32 * 0.07),
                );
            }
            draw_circle(cx, cy, radius * 1.02, rgb8([0, 0, 0], 0.55));
            draw_circle(cx, cy, radius, Color::new(0.0, 0.0, 0.0, 1.0));
            draw_circle_lines(cx, cy, radius, 3.0, rgb8(accent, 0.22));
        }
    }
}

/// Draws a small faceted star/glow orb.
pub fn draw_orb(position: Vec3, radius: f32, color: Color) {
    draw_sphere_ex(
        position,
        radius,
        None,
        color,
        DrawSphereParams {
            rings: 6,
            slices: 8,
            ..Default::default()
        },
    );
}

/// Draws a star at a screen-space position and a parallax depth.
pub fn draw_star(screen: Vec2, depth: f32, radius: f32, color: Color, quality: usize) {
    let position = at_screen_depth(screen, depth);
    draw_sphere_ex(
        position,
        radius,
        None,
        color,
        DrawSphereParams {
            rings: quality,
            slices: quality + 2,
            ..Default::default()
        },
    );
}

/// Wing planform, the main silhouette cue at 32 px.
#[derive(Clone, Copy)]
enum WingStyle {
    /// Swept back, the balanced hull.
    Swept,
    /// Long and sharply swept, the fast hull.
    Delta,
    /// Broad and nearly straight, the heavy hull.
    Broad,
}

/// How one ship hull is proportioned and painted.
struct ShipLook {
    /// Overall size multiplier.
    scale: f32,
    /// Wing span multiplier.
    span: f32,
    /// Tail fin height multiplier.
    fin: f32,
    /// Nose length multiplier.
    nose: f32,
    /// Wing planform.
    wing: WingStyle,
    /// Number of engine glows: 1, 2 or 3.
    engines: usize,
    body: Color,
    hot: Color,
    dark: Color,
    steel: Color,
    cockpit: Color,
    engine: Color,
}

/// The three hulls: same faceted construction, different wing planform, nose,
/// engine count and palette, so each reads as its own ship without any binary
/// assets.
fn ship_look(ship: ShipId) -> ShipLook {
    let spec = ship.spec();
    let body = rgb8(spec.palette, 1.0);
    let hot = blend(body, WHITE, 0.45);
    let dark = blend(body, BLACK, 0.62);
    let steel = blend(body, BLACK, 0.35);

    match ship {
        ShipId::Platypus => ShipLook {
            scale: 1.0,
            span: 1.0,
            fin: 1.0,
            nose: 1.0,
            wing: WingStyle::Swept,
            engines: 2,
            body,
            hot,
            dark,
            steel,
            cockpit: Color::new(0.35, 0.92, 1.0, 1.0),
            engine: Color::new(0.30, 0.92, 1.0, 1.0),
        },
        ShipId::Kilat => ShipLook {
            scale: 0.88,
            span: 1.22,
            fin: 1.30,
            nose: 1.45,
            wing: WingStyle::Delta,
            engines: 1,
            body,
            hot,
            dark,
            steel,
            cockpit: Color::new(0.88, 1.0, 1.0, 1.0),
            engine: Color::new(0.45, 0.80, 1.0, 1.0),
        },
        ShipId::Benteng => ShipLook {
            scale: 1.12,
            span: 1.42,
            fin: 0.70,
            nose: 0.80,
            wing: WingStyle::Broad,
            engines: 3,
            body,
            hot,
            dark,
            steel,
            cockpit: Color::new(1.0, 0.86, 0.42, 1.0),
            engine: Color::new(1.0, 0.62, 0.18, 1.0),
        },
    }
}

/// The player ship: a faceted dart with swept wings, a cockpit bubble and
/// twin engine glows. Proportions and paint come from the chosen hull.
pub fn draw_player(position: Vec2, ship: ShipId, time: f32, bank: f32) {
    draw_player_scaled(position, ship, time, bank, 1.0);
}

/// The same ship model at an arbitrary size, for menu previews.
pub fn draw_player_scaled(position: Vec2, ship: ShipId, time: f32, bank: f32, size_scale: f32) {
    let look = ship_look(ship);
    let scale = config::PLAYER_SIZE * 0.68 * look.scale * size_scale;
    let mut centre = world(position, 0.0);
    centre.z += (time * 2.2).sin() * 4.0;

    // A gentle idle sway plus a roll into vertical movement: the ship leans
    // into a climb or a dive. Purely visual; the hitbox never rotates.
    let rotation = Quat::from_rotation_x((time * 1.9).sin() * 0.14 + bank)
        * Quat::from_rotation_y((time * 0.8).sin() * 0.08);

    let orange = look.body;
    let hot = look.hot;
    let dark = look.dark;
    let steel = look.steel;

    let nose = vec3(1.35 * look.nose, 0.0, 0.0);
    let tail = vec3(-1.0, 0.0, 0.0);
    let top = vec3(0.0, 0.42, 0.0);
    let bottom = vec3(0.0, -0.30, 0.0);
    let left = vec3(0.0, 0.0, -0.42);
    let right = vec3(0.0, 0.0, 0.42);

    let mut mesh = MeshBuilder::default();

    // Hull: eight triangular facets, shaded to read as a rounded 3D dart.
    facet(&mut mesh, centre, rotation, scale, nose, top, right, hot);
    facet(
        &mut mesh, centre, rotation, scale, nose, right, bottom, steel,
    );
    facet(&mut mesh, centre, rotation, scale, nose, bottom, left, dark);
    facet(&mut mesh, centre, rotation, scale, nose, left, top, orange);
    facet(&mut mesh, centre, rotation, scale, tail, right, top, dark);
    facet(
        &mut mesh, centre, rotation, scale, tail, bottom, right, dark,
    );
    facet(&mut mesh, centre, rotation, scale, tail, left, bottom, dark);
    facet(&mut mesh, centre, rotation, scale, tail, top, left, steel);

    // Wing pair; thin prisms keep visible thickness from any angle. The tip
    // position is what makes the three hulls read differently at 32 px.
    let tip_x = match look.wing {
        WingStyle::Swept => -0.42,
        WingStyle::Delta => -0.98,
        WingStyle::Broad => 0.10,
    };
    wing(
        &mut mesh, centre, rotation, scale, -1.0, look.span, tip_x, orange, dark, hot,
    );
    wing(
        &mut mesh, centre, rotation, scale, 1.0, look.span, tip_x, orange, dark, hot,
    );

    // Tail fin.
    let fin_a = vec3(-0.55, 0.10, 0.0);
    let fin_b = vec3(-0.18, 0.95 * look.fin, 0.0);
    let fin_c = vec3(0.35, 0.20, 0.0);
    facet(&mut mesh, centre, rotation, scale, fin_a, fin_b, fin_c, hot);

    mesh.draw();

    // Cockpit bubble.
    let cockpit = centre + rotation * (vec3(0.30, 0.24, 0.0) * scale);
    draw_orb(cockpit, scale * 0.22, look.cockpit);
    draw_orb(cockpit, scale * 0.11, Color::new(0.92, 1.0, 1.0, 1.0));

    // Engines and their glow trails: one, two or three depending on the hull.
    let engine_lanes: &[f32] = match look.engines {
        1 => &[0.0],
        2 => &[-0.20, 0.20],
        _ => &[-0.30, 0.0, 0.30],
    };
    for lane in engine_lanes {
        let lane = *lane;
        let engine = centre + rotation * (vec3(-0.92, 0.0, lane) * scale);
        let inner = centre + rotation * (vec3(-1.55, 0.0, lane) * scale);
        draw_orb(engine, scale * 0.18, look.engine);
        draw_orb(inner, scale * 0.10, Color::new(0.93, 1.0, 1.0, 1.0));
        draw_line_3d(
            engine,
            centre + rotation * (vec3(-2.2, 0.0, lane) * scale),
            blend(look.engine, Color::new(1.0, 1.0, 1.0, 0.75), 0.35),
        );

        // Flickering exhaust plume, so the thruster reads as a live flame.
        let flicker = 0.75 + (time * 26.0 + lane * 7.0).sin() * 0.25;
        for step in 0..3 {
            let t = step as f32 / 2.0;
            let at = inner - rotation * (vec3(scale * (0.20 + t * 0.70), 0.0, 0.0));
            let radius = (scale * (0.17 - t * 0.05) * (flicker + t * 0.25)).max(1.0);
            let alpha = 0.8 - t * 0.32;
            draw_orb(at, radius, Color::new(1.0, 0.58 + t * 0.22, 0.16, alpha));
        }
    }
}

/// One triangular hull facet, transformed from ship space into world space.
#[allow(clippy::too_many_arguments)]
fn facet(
    mesh: &mut MeshBuilder,
    centre: Vec3,
    rotation: Quat,
    scale: f32,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    color: Color,
) {
    mesh.tri(
        centre + rotation * (a * scale),
        centre + rotation * (b * scale),
        centre + rotation * (c * scale),
        color,
    );
}

/// A thin swept wing built as a triangular prism.
#[allow(clippy::too_many_arguments)]
fn wing(
    mesh: &mut MeshBuilder,
    centre: Vec3,
    rotation: Quat,
    scale: f32,
    side: f32,
    span: f32,
    tip_x: f32,
    top_color: Color,
    bottom_color: Color,
    edge_color: Color,
) {
    let root_front = vec3(0.22, 0.0, side * 0.20);
    let root_back = vec3(-0.70, 0.0, side * 0.18);
    let tip = vec3(tip_x, 0.0, side * 1.10 * span);
    let thickness = vec3(0.0, 0.055, 0.0);

    let top = [
        root_front + thickness,
        root_back + thickness,
        tip + thickness,
    ];
    let bottom = [
        root_front - thickness,
        root_back - thickness,
        tip - thickness,
    ];

    facet(
        mesh, centre, rotation, scale, top[0], top[1], top[2], top_color,
    );
    facet(
        mesh,
        centre,
        rotation,
        scale,
        bottom[0],
        bottom[2],
        bottom[1],
        bottom_color,
    );

    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
        mesh.quad(
            centre + rotation * (top[a] * scale),
            centre + rotation * (bottom[a] * scale),
            centre + rotation * (bottom[b] * scale),
            centre + rotation * (top[b] * scale),
            edge_color,
        );
    }
}

/// How one enemy hull is shaped. The roster shares the faceted construction
/// but every kind gets its own proportions and ornaments, so silhouettes differ.
struct EnemyLook {
    nose: f32,
    tail: f32,
    top: f32,
    bottom: f32,
    front: f32,
    back: f32,
    /// Number of glowing orbs orbiting the hull.
    ring: usize,
    /// Size of the central eye.
    core: f32,
    /// Draw the up/down tail fins.
    fins: bool,
    /// Draw side pods.
    pods: bool,
    /// Draw forward spikes.
    spikes: bool,
}

/// Silhouette table for the enemy roster.
fn enemy_look(kind: EnemyKind) -> EnemyLook {
    match kind {
        EnemyKind::Scout => EnemyLook {
            nose: 1.35,
            tail: 0.95,
            top: 0.58,
            bottom: 0.58,
            front: 0.46,
            back: 0.46,
            ring: 10,
            core: 0.20,
            fins: true,
            pods: false,
            spikes: false,
        },
        EnemyKind::Weaver => EnemyLook {
            nose: 1.55,
            tail: 1.10,
            top: 0.48,
            bottom: 0.48,
            front: 0.36,
            back: 0.36,
            ring: 8,
            core: 0.18,
            fins: true,
            pods: false,
            spikes: false,
        },
        EnemyKind::Hunter => EnemyLook {
            nose: 1.15,
            tail: 0.85,
            top: 0.62,
            bottom: 0.62,
            front: 0.52,
            back: 0.52,
            ring: 6,
            core: 0.22,
            fins: true,
            pods: false,
            spikes: false,
        },
        EnemyKind::Gunner => EnemyLook {
            nose: 1.15,
            tail: 0.90,
            top: 0.66,
            bottom: 0.66,
            front: 0.58,
            back: 0.58,
            ring: 12,
            core: 0.22,
            fins: false,
            pods: true,
            spikes: false,
        },
        EnemyKind::Diver => EnemyLook {
            nose: 1.90,
            tail: 0.75,
            top: 0.38,
            bottom: 0.38,
            front: 0.30,
            back: 0.30,
            ring: 4,
            core: 0.16,
            fins: true,
            pods: false,
            spikes: true,
        },
        EnemyKind::Bomber => EnemyLook {
            nose: 1.05,
            tail: 1.00,
            top: 0.76,
            bottom: 0.76,
            front: 0.72,
            back: 0.72,
            ring: 6,
            core: 0.24,
            fins: false,
            pods: true,
            spikes: false,
        },
        EnemyKind::Tank => EnemyLook {
            nose: 1.00,
            tail: 1.10,
            top: 0.82,
            bottom: 0.82,
            front: 0.82,
            back: 0.82,
            ring: 0,
            core: 0.26,
            fins: false,
            pods: true,
            spikes: false,
        },
        EnemyKind::Carrier => EnemyLook {
            nose: 1.30,
            tail: 1.45,
            top: 0.70,
            bottom: 0.70,
            front: 0.92,
            back: 0.92,
            ring: 14,
            core: 0.20,
            fins: true,
            pods: true,
            spikes: false,
        },
        EnemyKind::Drone => EnemyLook {
            nose: 1.00,
            tail: 0.65,
            top: 0.45,
            bottom: 0.45,
            front: 0.42,
            back: 0.42,
            ring: 3,
            core: 0.24,
            fins: false,
            pods: false,
            spikes: false,
        },
    }
}

/// Enemy fighter: a faceted alien diamond with glowing ring orbs and fins.
///
/// `kind` picks the hull palette, proportions and hitbox scale, `flash` blends
/// the hull towards white for a non-lethal hit, and `charge` pulses a diver
/// while it telegraphs its dash.
pub fn draw_enemy(position: Vec2, kind: EnemyKind, flash: f32, charge: f32, time: f32) {
    let stats = kind.stats();
    let look = enemy_look(kind);
    let charge = charge.clamp(0.0, 1.0);
    let pulse = 1.0 + charge * 0.16 * (time * 22.0).sin().abs();
    let scale = stats.size * 0.62 * pulse;
    let mut centre = world(position, 0.0);
    centre.z += (time * 2.6 + position.x * 0.01).sin() * 5.0;

    let rotation = Quat::from_rotation_z((time * 1.6 + position.y * 0.01).sin() * 0.18)
        * Quat::from_rotation_y((time * 1.1 + position.x * 0.02).cos() * 0.12);

    let (rim, dark) = match kind {
        EnemyKind::Scout => (
            Color::new(1.0, 0.48, 0.42, 1.0),
            Color::new(0.34, 0.06, 0.09, 1.0),
        ),
        EnemyKind::Weaver => (
            Color::new(0.88, 0.58, 1.0, 1.0),
            Color::new(0.20, 0.07, 0.38, 1.0),
        ),
        EnemyKind::Hunter => (
            Color::new(1.0, 0.70, 0.32, 1.0),
            Color::new(0.30, 0.14, 0.04, 1.0),
        ),
        EnemyKind::Gunner => (
            Color::new(0.42, 0.82, 1.0, 1.0),
            Color::new(0.04, 0.13, 0.32, 1.0),
        ),
        EnemyKind::Diver => (
            Color::new(1.0, 0.90, 0.40, 1.0),
            Color::new(0.36, 0.26, 0.03, 1.0),
        ),
        EnemyKind::Bomber => (
            Color::new(0.55, 1.0, 0.65, 1.0),
            Color::new(0.05, 0.28, 0.13, 1.0),
        ),
        EnemyKind::Tank => (
            Color::new(0.78, 0.84, 0.90, 1.0),
            Color::new(0.14, 0.17, 0.20, 1.0),
        ),
        EnemyKind::Carrier => (
            Color::new(1.0, 0.66, 0.78, 1.0),
            Color::new(0.34, 0.07, 0.16, 1.0),
        ),
        EnemyKind::Drone => (
            Color::new(0.92, 0.97, 1.0, 1.0),
            Color::new(0.24, 0.30, 0.38, 1.0),
        ),
    };

    // Hit flash: blend the hull and rim towards white while the timer runs.
    let heat = (flash / config::ENEMY_HIT_FLASH_TIME).clamp(0.0, 1.0);
    let hit_tint = Color::new(1.0, 0.97, 0.90, 1.0);
    let body = blend(rgb8(stats.tint, 1.0), hit_tint, heat);
    let rim = blend(rim, hit_tint, heat);
    // A telegraphing diver glows hotter instead of flashing white.
    let rim = blend(rim, Color::new(1.0, 0.92, 0.35, 1.0), charge * 0.6);

    let nose = vec3(-look.nose, 0.0, 0.0);
    let tail = vec3(look.tail, 0.0, 0.0);
    let top = vec3(0.0, look.top, 0.0);
    let bottom = vec3(0.0, -look.bottom, 0.0);
    let front = vec3(0.0, 0.0, look.front);
    let back = vec3(0.0, 0.0, -look.back);

    let mut mesh = MeshBuilder::default();
    facet(&mut mesh, centre, rotation, scale, nose, top, front, rim);
    facet(
        &mut mesh, centre, rotation, scale, nose, front, bottom, body,
    );
    facet(&mut mesh, centre, rotation, scale, nose, bottom, back, dark);
    facet(&mut mesh, centre, rotation, scale, nose, back, top, body);
    facet(&mut mesh, centre, rotation, scale, tail, front, top, dark);
    facet(
        &mut mesh, centre, rotation, scale, tail, bottom, front, dark,
    );
    facet(&mut mesh, centre, rotation, scale, tail, back, bottom, dark);
    facet(&mut mesh, centre, rotation, scale, tail, top, back, body);

    if look.fins {
        // Two fins give each fighter a recognisable silhouette.
        let fin = [
            vec3(-0.05, 0.48, 0.0),
            vec3(-0.70, 1.05, 0.0),
            vec3(0.45, 0.34, 0.0),
        ];
        facet(
            &mut mesh, centre, rotation, scale, fin[0], fin[1], fin[2], rim,
        );
        let fin_down = [
            vec3(-0.05, -0.48, 0.0),
            vec3(0.45, -0.34, 0.0),
            vec3(-0.70, -1.05, 0.0),
        ];
        facet(
            &mut mesh,
            centre,
            rotation,
            scale,
            fin_down[0],
            fin_down[1],
            fin_down[2],
            rim,
        );
    }
    mesh.draw();

    if look.spikes {
        // Forward needles: the diver's tell before it lunges.
        let root = centre + rotation * (vec3(-0.55, 0.0, 0.0) * scale);
        for (x, y, z) in [
            (-1.75, 0.55, 0.0),
            (-1.75, -0.55, 0.0),
            (-1.55, 0.0, 0.62),
            (-1.55, 0.0, -0.62),
        ] {
            draw_line_3d(root, centre + rotation * (vec3(x, y, z) * scale), rim);
        }
    }

    // Ring of glowing orbs around the hull (reads clearly as 3D).
    for index in 0..look.ring {
        let angle = time * 1.8 + index as f32 * std::f32::consts::TAU / look.ring as f32;
        let local = vec3(0.10, 0.82 * angle.sin(), 0.82 * angle.cos());
        draw_orb(centre + rotation * (local * scale), scale * 0.10, rim);
    }

    if look.pods {
        // Side pods: bulkier hulls carry visible equipment.
        for side in [-1.0, 1.0] {
            let pod = centre + rotation * (vec3(0.05, 0.0, side * 0.95) * scale);
            draw_orb(pod, scale * 0.15, rim);
            draw_orb(pod, scale * 0.07, dark);
        }
    }

    // Central eye/core.
    draw_orb(
        centre + rotation * (vec3(-0.28, 0.12, 0.0) * scale),
        scale * look.core,
        Color::new(1.0, 0.96, 0.75, 1.0),
    );
    draw_orb(
        centre + rotation * (vec3(-0.28, 0.12, 0.0) * scale),
        scale * look.core * 0.45,
        Color::new(1.0, 0.28, 0.18, 1.0),
    );
}

/// A hazard in the world: asteroid, space mine, laser gate or wreck wall.
pub fn draw_obstacle(obstacle: &Obstacle, time: f32) {
    match obstacle.kind() {
        ObstacleKind::Asteroid => draw_asteroid(obstacle),
        ObstacleKind::SpaceMine => draw_mine(obstacle, time),
        ObstacleKind::LaserGate => draw_laser_gate(obstacle, time),
        ObstacleKind::WreckWall => draw_wreck_wall(obstacle),
    }
}

/// A jagged, slowly tumbling rock. Craters are offset by the spin so the
/// rotation reads even though the silhouette is nearly round.
fn draw_asteroid(obstacle: &Obstacle) {
    let centre = world(obstacle.position(), 0.0);
    let radius = obstacle.size() * 0.5;
    let spin = obstacle.rotation();
    let rock = Color::new(0.40, 0.35, 0.33, 1.0);
    let dark = Color::new(0.17, 0.14, 0.14, 1.0);
    let lit = Color::new(0.64, 0.56, 0.48, 1.0);

    draw_orb(centre, radius, rock);

    // Jagged rim: uneven spikes around the edge, carried by the spin.
    for index in 0..9 {
        let angle = spin + index as f32 * std::f32::consts::TAU / 9.0;
        let reach = radius * (1.05 + ((index * 7) % 5) as f32 * 0.05);
        draw_line_3d(
            centre,
            centre + vec3(angle.cos() * reach, angle.sin() * reach, 0.0),
            lit,
        );
    }

    // Cracks appear as the rock takes hits, so damage is readable.
    let max_health = if obstacle.size() >= config::ASTEROID_LARGE_SIZE {
        config::ASTEROID_LARGE_HEALTH
    } else {
        config::ASTEROID_SMALL_HEALTH
    };
    let wear = 1.0 - (obstacle.health() as f32 / max_health as f32).clamp(0.0, 1.0);
    for index in 0..3 {
        if wear <= 0.0 {
            break;
        }
        let angle = spin * 1.7 + index as f32 * 2.1;
        let inner = radius * 0.18;
        let outer = radius * (0.55 + 0.3 * wear);
        draw_line_3d(
            centre + vec3(angle.cos() * inner, angle.sin() * inner, 4.0),
            centre + vec3(angle.cos() * outer, angle.sin() * outer, 4.0),
            dark,
        );
    }

    // Craters.
    for (dx, dy, scale) in [
        (0.34, 0.22, 0.26),
        (-0.30, -0.18, 0.18),
        (0.05, -0.38, 0.13),
    ] {
        let local = vec3(dx * radius, dy * radius, 3.0);
        let rotated = vec3(
            local.x * spin.cos() - local.y * spin.sin(),
            local.x * spin.sin() + local.y * spin.cos(),
            local.z,
        );
        draw_orb(centre + rotated, radius * scale, dark);
    }
}

/// A spiked mine. Its core blinks faster as the fuse runs down, so the player
/// can tell when it is about to go off.
fn draw_mine(obstacle: &Obstacle, time: f32) {
    let centre = world(obstacle.position(), 0.0);
    let radius = obstacle.size() * 0.5;
    let danger = if obstacle.armed() {
        let urgency = 1.0 - (obstacle.fuse() / config::MINE_ARM_DELAY).clamp(0.0, 1.0);
        (time * (10.0 + 24.0 * urgency)).sin() * 0.5 + 0.5
    } else {
        0.18
    };

    let body = Color::new(0.20, 0.24, 0.28, 1.0);
    let rim = Color::new(0.38, 0.44, 0.50, 1.0);
    draw_orb(centre, radius, body);
    draw_orb(centre, radius * 0.62, rim);

    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0 + time * 0.5;
        let root = centre + vec3(angle.cos() * radius * 0.6, angle.sin() * radius * 0.6, 0.0);
        let tip = centre + vec3(angle.cos() * radius * 1.4, angle.sin() * radius * 1.4, 0.0);
        draw_line_3d(root, tip, rim);
    }

    let core = Color::new(1.0, 0.22 + 0.28 * danger, 0.12, 1.0);
    draw_orb(
        centre + vec3(0.0, 0.0, radius * 0.4),
        radius * (0.20 + 0.12 * danger),
        core,
    );
}

/// Two emitters with a beam between them: dark dotted column while off,
/// flashing amber while it warns, hot red while it is live.
fn draw_laser_gate(obstacle: &Obstacle, time: f32) {
    let x = obstacle.position().x;
    let height = config::LOGICAL_HEIGHT as f32;
    let phase = obstacle.beam_phase();
    let progress = obstacle.beam_progress();

    let lamp = match phase {
        BeamPhase::Off => Color::new(0.45, 0.50, 0.60, 1.0),
        BeamPhase::Warning => Color::new(1.0, 0.76, 0.26, 1.0),
        BeamPhase::On => Color::new(1.0, 0.18, 0.22, 1.0),
    };

    for y in [14.0, height - 14.0] {
        let point = world(vec2(x, y), 0.0);
        draw_orb(point, 24.0, Color::new(0.16, 0.18, 0.24, 1.0));
        draw_orb(point, 14.0, Color::new(0.42, 0.46, 0.56, 1.0));
        draw_orb(point + vec3(0.0, 0.0, 8.0), 7.0, lamp);
    }

    let steps = 18;
    for index in 0..steps {
        let y = 24.0 + (height - 48.0) * index as f32 / (steps - 1) as f32;
        let point = world(vec2(x, y), -2.0);
        match phase {
            BeamPhase::Off => {
                if index % 3 == 0 {
                    draw_orb(point, 1.6, Color::new(0.45, 0.50, 0.60, 0.30));
                }
            }
            BeamPhase::Warning => {
                // Alternating dots make the warning read as a flashing hazard.
                let on = ((time * 9.0) as i32 + index) % 2 == 0;
                let color = if on {
                    Color::new(1.0, 0.78, 0.28, 0.95)
                } else {
                    Color::new(1.0, 0.55, 0.12, 0.35)
                };
                draw_orb(point, 2.2 + 1.6 * progress, color);
            }
            BeamPhase::On => {
                draw_orb(point, 4.2, Color::new(1.0, 0.14, 0.18, 0.80));
                draw_orb(point, 2.1, Color::new(1.0, 0.80, 0.58, 1.0));
            }
        }
    }
}

/// A riveted metal wall with a lit gap. Panels alternate in shade so the wall
/// does not read as a flat rectangle.
fn draw_wreck_wall(obstacle: &Obstacle) {
    let steel = Color::new(0.30, 0.33, 0.38, 1.0);
    let dark = Color::new(0.15, 0.17, 0.21, 1.0);
    let rust = Color::new(0.44, 0.30, 0.22, 1.0);
    let glow = Color::new(1.0, 0.46, 0.32, 0.95);

    let segments = obstacle.wall_segments();
    let mut mesh = MeshBuilder::default();

    for segment in segments {
        if segment.h <= 0.5 {
            continue;
        }

        let x0 = segment.x;
        let x1 = segment.x + segment.w;
        let y0 = segment.y;
        let y1 = segment.y + segment.h;

        // Front and back faces give the wall visible depth.
        for depth in [12.0, -12.0] {
            mesh.quad(
                world(vec2(x0, y0), depth),
                world(vec2(x1, y0), depth),
                world(vec2(x1, y1), depth),
                world(vec2(x0, y1), depth),
                steel,
            );
        }

        // Horizontal seams, one per panel.
        let panels = ((segment.h / 44.0).ceil() as i32).max(1);
        let step = segment.h / panels as f32;
        for index in 1..panels {
            let y = y0 + step * index as f32;
            mesh.quad(
                world(vec2(x0, y - 2.0), 13.0),
                world(vec2(x1, y - 2.0), 13.0),
                world(vec2(x1, y + 2.0), 13.0),
                world(vec2(x0, y + 2.0), 13.0),
                dark,
            );
        }

        // A rust streak down the middle of the wall.
        let mid = (x0 + x1) * 0.5;
        mesh.quad(
            world(vec2(mid - 5.0, y0), 13.0),
            world(vec2(mid + 5.0, y0), 13.0),
            world(vec2(mid + 5.0, y1), 13.0),
            world(vec2(mid - 5.0, y1), 13.0),
            rust,
        );
    }
    mesh.draw();

    // Bright lip on both sides of the opening, so the gap is obvious.
    let (centre, gap) = obstacle.gap();
    let x0 = obstacle.position().x - obstacle.size() * 0.5;
    let x1 = x0 + obstacle.size();
    let height = config::LOGICAL_HEIGHT as f32;
    for edge in [centre - gap * 0.5, centre + gap * 0.5] {
        if edge > 0.0 && edge < height {
            draw_line_3d(
                world(vec2(x0, edge), 14.0),
                world(vec2(x1, edge), 14.0),
                glow,
            );
        }
    }
}

/// Boss: one silhouette per model, brightened per phase, flashing white on a
/// non-lethal hit and glowing while it winds up an attack.
pub fn draw_boss(boss: &Boss, time: f32) {
    let centre = world(boss.position(), 0.0);
    let half = boss.size() * 0.5;
    let phase = boss.phase();
    let heat = (boss.hit_flash() / config::ENEMY_HIT_FLASH_TIME).clamp(0.0, 1.0);
    let charge = boss.telegraph().clamp(0.0, 1.0);
    let (base, rim) = boss_palette(boss.model(), phase);

    let white = Color::new(1.0, 0.97, 0.90, 1.0);
    let base = blend(base, white, heat);
    let rim = blend(rim, white, heat);
    // The wind-up glow is the boss telling the player what is coming.
    let rim = blend(rim, Color::new(1.0, 0.90, 0.30, 1.0), charge * 0.55);

    match boss.model() {
        BossModel::MataFajar => draw_sun_boss(centre, half, base, rim, time),
        BossModel::PenjelajahSabuk => draw_cruiser_boss(centre, half, base, rim, time),
        BossModel::JantungGalaksi => draw_crystal_boss(centre, half, base, rim, time),
        BossModel::RatuPetir => draw_lightning_boss(centre, half, base, rim, time),
        BossModel::KapalInduk => draw_carrier_boss(centre, half, base, rim, time),
        BossModel::PenjagaSingularitas => draw_singularity_boss(centre, half, base, rim, time),
    }

    // Phase-change shield: a bright flickering ring around the boss.
    if boss.invulnerable() {
        let flicker = (time * 20.0).sin() * 0.5 + 0.5;
        ring(
            centre,
            half.x * 1.3,
            0.35 + flicker * 0.3,
            time * 2.0,
            16,
            Color::new(1.0, 1.0, 1.0, 0.45 + 0.45 * flicker),
        );
    }

    // A dash leaves a hot streak behind the boss.
    if boss.dashing() {
        for index in 0..8 {
            let x = half.x + index as f32 * 18.0;
            draw_orb(
                centre + vec3(x, 0.0, 0.0),
                (8.0 - index as f32).max(1.0),
                Color::new(1.0, 0.55, 0.25, 0.55),
            );
        }
    }
}

/// Body and rim colours of each boss silhouette, brightened per phase.
fn boss_palette(model: BossModel, phase: u32) -> (Color, Color) {
    let (base, rim) = match model {
        BossModel::MataFajar => (
            Color::new(0.62, 0.14, 0.10, 1.0),
            Color::new(1.0, 0.62, 0.24, 1.0),
        ),
        BossModel::PenjelajahSabuk => (
            Color::new(0.30, 0.30, 0.24, 1.0),
            Color::new(0.86, 0.78, 0.52, 1.0),
        ),
        BossModel::JantungGalaksi => (
            Color::new(0.06, 0.26, 0.34, 1.0),
            Color::new(0.40, 0.95, 1.0, 1.0),
        ),
        BossModel::RatuPetir => (
            Color::new(0.26, 0.10, 0.44, 1.0),
            Color::new(0.82, 0.62, 1.0, 1.0),
        ),
        BossModel::KapalInduk => (
            Color::new(0.36, 0.18, 0.10, 1.0),
            Color::new(1.0, 0.70, 0.40, 1.0),
        ),
        BossModel::PenjagaSingularitas => (
            Color::new(0.05, 0.04, 0.10, 1.0),
            Color::new(0.86, 0.34, 1.0, 1.0),
        ),
    };

    let boost = 1.0 + 0.22 * (phase.saturating_sub(1)) as f32;
    (shade(base, boost), shade(rim, boost))
}

/// Spiked sun: a hot core, uneven radial spikes and two orbital rings.
fn draw_sun_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    let radius = half.y * 0.55;
    draw_sphere_ex(
        centre,
        radius,
        None,
        base,
        DrawSphereParams {
            rings: 10,
            slices: 14,
            ..Default::default()
        },
    );

    let mut mesh = MeshBuilder::default();
    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0 + time * 0.15;
        let direction = vec3(angle.cos(), angle.sin(), 0.0);
        let long = if index % 2 == 0 { 2.25 } else { 1.65 };
        spike(
            &mut mesh,
            centre,
            direction,
            radius * 0.9,
            radius * long,
            radius * 0.22,
            rim,
        );
    }
    spike(
        &mut mesh,
        centre,
        vec3(-1.0, 0.0, 0.0),
        radius * 0.9,
        radius * 2.6,
        radius * 0.2,
        rim,
    );
    mesh.draw();

    ring(centre, half.x * 0.95, 0.22, time * 0.7, 18, rim);
    ring(
        centre,
        half.x * 1.1,
        1.15,
        -time * 0.55,
        20,
        shade(base, 1.6),
    );
    draw_orb(centre, half.y * 0.18, Color::new(1.0, 0.96, 0.72, 1.0));
}

/// Cruiser: a long octahedral hull with side pods and four tail engines.
fn draw_cruiser_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    let mut mesh = MeshBuilder::default();
    let nose = vec3(-half.x, 0.0, 0.0);
    let tail = vec3(half.x * 0.85, 0.0, 0.0);
    let top = vec3(0.0, half.y * 0.55, 0.0);
    let bottom = vec3(0.0, -half.y * 0.45, 0.0);
    let front = vec3(0.0, 0.0, half.y * 0.45);
    let back = vec3(0.0, 0.0, -half.y * 0.45);

    for (a, b, c, color) in [
        (nose, top, front, rim),
        (nose, front, bottom, base),
        (nose, bottom, back, shade(base, 0.7)),
        (nose, back, top, base),
        (tail, front, top, shade(base, 0.85)),
        (tail, bottom, front, shade(base, 0.6)),
        (tail, back, bottom, base),
        (tail, top, back, shade(base, 0.8)),
    ] {
        mesh.tri(centre + a, centre + b, centre + c, color);
    }
    mesh.draw();

    for side in [-1.0, 1.0] {
        draw_orb(
            centre + vec3(half.x * 0.1, 0.0, side * half.y * 0.85),
            half.y * 0.22,
            rim,
        );
    }
    for lane in [-0.5, -0.17, 0.17, 0.5] {
        let flicker = 0.6 + 0.4 * (time * 9.0 + lane * 3.0).sin().abs();
        draw_orb(
            centre + vec3(half.x * 0.9, 0.0, lane * half.y),
            half.y * 0.13 * flicker,
            Color::new(0.65, 0.90, 1.0, 1.0),
        );
    }
}

/// Crystal heart: a tall bipyramid with orbiting shards.
fn draw_crystal_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    let mut mesh = MeshBuilder::default();
    let top = vec3(0.0, half.y, 0.0);
    let bottom = vec3(0.0, -half.y, 0.0);
    let radius = half.x * 0.62;

    for index in 0..6 {
        let a = index as f32 * std::f32::consts::TAU / 6.0 + time * 0.25;
        let b = (index + 1) as f32 * std::f32::consts::TAU / 6.0 + time * 0.25;
        let pa = vec3(a.cos() * radius, 0.0, a.sin() * radius);
        let pb = vec3(b.cos() * radius, 0.0, b.sin() * radius);
        mesh.tri(centre + top, centre + pa, centre + pb, rim);
        mesh.tri(centre + bottom, centre + pb, centre + pa, base);
    }
    mesh.draw();

    for index in 0..6 {
        let angle = time * 1.4 + index as f32 * std::f32::consts::TAU / 6.0;
        draw_orb(
            centre
                + vec3(
                    angle.cos() * half.x * 1.05,
                    (time * 0.8 + index as f32).sin() * half.y * 0.45,
                    angle.sin() * half.x * 0.9,
                ),
            half.x * 0.09,
            rim,
        );
    }
    draw_orb(centre, half.x * 0.2, Color::new(0.85, 1.0, 1.0, 1.0));
}

/// Lightning queen: a crowned core with twin forward lances and crackling arcs.
fn draw_lightning_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    draw_sphere_ex(
        centre,
        half.y * 0.5,
        None,
        base,
        DrawSphereParams {
            rings: 8,
            slices: 12,
            ..Default::default()
        },
    );

    let mut mesh = MeshBuilder::default();
    for index in 0..5 {
        let x = (index as f32 - 2.0) * half.x * 0.28;
        spike(
            &mut mesh,
            centre + vec3(x, half.y * 0.25, 0.0),
            vec3(0.0, 1.0, 0.0),
            0.0,
            half.y * 0.6,
            half.x * 0.09,
            rim,
        );
    }
    for side in [-1.0, 1.0] {
        spike(
            &mut mesh,
            centre + vec3(-half.x * 0.35, side * half.y * 0.35, 0.0),
            vec3(-1.0, 0.0, 0.0),
            0.0,
            half.x * 0.95,
            half.x * 0.11,
            rim,
        );
    }
    mesh.draw();

    for index in 0..4 {
        let sway = (time * 3.0 + index as f32 * 1.7).sin();
        draw_line_3d(
            centre + vec3(-half.x * 0.7, sway * half.y * 0.7, 0.0),
            centre + vec3(-half.x * 0.1, -sway * half.y * 0.5, 0.0),
            Color::new(0.92, 0.86, 1.0, 0.75),
        );
        draw_line_3d(
            centre + vec3(-half.x * 0.1, -sway * half.y * 0.5, 0.0),
            centre + vec3(half.x * 0.6, sway * half.y * 0.3, 0.0),
            Color::new(0.92, 0.86, 1.0, 0.55),
        );
    }
    draw_orb(centre, half.y * 0.16, Color::new(1.0, 1.0, 0.85, 1.0));
}

/// Carrier: a wide flat deck with launch bays and drones circling above it.
fn draw_carrier_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    let mut mesh = MeshBuilder::default();
    let nose = vec3(-half.x, 0.0, 0.0);
    let tail = vec3(half.x, 0.0, 0.0);
    let left = vec3(0.0, 0.0, half.y * 0.95);
    let right = vec3(0.0, 0.0, -half.y * 0.95);
    let keel = vec3(0.0, -half.y * 0.7, 0.0);

    // Deck, then the two sloped sides down to the keel.
    mesh.tri(centre + nose, centre + left, centre + tail, rim);
    mesh.tri(
        centre + nose,
        centre + tail,
        centre + right,
        shade(rim, 0.82),
    );
    mesh.tri(centre + nose, centre + right, centre + keel, base);
    mesh.tri(
        centre + nose,
        centre + keel,
        centre + left,
        shade(base, 1.15),
    );
    mesh.tri(
        centre + tail,
        centre + keel,
        centre + right,
        shade(base, 0.8),
    );
    mesh.tri(centre + tail, centre + left, centre + keel, base);
    mesh.draw();

    // Launch bays along the deck.
    for index in 0..3 {
        let x = -half.x * 0.45 + index as f32 * half.x * 0.45;
        let pulse = 0.6 + 0.4 * (time * 5.0 + index as f32).sin().abs();
        draw_orb(
            centre + vec3(x, half.y * 0.05, half.y * 0.45),
            half.y * 0.1 * pulse,
            Color::new(1.0, 0.86, 0.45, 1.0),
        );
    }

    // Drones circling the deck.
    for index in 0..4 {
        let angle = time * 1.1 + index as f32 * std::f32::consts::TAU / 4.0;
        draw_orb(
            centre
                + vec3(
                    angle.cos() * half.x * 0.8,
                    half.y * 0.55,
                    angle.sin() * half.y * 0.8,
                ),
            half.y * 0.09,
            rim,
        );
    }
}

/// Singularity guardian: a black core inside an accretion ring, with inward
/// gravity spikes.
fn draw_singularity_boss(centre: Vec3, half: Vec2, base: Color, rim: Color, time: f32) {
    draw_sphere_ex(
        centre,
        half.x * 0.48,
        None,
        base,
        DrawSphereParams {
            rings: 10,
            slices: 14,
            ..Default::default()
        },
    );

    ring(centre, half.x * 0.95, 0.38, time * 1.6, 26, rim);
    ring(
        centre,
        half.x * 1.15,
        0.38,
        time * 1.05,
        30,
        shade(rim, 0.65),
    );

    let mut mesh = MeshBuilder::default();
    for index in 0..8 {
        let angle = index as f32 * std::f32::consts::TAU / 8.0 - time * 0.3;
        let direction = vec3(angle.cos(), angle.sin(), 0.0);
        spike(
            &mut mesh,
            centre + direction * half.x * 1.35,
            -direction,
            0.0,
            half.x * 0.45,
            half.x * 0.08,
            rim,
        );
    }
    mesh.draw();

    draw_orb(centre, half.x * 0.14, Color::new(0.78, 0.36, 1.0, 1.0));
}

/// The beam attack: a dashed warning line, then a solid hot band.
pub fn draw_boss_beam(beam: BossBeam, time: f32) {
    let width = config::LOGICAL_WIDTH as f32;

    if beam.warning > 0.0 {
        let blink = ((time * 12.0) as i32) % 2 == 0;
        let color = if blink {
            Color::new(1.0, 0.30, 0.24, 0.95)
        } else {
            Color::new(1.0, 0.76, 0.28, 0.45)
        };
        let mut x = 10.0;
        while x < width {
            draw_orb(world(vec2(x, beam.y), 1.0), 3.4, color);
            x += 26.0;
        }
        return;
    }

    if beam.live {
        let mut mesh = MeshBuilder::default();
        let half = config::BOSS_BEAM_HALF;
        mesh.quad(
            world(vec2(0.0, beam.y - half), 2.0),
            world(vec2(width, beam.y - half), 2.0),
            world(vec2(width, beam.y + half), 2.0),
            world(vec2(0.0, beam.y + half), 2.0),
            Color::new(1.0, 0.18, 0.24, 0.85),
        );
        mesh.quad(
            world(vec2(0.0, beam.y - 3.0), 3.0),
            world(vec2(width, beam.y - 3.0), 3.0),
            world(vec2(width, beam.y + 3.0), 3.0),
            world(vec2(0.0, beam.y + 3.0), 3.0),
            Color::new(1.0, 0.85, 0.65, 1.0),
        );
        mesh.draw();
    }
}

/// Draws a ring of glowing orbs around `centre`, tilted around the X axis.
fn ring(centre: Vec3, radius: f32, tilt: f32, spin: f32, count: usize, color: Color) {
    let rotation = Quat::from_rotation_x(tilt) * Quat::from_rotation_z(spin);
    let step = std::f32::consts::TAU / count as f32;

    for index in 0..count {
        let angle = index as f32 * step;
        let local = vec3(angle.cos() * radius, angle.sin() * radius, 0.0);
        draw_orb(centre + rotation * local, 3.6, color);
    }
}

/// A tapered spike from `base_radius` out to `length`.
#[allow(clippy::too_many_arguments)]
fn spike(
    mesh: &mut MeshBuilder,
    centre: Vec3,
    direction: Vec3,
    base_radius: f32,
    length: f32,
    width: f32,
    color: Color,
) {
    let direction = direction.normalize_or_zero();
    if direction == Vec3::ZERO {
        return;
    }

    let helper = if direction.y.abs() > 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let side = direction.cross(helper).normalize_or_zero();
    let up = side.cross(direction).normalize_or_zero();
    let base = centre + direction * base_radius;
    let tip = centre + direction * length;

    let corners = [
        base + side * width,
        base + up * width,
        base - side * width,
        base - up * width,
    ];

    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) % 4];
        mesh.tri(a, b, tip, shade(color, 0.85 + index as f32 * 0.05));
        mesh.tri(base, b, a, shade(color, 0.46));
    }
}

/// Player projectile, styled after the weapon that fired it.
pub fn draw_player_bullet(position: Vec2, kind: BulletKind) {
    let centre = world(position, -12.0) + vec3(0.0, 0.0, 8.0);

    match kind {
        BulletKind::Pulse => {
            // Faint halo first: layered translucent orbs, no shaders.
            draw_orb(centre, 13.0, Color::new(1.0, 0.46, 0.08, 0.20));
            draw_orb(centre, 7.0, Color::new(1.0, 0.48, 0.08, 1.0));
            draw_orb(centre, 4.2, Color::new(1.0, 0.94, 0.42, 1.0));
            draw_orb(centre, 2.0, Color::new(1.0, 1.0, 0.92, 1.0));
            for (offset, radius, color) in [
                (12.0, 4.0, Color::new(1.0, 0.48, 0.08, 0.9)),
                (24.0, 2.6, Color::new(0.95, 0.30, 0.05, 0.7)),
                (34.0, 1.5, Color::new(0.85, 0.18, 0.04, 0.45)),
            ] {
                draw_orb(centre + vec3(-offset, 0.0, 0.0), radius, color);
            }
        }
        BulletKind::Laser => {
            // A long bright beam with a white core and cyan halo.
            let tail = centre - vec3(85.0, 0.0, 0.0);
            draw_orb(centre, 12.0, Color::new(0.20, 0.70, 1.0, 0.20));
            draw_line_3d(tail, centre, Color::new(0.10, 0.72, 1.0, 0.45));
            draw_line_3d(
                tail + vec3(10.0, 0.0, 0.0),
                centre,
                Color::new(0.50, 0.95, 1.0, 0.9),
            );
            draw_orb(centre, 6.0, Color::new(0.20, 0.82, 1.0, 1.0));
            draw_orb(centre, 3.2, Color::new(0.92, 1.0, 1.0, 1.0));
        }
        BulletKind::Missile => {
            draw_orb(centre, 12.0, Color::new(0.60, 0.80, 1.0, 0.18));
            let mut mesh = MeshBuilder::default();
            let nose = centre + vec3(13.0, 0.0, 0.0);
            let tail = centre - vec3(8.0, 0.0, 0.0);
            let up = centre + vec3(-4.0, 5.0, 0.0);
            let down = centre + vec3(-4.0, -5.0, 0.0);
            let left = centre + vec3(-4.0, 0.0, 5.0);
            let right = centre + vec3(-4.0, 0.0, -5.0);
            for (a, b) in [(up, left), (left, down), (down, right), (right, up)] {
                mesh.tri(nose, a, b, Color::new(0.82, 0.90, 1.0, 1.0));
                mesh.tri(tail, b, a, Color::new(0.28, 0.36, 0.55, 1.0));
            }
            mesh.draw();
            draw_orb(
                centre + vec3(1.0, 0.0, 0.0),
                3.0,
                Color::new(1.0, 0.82, 0.32, 1.0),
            );
            draw_orb(
                centre - vec3(12.0, 0.0, 0.0),
                4.0,
                Color::new(1.0, 0.45, 0.08, 0.9),
            );
            draw_orb(
                centre - vec3(21.0, 0.0, 0.0),
                2.4,
                Color::new(0.95, 0.22, 0.04, 0.7),
            );
        }
    }
}

/// Enemy projectile. Deliberately unlike the player's bolts: red/violet
/// instead of orange/cyan, and a different shape per kind.
pub fn draw_enemy_bullet(position: Vec2, kind: EnemyBulletKind) {
    let centre = world(position, -6.0);

    match kind {
        EnemyBulletKind::Round => {
            // Round red orb with a hot pink core, ringed by a faint halo so it
            // still reads on top of any particle cloud.
            draw_orb(centre, 15.0, Color::new(0.90, 0.10, 0.30, 0.20));
            draw_orb(centre, 9.0, Color::new(0.72, 0.06, 0.20, 1.0));
            draw_orb(centre, 6.0, Color::new(0.95, 0.20, 0.36, 1.0));
            draw_orb(
                centre + vec3(0.0, 0.0, 3.0),
                2.8,
                Color::new(1.0, 0.78, 0.86, 1.0),
            );
        }
        EnemyBulletKind::Needle => {
            // Thin violet spike: a line with a bright tip, no round body.
            let tail = centre - vec3(16.0, 0.0, 0.0);
            draw_line_3d(
                tail - vec3(10.0, 0.0, 0.0),
                centre,
                Color::new(0.58, 0.25, 1.0, 0.20),
            );
            draw_line_3d(tail, centre, Color::new(0.55, 0.20, 0.95, 0.85));
            draw_line_3d(
                tail + vec3(6.0, 0.0, 0.0),
                centre,
                Color::new(0.86, 0.62, 1.0, 1.0),
            );
            draw_orb(centre, 2.6, Color::new(0.95, 0.88, 1.0, 1.0));
        }
        EnemyBulletKind::Heavy => {
            // Large dark casing with spikes and a hot core: a mine.
            draw_orb(centre, 19.0, Color::new(0.50, 0.25, 0.90, 0.16));
            draw_orb(centre, 11.0, Color::new(0.14, 0.10, 0.22, 1.0));
            draw_orb(centre, 7.0, Color::new(0.30, 0.22, 0.44, 1.0));
            for index in 0..6 {
                let angle = index as f32 * std::f32::consts::TAU / 6.0;
                let tip = centre + vec3(angle.cos() * 17.0, angle.sin() * 17.0, 0.0);
                draw_line_3d(centre, tip, Color::new(0.62, 0.52, 0.78, 1.0));
            }
            draw_orb(
                centre + vec3(0.0, 0.0, 4.0),
                3.4,
                Color::new(1.0, 0.30, 0.42, 1.0),
            );
        }
    }
}

/// Pickups: a green health orb with a cross, or a blue rotating crystal.
pub fn draw_pickup(position: Vec2, kind: PickupKind, time: f32) {
    let mut centre = world(position, -10.0);
    centre.z += (time * 2.5).sin() * 3.0;

    match kind {
        PickupKind::Health => {
            draw_orb(centre, 15.0, Color::new(0.10, 0.55, 0.24, 1.0));
            draw_orb(centre, 11.0, Color::new(0.30, 0.95, 0.52, 1.0));
            let front = centre + vec3(0.0, 0.0, -14.0);
            draw_line_3d(
                front + vec3(-7.0, 0.0, 0.0),
                front + vec3(7.0, 0.0, 0.0),
                WHITE,
            );
            draw_line_3d(
                front + vec3(0.0, -7.0, 0.0),
                front + vec3(0.0, 7.0, 0.0),
                WHITE,
            );
            // A pair of orbiting sparks hints at the orb's volume.
            for index in 0..4 {
                let angle = time * 2.0 + index as f32 * std::f32::consts::TAU / 4.0;
                draw_orb(
                    centre + vec3(angle.cos() * 18.0, angle.sin() * 18.0, 0.0),
                    2.2,
                    Color::new(0.72, 1.0, 0.80, 0.9),
                );
            }
        }
        PickupKind::Bomb => {
            draw_orb(centre, 16.0, Color::new(0.55, 0.12, 0.04, 1.0));
            draw_orb(centre, 12.0, Color::new(1.0, 0.50, 0.10, 1.0));
            let front = centre + vec3(0.0, 0.0, -14.0);
            for index in 0..8 {
                let angle = time * 3.0 + index as f32 * std::f32::consts::TAU / 8.0;
                let a = front + vec3(angle.cos() * 7.0, angle.sin() * 7.0, 0.0);
                let b = front + vec3((angle + 0.5).cos() * 7.0, (angle + 0.5).sin() * 7.0, 0.0);
                draw_line_3d(a, b, Color::new(1.0, 0.90, 0.45, 0.9));
            }
        }
        PickupKind::WeaponUpgrade => {
            let spin = Quat::from_rotation_y(time * 1.9) * Quat::from_rotation_x(0.35);
            let mut mesh = MeshBuilder::default();
            let top = vec3(0.0, 1.35, 0.0);
            let bottom = vec3(0.0, -1.35, 0.0);
            let equator = [
                vec3(1.0, 0.0, 0.0),
                vec3(0.0, 0.0, 1.0),
                vec3(-1.0, 0.0, 0.0),
                vec3(0.0, 0.0, -1.0),
            ];
            let scale = 13.0;
            for index in 0..4 {
                let a = equator[index];
                let b = equator[(index + 1) % 4];
                facet(
                    &mut mesh,
                    centre,
                    spin,
                    scale,
                    top,
                    a,
                    b,
                    Color::new(0.28, 0.62, 1.0, 1.0),
                );
                facet(
                    &mut mesh,
                    centre,
                    spin,
                    scale,
                    bottom,
                    b,
                    a,
                    Color::new(0.10, 0.28, 0.72, 1.0),
                );
            }
            mesh.draw();
            draw_orb(centre, 4.5, Color::new(0.88, 0.98, 1.0, 1.0));

            for index in 0..6 {
                let angle = -time * 2.2 + index as f32 * std::f32::consts::TAU / 6.0;
                draw_orb(
                    centre + vec3(angle.cos() * 23.0, 0.0, angle.sin() * 23.0),
                    2.4,
                    SKYBLUE,
                );
            }
        }
    }
}

/// Builds one triangle mesh per ship so every ship is a single draw call.
#[derive(Default)]
struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl MeshBuilder {
    /// Pre-sizes the buffers so a burst of particles never reallocates mid-draw.
    fn with_capacity(triangles: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(triangles * 3),
            indices: Vec::with_capacity(triangles * 3),
        }
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: Color) {
        if self.vertices.len() + 3 > u16::MAX as usize {
            return;
        }

        let base = self.vertices.len() as u16;
        let uv = vec2(0.5, 0.5);
        self.vertices.push(Vertex::new2(a, uv, color));
        self.vertices.push(Vertex::new2(b, uv, color));
        self.vertices.push(Vertex::new2(c, uv, color));
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: Color) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }

    fn draw(self) {
        if self.indices.is_empty() {
            return;
        }

        draw_mesh(&Mesh {
            vertices: self.vertices,
            indices: self.indices,
            texture: None,
        });
    }
}

/// Darkens or brightens a colour, used instead of a lighting pipeline.
fn shade(color: Color, factor: f32) -> Color {
    Color::new(
        (color.r * factor).clamp(0.0, 1.0),
        (color.g * factor).clamp(0.0, 1.0),
        (color.b * factor).clamp(0.0, 1.0),
        color.a,
    )
}
