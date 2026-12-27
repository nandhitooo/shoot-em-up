//! Level data, wave scripts and obstacle events (PRD sections 7.2, FR-20/FR-21).
//!
//! Levels stay in code: retuning one is an edit to the data below, not to the
//! spawning logic. Loading scripts from files (RON) needs a serialisation
//! dependency and is scheduled for M3 (FR-20).
//!
//! Each level owns four things: its wave script, its obstacle events, its boss
//! and its look. Palettes are plain RGB bytes rather than renderer colours so
//! that this module stays independent of macroquad (PRD section 12).

pub mod obstacle;
pub mod wave;

pub use obstacle::{ObstacleRunner, ObstacleSpec};
pub use wave::{Wave, WaveRunner};

use crate::entities::boss::{BossModel, BossPattern, BossStation};
use crate::entities::enemy::{EnemyKind, MovementPattern};
use crate::entities::obstacle::ObstacleKind;

/// A boss encounter scheduled after a level's waves (FR-08, FR-18).
#[derive(Clone, Copy, Debug)]
pub struct BossSpec {
    /// Name shown in the warning and the boss health bar.
    pub name: &'static str,
    /// Seconds after the level starts when the boss flies in.
    pub time: f32,
    /// Health the boss starts with.
    pub health: i32,
    /// Hitbox width, in logical pixels.
    pub width: f32,
    /// Hitbox height, in logical pixels.
    pub height: f32,
    /// Which 3D silhouette the boss wears.
    pub model: BossModel,
    /// One attack per phase, in order.
    pub phases: [BossPattern; 3],
    /// Where the boss holds position: a centre brawler, a low sweeper or a high
    /// sniper.
    pub station: BossStation,
}

/// Colours of a level's scrolling backdrop, in RGB.
#[derive(Clone, Copy, Debug)]
pub struct SpaceTheme {
    /// Colour behind everything, drawn first each frame.
    pub background: [u8; 3],
    /// Star tint of each parallax layer, back to front.
    pub stars: [[u8; 3]; 3],
    /// Tints of the two drifting nebula clouds.
    pub nebula: [[u8; 3]; 2],
    /// Multiplier on the parallax scroll speeds, so later levels feel faster.
    pub scroll_scale: f32,
}

/// The signature backdrop feature of a sector. Values only for now; Task 5
/// draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// Soft drifting nebula clouds.
    Nebula,
    /// Tumbling rocks between the stars.
    AsteroidBelt,
    /// A bright galactic core burning at the far end.
    GalaxyCore,
    /// Sheets of ion lightning.
    IonStorm,
    /// Derelict hulls drifting past.
    ShipGraveyard,
    /// A vast dark gate on the horizon.
    BlackGate,
}

/// One playable level: a script, a boss and a look.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    /// Name shown on the HUD and the level banner.
    pub name: &'static str,
    /// Backdrop palette for this sector.
    pub theme: SpaceTheme,
    /// Signature backdrop feature, drawn from Task 5.
    #[allow(dead_code)] // Staged data: the Task 5 backdrop renderer reads this.
    pub backdrop: Backdrop,
    /// Waves, in spawn order.
    pub waves: &'static [Wave],
    /// Obstacle events, in spawn order.
    pub obstacles: &'static [ObstacleSpec],
    /// Boss that closes the level.
    pub boss: BossSpec,
}

/// Nebula Fajar: soft purple dawn clouds, the gentlest script.
const LEVEL_01_WAVES: &[Wave] = &[
    Wave {
        time: 2.0,
        count: 3,
        interval: 0.7,
        y: 360.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 6.0,
        count: 5,
        interval: 0.5,
        y: 240.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 90.0,
            frequency: 2.2,
        },
    },
    Wave {
        time: 11.0,
        count: 4,
        interval: 0.8,
        y: 500.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 14.0,
        count: 2,
        interval: 2.0,
        y: 300.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 1.6 },
    },
    Wave {
        time: 16.0,
        count: 6,
        interval: 0.4,
        y: 360.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 21.0,
        count: 4,
        interval: 0.6,
        y: 180.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 60.0,
            frequency: 3.0,
        },
    },
];

