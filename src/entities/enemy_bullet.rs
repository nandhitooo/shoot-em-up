//! Enemy bullets (FR-17). They fly in a straight line, aimed at wherever the
//! player was when the shot was fired.

use macroquad::prelude::*;

use crate::config;
use crate::render3d;

/// What kind of hostile projectile this is.
///
/// Every kind is drawn differently from the player's bolts: red/violet instead
/// of orange/cyan, and a distinct shape per kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyBulletKind {
    /// The usual aimed shot: a round red orb.
    Round,
    /// A fast, thin violet spike fired in spreads.
    Needle,
    /// A slow, large dark mine dropped by bombers.
    Heavy,
}

impl EnemyBulletKind {
    /// Collision size, in logical pixels.
    pub fn size(self) -> f32 {
        match self {
            EnemyBulletKind::Round => config::ENEMY_BULLET_SIZE,
            EnemyBulletKind::Needle => config::NEEDLE_BULLET_SIZE,
            EnemyBulletKind::Heavy => config::HEAVY_BULLET_SIZE,
        }
    }
}

/// A single enemy projectile.
pub struct EnemyBullet {
    /// Centre of the bullet, in logical pixels.
    position: Vec2,
    /// Constant velocity, in logical pixels per second.
    velocity: Vec2,
    kind: EnemyBulletKind,
}

impl EnemyBullet {
    /// Spawns a bullet at `origin` heading for `target`.
    ///
    /// If the target sits on the origin (degenerate aim) the bullet flies
    /// straight left instead of standing still.
    pub fn aimed_at(origin: Vec2, target: Vec2, speed: f32) -> Self {
        Self::heading(origin, target - origin, speed)
    }

    /// Scales the stored velocity, used for difficulty-based bullet speed.
    /// Positive factors only; anything else is ignored.
    pub fn scale_speed(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.velocity *= factor;
        }
    }

    /// Spawns a bullet at `origin` travelling along `direction`.
    pub fn heading(origin: Vec2, direction: Vec2, speed: f32) -> Self {
        let direction = direction.normalize_or_zero();
        let direction = if direction == Vec2::ZERO {
            vec2(-1.0, 0.0)
        } else {
            direction
        };

        Self {
            position: origin,
            velocity: direction * speed,
            kind: EnemyBulletKind::Round,
        }
    }

    /// A fast needle aimed at `target`.
    pub fn needle_at(origin: Vec2, target: Vec2) -> Self {
        let direction = (target - origin).normalize_or_zero();
        let direction = if direction == Vec2::ZERO {
            vec2(-1.0, 0.0)
        } else {
            direction
        };

        Self {
            position: origin,
            velocity: direction * config::NEEDLE_BULLET_SPEED,
            kind: EnemyBulletKind::Needle,
        }
    }

    /// A bomber's heavy shot: slow, drifting down and to the left so it stays
    /// readable instead of snapping at the ship.
    pub fn heavy(origin: Vec2) -> Self {
        Self {
            position: origin,
            velocity: vec2(-0.4, 1.0).normalize_or_zero() * config::HEAVY_BULLET_SPEED,
            kind: EnemyBulletKind::Heavy,
        }
    }

    /// What kind of projectile this is.
    pub fn kind(&self) -> EnemyBulletKind {
        self.kind
    }

    /// Moves the bullet along its straight path.
    pub fn update(&mut self, dt: f32) {
        self.position += self.velocity * dt;
    }

    /// Axis-aligned hitbox, used against the player (PRD section 7.5).
    pub fn rect(&self) -> Rect {
        let size = self.kind.size();
        let half = size * 0.5;
        Rect::new(self.position.x - half, self.position.y - half, size, size)
    }

    /// Centre of the projectile, used by tests.
    #[cfg(test)]
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// True once the bullet has left the play area on any side.
    pub fn is_offscreen(&self) -> bool {
        let margin = self.kind.size();
        self.position.x < -margin
            || self.position.x > config::LOGICAL_WIDTH as f32 + margin
            || self.position.y < -margin
            || self.position.y > config::LOGICAL_HEIGHT as f32 + margin
    }

    /// Draws the projectile as a glowing 3D orb, distinct from player bolts.
    pub fn draw(&self) {
        render3d::draw_enemy_bullet(self.position, self.kind());
    }
}

