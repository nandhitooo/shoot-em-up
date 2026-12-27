//! Hazards that scroll with the world: asteroids, space mines, laser gates and
//! wreck walls (PRD FR-19).
//!
//! One struct covers every kind. The kind decides which fields matter, which
//! keeps the world a single flat vector and the collision code short. All of
//! them drift left at the world scroll speed; only the mine and the gate have
//! their own timers.

use macroquad::prelude::{Rect, Vec2, vec2};

use crate::config;

/// Which hazard this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObstacleKind {
    /// Rock that splits into two smaller rocks when destroyed.
    Asteroid,
    /// Stationary mine that arms when the ship comes close, then blasts.
    SpaceMine,
    /// Two emitters with a beam that cycles off, warns, then fires.
    LaserGate,
    /// Wall with a passable gap.
    WreckWall,
}

impl ObstacleKind {
    /// True for hazards bullets cannot destroy; they absorb the shot instead.
    pub fn is_indestructible(self) -> bool {
        matches!(self, Self::LaserGate | Self::WreckWall)
    }

    /// Width of the hazard's footprint, used to spawn it just off screen.
    pub fn width(self) -> f32 {
        match self {
            Self::Asteroid => config::ASTEROID_LARGE_SIZE,
            Self::SpaceMine => config::MINE_SIZE,
            Self::LaserGate => config::GATE_WIDTH,
            Self::WreckWall => config::WALL_WIDTH,
        }
    }
}

/// Stage of a laser gate's cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeamPhase {
    /// No beam, safe to cross.
    Off,
    /// Flashing warning; still safe.
    Warning,
    /// Beam is live and damages the ship.
    On,
}

/// Something that happened to an obstacle this step and needs the world to
/// react (currently only a mine going off).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObstacleEvent {
    /// Nothing to report.
    None,
    /// A mine detonated: everything inside `radius` of `position` is hit.
    Blast { position: Vec2, radius: f32 },
}

/// A single hazard in the world.
#[derive(Clone, Debug)]
pub struct Obstacle {
    kind: ObstacleKind,
    position: Vec2,
    /// Footprint: rock/mine diameter, gate or wall width.
    size: f32,
    health: i32,
    /// Seconds alive; drives the asteroid spin.
    age: f32,
    /// Current spin of a rock, in radians.
    rotation: f32,
    /// Mine: true once the ship has come close enough.
    armed: bool,
    /// Mine: seconds left before the blast.
    fuse: f32,
    /// Mine: true after the blast, so the world can drop it.
    spent: bool,
    /// Gate: seconds into the off/warning/on cycle.
    beam_clock: f32,
    /// Wall: centre of the passable gap, in logical pixels.
    gap_centre: f32,
    /// Wall: height of the passable gap, in logical pixels.
    gap_height: f32,
}

impl Obstacle {
    /// A rock. Large ones split when destroyed; small ones are the pieces.
    pub fn asteroid(position: Vec2, large: bool) -> Self {
        let (size, health) = if large {
            (config::ASTEROID_LARGE_SIZE, config::ASTEROID_LARGE_HEALTH)
        } else {
            (config::ASTEROID_SMALL_SIZE, config::ASTEROID_SMALL_HEALTH)
        };

        Self {
            kind: ObstacleKind::Asteroid,
            position,
            size,
            health,
            age: 0.0,
            rotation: 0.0,
            armed: false,
            fuse: 0.0,
            spent: false,
            beam_clock: 0.0,
            gap_centre: 0.0,
            gap_height: 0.0,
        }
    }

    /// A mine, drifting with the world until the ship comes near.
    pub fn space_mine(position: Vec2) -> Self {
        Self {
            kind: ObstacleKind::SpaceMine,
            position,
            size: config::MINE_SIZE,
            health: config::MINE_HEALTH,
            age: 0.0,
            rotation: 0.0,
            armed: false,
            fuse: 0.0,
            spent: false,
            beam_clock: 0.0,
            gap_centre: 0.0,
            gap_height: 0.0,
        }
    }

    /// A gate spanning the play area at `position.x`, starting its cycle off.
    pub fn laser_gate(position: Vec2) -> Self {
        Self {
            kind: ObstacleKind::LaserGate,
            position,
            size: config::GATE_WIDTH,
            health: 0,
            age: 0.0,
            rotation: 0.0,
            armed: false,
            fuse: 0.0,
            spent: false,
            beam_clock: 0.0,
            gap_centre: 0.0,
            gap_height: 0.0,
        }
    }

