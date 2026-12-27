//! Player projectiles.
//!
//! The ship can carry three weapon modes (FR-12):
//! - **Pulse** fires the familiar spread of fast bolts.
//! - **Laser** fires a piercing high-damage beam.
//! - **Missile** fires slower projectiles that steer towards the nearest target.
//!
//! All three share one collision box/update path so the gameplay code stays
//! simple.

use macroquad::prelude::*;

use crate::config;
use crate::render3d;

/// Which weapon fired the projectile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    /// Standard pulse bolt.
    Pulse,
    /// Piercing laser bolt.
    Laser,
    /// Homing missile.
    Missile,
}

impl BulletKind {
    /// Damage a projectile of this kind deals.
    ///
    /// This table is the single source of truth for weapon damage: the laser
    /// and the missile scale with the ship's weapon level, the pulse bolt does
    /// not. `crate::entities::player::Player::shot_damage` reads it too.
    pub fn damage(self, weapon_level: u32) -> i32 {
        match self {
            BulletKind::Pulse => config::PLAYER_BULLET_DAMAGE,
            BulletKind::Laser => config::PLAYER_BULLET_DAMAGE * 2 + weapon_level as i32,
            BulletKind::Missile => config::PLAYER_BULLET_DAMAGE * 3,
        }
    }

    /// Damage this projectile deals to a regular enemy.
    ///
    /// Enemy health is counted in hits (a tank has 6), so this stays small:
    /// a pulse bolt removes one point, a laser two and a missile three. Bosses
    /// keep using [`BulletKind::damage`], which is in boss hit points.
    pub fn enemy_damage(self) -> i32 {
        match self {
            BulletKind::Pulse => 1,
            BulletKind::Laser => 2,
            BulletKind::Missile => 3,
        }
    }
}

/// A single player bullet.
pub struct Bullet {
    /// Centre of the bullet, in logical pixels.
    position: Vec2,
    /// Constant velocity, in logical pixels per second.
    velocity: Vec2,
    kind: BulletKind,
    /// Damage dealt to an enemy or the boss on a hit.
    damage: i32,
    /// Seconds until this bullet may damage something again. Used by piercing
    /// lasers so one beam cannot shred a target every tick.
    hit_cooldown: f32,
}

impl Bullet {
    /// Standard pulse bolt.
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            velocity: vec2(config::BULLET_SPEED, 0.0),
            kind: BulletKind::Pulse,
            damage: config::PLAYER_BULLET_DAMAGE,
            hit_cooldown: 0.0,
        }
    }

    /// Piercing laser bolt with the given damage.
    pub fn laser(position: Vec2, damage: i32) -> Self {
        Self {
            position,
            velocity: vec2(config::LASER_BULLET_SPEED, 0.0),
            kind: BulletKind::Laser,
            damage,
            hit_cooldown: 0.0,
        }
    }

    /// Homing missile with the given damage.
    pub fn missile(position: Vec2, damage: i32) -> Self {
        Self {
            position,
            velocity: vec2(config::MISSILE_SPEED, 0.0),
            kind: BulletKind::Missile,
            damage,
            hit_cooldown: 0.0,
        }
    }

    /// Moves the bullet. Missiles steer towards `target` when one is supplied.
    pub fn update(&mut self, dt: f32, target: Option<Vec2>) {
        self.hit_cooldown = (self.hit_cooldown - dt).max(0.0);

        if self.kind == BulletKind::Missile
            && let Some(target) = target
        {
            let desired = (target - self.position).normalize_or_zero() * config::MISSILE_SPEED;
            if desired != Vec2::ZERO {
                let turn = (config::MISSILE_TURN_RATE * dt).clamp(0.0, 1.0);
                self.velocity = self.velocity.lerp(desired, turn);
            }
        }

        self.position += self.velocity * dt;
    }

    /// Axis-aligned hitbox, used against enemies (PRD section 7.5).
    pub fn rect(&self) -> Rect {
        let size = self.size();
        Rect::new(
            self.position.x - size * 0.5,
            self.position.y - size * 0.5,
            size,
            size,
        )
    }

    /// True once the bullet has left the play area.
    pub fn is_offscreen(&self) -> bool {
        let margin = self.size();
        let width = config::LOGICAL_WIDTH as f32;
        let height = config::LOGICAL_HEIGHT as f32;
        self.position.x < -margin
            || self.position.x > width + margin
            || self.position.y < -margin
            || self.position.y > height + margin
    }

    /// Centre of the bullet, used by tests.
    #[cfg(test)]
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Damage this projectile deals on a hit.
    pub fn damage(&self) -> i32 {
        self.damage
    }

    /// True when the bullet can damage a target again.
    pub fn can_hit(&self) -> bool {
        self.hit_cooldown <= 0.0
    }

    /// Records a hit, starting the piercing cooldown.
    pub fn on_hit(&mut self) {
        self.hit_cooldown = 0.06;
    }

    /// True when the bullet keeps flying after damaging a target.
    pub fn is_piercing(&self) -> bool {
        self.kind == BulletKind::Laser
    }

    /// Which weapon fired this bullet.
    pub fn kind(&self) -> BulletKind {
        self.kind
    }

    /// Collision size, slightly larger for the heavier projectiles.
    fn size(&self) -> f32 {
        match self.kind {
            BulletKind::Pulse => config::BULLET_SIZE,
            BulletKind::Laser => config::BULLET_SIZE * 1.4,
            BulletKind::Missile => config::BULLET_SIZE * 1.7,
        }
    }

    /// Draws the 3D projectile matching its weapon type.
    pub fn draw(&self) {
        render3d::draw_player_bullet(self.position, self.kind());
    }
}

