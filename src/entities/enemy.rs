//! Enemies, their movement patterns (FR-16) and their shots (FR-17).
//!
//! The movement behaviour is selected by [`MovementPattern`] and the stats by
//! [`EnemyKind`]; wave data drives both (see `crate::level`). The 3D model lives
//! in `crate::render3d`.
//!
//! [`EnemyKind::stats`] is the data table for enemy tuning: every HP, hitbox
//! size, flight speed, score value and hull tint lives there, so adding a kind
//! is one row rather than a new branch in the gameplay code.

use macroquad::prelude::*;

use crate::config;
use crate::entities::enemy_bullet::EnemyBullet;
use crate::render3d;

/// How an enemy moves once spawned, and what it throws at the ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MovementPattern {
    /// Straight run to the left.
    Straight,
    /// Straight run while weaving around the spawn line.
    Sine { amplitude: f32, frequency: f32 },
    /// Straight run while steering towards the player's height.
    Chase,
    /// Flies in, halts mid-screen and fires aimed shots (FR-16/FR-17).
    StopAndShoot { fire_interval: f32 },
    /// Crawls forward while telegraphing, then dashes left fast.
    Diver { telegraph: f32 },
    /// Flies straight and drops a slow mine every interval.
    Bomber { drop_interval: f32 },
    /// Flies straight and fires a three-way spread every interval.
    Spread { fire_interval: f32 },
    /// Flies straight and releases three drones once, after the delay.
    Carrier { release_delay: f32 },
}

/// Which ship class an enemy belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    /// Straight-running rank and file.
    Scout,
    /// Weaves around its spawn line.
    Weaver,
    /// Chases the ship's height.
    Hunter,
    /// Holds mid-screen and fires aimed shots.
    Gunner,
    /// Telegraphs, then dashes. Spawned by the Task 3 sector scripts.
    #[allow(dead_code)]
    Diver,
    /// Drops slow mines in its wake. Spawned by the Task 3 sector scripts.
    #[allow(dead_code)]
    Bomber,
    /// Armoured, fires a three-way spread. Spawned by the Task 3 sector scripts.
    #[allow(dead_code)]
    Tank,
    /// Releases drones. Spawned by the Task 3 sector scripts.
    #[allow(dead_code)]
    Carrier,
    /// Small, fragile escort released by a carrier.
    Drone,
}

/// One row of the enemy data table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyStats {
    /// Hits needed to destroy the enemy.
    pub health: i32,
    /// Hitbox edge length, in logical pixels.
    pub size: f32,
    /// Flight speed towards the left, in logical pixels per second.
    pub speed: f32,
    /// Points awarded for destroying it, before the combo multiplier.
    pub score: u32,
    /// Base hull colour, also the tint the hit flash blends towards.
    pub tint: [u8; 3],
}

impl EnemyKind {
    /// The full tuning row for this kind.
    pub const fn stats(self) -> EnemyStats {
        match self {
            EnemyKind::Scout => EnemyStats {
                health: 1,
                size: config::ENEMY_SIZE,
                speed: config::ENEMY_SPEED,
                score: config::SCORE_PER_ENEMY,
                tint: [209, 51, 61],
            },
            EnemyKind::Weaver => EnemyStats {
                health: 2,
                size: 34.0,
                speed: 190.0,
                score: 120,
                tint: [128, 56, 214],
            },
            EnemyKind::Hunter => EnemyStats {
                health: 1,
                size: 38.0,
                speed: 220.0,
                score: 150,
                tint: [184, 97, 31],
            },
            EnemyKind::Gunner => EnemyStats {
                health: 3,
                size: 40.0,
                speed: 170.0,
                score: 200,
                tint: [41, 102, 204],
            },
            EnemyKind::Diver => EnemyStats {
                health: 2,
                size: 32.0,
                speed: 240.0,
                score: 160,
                tint: [240, 200, 60],
            },
            EnemyKind::Bomber => EnemyStats {
                health: 3,
                size: 44.0,
                speed: 150.0,
                score: 220,
                tint: [60, 200, 120],
            },
            EnemyKind::Tank => EnemyStats {
                health: 6,
                size: 48.0,
                speed: 120.0,
                score: 300,
                tint: [140, 150, 160],
            },
            EnemyKind::Carrier => EnemyStats {
                health: 12,
                size: 56.0,
                speed: 90.0,
                score: 500,
                tint: [240, 120, 160],
            },
            EnemyKind::Drone => EnemyStats {
                health: 1,
                size: 18.0,
                speed: 260.0,
                score: 40,
                tint: [210, 230, 245],
            },
        }
    }

