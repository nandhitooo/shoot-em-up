//! GPU-free particle and popup effects (Task 5).
//!
//! Everything lives in fixed pools sized at start-up: spawning never allocates
//! and never grows past the hard caps, which keeps the busiest sector at a
//! steady frame rate. The simulation here is pure data; `render3d` draws it.

use macroquad::prelude::{Vec2, vec2};

/// Hard cap on live particles. The busiest sector must stay under it.
pub const MAX_PARTICLES: usize = 600;
/// Hard cap on floating score/combo popups.
pub const MAX_POPUPS: usize = 32;

/// What one particle looks like and how it moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    /// Small bright dot, the everyday hit spark.
    Spark,
    /// Tumbling shard thrown out by an explosion.
    Debris,
    /// Slow, expanding puff that fades quickly.
    Smoke,
    /// Short-lived bright flash, used for muzzles and bomb cores.
    Flash,
    /// Fading dot behind a thruster.
    Trail,
}

/// One particle. Plain data so the pool is one flat array.
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    /// Position in logical pixels.
    pub position: Vec2,
    /// Velocity in logical pixels per second.
    pub velocity: Vec2,
    /// Seconds alive.
    pub age: f32,
    /// Seconds before it disappears.
    pub lifetime: f32,
    /// Base radius in logical pixels.
    pub size: f32,
    /// RGB tint.
    pub tint: [u8; 3],
    /// Shape and motion style.
    pub kind: ParticleKind,
    /// Rotation of a debris shard, in radians.
    pub spin: f32,
    /// Fraction of velocity lost per second, from 0 to 1.
    pub drag: f32,
}

impl Particle {
    /// Parked placeholder used to fill the pool.
    const EMPTY: Self = Self {
        position: Vec2::new(0.0, 0.0),
        velocity: Vec2::new(0.0, 0.0),
        age: 0.0,
        lifetime: 1.0,
        size: 1.0,
        tint: [255, 255, 255],
        kind: ParticleKind::Spark,
        spin: 0.0,
        drag: 0.0,
    };
}

/// Fixed pool of particles.
pub struct Particles {
    pool: Vec<Particle>,
    alive: usize,
    seed: u32,
}

impl Default for Particles {
    fn default() -> Self {
        Self::new()
    }
}

impl Particles {
    /// Pool with room for [`MAX_PARTICLES`], allocated once.
    pub fn new() -> Self {
        Self {
            pool: vec![Particle::EMPTY; MAX_PARTICLES],
            alive: 0,
            seed: 0x9E37_79B9,
        }
    }

    /// Number of live particles.
    pub fn len(&self) -> usize {
        self.alive
    }

    /// True when nothing is alive.
    pub fn is_empty(&self) -> bool {
        self.alive == 0
    }

    /// Adds one particle. Returns false when the pool is full.
    pub fn spawn(&mut self, particle: Particle) -> bool {
        if self.alive >= MAX_PARTICLES {
            return false;
        }

        self.pool[self.alive] = particle;
        self.alive += 1;
        true
    }

    /// Ages, moves and retires particles. No allocation, ever.
    pub fn update(&mut self, dt: f32) {
        let mut index = 0;
        while index < self.alive {
            let dead = {
                let particle = &mut self.pool[index];
                particle.age += dt;
                particle.velocity *= (1.0 - particle.drag * dt).max(0.0);
                particle.position += particle.velocity * dt;
                particle.spin += dt * 3.0;
                particle.age >= particle.lifetime
            };

            if dead {
                self.alive -= 1;
                self.pool.swap(index, self.alive);
            } else {
                index += 1;
            }
        }
    }