/// Sabuk Asteroid: rust-coloured dust, more chasers and tighter spacing.
const LEVEL_02_WAVES: &[Wave] = &[
    Wave {
        time: 1.5,
        count: 4,
        interval: 0.55,
        y: 300.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 5.0,
        count: 4,
        interval: 0.5,
        y: 200.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 110.0,
            frequency: 2.6,
        },
    },
    Wave {
        time: 9.0,
        count: 6,
        interval: 0.35,
        y: 480.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 12.5,
        count: 3,
        interval: 1.4,
        y: 360.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 1.2 },
    },
    Wave {
        time: 16.0,
        count: 5,
        interval: 0.4,
        y: 150.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 70.0,
            frequency: 3.4,
        },
    },
    Wave {
        time: 19.5,
        count: 6,
        interval: 0.3,
        y: 520.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 23.0,
        count: 8,
        interval: 0.3,
        y: 360.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
];

/// Inti Galaksi: cold cyan light, the densest script.
const LEVEL_03_WAVES: &[Wave] = &[
    Wave {
        time: 1.0,
        count: 5,
        interval: 0.45,
        y: 220.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 4.0,
        count: 5,
        interval: 0.4,
        y: 540.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 100.0,
            frequency: 3.0,
        },
    },
    Wave {
        time: 7.5,
        count: 8,
        interval: 0.28,
        y: 360.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 11.0,
        count: 4,
        interval: 1.0,
        y: 280.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 0.9 },
    },
    Wave {
        time: 14.0,
        count: 6,
        interval: 0.3,
        y: 140.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 60.0,
            frequency: 4.0,
        },
    },
    Wave {
        time: 16.5,
        count: 6,
        interval: 0.3,
        y: 620.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 60.0,
            frequency: 4.0,
        },
    },
    Wave {
        time: 19.0,
        count: 8,
        interval: 0.25,
        y: 400.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 22.0,
        count: 10,
        interval: 0.22,
        y: 340.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
];

/// Badai Ion: a violet storm that hides the first divers.
const LEVEL_04_WAVES: &[Wave] = &[
    Wave {
        time: 1.5,
        count: 6,
        interval: 0.55,
        y: 300.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 5.0,
        count: 7,
        interval: 0.5,
        y: 200.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 100.0,
            frequency: 2.6,
        },
    },
    Wave {
        time: 8.5,
        count: 4,
        interval: 1.2,
        y: 480.0,
        kind: EnemyKind::Diver,
        pattern: MovementPattern::Diver { telegraph: 0.9 },
    },
    Wave {
        time: 12.0,
        count: 4,
        interval: 1.2,
        y: 360.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 1.2 },
    },
    Wave {
        time: 15.0,
        count: 8,
        interval: 0.35,
        y: 560.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 18.0,
        count: 6,
        interval: 0.9,
        y: 160.0,
        kind: EnemyKind::Diver,
        pattern: MovementPattern::Diver { telegraph: 0.7 },
    },
    Wave {
        time: 21.0,
        count: 8,
        interval: 0.4,
        y: 420.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 70.0,
            frequency: 3.4,
        },
    },
    Wave {
        time: 24.0,
        count: 12,
        interval: 0.25,
        y: 340.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
];

/// Kuburan Armada: hulks and bombers drifting through dead space.
const LEVEL_05_WAVES: &[Wave] = &[
    Wave {
        time: 1.0,
        count: 6,
        interval: 0.45,
        y: 220.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 4.0,
        count: 6,
        interval: 0.4,
        y: 540.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 100.0,
            frequency: 3.0,
        },
    },
    Wave {
        time: 7.0,
        count: 4,
        interval: 1.6,
        y: 260.0,
        kind: EnemyKind::Bomber,
        pattern: MovementPattern::Bomber { drop_interval: 2.0 },
    },
    Wave {
        time: 10.0,
        count: 8,
        interval: 0.3,
        y: 360.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 13.0,
        count: 5,
        interval: 1.0,
        y: 280.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 0.9 },
    },
    Wave {
        time: 16.0,
        count: 5,
        interval: 1.2,
        y: 520.0,
        kind: EnemyKind::Bomber,
        pattern: MovementPattern::Bomber { drop_interval: 1.6 },
    },
    Wave {
        time: 19.0,
        count: 6,
        interval: 0.8,
        y: 140.0,
        kind: EnemyKind::Diver,
        pattern: MovementPattern::Diver { telegraph: 0.8 },
    },
    Wave {
        time: 22.0,
        count: 8,
        interval: 0.3,
        y: 620.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 60.0,
            frequency: 4.0,
        },
    },
    Wave {
        time: 25.0,
        count: 10,
        interval: 0.22,
        y: 400.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
];