    /// The movement class this kind flies by default.
    ///
    /// Wave scripts may override the parameters (amplitude, intervals), but the
    /// variant always matches this one; carriers use it to arm their drones.
    pub fn movement(self) -> MovementPattern {
        match self {
            EnemyKind::Scout | EnemyKind::Drone => MovementPattern::Straight,
            EnemyKind::Weaver => MovementPattern::Sine {
                amplitude: 80.0,
                frequency: 2.5,
            },
            EnemyKind::Hunter => MovementPattern::Chase,
            EnemyKind::Gunner => MovementPattern::StopAndShoot { fire_interval: 1.4 },
            EnemyKind::Diver => MovementPattern::Diver { telegraph: 0.9 },
            EnemyKind::Bomber => MovementPattern::Bomber { drop_interval: 2.2 },
            EnemyKind::Tank => MovementPattern::Spread { fire_interval: 1.6 },
            EnemyKind::Carrier => MovementPattern::Carrier { release_delay: 5.0 },
        }
    }

    /// Hitbox edge length, in logical pixels.
    pub fn size(self) -> f32 {
        self.stats().size
    }

    /// Points awarded for destroying an enemy of this kind.
    pub fn score(self) -> u32 {
        self.stats().score
    }

    /// Radius of the explosion drawn when this kind dies. Bigger hulls pop
    /// bigger, so a carrier's death reads differently from a drone's.
    pub fn blast_radius(self) -> f32 {
        self.stats().size
    }
}

/// An enemy a carrier wants to release this step.
#[derive(Clone, Copy, Debug)]
pub struct EnemySpawn {
    /// Centre to spawn at, in logical pixels.
    pub position: Vec2,
    /// Kind of the new enemy.
    pub kind: EnemyKind,
    /// Behaviour the new enemy follows.
    pub pattern: MovementPattern,
}

/// A single enemy ship.
pub struct Enemy {
    /// Centre of the enemy, in logical pixels.
    position: Vec2,
    /// Ship class, which supplies size, speed, score and tint.
    kind: EnemyKind,
    /// Behaviour for this enemy.
    pattern: MovementPattern,
    /// Vertical line the enemy spawned on; the oscillation centre for `Sine`.
    base_y: f32,
    /// Seconds alive, which drives oscillating patterns and the diver telegraph.
    age: f32,
    /// Seconds until the next shot, for firing patterns.
    fire_timer: f32,
    /// True once a carrier has released its escorts; it only releases once.
    released: bool,
    /// Remaining hit points; the enemy dies at zero.
    health: i32,
    /// Seconds of white hit flash left after taking damage.
    flash: f32,
}

impl Enemy {
    /// Spawns an enemy centred on `position` with the given class and behaviour.
    pub fn new(position: Vec2, kind: EnemyKind, pattern: MovementPattern) -> Self {
        let fire_timer = match pattern {
            MovementPattern::StopAndShoot { fire_interval } => fire_interval,
            MovementPattern::Bomber { drop_interval } => drop_interval,
            MovementPattern::Spread { fire_interval } => fire_interval,
            MovementPattern::Carrier { release_delay } => release_delay,
            _ => 0.0,
        };

        Self {
            position,
            kind,
            pattern,
            base_y: position.y,
            age: 0.0,
            fire_timer,
            released: false,
            health: kind.stats().health,
            flash: 0.0,
        }
    }

