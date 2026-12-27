//! Item drops from destroyed enemies (FR-13).
//!
//! Pickups drift left with the scrolling world, bob gently so they are easy to
//! spot, and vanish after a while if the player ignores them (FR-15).

use macroquad::prelude::*;

use crate::config;
use crate::render3d;

/// What a pickup does when the ship collects it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupKind {
    /// Restores health.
    Health,
    /// Raises the weapon level by one.
    WeaponUpgrade,
    /// Adds one screen-clearing bomb.
    Bomb,
}

/// A single collectable item.
pub struct Pickup {
    /// Centre of the pickup, in logical pixels.
    position: Vec2,
    /// Vertical line the pickup bobs around.
    base_y: f32,
    kind: PickupKind,
    /// Seconds alive, drives the bobbing.
    age: f32,
    /// Seconds left before the pickup disappears.
    ttl: f32,
}

impl Pickup {
    /// Drops a pickup centred on `position`.
    pub fn new(position: Vec2, kind: PickupKind) -> Self {
        Self {
            position,
            base_y: position.y,
            kind,
            age: 0.0,
            ttl: config::PICKUP_TTL,
        }
    }

    /// Drifts left, bobs, and ages towards expiry.
    pub fn update(&mut self, dt: f32) {
        self.age += dt;
        self.ttl -= dt;
        self.position.x -= config::PICKUP_DRIFT_SPEED * dt;
        self.position.y = self.base_y + (self.age * 3.0).sin() * 6.0;
    }

    /// What collecting this pickup does.
    pub fn kind(&self) -> PickupKind {
        self.kind
    }

    /// Axis-aligned hitbox, used for the collection check (PRD section 7.5).
    pub fn rect(&self) -> Rect {
        let half = config::PICKUP_SIZE * 0.5;
        Rect::new(
            self.position.x - half,
            self.position.y - half,
            config::PICKUP_SIZE,
            config::PICKUP_SIZE,
        )
    }

    /// True once the pickup expired or scrolled off the left edge.
    pub fn is_gone(&self) -> bool {
        self.ttl <= 0.0 || self.position.x + config::PICKUP_SIZE * 0.5 < 0.0
    }

    /// Draws the 3D item: a green health orb with a cross, or a blue crystal
    /// for a weapon upgrade.
    pub fn draw(&self, time: f32) {
        render3d::draw_pickup(self.position, self.kind, time);
    }
}

#[cfg(test)]
mod tests {
    use super::{Pickup, PickupKind};
    use crate::config;
    use macroquad::prelude::vec2;

    #[test]
    fn pickups_drift_left() {
        let mut pickup = Pickup::new(vec2(600.0, 300.0), PickupKind::Health);

        for _ in 0..60 {
            pickup.update(1.0 / 60.0);
        }

        assert!(pickup.rect().x < 600.0);
        assert!(!pickup.is_gone());
    }

    #[test]
    fn pickups_expire_after_their_lifetime() {
        let mut pickup = Pickup::new(vec2(600.0, 300.0), PickupKind::WeaponUpgrade);

        let ticks = (config::PICKUP_TTL * 60.0) as u32 + 1;
        for _ in 0..ticks {
            pickup.update(1.0 / 60.0);
        }

        assert!(pickup.is_gone(), "ignored pickups should disappear");
    }
}
