//! Obstacle spawn events and the runner that turns them into placements
//! (FR-19).
//!
//! Like the wave script, this is plain data plus a time cursor: a level says
//! when each hazard appears and where, and the runner reports the ones that are
//! due. Unlike waves, a level's obstacles never loop: the boss closes the
//! sector once the script is spent.

use crate::entities::obstacle::ObstacleKind;

/// One hazard scheduled by a level script.
#[derive(Clone, Copy, Debug)]
pub struct ObstacleSpec {
    /// Seconds after the level starts when the hazard enters from the right.
    pub time: f32,
    /// Which hazard to place.
    pub kind: ObstacleKind,
    /// Vertical placement: the centre for rocks and mines, the centre of the
    /// passable gap for a wall.
    pub y: f32,
    /// Height of the passable gap for a wall, in logical pixels. Ignored by the
    /// other kinds.
    pub gap: f32,
}

/// Plays one level's obstacle script once, then stays finished.
pub struct ObstacleRunner {
    specs: &'static [ObstacleSpec],
    /// Seconds since the level started.
    elapsed: f32,
    /// Whether each spec has been spawned already.
    spawned: Vec<bool>,
}

impl ObstacleRunner {
    /// Runner for `specs`, starting at time zero.
    pub fn new(specs: &'static [ObstacleSpec]) -> Self {
        Self {
            specs,
            elapsed: 0.0,
            spawned: vec![false; specs.len()],
        }
    }

    /// Advances the script and returns everything that should appear this step.
    ///
    /// Spawn times are compared against the same elapsed clock as the wave
    /// runner, so obstacles and enemies stay in sync even if a frame is slow.
    pub fn update(&mut self, dt: f32) -> Vec<ObstacleSpec> {
        self.elapsed += dt;
        let mut due = Vec::new();

        for (index, spec) in self.specs.iter().enumerate() {
            if !self.spawned[index] && self.elapsed >= spec.time {
                self.spawned[index] = true;
                due.push(*spec);
            }
        }

        due
    }
}

#[cfg(test)]
mod tests {
    use super::{ObstacleRunner, ObstacleSpec};
    use crate::entities::obstacle::ObstacleKind;

    const SCRIPT: &[ObstacleSpec] = &[
        ObstacleSpec {
            time: 2.0,
            kind: ObstacleKind::Asteroid,
            y: 200.0,
            gap: 0.0,
        },
        ObstacleSpec {
            time: 4.0,
            kind: ObstacleKind::WreckWall,
            y: 360.0,
            gap: 120.0,
        },
    ];

    #[test]
    fn obstacles_spawn_at_their_scheduled_times() {
        let mut runner = ObstacleRunner::new(SCRIPT);

        assert!(runner.update(1.0).is_empty(), "before the first event");
        let first = runner.update(1.0);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].kind, ObstacleKind::Asteroid);

        let second = runner.update(2.0);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].kind, ObstacleKind::WreckWall);
        assert!(runner.update(10.0).is_empty(), "the script does not loop");
    }

    #[test]
    fn many_small_steps_spawn_the_same_obstacles_once() {
        let mut stepped = ObstacleRunner::new(SCRIPT);
        let mut count = 0;
        for _ in 0..300 {
            count += stepped.update(1.0 / 60.0).len();
        }

        let mut single = ObstacleRunner::new(SCRIPT);
        assert_eq!(count, single.update(5.0).len());
        assert_eq!(count, 2);
    }
}