    /// A wall with a gap centred on `position.y`. The gap is never narrower
    /// than [`config::WALL_GAP_MIN`], so the ship always fits.
    pub fn wreck_wall(position: Vec2, gap_height: f32) -> Self {
        Self {
            kind: ObstacleKind::WreckWall,
            position,
            size: config::WALL_WIDTH,
            health: 0,
            age: 0.0,
            rotation: 0.0,
            armed: false,
            fuse: 0.0,
            spent: false,
            beam_clock: 0.0,
            gap_centre: position.y,
            gap_height: gap_height.max(config::WALL_GAP_MIN),
        }
    }

    /// Which hazard this is.
    pub fn kind(&self) -> ObstacleKind {
        self.kind
    }

    /// Centre of the hazard, in logical pixels.
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Footprint width, in logical pixels.
    pub fn size(&self) -> f32 {
        self.size
    }

    /// Remaining hits, for the destructible kinds.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// True when bullets cannot destroy this hazard.
    pub fn is_indestructible(&self) -> bool {
        self.kind.is_indestructible()
    }

    /// True once a mine has blasted and should be removed.
    pub fn is_spent(&self) -> bool {
        self.spent
    }

    /// Current spin of a rock, in radians.
    pub fn rotation(&self) -> f32 {
        self.rotation
    }

    /// True once a mine has noticed the ship.
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// Mine: seconds left before the blast, or zero when not armed.
    pub fn fuse(&self) -> f32 {
        self.fuse
    }

    /// Gate: stage of the beam cycle.
    pub fn beam_phase(&self) -> BeamPhase {
        let cycle = config::GATE_OFF_TIME + config::GATE_WARNING_TIME + config::GATE_ON_TIME;
        let time = self.beam_clock % cycle;

        if time < config::GATE_OFF_TIME {
            BeamPhase::Off
        } else if time < config::GATE_OFF_TIME + config::GATE_WARNING_TIME {
            BeamPhase::Warning
        } else {
            BeamPhase::On
        }
    }

    /// Gate: progress through the current stage, from 0 to 1. Drives the
    /// warning flash.
    pub fn beam_progress(&self) -> f32 {
        let cycle = config::GATE_OFF_TIME + config::GATE_WARNING_TIME + config::GATE_ON_TIME;
        let time = self.beam_clock % cycle;

        match self.beam_phase() {
            BeamPhase::Off => time / config::GATE_OFF_TIME,
            BeamPhase::Warning => (time - config::GATE_OFF_TIME) / config::GATE_WARNING_TIME,
            BeamPhase::On => {
                (time - config::GATE_OFF_TIME - config::GATE_WARNING_TIME) / config::GATE_ON_TIME
            }
        }
    }

    /// Wall: centre and height of the passable gap.
    pub fn gap(&self) -> (f32, f32) {
        (self.gap_centre, self.gap_height)
    }

    /// Bounding box of the hazard. Walls and gates span the whole play area.
    pub fn rect(&self) -> Rect {
        match self.kind {
            ObstacleKind::Asteroid | ObstacleKind::SpaceMine => {
                rect_around(self.position, self.size)
            }
            ObstacleKind::LaserGate | ObstacleKind::WreckWall => Rect::new(
                self.position.x - self.size * 0.5,
                0.0,
                self.size,
                config::LOGICAL_HEIGHT as f32,
            ),
        }
    }

    /// The solid parts of a wall: everything above and below the gap.
    pub fn wall_segments(&self) -> [Rect; 2] {
        let top = (self.gap_centre - self.gap_height * 0.5).max(0.0);
        let bottom = (self.gap_centre + self.gap_height * 0.5).min(config::LOGICAL_HEIGHT as f32);
        let x = self.position.x - self.size * 0.5;

        [
            Rect::new(x, 0.0, self.size, top),
            Rect::new(
                x,
                bottom,
                self.size,
                (config::LOGICAL_HEIGHT as f32 - bottom).max(0.0),
            ),
        ]
    }

    /// The live beam of a gate, a thin column between the emitters.
    pub fn beam_rect(&self) -> Rect {
        Rect::new(
            self.position.x - 5.0,
            0.0,
            10.0,
            config::LOGICAL_HEIGHT as f32,
        )
    }

    /// True when this hazard stops a player bullet.
    pub fn blocks(&self, rect: &Rect) -> bool {
        match self.kind {
            ObstacleKind::Asteroid | ObstacleKind::SpaceMine => self.rect().overlaps(rect),
            ObstacleKind::WreckWall => self
                .wall_segments()
                .iter()
                .any(|segment| segment.w > 0.0 && segment.overlaps(rect)),
            ObstacleKind::LaserGate => {
                self.beam_phase() == BeamPhase::On && self.beam_rect().overlaps(rect)
            }
        }
    }

