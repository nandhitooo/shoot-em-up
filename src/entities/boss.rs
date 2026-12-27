//! The six sector bosses (FR-08, FR-18): each flies in, holds a line, and
//! attacks through three phases as its health drops.
//!
//! A boss owns its own hitbox, health pool and attack plan. Every pattern wins
//! up for at least half a second before it commits, so every attack is readable;
//! the same wind-up drives the renderer's warning glow.

use macroquad::prelude::*;

use crate::config;
use crate::entities::enemy::{EnemyKind, EnemySpawn, MovementPattern};
use crate::entities::enemy_bullet::EnemyBullet;
use crate::render3d;

/// Phase boundaries, as fractions of maximum health.
const PHASE_TWO_AT: f32 = 0.66;
const PHASE_THREE_AT: f32 = 0.33;

/// Which 3D silhouette a boss wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossModel {
    /// Spiked sun with two orbital rings.
    MataFajar,
    /// Long armoured cruiser with side pods.
    PenjelajahSabuk,
    /// Tall crystal heart with orbiting shards.
    JantungGalaksi,
    /// Crowned figure with twin lightning lances.
    RatuPetir,
    /// Wide carrier deck with launch bays.
    KapalInduk,
    /// Dark sphere inside an accretion ring.
    PenjagaSingularitas,
}

/// How a boss attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossPattern {
    /// Aimed shots that widen from one bullet into a fan.
    AimedFans,
    /// A spinning ring of bullets; later phases add arms and spin faster.
    Spiral,
    /// A wall of shots across the screen with one gap at the player's height.
    Gate,
    /// A telegraph line, then a live laser beam that sweeps down.
    Beam,
    /// Releases drones and a radial burst of bullets.
    Summoner,
    /// Winds up, then dashes across the screen and returns.
    Charge,
}

impl BossPattern {
    /// Seconds of visible wind-up before this pattern commits. Never below the
    /// fairness floor in [`config::BOSS_TELEGRAPH_MIN`].
    pub fn telegraph(self) -> f32 {
        match self {
            BossPattern::Beam | BossPattern::Charge => config::BOSS_BEAM_TELEGRAPH,
            _ => config::BOSS_TELEGRAPH_MIN,
        }
    }
}

/// Where a boss takes up position once it has flown in.
#[derive(Clone, Copy, Debug)]
pub struct BossStation {
    /// Vertical line the boss hovers around, in logical pixels.
    pub hold_y: f32,
    /// Half-height of its vertical sweep, in logical pixels. Zero parks it.
    pub sweep: f32,
}

/// A live laser beam, exposed so the world can hurt the ship and the renderer
/// can draw the warning line and the beam itself.
#[derive(Clone, Copy, Debug)]
pub struct BossBeam {
    /// Vertical position of the line, in logical pixels.
    pub y: f32,
    /// True while the beam is live and damaging.
    pub live: bool,
    /// Seconds left in the warning phase, or zero once live.
    pub warning: f32,
}

/// Everything one boss step produced: its shots and any drones it released.
#[derive(Default)]
pub struct BossAttack {
    /// Bullets to add to the world.
    pub bullets: Vec<EnemyBullet>,
    /// Drones to spawn in the world.
    pub drones: Vec<EnemySpawn>,
}

/// Charge sub-state: ready, winding up, dashing left, or flying back.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ChargeState {
    Ready,
    Windup(f32),
    Dash,
    Return,
}

/// Arms per spiral volley, for phases 1 to 3.
const SPIRAL_ARMS: [u32; 3] = [2, 2, 3];
/// Seconds between spiral volleys, for phases 1 to 3.
const SPIRAL_INTERVALS: [f32; 3] = [0.7, 0.55, 0.45];
/// Radians the spiral pattern rotates after each volley.
const SPIRAL_SPIN: f32 = 0.45;

/// Aimed-fan shots per volley, for phases 1 to 3.
const FAN_SHOTS: [u32; 3] = [1, 3, 5];
/// Seconds between aimed volleys, for phases 1 to 3.
const FAN_INTERVALS: [f32; 3] = [1.4, 1.05, 0.85];
/// Total fan width in radians, for phases 1 to 3.
const FAN_SPREAD: [f32; 3] = [0.0, 0.5, 0.9];