#[cfg(test)]
mod tests {
    use super::{EnemyBullet, EnemyBulletKind};
    use crate::config;
    use macroquad::prelude::vec2;

    #[test]
    fn aimed_bullet_moves_towards_the_target() {
        let mut bullet = EnemyBullet::aimed_at(vec2(900.0, 300.0), vec2(140.0, 360.0), 320.0);
        let start_distance = (vec2(140.0, 360.0) - vec2(900.0, 300.0)).length();

        for _ in 0..30 {
            bullet.update(1.0 / 60.0);
        }

        assert!(!bullet.is_offscreen());
        let remaining = (vec2(140.0, 360.0) - bullet.position).length();
        assert!(
            remaining < start_distance,
            "bullet should close in on the target"
        );
    }

    #[test]
    fn degenerate_aim_falls_back_to_straight_left() {
        let bullet = EnemyBullet::aimed_at(vec2(900.0, 300.0), vec2(900.0, 300.0), 320.0);
        assert!(bullet.velocity.x < 0.0);
        assert!(bullet.velocity.y.abs() < f32::EPSILON);
    }

    #[test]
    fn heavy_shots_are_slow_and_large() {
        let mut heavy = EnemyBullet::heavy(vec2(800.0, 300.0));
        assert_eq!(heavy.kind(), EnemyBulletKind::Heavy);
        let start = heavy.position();

        for _ in 0..60 {
            heavy.update(1.0 / 60.0);
        }

        let travelled = (heavy.position() - start).length();
        assert!(
            travelled <= config::HEAVY_BULLET_SPEED + 1e-3,
            "a heavy shot must drift slowly, travelled {travelled}"
        );
        assert!(travelled > 1.0, "a heavy shot still drifts");
        assert!((heavy.rect().w - config::HEAVY_BULLET_SIZE).abs() < f32::EPSILON);
    }

    #[test]
    fn needle_shots_are_fast_and_thin() {
        let mut needle = EnemyBullet::needle_at(vec2(900.0, 300.0), vec2(140.0, 300.0));
        assert_eq!(needle.kind(), EnemyBulletKind::Needle);
        let start = needle.position();

        needle.update(1.0 / 60.0);

        let travelled = (needle.position() - start).length();
        assert!(
            travelled > config::ENEMY_BULLET_SPEED / 60.0,
            "a needle outruns a round shot"
        );
        assert!((needle.rect().w - config::NEEDLE_BULLET_SIZE).abs() < f32::EPSILON);
    }

    #[test]
    fn aimed_shots_are_round() {
        let shot = EnemyBullet::aimed_at(vec2(900.0, 300.0), vec2(140.0, 360.0), 320.0);
        assert_eq!(shot.kind(), EnemyBulletKind::Round);
    }

    #[test]
    fn the_three_kinds_have_different_sizes() {
        let sizes = [
            EnemyBulletKind::Round.size(),
            EnemyBulletKind::Needle.size(),
            EnemyBulletKind::Heavy.size(),
        ];
        for (index, size) in sizes.iter().enumerate() {
            assert!(
                !sizes.iter().skip(index + 1).any(|other| other == size),
                "two enemy bullet kinds share a hitbox size"
            );
        }
    }

    #[test]
    fn bullets_are_culled_outside_the_play_area() {
        let mut bullet = EnemyBullet::aimed_at(vec2(900.0, 300.0), vec2(-5000.0, 300.0), 320.0);

        for _ in 0..600 {
            bullet.update(1.0 / 60.0);
        }

        assert!(bullet.is_offscreen());
    }
}