    /// Ship class of this enemy.
    pub fn kind(&self) -> EnemyKind {
        self.kind
    }

    /// Remaining hit points.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// True while the enemy still has hit points left.
    pub fn is_alive(&self) -> bool {
        self.health() > 0
    }

    /// Applies `amount` damage and starts the hit flash.
    ///
    /// Returns `true` when this hit destroyed the enemy, so the caller only
    /// scores, explodes and drops for a kill.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        self.health = (self.health - amount.max(0)).max(0);
        self.flash = config::ENEMY_HIT_FLASH_TIME;
        !self.is_alive()
    }

    /// Seconds of hit flash left, used by the renderer.
    pub fn hit_flash(&self) -> f32 {
        self.flash
    }

    /// How far a diver is through its telegraph, from 0 to 1.
    ///
    /// Zero for every other kind and zero again once the dash starts, so the
    /// renderer only pulses during the warning window.
    pub fn telegraph_progress(&self) -> f32 {
        match self.pattern {
            MovementPattern::Diver { telegraph } if telegraph > 0.0 && self.age < telegraph => {
                (self.age / telegraph).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// One fixed logic step. `player` is the steering target for `Chase`, the
    /// aim point for the shooters and the gap the diver closes on.
    ///
    /// Shots land in `shots` and released escorts in `spawns`, so the caller
    /// owns both buffers and a step allocates nothing unless something fires.
    pub fn update(
        &mut self,
        dt: f32,
        player: Vec2,
        shots: &mut Vec<EnemyBullet>,
        spawns: &mut Vec<EnemySpawn>,
    ) {
        self.age += dt;
        self.flash = (self.flash - dt).max(0.0);
        let speed = self.kind.stats().speed;

        match self.pattern {
            MovementPattern::Straight => {
                self.position.x -= speed * dt;
            }
            MovementPattern::Sine {
                amplitude,
                frequency,
            } => {
                self.position.x -= speed * dt;
                self.position.y = self.base_y + amplitude * (self.age * frequency).sin();
            }
            MovementPattern::Chase => {
                self.position.x -= speed * dt;
                let max_step = config::ENEMY_CHASE_SPEED * dt;
                self.position.y += (player.y - self.position.y).clamp(-max_step, max_step);
            }
            MovementPattern::StopAndShoot { fire_interval } => {
                // Fly in until the hold line, then stay put and open fire.
                if self.position.x > config::ENEMY_STOP_X {
                    self.position.x = (self.position.x - speed * dt).max(config::ENEMY_STOP_X);
                } else {
                    self.fire_timer = (self.fire_timer - dt).max(0.0);
                    if self.fire_timer <= 0.0 {
                        self.fire_timer = fire_interval;
                        shots.push(EnemyBullet::aimed_at(
                            self.muzzle(),
                            player,
                            config::ENEMY_BULLET_SPEED,
                        ));
                    }
                }
            }
            MovementPattern::Diver { telegraph } => {
                if self.age < telegraph {
                    // Wind-up: creep forward so the dash is readable.
                    self.position.x -= speed * config::DIVER_TELEGRAPH_SPEED_SCALE * dt;
                } else {
                    self.position.x -= speed * config::DIVER_DASH_MULTIPLIER * dt;
                }
            }
            MovementPattern::Bomber { drop_interval } => {
                self.position.x -= speed * dt;
                self.fire_timer = (self.fire_timer - dt).max(0.0);
                if self.fire_timer <= 0.0 {
                    self.fire_timer = drop_interval;
                    shots.push(EnemyBullet::heavy(self.muzzle()));
                }
            }
            MovementPattern::Spread { fire_interval } => {
                self.position.x -= speed * dt;
                self.fire_timer = (self.fire_timer - dt).max(0.0);
                if self.fire_timer <= 0.0 {
                    self.fire_timer = fire_interval;
                    let aim = player - self.muzzle();
                    for offset in [-config::ENEMY_SPREAD_ANGLE, 0.0, config::ENEMY_SPREAD_ANGLE] {
                        shots.push(EnemyBullet::needle_at(
                            self.muzzle(),
                            self.muzzle() + rotate(aim, offset),
                        ));
                    }
                }
            }
            MovementPattern::Carrier { release_delay } => {
                self.position.x -= speed * dt;
                // One release, three drones: the carrier is a one-shot threat.
                if !self.released && self.age >= release_delay {
                    self.released = true;
                    for lane in [-1.0, 0.0, 1.0] {
                        spawns.push(EnemySpawn {
                            position: self.position
                                + vec2(0.0, lane * config::CARRIER_DRONE_SPACING),
                            kind: EnemyKind::Drone,
                            pattern: EnemyKind::Drone.movement(),
                        });
                    }
                }
            }
        }

        // Keep the whole enemy on screen even when an oscillation overshoots.
        let half = self.kind.size() * 0.5;
        self.position.y = self
            .position
            .y
            .clamp(half, config::LOGICAL_HEIGHT as f32 - half);
    }

    /// Centre of the enemy, used as the drop point when it is destroyed.
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Point the enemy's bullets leave from: its left edge.
    fn muzzle(&self) -> Vec2 {
        self.position - vec2(self.kind.size() * 0.5, 0.0)
    }

    /// Axis-aligned hitbox, used for bullet collision (PRD section 7.5).
    pub fn rect(&self) -> Rect {
        rect_around(self.position, self.kind.size())
    }

    /// True once the enemy has left the left edge of the play area.
    pub fn is_offscreen(&self) -> bool {
        self.position.x + self.kind.size() * 0.5 < 0.0
    }

    /// Draws the 3D fighter, tinted by kind, flashed while recently hit and
    /// pulsing while a diver telegraphs.
    pub fn draw(&self, time: f32) {
        render3d::draw_enemy(
            self.position,
            self.kind,
            self.hit_flash(),
            self.telegraph_progress(),
            time,
        );
    }
}

/// Rotates `v` by `angle` radians.
fn rotate(v: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

/// Axis-aligned box of `size` centred on `centre`.
pub fn rect_around(centre: Vec2, size: f32) -> Rect {
    let half = size * 0.5;
    Rect::new(centre.x - half, centre.y - half, size, size)
}

#[cfg(test)]
mod tests {
    use super::{Enemy, EnemyKind, EnemySpawn, MovementPattern};
    use crate::config;
    use crate::entities::enemy_bullet::{EnemyBullet, EnemyBulletKind};
    use macroquad::prelude::vec2;

    const DT: f32 = 1.0 / 60.0;
    const PLAYER: macroquad::prelude::Vec2 = macroquad::prelude::Vec2::new(140.0, 360.0);
    /// The full roster, in the order block B lists it.
    const KINDS: [EnemyKind; 9] = [
        EnemyKind::Scout,
        EnemyKind::Weaver,
        EnemyKind::Hunter,
        EnemyKind::Gunner,
        EnemyKind::Diver,
        EnemyKind::Bomber,
        EnemyKind::Tank,
        EnemyKind::Carrier,
        EnemyKind::Drone,
    ];

    /// One logic step that collects everything the enemy produced.
    fn step(enemy: &mut Enemy) -> (Vec<EnemyBullet>, Vec<EnemySpawn>) {
        let mut shots = Vec::new();
        let mut spawns = Vec::new();
        enemy.update(DT, PLAYER, &mut shots, &mut spawns);
        (shots, spawns)
    }

    fn straight_enemy() -> Enemy {
        Enemy::new(
            vec2(600.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        )
    }

    #[test]
    fn every_kind_has_its_documented_stats() {
        for kind in KINDS {
            let stats = kind.stats();
            assert!(stats.health > 0, "{kind:?} starts with health");
            assert!(stats.size > 0.0, "{kind:?} has a hitbox");
            assert!(stats.speed > 0.0, "{kind:?} can move");
            assert!(stats.score > 0, "{kind:?} is worth points");
            assert_ne!(stats.tint, [0, 0, 0], "{kind:?} has a hull tint");
        }

        // The roster numbers block B fixes.
        assert_eq!(EnemyKind::Tank.stats().health, 6);
        assert_eq!(EnemyKind::Carrier.stats().health, 12);
        assert_eq!(EnemyKind::Drone.stats().health, 1);
        assert_eq!(EnemyKind::Scout.stats().score, config::SCORE_PER_ENEMY);
        assert!(
            EnemyKind::Drone.stats().size < EnemyKind::Scout.stats().size,
            "a drone is smaller than a scout"
        );
        assert!(
            EnemyKind::Carrier.stats().size > EnemyKind::Tank.stats().size,
            "the carrier is the biggest hull"
        );

        // Explosions scale with the hull.
        assert!(
            EnemyKind::Carrier.blast_radius() > EnemyKind::Drone.blast_radius(),
            "a carrier pops bigger than a drone"
        );
    }

    #[test]
    fn every_kind_has_its_own_tint_and_score() {
        let tints: Vec<[u8; 3]> = KINDS.iter().map(|kind| kind.stats().tint).collect();
        let scores: Vec<u32> = KINDS.iter().map(|kind| kind.stats().score).collect();

        for (index, tint) in tints.iter().enumerate() {
            assert!(
                !tints.iter().skip(index + 1).any(|other| other == tint),
                "two kinds share a tint"
            );
        }
        assert_eq!(
            scores.len(),
            scores
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            "two kinds share a score value"
        );
    }

    #[test]
    fn every_kind_flies_its_documented_movement() {
        use std::mem::discriminant;
        assert_eq!(KINDS.len(), 9, "eight kinds plus the drone");

        let families = [
            (EnemyKind::Scout, MovementPattern::Straight),
            (
                EnemyKind::Weaver,
                MovementPattern::Sine {
                    amplitude: 0.0,
                    frequency: 0.0,
                },
            ),
            (EnemyKind::Hunter, MovementPattern::Chase),
            (
                EnemyKind::Gunner,
                MovementPattern::StopAndShoot { fire_interval: 0.0 },
            ),
            (EnemyKind::Diver, MovementPattern::Diver { telegraph: 0.0 }),
            (
                EnemyKind::Bomber,
                MovementPattern::Bomber { drop_interval: 0.0 },
            ),
            (
                EnemyKind::Tank,
                MovementPattern::Spread { fire_interval: 0.0 },
            ),
            (
                EnemyKind::Carrier,
                MovementPattern::Carrier { release_delay: 0.0 },
            ),
            (EnemyKind::Drone, MovementPattern::Straight),
        ];

        for (kind, expected) in families {
            assert_eq!(
                discriminant(&kind.movement()),
                discriminant(&expected),
                "{kind:?} flies the wrong movement class"
            );
        }
    }

    #[test]
    fn a_lethal_hit_reports_the_kill() {
        let mut enemy = straight_enemy();
        assert!(enemy.is_alive());

        assert!(enemy.take_damage(1), "one point kills a one-hit enemy");
        assert!(!enemy.is_alive());
        assert_eq!(enemy.health(), 0, "health never goes negative");
    }

    #[test]
    fn a_tank_takes_six_hits_and_the_last_one_kills() {
        let mut tank = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Tank,
            MovementPattern::Spread { fire_interval: 1.0 },
        );

        for hit in 1..6 {
            assert!(!tank.take_damage(1), "hit {hit} must not kill the tank");
            assert!(tank.is_alive());
        }

        assert!(tank.take_damage(1), "the sixth hit destroys the tank");
        assert!(!tank.is_alive());
    }

    #[test]
    fn a_hit_short_of_zero_leaves_the_enemy_alive_and_flashing() {
        let mut enemy = straight_enemy();

        assert!(!enemy.take_damage(0), "no damage means no kill");
        assert!(enemy.is_alive());
        assert_eq!(enemy.health(), 1);
        assert!(enemy.hit_flash() > 0.0, "even a chip hit starts the flash");
    }

    #[test]
    fn hit_flash_fades_after_its_window() {
        let mut enemy = straight_enemy();
        enemy.take_damage(0);
        let window = config::ENEMY_HIT_FLASH_TIME;
        let steps = (window / DT).ceil() as u32 + 2;

        for _ in 0..steps {
            let _ = step(&mut enemy);
        }

        assert_eq!(enemy.hit_flash(), 0.0, "the flash must expire");
    }

    #[test]
    fn enemy_leaves_the_screen_to_the_left() {
        let mut enemy = Enemy::new(
            vec2(40.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        );
        assert!(!enemy.is_offscreen());

        for _ in 0..30 {
            let _ = step(&mut enemy);
        }

        assert!(enemy.is_offscreen());
    }

    #[test]
    fn hitbox_is_square_around_the_centre() {
        let enemy = straight_enemy();
        let rect = enemy.rect();
        assert!(rect.w > 0.0 && rect.w == rect.h);
        assert!((rect.x + rect.w * 0.5 - 600.0).abs() < f32::EPSILON);
        assert!((rect.y + rect.h * 0.5 - 300.0).abs() < f32::EPSILON);
    }

    #[test]
    fn straight_enemy_keeps_its_line() {
        let mut enemy = straight_enemy();

        for _ in 0..60 {
            let _ = step(&mut enemy);
        }

        assert!((enemy.position.y - 300.0).abs() < f32::EPSILON);
        assert!((enemy.position.x - (600.0 - config::ENEMY_SPEED)).abs() < 1e-3);
    }

    #[test]
    fn sine_enemy_weaves_around_its_spawn_line() {
        let mut enemy = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Weaver,
            MovementPattern::Sine {
                amplitude: 80.0,
                frequency: 2.0,
            },
        );

        // A full period brings it back to the spawn line.
        let mut max_offset: f32 = 0.0;
        for _ in 0..60 {
            let _ = step(&mut enemy);
            max_offset = max_offset.max((enemy.position.y - 300.0).abs());
        }

        assert!(max_offset > 1.0, "sine enemy should leave its line");
        assert!(
            max_offset <= 80.0 + 1e-3,
            "amplitude must be respected, got {max_offset}"
        );
    }

    #[test]
    fn stop_and_shoot_enemy_holds_the_line_and_fires() {
        let mut enemy = Enemy::new(
            vec2(1298.0, 300.0),
            EnemyKind::Gunner,
            MovementPattern::StopAndShoot { fire_interval: 0.5 },
        );

        let mut shots = 0;
        for _ in 0..300 {
            if !step(&mut enemy).0.is_empty() {
                shots += 1;
            }
        }

        assert!((enemy.position.x - config::ENEMY_STOP_X).abs() < 1e-3);
        assert!(shots >= 4, "should keep firing once halted, got {shots}");
    }

    #[test]
    fn stop_and_shoot_enemy_is_silent_while_flying_in() {
        let mut enemy = Enemy::new(
            vec2(1298.0, 300.0),
            EnemyKind::Gunner,
            MovementPattern::StopAndShoot { fire_interval: 0.1 },
        );

        assert!(step(&mut enemy).0.is_empty());
    }

    #[test]
    fn chase_enemy_closes_in_on_the_player_height() {
        let mut enemy = Enemy::new(
            vec2(900.0, 100.0),
            EnemyKind::Hunter,
            MovementPattern::Chase,
        );
        let start_gap = (PLAYER.y - 100.0).abs();

        for _ in 0..30 {
            let _ = step(&mut enemy);
        }

        let gap = (PLAYER.y - enemy.position.y).abs();
        assert!(gap < start_gap, "chase should reduce the height gap");
    }

    #[test]
    fn diver_telegraphs_before_it_dashes() {
        let telegraph = 0.5;
        let mut diver = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Diver,
            MovementPattern::Diver { telegraph },
        );
        let start = diver.position.x;

        // Inside the telegraph window it only creeps.
        for _ in 0..20 {
            let _ = step(&mut diver);
        }
        let crept = start - diver.position.x;
        assert!(diver.telegraph_progress() > 0.0, "the warning is running");

        // After the window it covers far more ground per step.
        for _ in 0..30 {
            let _ = step(&mut diver);
        }
        let dashing = (start - diver.position.x) - crept;
        assert!(
            dashing > crept * 3.0,
            "the dash ({dashing}px) must be much faster than the telegraph ({crept}px)"
        );
        assert_eq!(
            diver.telegraph_progress(),
            0.0,
            "the warning stops once the dash starts"
        );
    }

    #[test]
    fn bomber_drops_a_heavy_shot_on_its_interval() {
        let mut bomber = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Bomber,
            MovementPattern::Bomber { drop_interval: 0.5 },
        );

        let mut drops = 0;
        for _ in 0..60 {
            let (shots, _) = step(&mut bomber);
            for shot in shots {
                assert_eq!(
                    shot.kind(),
                    EnemyBulletKind::Heavy,
                    "bombers drop heavy shots"
                );
                drops += 1;
            }
        }

        assert!(drops >= 2, "one drop per interval, got {drops}");
        assert!(
            step(&mut bomber).1.is_empty(),
            "bombers do not release escorts"
        );
    }

    #[test]
    fn tank_fires_a_three_way_spread() {
        let mut tank = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Tank,
            MovementPattern::Spread { fire_interval: 0.5 },
        );

        let mut volley = Vec::new();
        for _ in 0..60 {
            let (shots, _) = step(&mut tank);
            if !shots.is_empty() {
                volley = shots;
                break;
            }
        }

        assert_eq!(volley.len(), 3, "a tank volley is three shots");
        for shot in &volley {
            assert_eq!(shot.kind(), EnemyBulletKind::Needle);
        }

        // The three shots must fan out: step them one tick and compare how far
        // they moved vertically, which differs only if the angles differ.
        let before: Vec<_> = volley.iter().map(|shot| shot.position()).collect();
        for shot in &mut volley {
            shot.update(1.0 / 60.0);
        }
        let drift: Vec<f32> = volley
            .iter()
            .zip(&before)
            .map(|(shot, before)| shot.position().y - before.y)
            .collect();

        assert!(
            drift[0] > drift[1] + 1e-3 && drift[1] > drift[2] + 1e-3,
            "the spread should fan out, got {drift:?}"
        );
    }

    #[test]
    fn carrier_releases_exactly_three_drones_once() {
        let mut carrier = Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Carrier,
            MovementPattern::Carrier { release_delay: 0.5 },
        );

        let mut released = Vec::new();
        // Run well past two release windows: the carrier must not release again.
        for _ in 0..180 {
            let (_, spawns) = step(&mut carrier);
            released.extend(spawns);
        }

        assert_eq!(released.len(), 3, "a carrier releases exactly three drones");
        for spawn in &released {
            assert_eq!(spawn.kind, EnemyKind::Drone);
            assert_eq!(spawn.pattern, MovementPattern::Straight);
        }
        assert!(
            released[0].position.y < released[1].position.y
                && released[1].position.y < released[2].position.y,
            "the drones come out in lanes"
        );
        assert!(step(&mut carrier).0.is_empty(), "a carrier does not shoot");
    }
}