/// Gerbang Hitam: the last sector, with tanks and a carrier in the way.
const LEVEL_06_WAVES: &[Wave] = &[
    Wave {
        time: 1.0,
        count: 8,
        interval: 0.4,
        y: 300.0,
        kind: EnemyKind::Scout,
        pattern: MovementPattern::Straight,
    },
    Wave {
        time: 4.0,
        count: 8,
        interval: 0.35,
        y: 180.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 110.0,
            frequency: 3.2,
        },
    },
    Wave {
        time: 7.0,
        count: 3,
        interval: 2.5,
        y: 300.0,
        kind: EnemyKind::Tank,
        pattern: MovementPattern::Spread { fire_interval: 1.6 },
    },
    Wave {
        time: 10.5,
        count: 11,
        interval: 0.28,
        y: 560.0,
        kind: EnemyKind::Hunter,
        pattern: MovementPattern::Chase,
    },
    Wave {
        time: 13.5,
        count: 1,
        interval: 1.0,
        y: 360.0,
        kind: EnemyKind::Carrier,
        pattern: MovementPattern::Carrier { release_delay: 5.0 },
    },
    Wave {
        time: 17.0,
        count: 6,
        interval: 1.0,
        y: 240.0,
        kind: EnemyKind::Gunner,
        pattern: MovementPattern::StopAndShoot { fire_interval: 1.0 },
    },
    Wave {
        time: 20.0,
        count: 6,
        interval: 1.1,
        y: 480.0,
        kind: EnemyKind::Bomber,
        pattern: MovementPattern::Bomber { drop_interval: 1.8 },
    },
    Wave {
        time: 23.0,
        count: 8,
        interval: 0.7,
        y: 160.0,
        kind: EnemyKind::Diver,
        pattern: MovementPattern::Diver { telegraph: 0.8 },
    },
    Wave {
        time: 26.0,
        count: 11,
        interval: 0.2,
        y: 400.0,
        kind: EnemyKind::Weaver,
        pattern: MovementPattern::Sine {
            amplitude: 80.0,
            frequency: 4.2,
        },
    },
];

/// Asteroids only: the gentlest introduction to hazards.
const LEVEL_01_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 8.0,
        kind: ObstacleKind::Asteroid,
        y: 200.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 13.0,
        kind: ObstacleKind::Asteroid,
        y: 520.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 18.5,
        kind: ObstacleKind::Asteroid,
        y: 360.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 23.0,
        kind: ObstacleKind::Asteroid,
        y: 140.0,
        gap: 0.0,
    },
];

/// The belt adds mines among the rocks.
const LEVEL_02_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 3.0,
        kind: ObstacleKind::Asteroid,
        y: 420.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 8.0,
        kind: ObstacleKind::SpaceMine,
        y: 300.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 14.0,
        kind: ObstacleKind::Asteroid,
        y: 180.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 21.0,
        kind: ObstacleKind::SpaceMine,
        y: 520.0,
        gap: 0.0,
    },
];

/// The core adds laser gates.
const LEVEL_03_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 5.0,
        kind: ObstacleKind::Asteroid,
        y: 260.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 10.0,
        kind: ObstacleKind::LaserGate,
        y: 360.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 15.0,
        kind: ObstacleKind::SpaceMine,
        y: 600.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 20.0,
        kind: ObstacleKind::LaserGate,
        y: 360.0,
        gap: 0.0,
    },
];

/// The storm introduces wreck walls.
const LEVEL_04_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 6.0,
        kind: ObstacleKind::WreckWall,
        y: 360.0,
        gap: 120.0,
    },
    ObstacleSpec {
        time: 13.0,
        kind: ObstacleKind::Asteroid,
        y: 180.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 19.0,
        kind: ObstacleKind::WreckWall,
        y: 300.0,
        gap: 110.0,
    },
    ObstacleSpec {
        time: 23.0,
        kind: ObstacleKind::SpaceMine,
        y: 560.0,
        gap: 0.0,
    },
];