    /// Live particles, in pool order.
    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.pool[..self.alive].iter()
    }

    /// Removes everything, for a level change.
    pub fn clear(&mut self) {
        self.alive = 0;
    }

    /// One fading dot behind a thruster.
    pub fn trail(&mut self, position: Vec2, tint: [u8; 3], size: f32) {
        self.spawn(Particle {
            position,
            velocity: vec2(-70.0, 0.0),
            age: 0.0,
            lifetime: 0.35,
            size,
            tint,
            kind: ParticleKind::Trail,
            spin: 0.0,
            drag: 3.0,
        });
    }

    /// A quick bright flash, for muzzle fire.
    pub fn muzzle(&mut self, position: Vec2, tint: [u8; 3]) {
        for index in 0..3 {
            let angle = self.unit() * std::f32::consts::TAU;
            let lifetime = 0.09 + index as f32 * 0.02;
            let size = 5.0 - index as f32;
            self.spawn(Particle {
                position,
                velocity: vec2(angle.cos(), angle.sin()) * 120.0,
                age: 0.0,
                lifetime,
                size,
                tint,
                kind: ParticleKind::Flash,
                spin: 0.0,
                drag: 8.0,
            });
        }
    }

    /// A ring of sparks at a bullet impact.
    pub fn impact(&mut self, position: Vec2, tint: [u8; 3]) {
        for index in 0..4 {
            let jitter = self.unit();
            let angle = index as f32 * std::f32::consts::TAU / 4.0 + jitter;
            self.spawn(Particle {
                position,
                velocity: vec2(angle.cos(), angle.sin()) * 160.0,
                age: 0.0,
                lifetime: 0.16,
                size: 2.6,
                tint,
                kind: ParticleKind::Spark,
                spin: 0.0,
                drag: 5.0,
            });
        }
    }

    /// Sparks, shards and smoke scaled to the victim's size.
    pub fn explosion(&mut self, position: Vec2, radius: f32, tint: [u8; 3]) {
        let sparks = (8 + radius as usize / 3).min(36);
        let shards = (4 + radius as usize / 8).min(14);

        for index in 0..sparks {
            let jitter = self.unit();
            let angle = index as f32 * std::f32::consts::TAU / sparks as f32 + jitter * 0.4;
            let speed = radius * (1.6 + self.unit() * 2.4);
            let lifetime = 0.32 + self.unit() * 0.25;
            let size = 2.0 + radius * 0.02;
            self.spawn(Particle {
                position,
                velocity: vec2(angle.cos(), angle.sin()) * speed,
                age: 0.0,
                lifetime,
                size,
                tint,
                kind: ParticleKind::Spark,
                spin: 0.0,
                drag: 2.4,
            });
        }

        for index in 0..shards {
            let angle = index as f32 * std::f32::consts::TAU / shards as f32 + 0.7;
            let speed = radius * (0.9 + self.unit());
            let lifetime = 0.55 + self.unit() * 0.3;
            let size = 3.0 + radius * 0.03;
            let spin = self.unit() * std::f32::consts::TAU;
            self.spawn(Particle {
                position,
                velocity: vec2(angle.cos(), angle.sin()) * speed,
                age: 0.0,
                lifetime,
                size,
                tint: [190, 190, 200],
                kind: ParticleKind::Debris,
                spin,
                drag: 0.8,
            });
        }

        for _ in 0..5 {
            let jitter = self.unit();
            let drift = vec2(jitter - 0.5, self.unit() - 0.5) * 40.0;
            let size = radius * 0.22;
            self.spawn(Particle {
                position,
                velocity: drift,
                age: 0.0,
                lifetime: 0.45,
                size,
                tint,
                kind: ParticleKind::Smoke,
                spin: 0.0,
                drag: 1.5,
            });
        }
    }

    /// Deterministic random in `0.0..1.0` so effects are reproducible in tests.
    fn unit(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }
}

/// A floating "+300" or "x4" that drifts upward and fades.
#[derive(Clone, Copy, Debug)]
pub struct Popup {
    /// Where it appeared, in logical pixels.
    pub position: Vec2,
    /// Number to show.
    pub value: u32,
    /// True for a combo tag ("x4"), false for points ("+300").
    pub combo: bool,
    /// Seconds alive.
    pub age: f32,
    /// Seconds before it disappears.
    pub lifetime: f32,
}

