//! Wave script data and the runner that turns it into spawn requests (FR-04).
//!
//! A level is a list of [`Wave`] values: plain data with no behaviour. The
//! runner only tracks time and how many enemies of each wave have appeared, so
//! the script can later be loaded from a file (FR-20, M3) without changing
//! this code.

use crate::entities::enemy::{EnemyKind, MovementPattern};

/// One entry in a level's wave script.
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    /// Seconds after the level starts when this wave begins.
    pub time: f32,
    /// Number of enemies in the wave.
    pub count: u32,
    /// Seconds between two enemies of the same wave.
    pub interval: f32,
    /// Vertical spawn line, in logical pixels.
    pub y: f32,
    /// Ship class, which supplies health, size, speed, score and tint.
    pub kind: EnemyKind,
    /// Movement the spawned enemies follow.
    pub pattern: MovementPattern,
}

/// An enemy the script wants to spawn now.
#[derive(Clone, Copy, Debug)]
pub struct SpawnRequest {
    /// Vertical spawn line, in logical pixels.
    pub y: f32,
    /// Ship class the enemy should be built from.
    pub kind: EnemyKind,
    /// Movement the enemy should follow.
    pub pattern: MovementPattern,
}

/// Plays one wave script, looping it forever until levels exist (M3).
pub struct WaveRunner {
    waves: &'static [Wave],
    /// Seconds since the current pass through the script began.
    elapsed: f32,
    /// Enemies already spawned, per wave.
    spawned: Vec<u32>,
}

impl WaveRunner {
    /// Runner for `waves`, starting at time zero.
    pub fn new(waves: &'static [Wave]) -> Self {
        Self {
            waves,
            elapsed: 0.0,
            spawned: vec![0; waves.len()],
        }
    }

    /// Advances the script and returns everything that should spawn this step.
    ///
    /// Spawn times are computed from the wave start plus `n * interval` rather
    /// than accumulated, so long runs cannot drift.
    pub fn update(&mut self, dt: f32) -> Vec<SpawnRequest> {
        self.elapsed += dt;
        let mut requests = Vec::new();

        for (index, wave) in self.waves.iter().enumerate() {
            let spawned = &mut self.spawned[index];
            while *spawned < wave.count
                && self.elapsed >= wave.time + *spawned as f32 * wave.interval
            {
                *spawned += 1;
                requests.push(SpawnRequest {
                    y: wave.y,
                    kind: wave.kind,
                    pattern: wave.pattern,
                });
            }
        }

        if self.is_finished() {
            self.restart();
        }

        requests
    }

    /// True once every wave has spawned all of its enemies.
    fn is_finished(&self) -> bool {
        self.waves
            .iter()
            .zip(&self.spawned)
            .all(|(wave, spawned)| *spawned >= wave.count)
    }

    /// Loops the script. M3 replaces this with a level-complete screen.
    fn restart(&mut self) {
        self.elapsed = 0.0;
        self.spawned.fill(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{Wave, WaveRunner};
    use crate::entities::enemy::{EnemyKind, MovementPattern};

    const SCRIPT: &[Wave] = &[Wave {
        time: 1.0,
        count: 2,
        interval: 0.5,
        y: 200.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 40.0,
            frequency: 1.5,
        },
    }];

    #[test]
    fn waves_spawn_at_their_scheduled_times() {
        let mut runner = WaveRunner::new(SCRIPT);

        assert!(runner.update(0.5).is_empty(), "before the wave start");
        assert_eq!(runner.update(0.5).len(), 1, "first enemy at t=1.0");
        assert_eq!(runner.update(0.5).len(), 1, "second enemy at t=1.5");
        assert!(runner.update(0.5).is_empty(), "wave is exhausted");
    }

    #[test]
    fn spawns_carry_the_wave_placement_kind_and_pattern() {
        let mut runner = WaveRunner::new(SCRIPT);

        let spawns = runner.update(1.0);

        assert_eq!(spawns.len(), 1);
        assert!((spawns[0].y - 200.0).abs() < f32::EPSILON);
        assert_eq!(spawns[0].kind, EnemyKind::Weaver);
        assert_eq!(
            spawns[0].pattern,
            MovementPattern::Sine {
                amplitude: 40.0,
                frequency: 1.5
            }
        );
    }

    #[test]
    fn script_loops_after_the_last_enemy() {
        let mut runner = WaveRunner::new(SCRIPT);

        // Whole script: enemies at 1.0 and 1.5.
        assert_eq!(runner.update(2.0).len(), 2);

        assert!(runner.update(0.5).is_empty(), "new pass starts at zero");
        assert_eq!(runner.update(0.6).len(), 1, "script replays");
    }

    #[test]
    fn many_small_steps_match_one_big_step() {
        let mut stepped = WaveRunner::new(SCRIPT);
        let mut single = WaveRunner::new(SCRIPT);

        let mut stepped_spawns = 0;
        for _ in 0..120 {
            stepped_spawns += stepped.update(1.0 / 60.0).len();
        }
        let single_spawns = single.update(2.0).len();

        assert_eq!(stepped_spawns, single_spawns);
    }
}