/// The graveyard mixes walls, rocks and a gate.
const LEVEL_05_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 5.5,
        kind: ObstacleKind::WreckWall,
        y: 420.0,
        gap: 110.0,
    },
    ObstacleSpec {
        time: 12.0,
        kind: ObstacleKind::Asteroid,
        y: 200.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 17.5,
        kind: ObstacleKind::LaserGate,
        y: 360.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 23.5,
        kind: ObstacleKind::WreckWall,
        y: 260.0,
        gap: 120.0,
    },
];

/// The last sector throws every hazard at the ship.
const LEVEL_06_OBSTACLES: &[ObstacleSpec] = &[
    ObstacleSpec {
        time: 5.5,
        kind: ObstacleKind::LaserGate,
        y: 360.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 11.0,
        kind: ObstacleKind::WreckWall,
        y: 300.0,
        gap: 110.0,
    },
    ObstacleSpec {
        time: 15.0,
        kind: ObstacleKind::SpaceMine,
        y: 560.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 19.0,
        kind: ObstacleKind::Asteroid,
        y: 180.0,
        gap: 0.0,
    },
    ObstacleSpec {
        time: 24.5,
        kind: ObstacleKind::WreckWall,
        y: 420.0,
        gap: 120.0,
    },
];

/// Every level, in play order. Each boss has its own model, hitbox and
/// three-phase attack plan; the last one combines Charge, Gate and Spiral.
pub const LEVELS: [Level; 6] = [
    Level {
        name: "Nebula Fajar",
        theme: SpaceTheme {
            background: [8, 12, 24],
            stars: [[64, 64, 64], [128, 128, 128], [211, 211, 211]],
            nebula: [[92, 62, 160], [40, 70, 140]],
            scroll_scale: 1.0,
        },
        backdrop: Backdrop::Nebula,
        waves: LEVEL_01_WAVES,
        obstacles: LEVEL_01_OBSTACLES,
        boss: BossSpec {
            name: "MATA FAJAR",
            time: 27.5,
            health: 6300,
            width: 140.0,
            height: 100.0,
            model: BossModel::MataFajar,
            phases: [
                BossPattern::AimedFans,
                BossPattern::AimedFans,
                BossPattern::Spiral,
            ],
            // Centre of the screen, gentle bob.
            station: BossStation {
                hold_y: 360.0,
                sweep: 70.0,
            },
        },
    },
    Level {
        name: "Sabuk Asteroid",
        theme: SpaceTheme {
            background: [22, 14, 10],
            stars: [[120, 95, 75], [180, 150, 110], [235, 215, 180]],
            nebula: [[150, 80, 40], [110, 90, 60]],
            scroll_scale: 1.08,
        },
        backdrop: Backdrop::AsteroidBelt,
        waves: LEVEL_02_WAVES,
        obstacles: LEVEL_02_OBSTACLES,
        boss: BossSpec {
            name: "PENJELAJAH SABUK",
            time: 30.0,
            health: 6450,
            width: 175.0,
            height: 85.0,
            model: BossModel::PenjelajahSabuk,
            phases: [BossPattern::Spiral, BossPattern::Spiral, BossPattern::Gate],
            // Low sweeper: roams most of the lower half of the screen.
            station: BossStation {
                hold_y: 490.0,
                sweep: 160.0,
            },
        },
    },
    Level {
        name: "Inti Galaksi",
        theme: SpaceTheme {
            background: [4, 16, 26],
            stars: [[60, 130, 140], [110, 190, 190], [200, 245, 245]],
            nebula: [[40, 150, 170], [70, 110, 200]],
            scroll_scale: 1.16,
        },
        backdrop: Backdrop::GalaxyCore,
        waves: LEVEL_03_WAVES,
        obstacles: LEVEL_03_OBSTACLES,
        boss: BossSpec {
            name: "JANTUNG GALAKSI",
            time: 28.5,
            health: 6600,
            width: 125.0,
            height: 130.0,
            model: BossModel::JantungGalaksi,
            phases: [BossPattern::Gate, BossPattern::Gate, BossPattern::AimedFans],
            // High sniper: sits near the top and barely moves.
            station: BossStation {
                hold_y: 150.0,
                sweep: 26.0,
            },
        },
    },
    Level {
        name: "Badai Ion",
        theme: SpaceTheme {
            background: [20, 8, 34],
            stars: [[110, 80, 160], [170, 120, 220], [235, 200, 255]],
            nebula: [[150, 60, 220], [70, 30, 150]],
            scroll_scale: 1.24,
        },
        backdrop: Backdrop::IonStorm,
        waves: LEVEL_04_WAVES,
        obstacles: LEVEL_04_OBSTACLES,
        boss: BossSpec {
            name: "RATU PETIR",
            time: 31.0,
            health: 6750,
            width: 150.0,
            height: 120.0,
            model: BossModel::RatuPetir,
            phases: [BossPattern::Beam, BossPattern::Beam, BossPattern::Summoner],
            station: BossStation {
                hold_y: 300.0,
                sweep: 90.0,
            },
        },
    },
    Level {
        name: "Kuburan Armada",
        theme: SpaceTheme {
            background: [10, 18, 16],
            stars: [[70, 110, 95], [120, 170, 150], [210, 240, 225]],
            nebula: [[50, 120, 90], [90, 80, 140]],
            scroll_scale: 1.32,
        },
        backdrop: Backdrop::ShipGraveyard,
        waves: LEVEL_05_WAVES,
        obstacles: LEVEL_05_OBSTACLES,
        boss: BossSpec {
            name: "KAPAL INDUK",
            time: 32.0,
            health: 6900,
            width: 200.0,
            height: 110.0,
            model: BossModel::KapalInduk,
            phases: [
                BossPattern::Summoner,
                BossPattern::Summoner,
                BossPattern::Beam,
            ],
            station: BossStation {
                hold_y: 560.0,
                sweep: 100.0,
            },
        },
    },
    Level {
        name: "Gerbang Hitam",
        theme: SpaceTheme {
            background: [26, 4, 10],
            stars: [[140, 70, 70], [200, 110, 100], [255, 200, 180]],
            nebula: [[190, 30, 50], [80, 10, 40]],
            scroll_scale: 1.4,
        },
        backdrop: Backdrop::BlackGate,
        waves: LEVEL_06_WAVES,
        obstacles: LEVEL_06_OBSTACLES,
        boss: BossSpec {
            name: "PENJAGA SINGULARITAS",
            time: 33.0,
            health: 7000,
            width: 165.0,
            height: 165.0,
            model: BossModel::PenjagaSingularitas,
            phases: [BossPattern::Charge, BossPattern::Gate, BossPattern::Spiral],
            station: BossStation {
                hold_y: 220.0,
                sweep: 60.0,
            },
        },
    },
];