impl Popup {
    const EMPTY: Self = Self {
        position: Vec2::new(0.0, 0.0),
        value: 0,
        combo: false,
        age: 0.0,
        lifetime: 1.0,
    };
}

/// Fixed pool of score/combo popups.
pub struct Popups {
    pool: Vec<Popup>,
    alive: usize,
}

impl Default for Popups {
    fn default() -> Self {
        Self::new()
    }
}

impl Popups {
    /// Pool with room for [`MAX_POPUPS`], allocated once.
    pub fn new() -> Self {
        Self {
            pool: vec![Popup::EMPTY; MAX_POPUPS],
            alive: 0,
        }
    }

    /// Number of live popups.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.alive
    }

    /// Adds a popup, dropping it if the pool is full.
    pub fn push(&mut self, position: Vec2, value: u32, combo: bool) -> bool {
        if self.alive >= MAX_POPUPS {
            return false;
        }

        self.pool[self.alive] = Popup {
            position,
            value,
            combo,
            age: 0.0,
            lifetime: if combo { 0.9 } else { 1.1 },
        };
        self.alive += 1;
        true
    }

    /// Ages and retires popups.
    pub fn update(&mut self, dt: f32) {
        let mut index = 0;
        while index < self.alive {
            let dead = {
                let popup = &mut self.pool[index];
                popup.age += dt;
                popup.position.y -= 34.0 * dt;
                popup.age >= popup.lifetime
            };

            if dead {
                self.alive -= 1;
                self.pool.swap(index, self.alive);
            } else {
                index += 1;
            }
        }
    }

    /// Live popups, in pool order.
    pub fn iter(&self) -> impl Iterator<Item = &Popup> {
        self.pool[..self.alive].iter()
    }

    /// Removes everything, for a level change.
    pub fn clear(&mut self) {
        self.alive = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_PARTICLES, MAX_POPUPS, ParticleKind, Particles, Popups};
    use macroquad::prelude::{Vec2, vec2};

    #[test]
    fn the_particle_pool_never_exceeds_its_cap() {
        let mut particles = Particles::new();
        for index in 0..(MAX_PARTICLES * 4) {
            particles.spawn(super::Particle {
                position: vec2(index as f32, 0.0),
                velocity: Vec2::ZERO,
                age: 0.0,
                lifetime: 1.0,
                size: 1.0,
                tint: [255, 255, 255],
                kind: ParticleKind::Spark,
                spin: 0.0,
                drag: 0.0,
            });
        }

        assert_eq!(particles.len(), MAX_PARTICLES);
    }

    #[test]
    fn explosions_stay_inside_the_cap() {
        let mut particles = Particles::new();
        for _ in 0..120 {
            particles.explosion(vec2(600.0, 300.0), 120.0, [255, 140, 60]);
        }

        assert!(particles.len() <= MAX_PARTICLES);
    }

    #[test]
    fn dead_particles_are_recycled() {
        let mut particles = Particles::new();
        particles.impact(vec2(10.0, 10.0), [255, 255, 255]);
        let spawned = particles.len();
        assert!(spawned > 0);

        particles.update(1.0);

        assert!(particles.is_empty(), "short-lived sparks expire");
        particles.trail(vec2(0.0, 0.0), [255, 100, 60], 3.0);
        assert_eq!(particles.len(), 1);
    }

    #[test]
    fn the_particle_count_only_shrinks_when_particles_die() {
        let mut particles = Particles::new();
        particles.explosion(vec2(600.0, 300.0), 80.0, [255, 140, 60]);
        let before = particles.len();

        for _ in 0..10 {
            particles.update(1.0 / 60.0);
        }

        assert!(
            particles.len() <= before,
            "no particle should be created by updating"
        );
    }

    #[test]
    fn the_popup_pool_never_exceeds_its_cap() {
        let mut popups = Popups::new();
        for index in 0..(MAX_POPUPS * 3) {
            popups.push(vec2(10.0, index as f32), 100, false);
        }

        assert_eq!(popups.len(), MAX_POPUPS);
    }
}