/// Seconds between gate walls, for phases 1 to 3.
const GATE_INTERVALS: [f32; 3] = [1.4, 1.1, 0.9];
/// Height of the gap in a gate wall, for phases 1 to 3. Always at least two
/// ship widths so the wall is survivable.
const GATE_GAPS: [f32; 3] = [190.0, 160.0, 130.0];
/// Vertical spacing between the shots of a gate wall.
const GATE_STEP: f32 = 60.0;
/// Margin kept clear at the top and bottom of a gate wall.
const GATE_MARGIN: f32 = 50.0;
/// Gate bullets travel slower than aimed ones so the gap stays readable.
const GATE_BULLET_SPEED: f32 = 240.0;

/// Seconds between beam attacks, for phases 1 to 3.
const BEAM_INTERVALS: [f32; 3] = [1.9, 1.6, 1.3];

/// Seconds between summon attacks, for phases 1 to 3.
const SUMMON_INTERVALS: [f32; 3] = [2.5, 2.0, 1.6];
/// Radial burst size, for phases 1 to 3.
const SUMMON_BURST: [u32; 3] = [10, 12, 14];
/// Drones released per summon.
const SUMMON_DRONES: usize = 2;

/// Seconds between charges, for phases 1 to 3.
const CHARGE_INTERVALS: [f32; 3] = [2.4, 2.0, 1.7];

/// The level boss.
pub struct Boss {
    /// Centre of the boss, in logical pixels.
    position: Vec2,
    /// Vertical line the boss bobs around once it has arrived.
    base_y: f32,
    /// Hitbox width and height, in logical pixels.
    size: Vec2,
    health: i32,
    max_health: i32,
    /// 3D silhouette this boss wears.
    model: BossModel,
    /// Attack used in each of the three phases.
    phases: [BossPattern; 3],
    /// Where and how far it roams while attacking.
    station: BossStation,
    /// Seconds alive, drives the bobbing.
    age: f32,
    /// Last observed phase, used to start the phase-change pause.
    phase_now: u32,
    /// Seconds until the next attack begins winding up.
    fire_timer: f32,
    /// Seconds left in the current wind-up, or zero when committed.
    windup: f32,
    /// Length of the current wind-up, for the renderer's progress.
    windup_total: f32,
    /// Remaining phase-change invulnerability, in seconds.
    invuln: f32,
    /// Remaining white hit flash, in seconds.
    hit_flash: f32,
    /// Current angle of the spiral pattern, in radians.
    spin: f32,
    /// Sub-state of the charge attack.
    charge: ChargeState,
    /// Seconds left warning before the beam fires.
    beam_warning: f32,
    /// Seconds the beam stays live.
    beam_live: f32,
    /// Vertical position of the beam and the warning line.
    beam_y: f32,
}

impl Boss {
    /// Boss that enters from `position` with `health`, a `size` hitbox, `model`
    /// silhouette, one attack per phase and a roaming `station`.
    pub fn new(
        position: Vec2,
        health: i32,
        size: Vec2,
        model: BossModel,
        phases: [BossPattern; 3],
        station: BossStation,
    ) -> Self {
        Self {
            position,
            base_y: station.hold_y,
            size,
            health,
            max_health: health,
            model,
            phases,
            station,
            age: 0.0,
            phase_now: 1,
            fire_timer: 0.8,
            windup: 0.0,
            windup_total: 0.0,
            invuln: 0.0,
            hit_flash: 0.0,
            spin: 0.0,
            charge: ChargeState::Ready,
            beam_warning: 0.0,
            beam_live: 0.0,
            beam_y: station.hold_y,
        }
    }