    /// True when touching this hazard hurts the ship. Mines do not grind: they
    /// blast instead.
    pub fn damages_ship(&self, rect: &Rect) -> bool {
        match self.kind {
            ObstacleKind::Asteroid => self.rect().overlaps(rect),
            ObstacleKind::SpaceMine => false,
            ObstacleKind::WreckWall => self
                .wall_segments()
                .iter()
                .any(|segment| segment.w > 0.0 && segment.overlaps(rect)),
            ObstacleKind::LaserGate => {
                self.beam_phase() == BeamPhase::On && self.beam_rect().overlaps(rect)
            }
        }
    }

    /// Damage one contact with this hazard deals.
    pub fn contact_damage(&self) -> i32 {
        match self.kind {
            ObstacleKind::Asteroid => config::ASTEROID_DAMAGE,
            ObstacleKind::LaserGate => config::GATE_DAMAGE,
            ObstacleKind::WreckWall => config::WALL_DAMAGE,
            ObstacleKind::SpaceMine => config::MINE_BLAST_DAMAGE,
        }
    }

    /// Applies bullet damage. Returns true when the hazard is destroyed.
    /// Indestructible hazards ignore the hit.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if self.is_indestructible() {
            return false;
        }

        self.health -= amount;
        self.health <= 0
    }

    /// The two small rocks a destroyed large asteroid breaks into.
    pub fn split(&self) -> [Obstacle; 2] {
        let offset = self.size * 0.28;

        [
            Obstacle::asteroid(self.position + vec2(0.0, -offset), false),
            Obstacle::asteroid(self.position + vec2(0.0, offset), false),
        ]
    }

    /// Advances the hazard one step and reports anything the world must react
    /// to. `scroll_scale` comes from the sector theme, so later sectors feel
    /// faster.
    pub fn update(&mut self, dt: f32, player: Vec2, scroll_scale: f32) -> ObstacleEvent {
        self.age += dt;
        self.position.x -= config::OBSTACLE_SCROLL_SPEED * scroll_scale * dt;

        match self.kind {
            ObstacleKind::Asteroid => {
                self.rotation += dt * 0.6;
                ObstacleEvent::None
            }
            ObstacleKind::SpaceMine => {
                if self.spent {
                    return ObstacleEvent::None;
                }

                if !self.armed && (player - self.position).length() <= config::MINE_ARM_RADIUS {
                    self.armed = true;
                    self.fuse = config::MINE_ARM_DELAY;
                }

                if self.armed {
                    self.fuse -= dt;
                    if self.fuse <= 0.0 {
                        self.spent = true;
                        return ObstacleEvent::Blast {
                            position: self.position,
                            radius: config::MINE_BLAST_RADIUS,
                        };
                    }
                }
                ObstacleEvent::None
            }
            ObstacleKind::LaserGate => {
                self.beam_clock += dt;
                ObstacleEvent::None
            }
            ObstacleKind::WreckWall => ObstacleEvent::None,
        }
    }

    /// True once the hazard has drifted past the left edge.
    pub fn is_offscreen(&self) -> bool {
        self.position.x + self.size * 0.5 < 0.0
    }
}

/// Box of `size` centred on `centre`.
fn rect_around(centre: Vec2, size: f32) -> Rect {
    Rect::new(centre.x - size * 0.5, centre.y - size * 0.5, size, size)
}

#[cfg(test)]
mod tests {
    use super::{BeamPhase, Obstacle, ObstacleEvent, ObstacleKind};
    use crate::config;
    use macroquad::prelude::vec2;

    /// Far from any hazard, so mines stay asleep.
    const FAR: macroquad::prelude::Vec2 = vec2(-5000.0, -5000.0);

    #[test]
    fn a_large_asteroid_splits_into_two_small_ones() {
        let mut rock = Obstacle::asteroid(vec2(600.0, 300.0), true);
        assert_eq!(rock.kind(), ObstacleKind::Asteroid);
        assert_eq!(rock.health(), config::ASTEROID_LARGE_HEALTH);

        for _ in 1..config::ASTEROID_LARGE_HEALTH {
            assert!(!rock.take_damage(1), "the rock survives a partial hit");
        }
        assert!(rock.take_damage(1), "the last hit destroys it");

        let pieces = rock.split();
        assert_eq!(pieces.len(), 2, "a large rock breaks into two");
        for piece in &pieces {
            assert_eq!(piece.kind(), ObstacleKind::Asteroid);
            assert_eq!(piece.size(), config::ASTEROID_SMALL_SIZE);
            assert_eq!(piece.health(), config::ASTEROID_SMALL_HEALTH);
        }
        assert_ne!(
            pieces[0].position(),
            pieces[1].position(),
            "the pieces fly apart"
        );
    }