#[cfg(test)]
mod tests {
    use super::{Bullet, BulletKind};
    use crate::config;
    use macroquad::prelude::vec2;

    #[test]
    fn pulse_bolts_fly_right_at_the_configured_speed() {
        let mut bullet = Bullet::new(vec2(200.0, 300.0));
        let start = bullet.position();

        for _ in 0..60 {
            bullet.update(1.0 / 60.0, None);
        }

        assert!((bullet.position().x - start.x - config::BULLET_SPEED).abs() < 1.0);
        assert_eq!(bullet.kind(), BulletKind::Pulse);
    }

    #[test]
    fn missiles_turn_towards_a_target() {
        let mut missile = Bullet::missile(vec2(200.0, 300.0), 30);
        let target = vec2(900.0, 100.0);
        let start_gap = (target - missile.position()).length();

        for _ in 0..120 {
            missile.update(1.0 / 60.0, Some(target));
        }

        assert!(
            (target - missile.position()).length() < start_gap,
            "the missile should close in on the target"
        );
        assert_eq!(missile.kind(), BulletKind::Missile);
    }

    #[test]
    fn damage_follows_the_bullet_kind() {
        assert_eq!(BulletKind::Pulse.damage(1), config::PLAYER_BULLET_DAMAGE);
        assert_eq!(BulletKind::Pulse.damage(5), config::PLAYER_BULLET_DAMAGE);
        assert_eq!(
            BulletKind::Laser.damage(3),
            config::PLAYER_BULLET_DAMAGE * 2 + 3
        );
        assert_eq!(
            BulletKind::Missile.damage(1),
            config::PLAYER_BULLET_DAMAGE * 3
        );
        assert!(
            BulletKind::Laser.damage(1) > BulletKind::Pulse.damage(1),
            "the laser hits harder than a pulse bolt"
        );
    }

    #[test]
    fn enemy_damage_is_counted_in_hits() {
        assert_eq!(BulletKind::Pulse.enemy_damage(), 1);
        assert_eq!(BulletKind::Laser.enemy_damage(), 2);
        assert_eq!(BulletKind::Missile.enemy_damage(), 3);
        assert!(
            BulletKind::Missile.enemy_damage() > BulletKind::Pulse.enemy_damage(),
            "heavier weapons chew through enemy health faster"
        );
    }

    #[test]
    fn lasers_are_piercing_and_use_a_hit_cooldown() {
        let mut laser = Bullet::laser(vec2(600.0, 300.0), 20);
        assert!(laser.is_piercing());
        assert!(laser.can_hit());

        laser.on_hit();
        assert!(
            !laser.can_hit(),
            "a fresh hit must not damage again at once"
        );

        laser.update(0.1, None);
        assert!(laser.can_hit(), "the cooldown should expire");
    }
}