    /// One fixed logic step: fly in, hover, and attack according to the phase.
    pub fn update(&mut self, dt: f32, player: Vec2) -> BossAttack {
        self.age += dt;
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        self.tick_beam(dt);

        // Phase change: a full second of invulnerability and silence.
        if self.invuln > 0.0 {
            self.invuln = (self.invuln - dt).max(0.0);
            self.windup = 0.0;
            return BossAttack::default();
        }

        // Fly in without shooting, then hold and bob.
        if self.position.x > config::BOSS_HOLD_X {
            self.position.x =
                (self.position.x - config::BOSS_ENTRY_SPEED * dt).max(config::BOSS_HOLD_X);
            return BossAttack::default();
        }

        // Detect the phase change on the step after the damage landed.
        let phase = self.phase();
        if phase != self.phase_now {
            self.phase_now = phase;
            self.invuln = config::BOSS_PHASE_INVULN;
            self.fire_timer = 0.5;
            self.windup = 0.0;
            self.windup_total = 0.0;
            self.charge = ChargeState::Ready;
            self.beam_warning = 0.0;
            self.beam_live = 0.0;
            return BossAttack::default();
        }

        match self.pattern() {
            BossPattern::Charge => self.update_charge(dt),
            _ => self.update_pattern(dt, player),
        }
    }

    /// Zero-based attack phase, for indexing the per-phase tuning tables.
    fn phase_index(&self) -> usize {
        (self.phase() - 1) as usize
    }

    /// The pattern this boss uses in its current phase.
    pub fn pattern(&self) -> BossPattern {
        self.phases[self.phase_index()]
    }

    /// Applies damage from a player bullet. Ignored during the phase-change
    /// invulnerability window. Returns true when the hit landed.
    pub fn take_damage(&mut self, damage: i32) -> bool {
        if self.invuln > 0.0 || !self.is_alive() {
            return false;
        }

        self.health = (self.health - damage).max(0);
        self.hit_flash = config::ENEMY_HIT_FLASH_TIME;
        true
    }