    #[test]
    fn a_mine_arms_only_when_the_ship_is_close() {
        let mut mine = Obstacle::space_mine(vec2(600.0, 300.0));

        mine.update(1.0 / 60.0, FAR, 1.0);
        assert!(!mine.armed(), "the ship is far away");

        mine.update(1.0 / 60.0, vec2(600.0, 300.0), 1.0);
        assert!(mine.armed(), "the ship came within the arm radius");
        assert!(
            (mine.fuse() - config::MINE_ARM_DELAY).abs() < 0.02,
            "the fuse starts at the arm delay"
        );
    }

    #[test]
    fn a_mine_blasts_after_its_fuse_and_only_once() {
        let mut mine = Obstacle::space_mine(vec2(600.0, 300.0));
        mine.update(1.0 / 60.0, vec2(600.0, 300.0), 1.0);

        let mut blasts = 0;
        let mut steps = 0;
        while steps < 120 {
            if let ObstacleEvent::Blast { radius, .. } = mine.update(1.0 / 60.0, FAR, 1.0) {
                blasts += 1;
                assert!((radius - config::MINE_BLAST_RADIUS).abs() < f32::EPSILON);
                assert!(mine.is_spent(), "a blasted mine is spent");
            }
            steps += 1;
        }

        assert_eq!(blasts, 1, "the mine blasts exactly once");
        assert!(
            steps as f32 / 60.0 >= config::MINE_ARM_DELAY,
            "the blast waits for the fuse"
        );
    }

    #[test]
    fn a_gate_cycles_off_warning_then_on() {
        let mut gate = Obstacle::laser_gate(vec2(900.0, 360.0));
        assert_eq!(gate.beam_phase(), BeamPhase::Off);

        gate.update(config::GATE_OFF_TIME + 0.01, FAR, 1.0);
        assert_eq!(gate.beam_phase(), BeamPhase::Warning);

        gate.update(config::GATE_WARNING_TIME, FAR, 1.0);
        assert_eq!(gate.beam_phase(), BeamPhase::On);

        gate.update(config::GATE_ON_TIME, FAR, 1.0);
        assert_eq!(gate.beam_phase(), BeamPhase::Off, "the cycle repeats");
    }

    #[test]
    fn a_wall_gap_is_always_wide_enough_to_fly_through() {
        let wall = Obstacle::wreck_wall(vec2(900.0, 360.0), 10.0);
        let (centre, height) = wall.gap();

        assert!(
            height >= config::WALL_GAP_MIN,
            "a narrow request is widened to the minimum"
        );
        assert!(
            height >= config::PLAYER_SIZE * 3.0,
            "the gap is at least three ship widths"
        );
        assert!(
            (centre - 360.0).abs() < f32::EPSILON,
            "the gap stays centred"
        );

        let segments = wall.wall_segments();
        let covered: f32 = segments.iter().map(|segment| segment.h).sum();
        assert!(
            (covered + height - config::LOGICAL_HEIGHT as f32).abs() < 0.5,
            "the wall covers everything except the gap"
        );
    }

    #[test]
    fn indestructible_hazards_absorb_hits_without_damage() {
        let mut gate = Obstacle::laser_gate(vec2(900.0, 360.0));
        let mut wall = Obstacle::wreck_wall(vec2(900.0, 360.0), 120.0);

        assert!(!gate.take_damage(99));
        assert!(!wall.take_damage(99));
        assert_eq!(gate.health(), 0);
        assert_eq!(wall.health(), 0);
        assert!(gate.is_indestructible());
        assert!(wall.is_indestructible());
    }

    #[test]
    fn obstacles_drift_left_with_the_world() {
        let mut rock = Obstacle::asteroid(vec2(600.0, 300.0), true);
        let start = rock.position().x;

        rock.update(1.0, FAR, 1.0);
        let slow = start - rock.position().x;

        let mut fast = Obstacle::asteroid(vec2(600.0, 300.0), true);
        fast.update(1.0, FAR, 1.4);
        let quick = start - fast.position().x;

        assert!(slow > 0.0, "obstacles move left");
        assert!(quick > slow, "later sectors scroll faster");
    }

    #[test]
    fn a_mine_is_destroyable_but_a_rock_needs_its_full_health() {
        let mut mine = Obstacle::space_mine(vec2(600.0, 300.0));
        assert!(!mine.take_damage(1));
        assert!(mine.take_damage(1), "two hits shoot the mine down");

        let mut rock = Obstacle::asteroid(vec2(600.0, 300.0), false);
        assert!(!rock.take_damage(1));
        assert!(rock.take_damage(1), "a small rock takes two hits");
    }
}