/// How many levels the game ships with.
pub fn level_count() -> usize {
    LEVELS.len()
}

/// The level at `index`, clamped to the last one so callers cannot index out of
/// bounds.
pub fn level(index: usize) -> &'static Level {
    &LEVELS[index.min(LEVELS.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::{Backdrop, LEVELS, ObstacleSpec, Wave, level, level_count};
    use crate::config::{self, LOGICAL_HEIGHT, PLAYER_SIZE, WALL_GAP_MIN};
    use crate::entities::boss::{BossModel, BossPattern};
    use crate::entities::enemy::EnemyKind;
    use crate::entities::obstacle::{Obstacle, ObstacleKind};
    use macroquad::prelude::vec2;

    /// Time the last enemy of a script is spawned, measured from level start.
    fn last_wave_spawn(waves: &[Wave]) -> f32 {
        waves
            .iter()
            .map(|wave| wave.time + (wave.count.saturating_sub(1)) as f32 * wave.interval)
            .fold(0.0_f32, f32::max)
    }

    /// Time the last hazard of a script enters, measured from level start.
    fn last_obstacle_spawn(specs: &[ObstacleSpec]) -> f32 {
        specs.iter().map(|spec| spec.time).fold(0.0_f32, f32::max)
    }

    /// Time the last spawn event of any kind fires.
    fn last_spawn(level: &super::Level) -> f32 {
        last_wave_spawn(level.waves).max(last_obstacle_spawn(level.obstacles))
    }

    #[test]
    fn there_are_six_sectors_with_names() {
        assert_eq!(level_count(), 6, "Block B asks for six sectors");
        for level in &LEVELS {
            assert!(!level.name.is_empty(), "every level is named");
            assert!(!level.waves.is_empty(), "every level has waves");
        }
    }

    #[test]
    fn every_sector_has_its_own_palette() {
        for (index, level) in LEVELS.iter().enumerate() {
            for other in LEVELS.iter().skip(index + 1) {
                assert_ne!(
                    level.theme.background, other.theme.background,
                    "{} and {} must not share a backdrop",
                    level.name, other.name
                );
            }
        }
    }

    #[test]
    fn every_sector_has_a_backdrop_feature() {
        let mut seen: Vec<Backdrop> = Vec::new();
        for level in &LEVELS {
            assert!(
                !seen.contains(&level.backdrop),
                "{} repeats the {:?} backdrop",
                level.name,
                level.backdrop
            );
            seen.push(level.backdrop);
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn every_sector_has_ten_to_fourteen_spawn_events() {
        for level in &LEVELS {
            let events = level.waves.len() + level.obstacles.len();
            assert!(
                (10..=14).contains(&events),
                "{} has {events} spawn events, expected 10-14",
                level.name
            );
        }
    }

    #[test]
    fn the_scroll_speed_ramps_from_one_to_one_point_four() {
        assert!(
            (LEVELS[0].theme.scroll_scale - 1.0).abs() < f32::EPSILON,
            "the first sector scrolls at the base speed"
        );
        assert!(
            (LEVELS[5].theme.scroll_scale - 1.4).abs() < f32::EPSILON,
            "the last sector scrolls 40% faster"
        );
        for pair in LEVELS.windows(2) {
            assert!(
                pair[1].theme.scroll_scale > pair[0].theme.scroll_scale,
                "{} should scroll faster than {}",
                pair[1].name,
                pair[0].name
            );
        }
    }

    #[test]
    fn every_sector_introduces_a_new_kind_or_obstacle() {
        let mut enemies: Vec<EnemyKind> = Vec::new();
        let mut obstacles: Vec<ObstacleKind> = Vec::new();

        for level in &LEVELS {
            let mut introduced = false;
            for wave in level.waves {
                if !enemies.contains(&wave.kind) {
                    enemies.push(wave.kind);
                    introduced = true;
                }
            }
            for spec in level.obstacles {
                if !obstacles.contains(&spec.kind) {
                    obstacles.push(spec.kind);
                    introduced = true;
                }
            }
            assert!(
                introduced,
                "{} adds no new enemy kind or obstacle",
                level.name
            );
        }
    }

    #[test]
    fn bosses_arrive_after_a_calm_gap() {
        for level in &LEVELS {
            let last = last_spawn(level);
            assert!(
                level.boss.time - last >= 4.0,
                "{} boss at {} leaves only {:.1}s after the script ending at {last}",
                level.name,
                level.boss.time,
                level.boss.time - last
            );
        }
    }

    #[test]
    fn every_level_boss_holds_its_own_line() {
        let lines: Vec<f32> = LEVELS
            .iter()
            .map(|level| level.boss.station.hold_y)
            .collect();
        for (index, line) in lines.iter().enumerate() {
            assert!(
                !lines
                    .iter()
                    .skip(index + 1)
                    .any(|other| (other - line).abs() < 1.0),
                "two bosses hover on the same line"
            );
        }
    }

    #[test]
    fn boss_stations_keep_the_hitbox_on_screen() {
        for level in LEVELS.iter() {
            let station = level.boss.station;
            let top = station.hold_y - station.sweep - level.boss.height * 0.5;
            let bottom = station.hold_y + station.sweep + level.boss.height * 0.5;
            assert!(top > 0.0, "{} clips the ceiling at {top}", level.name);
            assert!(
                bottom < LOGICAL_HEIGHT as f32,
                "{} clips the floor at {bottom}",
                level.name
            );
        }
    }

    #[test]
    fn every_boss_has_its_own_model_and_hitbox() {
        for (index, level) in LEVELS.iter().enumerate() {
            assert!(level.boss.width > 0.0, "{} has no hitbox", level.name);
            assert!(level.boss.height > 0.0, "{} has no hitbox", level.name);

            for other in LEVELS.iter().skip(index + 1) {
                assert_ne!(
                    level.boss.model, other.boss.model,
                    "{} and {} share a model",
                    level.name, other.name
                );
                assert!(
                    level.boss.width != other.boss.width || level.boss.height != other.boss.height,
                    "{} and {} share a hitbox size",
                    level.name,
                    other.name
                );
            }
        }
    }

    #[test]
    fn every_boss_has_a_three_phase_plan() {
        for level in &LEVELS {
            let phases = level.boss.phases;
            assert!(
                phases[0] != phases[1] || phases[1] != phases[2],
                "{} reuses one pattern for all three phases",
                level.name
            );
        }
    }

    #[test]
    fn no_two_bosses_share_an_attack_plan() {
        for (index, level) in LEVELS.iter().enumerate() {
            for other in LEVELS.iter().skip(index + 1) {
                assert_ne!(
                    level.boss.phases, other.boss.phases,
                    "{} and {} follow the same plan",
                    level.name, other.name
                );
            }
        }
    }

    #[test]
    fn the_final_boss_combines_charge_gate_and_spiral() {
        assert_eq!(
            LEVELS[5].boss.phases,
            [BossPattern::Charge, BossPattern::Gate, BossPattern::Spiral]
        );
    }

    #[test]
    fn the_new_bosses_add_the_new_patterns() {
        let patterns: Vec<BossPattern> =
            LEVELS.iter().flat_map(|level| level.boss.phases).collect();

        for pattern in [
            BossPattern::Beam,
            BossPattern::Summoner,
            BossPattern::Charge,
        ] {
            assert!(
                patterns.contains(&pattern),
                "{pattern:?} is never used by a boss"
            );
        }
    }

    #[test]
    fn every_boss_model_is_used_once() {
        let models: Vec<BossModel> = LEVELS.iter().map(|level| level.boss.model).collect();
        assert_eq!(models.len(), 6);
        for model in [
            BossModel::MataFajar,
            BossModel::PenjelajahSabuk,
            BossModel::JantungGalaksi,
            BossModel::RatuPetir,
            BossModel::KapalInduk,
            BossModel::PenjagaSingularitas,
        ] {
            assert_eq!(
                models.iter().filter(|other| **other == model).count(),
                1,
                "{model:?} should belong to exactly one boss"
            );
        }
    }

    /// A Platypus at `level` with the Pulse weapon equipped.
    fn pulse_player(level: u32) -> crate::entities::player::Player {
        let mut player =
            crate::entities::player::Player::new(crate::entities::player::ShipId::Platypus);
        while player.weapon_level() < level {
            player.upgrade_weapon();
        }
        player
    }

    #[test]
    fn every_boss_dies_inside_the_release_time_window() {
        // Seconds of continuous Pulse hits each boss needs, at the start and at
        // the end of the weapon ladder.
        let slow = pulse_player(1);
        let fast = pulse_player(config::WEAPON_MAX_LEVEL);
        assert_eq!(slow.weapon_level(), 1);
        assert_eq!(fast.weapon_level(), config::WEAPON_MAX_LEVEL);

        for level in &LEVELS {
            let health = level.boss.health as f32;
            assert!(health > 0.0, "{} has a boss with health", level.name);

            let slow_ttk = health / slow.sustained_dps();
            assert!(
                (40.0..=90.0).contains(&slow_ttk),
                "{}: {slow_ttk:.1}s to kill at weapon level 1",
                level.name
            );

            let fast_ttk = health / fast.sustained_dps();
            assert!(
                (15.0..=45.0).contains(&fast_ttk),
                "{}: {fast_ttk:.1}s to kill at weapon level {}",
                level.name,
                config::WEAPON_MAX_LEVEL
            );
        }
    }

    #[test]
    fn the_enemy_count_rises_every_sector() {
        let counts: Vec<u32> = LEVELS
            .iter()
            .map(|level| level.waves.iter().map(|wave| wave.count).sum())
            .collect();

        for pair in counts.windows(2) {
            assert!(
                pair[1] > pair[0],
                "the enemy count must rise every sector, got {counts:?}"
            );
        }
    }

    #[test]
    fn difficulty_multipliers_match_the_config_tables() {
        use crate::settings::Difficulty;

        for difficulty in Difficulty::ALL {
            assert_eq!(
                difficulty.boss_health_multiplier(),
                config::DIFFICULTY_BOSS_HEALTH[difficulty.index()]
            );
            assert_eq!(
                difficulty.bullet_speed_multiplier(),
                config::DIFFICULTY_BULLET_SPEED[difficulty.index()]
            );
        }

        assert!(Difficulty::Easy.boss_health_multiplier() < 1.0);
        assert_eq!(Difficulty::Normal.boss_health_multiplier(), 1.0);
        assert!(Difficulty::Hard.boss_health_multiplier() > 1.0);
    }

    #[test]
    fn boss_health_rises_from_6300_to_7000() {
        assert_eq!(LEVELS[0].boss.health, 6300);
        assert_eq!(LEVELS[5].boss.health, 7000);
    }

    #[test]
    fn later_levels_are_harder() {
        for pair in LEVELS.windows(2) {
            let (earlier, later) = (pair[0], pair[1]);
            assert!(
                later.boss.health > earlier.boss.health,
                "{} should outlast {}",
                later.name,
                earlier.name
            );
            assert!(
                later.waves.len() >= earlier.waves.len(),
                "{} should not have fewer waves than {}",
                later.name,
                earlier.name
            );
            assert!(
                later.theme.scroll_scale > earlier.theme.scroll_scale,
                "{} should scroll faster than {}",
                later.name,
                earlier.name
            );
        }
    }

    #[test]
    fn every_wave_kind_matches_its_movement_pattern() {
        use std::mem::discriminant;

        for level in &LEVELS {
            for wave in level.waves {
                assert_eq!(
                    discriminant(&wave.kind.movement()),
                    discriminant(&wave.pattern),
                    "{} wave at {}: kind and pattern disagree",
                    level.name,
                    wave.time
                );
            }
        }
    }

    #[test]
    fn every_wave_kind_has_its_stats_row() {
        for level in &LEVELS {
            for wave in level.waves {
                let stats = wave.kind.stats();
                assert!(stats.health > 0, "{} enemy has no health", level.name);
                assert!(stats.size > 0.0, "{} enemy has no hitbox", level.name);
                assert!(stats.speed > 0.0, "{} enemy cannot move", level.name);
                assert_eq!(wave.kind.score(), stats.score);
            }
        }
    }

    #[test]
    fn out_of_range_indices_clamp_to_the_last_level() {
        assert_eq!(level(0).name, LEVELS[0].name);
        assert_eq!(level(99).name, LEVELS[LEVELS.len() - 1].name);
    }

    /// Every hazard script must leave a route through. Walls always leave a gap
    /// of at least three ship widths, gaps stay on screen, and no two full-height
    /// hazards (walls and gates) overlap in time.
    #[test]
    fn obstacle_scripts_leave_a_way_through() {
        let height = LOGICAL_HEIGHT as f32;

        for level in &LEVELS {
            for spec in level.obstacles {
                assert!(
                    spec.y > 0.0 && spec.y < height,
                    "{} obstacle at y={} is off screen",
                    level.name,
                    spec.y
                );

                if spec.kind == ObstacleKind::WreckWall {
                    let wall = Obstacle::wreck_wall(vec2(600.0, spec.y), spec.gap);
                    let (centre, gap) = wall.gap();
                    assert!(
                        gap >= PLAYER_SIZE * 3.0 && gap >= WALL_GAP_MIN,
                        "{} wall gap of {gap} is too narrow",
                        level.name
                    );
                    assert!(
                        centre - gap * 0.5 >= 0.0 && centre + gap * 0.5 <= height,
                        "{} wall gap leaves the screen",
                        level.name
                    );
                }
            }

            // Walls and gates both span the full height. If two of them are on
            // screen together the sector can become impossible, so require at
            // least the time it takes one to cross the screen between them.
            let full_height: Vec<&ObstacleSpec> = level
                .obstacles
                .iter()
                .filter(|spec| {
                    matches!(spec.kind, ObstacleKind::WreckWall | ObstacleKind::LaserGate)
                })
                .collect();
            let crossing = (config::LOGICAL_WIDTH as f32 + config::WALL_WIDTH)
                / (config::OBSTACLE_SCROLL_SPEED * level.theme.scroll_scale);

            for pair in full_height.windows(2) {
                assert!(
                    pair[1].time - pair[0].time >= crossing,
                    "{} places two full-height hazards {:.1}s apart; they overlap",
                    level.name,
                    pair[1].time - pair[0].time
                );
            }
        }
    }
}