    /// False once the health pool is empty.
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }

    /// Remaining health, for the boss bar.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// Starting health, for scaling the boss bar.
    pub fn max_health(&self) -> i32 {
        self.max_health
    }

    /// Hitbox width and height, in logical pixels.
    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// 3D silhouette this boss wears.
    pub fn model(&self) -> BossModel {
        self.model
    }

    /// Centre of the boss, in logical pixels.
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Current attack phase, 1 to 3 (drives both attack and tint).
    pub fn phase(&self) -> u32 {
        let ratio = self.health as f32 / self.max_health.max(1) as f32;
        if ratio > PHASE_TWO_AT {
            1
        } else if ratio > PHASE_THREE_AT {
            2
        } else {
            3
        }
    }

    /// True while the phase-change invulnerability is running.
    pub fn invulnerable(&self) -> bool {
        self.invuln > 0.0
    }

    /// Remaining white hit flash, in seconds, for the renderer.
    pub fn hit_flash(&self) -> f32 {
        self.hit_flash
    }

    /// Progress through the current wind-up, 0 to 1. Drives the warning glow.
    pub fn telegraph(&self) -> f32 {
        if self.windup_total > 0.0 && self.windup > 0.0 {
            1.0 - self.windup / self.windup_total
        } else if self.beam_warning > 0.0 {
            1.0 - self.beam_warning / config::BOSS_BEAM_TELEGRAPH
        } else if let ChargeState::Windup(left) = self.charge {
            1.0 - left / config::BOSS_CHARGE_TELEGRAPH
        } else {
            0.0
        }
    }

    /// True while the boss is dashing across the screen.
    pub fn dashing(&self) -> bool {
        self.charge == ChargeState::Dash
    }

    /// The beam this boss is currently warning about or firing.
    pub fn beam(&self) -> Option<BossBeam> {
        if self.beam_warning > 0.0 {
            Some(BossBeam {
                y: self.beam_y,
                live: false,
                warning: self.beam_warning,
            })
        } else if self.beam_live > 0.0 {
            Some(BossBeam {
                y: self.beam_y,
                live: true,
                warning: 0.0,
            })
        } else {
            None
        }
    }

    /// Axis-aligned hitbox, sized per boss (PRD section 7.5).
    pub fn rect(&self) -> Rect {
        Rect::new(
            self.position.x - self.size.x * 0.5,
            self.position.y - self.size.y * 0.5,
            self.size.x,
            self.size.y,
        )
    }

    /// Point the boss's bullets leave from: its left edge.
    fn muzzle(&self) -> Vec2 {
        self.position - vec2(self.size.x * 0.5, 0.0)
    }

    /// Counts down the beam's warning and live windows, sweeping the line down
    /// while it is live.
    fn tick_beam(&mut self, dt: f32) {
        if self.beam_warning > 0.0 {
            self.beam_warning -= dt;
            if self.beam_warning <= 0.0 {
                self.beam_warning = 0.0;
                self.beam_live = config::BOSS_BEAM_TIME;
            }
            return;
        }

        if self.beam_live > 0.0 {
            self.beam_live = (self.beam_live - dt).max(0.0);
            self.beam_y = (self.beam_y + config::BOSS_BEAM_SWEEP * dt)
                .min(config::LOGICAL_HEIGHT as f32 - 20.0);
        }
    }

    /// Wind-up, then commit. Every pattern except Charge comes through here.
    fn update_pattern(&mut self, dt: f32, player: Vec2) -> BossAttack {
        self.position.y = self.base_y + (self.age * 0.9).sin() * self.station.sweep;

        if self.windup > 0.0 {
            self.windup -= dt;
            if self.windup > 0.0 {
                return BossAttack::default();
            }
            self.windup = 0.0;
            return self.fire(player);
        }

        self.fire_timer = (self.fire_timer - dt).max(0.0);
        if self.fire_timer > 0.0 {
            return BossAttack::default();
        }

        self.windup = self.pattern().telegraph();
        self.windup_total = self.windup;
        self.fire_timer = 0.0;
        BossAttack::default()
    }

    /// Fires the pattern once, mixing in the previous phase's attack in phase 3.
    fn fire(&mut self, player: Vec2) -> BossAttack {
        let index = self.phase_index();
        let phase = self.phase();
        let origin = self.muzzle();
        let mut attack = BossAttack::default();

        match self.pattern() {
            BossPattern::AimedFans => {
                self.fire_timer = FAN_INTERVALS[index];
                attack.bullets = self.volley(origin, player, FAN_SHOTS[index], FAN_SPREAD[index]);
                if phase == 3 {
                    // Phase 3 mixes in the spiral it opened with.
                    attack.bullets.extend(self.spiral_shots(2));
                }
            }
            BossPattern::Spiral => {
                self.fire_timer = SPIRAL_INTERVALS[index];
                attack.bullets = self.spiral_shots(SPIRAL_ARMS[index]);
                if phase == 3 {
                    // Phase 3 adds the aimed fan from phase 1.
                    attack
                        .bullets
                        .extend(self.volley(origin, player, 3, FAN_SPREAD[1]));
                }
            }
            BossPattern::Gate => {
                self.fire_timer = GATE_INTERVALS[index];
                attack.bullets = self.gate(origin, player.y, GATE_GAPS[index]);
                if phase == 3 {
                    attack.bullets.extend(self.volley(origin, player, 1, 0.0));
                }
            }
            BossPattern::Beam => {
                self.fire_timer = BEAM_INTERVALS[index];
                self.beam_warning = config::BOSS_BEAM_TELEGRAPH;
                self.beam_y = player.y.clamp(60.0, config::LOGICAL_HEIGHT as f32 - 60.0);
                if phase == 3 {
                    attack
                        .bullets
                        .extend(self.volley(origin, player, 3, FAN_SPREAD[1]));
                }
            }
            BossPattern::Summoner => {
                self.fire_timer = SUMMON_INTERVALS[index];
                attack.bullets = self.radial_burst(SUMMON_BURST[index]);
                for slot in 0..SUMMON_DRONES {
                    let offset = if slot == 0 { -1.0 } else { 1.0 };
                    let y = (origin.y + offset * self.size.y * 0.55)
                        .clamp(40.0, config::LOGICAL_HEIGHT as f32 - 40.0);
                    attack.drones.push(EnemySpawn {
                        position: vec2(origin.x - 20.0, y),
                        kind: EnemyKind::Drone,
                        pattern: MovementPattern::Straight,
                    });
                }
            }
            BossPattern::Charge => {}
        }

        attack
    }

    /// Wind-up, dash across the screen, then fly back to the hold line.
    fn update_charge(&mut self, dt: f32) -> BossAttack {
        let index = self.phase_index();

        match self.charge {
            ChargeState::Ready => {
                self.position.y = self.base_y;
                self.fire_timer = (self.fire_timer - dt).max(0.0);
                if self.fire_timer <= 0.0 {
                    self.windup = config::BOSS_CHARGE_TELEGRAPH;
                    self.windup_total = self.windup;
                    self.charge = ChargeState::Windup(config::BOSS_CHARGE_TELEGRAPH);
                }
            }
            ChargeState::Windup(left) => {
                let left = (left - dt).max(0.0);
                self.windup = left;
                // Pull back a little, so the dash starts with a readable lunge.
                self.position.x = (self.position.x + 70.0 * dt).min(config::BOSS_HOLD_X + 70.0);
                self.position.y = self.base_y;
                if left <= 0.0 {
                    self.charge = ChargeState::Dash;
                } else {
                    self.charge = ChargeState::Windup(left);
                }
            }
            ChargeState::Dash => {
                self.position.x -= config::BOSS_CHARGE_SPEED * dt;
                self.position.y = self.base_y;
                if self.position.x <= config::BOSS_CHARGE_LEFT_X {
                    self.position.x = config::BOSS_CHARGE_LEFT_X;
                    self.charge = ChargeState::Return;
                }
            }
            ChargeState::Return => {
                self.position.x =
                    (self.position.x + config::BOSS_RETURN_SPEED * dt).min(config::BOSS_HOLD_X);
                if self.position.x >= config::BOSS_HOLD_X {
                    self.charge = ChargeState::Ready;
                    self.fire_timer = CHARGE_INTERVALS[index];
                }
            }
        }

        BossAttack::default()
    }

    /// One rotating ring of `arms` bullets from the muzzle.
    fn spiral_shots(&mut self, arms: u32) -> Vec<EnemyBullet> {
        let origin = self.muzzle();
        let step = std::f32::consts::TAU / arms as f32;

        let bullets = (0..arms)
            .map(|arm| {
                let direction = Vec2::from_angle(self.spin + arm as f32 * step);
                EnemyBullet::heading(origin, direction, config::ENEMY_BULLET_SPEED)
            })
            .collect();

        self.spin = (self.spin + SPIRAL_SPIN).rem_euclid(std::f32::consts::TAU);
        bullets
    }

    /// A ring of `count` bullets flying out in every direction.
    fn radial_burst(&mut self, count: u32) -> Vec<EnemyBullet> {
        let origin = self.muzzle();
        let offset = self.spin;

        (0..count)
            .map(|index| {
                let angle = offset + index as f32 * std::f32::consts::TAU / count.max(1) as f32;
                EnemyBullet::heading(origin, Vec2::from_angle(angle), config::ENEMY_BULLET_SPEED)
            })
            .collect()
    }

    /// Fires a vertical wall of bullets with a gap of `gap` centred on
    /// `player_y`.
    fn gate(&self, origin: Vec2, player_y: f32, gap: f32) -> Vec<EnemyBullet> {
        let half_gap = gap * 0.5;
        let top = GATE_MARGIN;
        let bottom = config::LOGICAL_HEIGHT as f32 - GATE_MARGIN;
        let gap_centre = player_y.clamp(top + half_gap, bottom - half_gap);

        let mut bullets = Vec::new();
        let mut y = top;
        while y <= bottom {
            if (y - gap_centre).abs() > half_gap {
                bullets.push(EnemyBullet::heading(
                    vec2(origin.x, y),
                    vec2(-1.0, 0.0),
                    GATE_BULLET_SPEED,
                ));
            }
            y += GATE_STEP;
        }
        bullets
    }

    /// Fires `shots` bullets fanned across `spread` radians, centred on `target`.
    fn volley(&self, origin: Vec2, target: Vec2, shots: u32, spread: f32) -> Vec<EnemyBullet> {
        let base = (target - origin).normalize_or_zero();
        let base_angle = if base == Vec2::ZERO {
            std::f32::consts::PI
        } else {
            base.y.atan2(base.x)
        };

        (0..shots)
            .map(|index| {
                let offset = if shots <= 1 {
                    0.0
                } else {
                    (index as f32 / (shots - 1) as f32 - 0.5) * spread
                };
                EnemyBullet::heading(
                    origin,
                    Vec2::from_angle(base_angle + offset),
                    config::ENEMY_BULLET_SPEED,
                )
            })
            .collect()
    }

    /// Draws the 3D boss, its telegraph glow and its beam.
    pub fn draw(&self, time: f32) {
        render3d::draw_boss(self, time);
        if let Some(beam) = self.beam() {
            render3d::draw_boss_beam(beam, time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Boss, BossModel, BossPattern, BossStation};
    use crate::config;
    use crate::entities::enemy_bullet::EnemyBullet;
    use macroquad::prelude::{Vec2, vec2};

    const DT: f32 = 1.0 / 60.0;
    const PLAYER: Vec2 = Vec2::new(140.0, 360.0);
    /// Station that holds the boss still, so volley geometry is predictable.
    const PARKED: BossStation = BossStation {
        hold_y: 360.0,
        sweep: 0.0,
    };
    /// Every pattern the fleet uses.
    const PATTERNS: [BossPattern; 6] = [
        BossPattern::AimedFans,
        BossPattern::Spiral,
        BossPattern::Gate,
        BossPattern::Beam,
        BossPattern::Summoner,
        BossPattern::Charge,
    ];

    /// Boss of `health` in every phase using `pattern`, already on station and
    /// past its phase-change pause.
    fn arrived(pattern: BossPattern, health: i32) -> Boss {
        arrived_at(pattern, health, PARKED)
    }

    fn arrived_at(pattern: BossPattern, health: i32, station: BossStation) -> Boss {
        let mut boss = Boss::new(
            vec2(1298.0, station.hold_y),
            300,
            vec2(140.0, 100.0),
            BossModel::MataFajar,
            [pattern; 3],
            station,
        );
        boss.take_damage(300 - health);

        // Two seconds to fly in, plus the phase-change pause if the damage
        // crossed a boundary.
        for _ in 0..180 {
            let _ = boss.update(DT, PLAYER);
        }
        boss
    }

    /// Advances the boss until `done` is true, returning the elapsed time.
    fn run_until(boss: &mut Boss, limit: f32, done: impl Fn(&Boss) -> bool) -> f32 {
        let mut elapsed = 0.0;
        while elapsed < limit {
            let _ = boss.update(DT, PLAYER);
            elapsed += DT;
            if done(boss) {
                return elapsed;
            }
        }
        elapsed
    }

    #[test]
    fn every_pattern_telegraphs_for_at_least_half_a_second() {
        for pattern in PATTERNS {
            assert!(
                pattern.telegraph() >= config::BOSS_TELEGRAPH_MIN,
                "{pattern:?} is not telegraphed"
            );
        }
    }

    #[test]
    fn the_first_attack_waits_for_the_telegraph() {
        for pattern in PATTERNS {
            // Start on station, with the full first-attack timer ahead.
            let mut boss = Boss::new(
                vec2(config::BOSS_HOLD_X, 360.0),
                300,
                vec2(140.0, 100.0),
                BossModel::MataFajar,
                [pattern; 3],
                PARKED,
            );
            let mut warning = 0.0;
            let mut acted = false;

            for _ in 0..300 {
                let attack = boss.update(DT, PLAYER);
                warning += DT;
                acted = !attack.bullets.is_empty()
                    || !attack.drones.is_empty()
                    || boss.beam().is_some()
                    || boss.dashing();
                if acted {
                    break;
                }
            }

            assert!(acted, "{pattern:?} never attacked");
            assert!(
                warning >= config::BOSS_TELEGRAPH_MIN,
                "{pattern:?} attacked after only {warning:.2}s"
            );
        }
    }

    #[test]
    fn phases_flip_at_66_and_33_percent() {
        let mut boss = Boss::new(
            vec2(900.0, 300.0),
            300,
            vec2(140.0, 100.0),
            BossModel::MataFajar,
            [BossPattern::AimedFans; 3],
            PARKED,
        );
        assert_eq!(boss.phase(), 1);

        boss.take_damage(102); // 198/300 = 66%: phase 2
        assert_eq!(boss.phase(), 2);

        boss.take_damage(99); // 99/300 = 33%: phase 3
        assert_eq!(boss.phase(), 3);
    }

    #[test]
    fn a_phase_change_grants_one_second_of_invulnerability() {
        let mut boss = arrived(BossPattern::AimedFans, 300);
        // Drop it to half health: that is phase 2.
        boss.take_damage(160);
        let _ = boss.update(DT, PLAYER);

        assert!(boss.invulnerable(), "the phase change shields the boss");
        let before = boss.health();
        assert!(!boss.take_damage(100), "hits are ignored while shielded");
        assert_eq!(boss.health(), before);

        for _ in 0..(config::BOSS_PHASE_INVULN * 60.0) as u32 + 2 {
            let _ = boss.update(DT, PLAYER);
        }
        assert!(!boss.invulnerable(), "the shield expires");
        boss.take_damage(10);
        assert_eq!(boss.health(), before - 10, "damage lands again");
    }

    #[test]
    fn a_phase_change_pauses_firing() {
        let mut boss = arrived(BossPattern::Spiral, 300);
        boss.take_damage(160);
        let _ = boss.update(DT, PLAYER);

        for _ in 0..(config::BOSS_PHASE_INVULN * 60.0) as u32 - 2 {
            let attack = boss.update(DT, PLAYER);
            assert!(
                attack.bullets.is_empty() && attack.drones.is_empty(),
                "the boss should hold fire during the phase change"
            );
        }
    }

    #[test]
    fn a_gate_wall_keeps_a_two_ship_wide_gap_in_every_phase() {
        for health in [300, 180, 60] {
            let mut boss = arrived(BossPattern::Gate, health);
            let mut wall = Vec::new();
            for _ in 0..240 {
                let attack = boss.update(DT, PLAYER);
                if !attack.bullets.is_empty() {
                    wall = attack.bullets;
                    break;
                }
            }

            assert!(!wall.is_empty(), "the gate should fire a wall");
            let mut heights: Vec<f32> = wall
                .iter()
                .map(|bullet| {
                    let rect = bullet.rect();
                    rect.y + rect.h * 0.5
                })
                .collect();
            heights.sort_by(f32::total_cmp);

            let mut widest: f32 = *heights.first().unwrap_or(&0.0);
            for pair in heights.windows(2) {
                widest = widest.max(pair[1] - pair[0]);
            }
            let bottom = config::LOGICAL_HEIGHT as f32 - *heights.last().unwrap_or(&0.0);
            widest = widest.max(bottom);

            // Measure the clear gap between shot edges, not their centres.
            let clear = widest - config::ENEMY_BULLET_SIZE;
            assert!(
                clear >= config::PLAYER_SIZE * 2.0,
                "phase health {health}: clear gap of {clear} is too narrow: {heights:?}"
            );
        }
    }

    #[test]
    fn no_pattern_exceeds_the_bullet_cap() {
        for pattern in PATTERNS {
            let mut boss = arrived(pattern, 60);
            let mut live: Vec<EnemyBullet> = Vec::new();
            let mut peak = 0;

            for _ in 0..(20.0 * 60.0) as u32 {
                let attack = boss.update(DT, PLAYER);
                live.extend(attack.bullets);
                for bullet in &mut live {
                    bullet.update(DT);
                }
                live.retain(|bullet| !bullet.is_offscreen());
                peak = peak.max(live.len());
            }

            assert!(
                peak <= config::BOSS_MAX_BULLETS,
                "{pattern:?} reached {peak} live bullets"
            );
        }
    }

    #[test]
    fn a_charge_telegraphs_then_dashes_and_returns() {
        let mut boss = arrived(BossPattern::Charge, 300);
        let telegraph = run_until(&mut boss, 6.0, |boss| boss.dashing());
        assert!(
            telegraph >= config::BOSS_CHARGE_TELEGRAPH - DT,
            "the dash was telegraphed for {telegraph:.2}s"
        );

        let mut left_x = boss.position().x;
        for _ in 0..60 {
            let _ = boss.update(DT, PLAYER);
            left_x = left_x.min(boss.position().x);
        }
        assert!(
            left_x < config::LOGICAL_WIDTH as f32 * 0.6,
            "the dash should cross the screen, reached {left_x}"
        );

        let back = run_until(&mut boss, 6.0, |boss| {
            boss.position().x >= config::BOSS_HOLD_X - 0.5
        });
        assert!(back < 6.0, "the boss should fly back to its line");
    }

    #[test]
    fn a_beam_warns_before_it_fires() {
        let mut boss = arrived(BossPattern::Beam, 300);

        let warning = run_until(&mut boss, 4.0, |boss| {
            boss.beam().is_some_and(|beam| !beam.live)
        });
        assert!(warning >= config::BOSS_TELEGRAPH_MIN);

        let live = run_until(&mut boss, 4.0, |boss| {
            boss.beam().is_some_and(|beam| beam.live)
        });
        assert!(live < 4.0, "the beam should go live after its warning");
        assert!(boss.beam().is_some_and(|beam| beam.live));
    }

    #[test]
    fn every_phase_changes_the_attack() {
        for pattern in PATTERNS {
            let early = simulate(pattern, 300);
            let late = simulate(pattern, 60);
            assert_ne!(
                early, late,
                "phase 1 and phase 3 of {pattern:?} play identically"
            );
        }
    }

    /// Coarse signature of eight seconds of a pattern: bullets fired, drones
    /// released, beams started and dashes begun.
    fn simulate(pattern: BossPattern, health: i32) -> (u32, u32, u32, u32) {
        let mut boss = arrived(pattern, health);
        let (mut bullets, mut drones, mut beams, mut dashes) = (0, 0, 0, 0);
        let mut was_live = false;
        let mut was_dashing = false;

        for _ in 0..(8.0 * 60.0) as u32 {
            let attack = boss.update(DT, PLAYER);
            bullets += attack.bullets.len() as u32;
            drones += attack.drones.len() as u32;

            let live = boss.beam().is_some_and(|beam| beam.live);
            if live && !was_live {
                beams += 1;
            }
            was_live = live;

            if boss.dashing() && !was_dashing {
                dashes += 1;
            }
            was_dashing = boss.dashing();
        }

        (bullets, drones, beams, dashes)
    }

    #[test]
    fn the_final_boss_plan_runs_charge_gate_then_spiral() {
        let mut boss = Boss::new(
            vec2(1298.0, 220.0),
            300,
            vec2(165.0, 165.0),
            BossModel::PenjagaSingularitas,
            [BossPattern::Charge, BossPattern::Gate, BossPattern::Spiral],
            BossStation {
                hold_y: 220.0,
                sweep: 0.0,
            },
        );
        for _ in 0..180 {
            let _ = boss.update(DT, PLAYER);
        }
        assert_eq!(boss.pattern(), BossPattern::Charge);

        boss.take_damage(120); // 60% left: phase 2
        let _ = boss.update(DT, PLAYER);
        assert_eq!(boss.pattern(), BossPattern::Gate);

        for _ in 0..(config::BOSS_PHASE_INVULN * 60.0) as u32 + 2 {
            let _ = boss.update(DT, PLAYER);
        }
        boss.take_damage(100); // 27% left: phase 3
        let _ = boss.update(DT, PLAYER);
        assert_eq!(boss.pattern(), BossPattern::Spiral);
    }

    #[test]
    fn a_hitbox_is_sized_per_boss() {
        let boss = Boss::new(
            vec2(900.0, 300.0),
            100,
            vec2(200.0, 110.0),
            BossModel::KapalInduk,
            [BossPattern::Summoner; 3],
            PARKED,
        );
        let rect = boss.rect();
        assert!((rect.w - 200.0).abs() < f32::EPSILON);
        assert!((rect.h - 110.0).abs() < f32::EPSILON);
    }

    #[test]
    fn summoners_release_drones_alongside_their_burst() {
        let mut boss = arrived(BossPattern::Summoner, 300);
        for _ in 0..600 {
            let attack = boss.update(DT, PLAYER);
            if !attack.drones.is_empty() {
                assert_eq!(attack.drones.len(), super::SUMMON_DRONES);
                assert!(
                    !attack.bullets.is_empty(),
                    "the summon also fires a radial burst"
                );
                return;
            }
        }
        panic!("the summoner never released a drone");
    }
}
