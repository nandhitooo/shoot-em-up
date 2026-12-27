//! Global constants and tuning knobs.
//!
//! Kept free of rendering/engine types so the game logic stays portable if the
//! framework is swapped (PRD section 12).

/// Window title.
pub const WINDOW_TITLE: &str = "Rustplatypus";

/// Logical render resolution (PRD section 6). Everything is drawn in these
/// coordinates; scaling to other window sizes arrives with the letterbox pass.
pub const LOGICAL_WIDTH: i32 = 1280;
/// Logical render height.
pub const LOGICAL_HEIGHT: i32 = 720;

/// Logic ticks per second. Fixed step keeps behaviour deterministic (PRD 6/7.4).
pub const UPDATE_HZ: u32 = 60;
/// Duration of a single fixed logic step, in seconds.
pub const FIXED_DT: f32 = 1.0 / UPDATE_HZ as f32;
/// Maximum fixed steps simulated for a single rendered frame. Prevents the
/// "spiral of death" after a stall (debugger breakpoint, window drag, ...).
pub const MAX_FRAMES_PER_TICK: u32 = 5;

/// How long the boot state is shown before handing over to the main menu.
pub const BOOT_DURATION: f32 = 0.5;

/// Player ship bounding box, in logical pixels.
pub const PLAYER_SIZE: f32 = 32.0;
/// Player movement speed, in logical pixels per second.
pub const PLAYER_SPEED: f32 = 380.0;
/// Horizontal spawn position of the ship (left edge of the play area).
pub const PLAYER_START_X: f32 = 140.0;
/// Health the ship starts (and respawns) with.
pub const PLAYER_MAX_HEALTH: i32 = 100;
/// Lives per run, including the first one (FR-06).
pub const PLAYER_START_LIVES: u32 = 3;
/// Damage dealt by a single enemy collision.
pub const ENEMY_DAMAGE: i32 = 25;
/// Damage immunity after a hit or respawn, in seconds (FR-09).
pub const PLAYER_INVULNERABLE_TIME: f32 = 1.2;

/// Bullet size, in logical pixels.
pub const BULLET_SIZE: f32 = 8.0;
/// Highest weapon upgrade level (FR-11).
pub const WEAPON_MAX_LEVEL: u32 = 5;
/// Vertical gap between the bullets of an upgraded weapon.
pub const WEAPON_SPREAD_STEP: f32 = 10.0;
/// Bullet speed, in logical pixels per second.
pub const BULLET_SPEED: f32 = 900.0;
/// Minimum time between two shots while fire is held, in seconds.
pub const FIRE_INTERVAL: f32 = 0.12;
/// Speed of a piercing laser bolt, in logical pixels per second.
pub const LASER_BULLET_SPEED: f32 = 1500.0;
/// Seconds between laser shots.
pub const LASER_FIRE_INTERVAL: f32 = 0.20;
/// Speed of a homing missile, in logical pixels per second.
pub const MISSILE_SPEED: f32 = 540.0;
/// How quickly a missile can turn towards its target, per second.
pub const MISSILE_TURN_RATE: f32 = 4.5;
/// Seconds between missile volleys.
pub const MISSILE_FIRE_INTERVAL: f32 = 0.42;
/// Bombs available at the start of a run (FR-10).
pub const BOMB_START: u32 = 3;
/// Damage a bomb deals to the boss.
pub const BOMB_BOSS_DAMAGE: i32 = 350;

/// Enemy bounding box, in logical pixels.
pub const ENEMY_SIZE: f32 = 36.0;
/// Enemy flight speed towards the left, in logical pixels per second.
pub const ENEMY_SPEED: f32 = 200.0;
/// Vertical steering speed of chasing enemies, in logical pixels per second.
pub const ENEMY_CHASE_SPEED: f32 = 140.0;
/// Horizontal line where stop-and-shoot enemies hold position.
pub const ENEMY_STOP_X: f32 = 900.0;
/// Seconds an enemy's hull stays flashed white after taking a non-lethal hit.
pub const ENEMY_HIT_FLASH_TIME: f32 = 0.08;

/// Enemy bullet size, in logical pixels.
pub const ENEMY_BULLET_SIZE: f32 = 10.0;
/// Enemy bullet speed, in logical pixels per second.
pub const ENEMY_BULLET_SPEED: f32 = 320.0;
/// Damage dealt by a single enemy bullet.
pub const ENEMY_BULLET_DAMAGE: i32 = 10;

/// How fast a heavy enemy shot drifts, in logical pixels per second. Slow
/// enough that the player can read it and fly around it.
pub const HEAVY_BULLET_SPEED: f32 = 70.0;
/// Heavy enemy shot hitbox size, in logical pixels.
pub const HEAVY_BULLET_SIZE: f32 = 20.0;
/// Speed of a needle shot, in logical pixels per second. Fast and thin.
pub const NEEDLE_BULLET_SPEED: f32 = 560.0;
/// Needle shot hitbox size, in logical pixels.
pub const NEEDLE_BULLET_SIZE: f32 = 6.0;
/// Half-angle of the tank's three-way spread, in radians.
pub const ENEMY_SPREAD_ANGLE: f32 = 0.24;
/// Vertical gap between the drones a carrier releases, in logical pixels.
pub const CARRIER_DRONE_SPACING: f32 = 26.0;
/// Speed multiplier a diver uses once its telegraph finishes.
pub const DIVER_DASH_MULTIPLIER: f32 = 3.0;
/// Fraction of its speed a diver keeps while telegraphing its dash.
pub const DIVER_TELEGRAPH_SPEED_SCALE: f32 = 0.25;

/// How fast obstacles drift left with the world, in logical pixels per second.
pub const OBSTACLE_SCROLL_SPEED: f32 = 180.0;

/// Diameter of a large asteroid, in logical pixels.
pub const ASTEROID_LARGE_SIZE: f32 = 64.0;
/// Hits a large asteroid survives before it splits.
pub const ASTEROID_LARGE_HEALTH: i32 = 4;
/// Diameter of the two small asteroids a large one breaks into.
pub const ASTEROID_SMALL_SIZE: f32 = 34.0;
/// Hits a small asteroid survives.
pub const ASTEROID_SMALL_HEALTH: i32 = 2;
/// Damage a ship takes from touching an asteroid.
pub const ASTEROID_DAMAGE: i32 = 20;

/// Diameter of a space mine, in logical pixels.
pub const MINE_SIZE: f32 = 30.0;
/// Hits a space mine survives before it is shot down.
pub const MINE_HEALTH: i32 = 2;
/// Distance at which a mine notices the ship and starts arming.
pub const MINE_ARM_RADIUS: f32 = 140.0;
/// Seconds between a mine arming and its blast.
pub const MINE_ARM_DELAY: f32 = 0.6;
/// Radius of a mine's blast, in logical pixels.
pub const MINE_BLAST_RADIUS: f32 = 90.0;
/// Damage a mine blast deals inside its radius.
pub const MINE_BLAST_DAMAGE: i32 = 30;

/// Width of a laser gate's emitter column, in logical pixels.
pub const GATE_WIDTH: f32 = 26.0;
/// Seconds a gate beam stays off between cycles.
pub const GATE_OFF_TIME: f32 = 1.0;
/// Seconds a gate warns (flashing) before the beam fires.
pub const GATE_WARNING_TIME: f32 = 0.8;
/// Seconds a gate beam stays on.
pub const GATE_ON_TIME: f32 = 1.2;
/// Damage the beam deals to a ship flying through it.
pub const GATE_DAMAGE: i32 = 20;

/// Width of a wreck wall, in logical pixels.
pub const WALL_WIDTH: f32 = 48.0;
/// Narrowest gap a wreck wall may leave: three ship widths, so the ship always
/// fits through with room to spare.
pub const WALL_GAP_MIN: f32 = PLAYER_SIZE * 3.0;
/// Damage a ship takes from grinding against a wreck wall.
pub const WALL_DAMAGE: i32 = 20;

/// Health of the fast Kilat.
pub const SHIP_HEALTH_KILAT: i32 = 70;
/// Health of the heavy Benteng.
pub const SHIP_HEALTH_BENTENG: i32 = 140;
/// Movement speed of the fast Kilat, in logical pixels per second.
pub const SHIP_SPEED_KILAT: f32 = 460.0;
/// Movement speed of the heavy Benteng, in logical pixels per second.
pub const SHIP_SPEED_BENTENG: f32 = 300.0;

/// Damage a single player bullet deals to a boss.
pub const PLAYER_BULLET_DAMAGE: i32 = 10;
/// Seconds a boss stays invulnerable while it changes phase.
pub const BOSS_PHASE_INVULN: f32 = 1.0;
/// Shortest wind-up any boss attack may have, in seconds.
pub const BOSS_TELEGRAPH_MIN: f32 = 0.5;
/// Warning window before a beam fires, in seconds.
pub const BOSS_BEAM_TELEGRAPH: f32 = 0.8;
/// Seconds a beam stays live.
pub const BOSS_BEAM_TIME: f32 = 0.45;
/// How fast a live beam sweeps down, in logical pixels per second.
pub const BOSS_BEAM_SWEEP: f32 = 140.0;
/// Half-height of the beam's damage band, in logical pixels.
pub const BOSS_BEAM_HALF: f32 = 9.0;
/// Damage one beam hit deals to the ship.
pub const BOSS_BEAM_DAMAGE: i32 = 18;
/// Charge wind-up before the dash, in seconds.
pub const BOSS_CHARGE_TELEGRAPH: f32 = 0.8;
/// Speed of the charge dash, in logical pixels per second.
pub const BOSS_CHARGE_SPEED: f32 = 900.0;
/// Horizontal line the charge dash turns around at.
pub const BOSS_CHARGE_LEFT_X: f32 = 260.0;
/// Speed of the flight back to the hold line.
pub const BOSS_RETURN_SPEED: f32 = 460.0;
/// Length of the boss death sequence, in seconds.
pub const BOSS_DEATH_TIME: f32 = 2.0;
/// Seconds between explosions during the death sequence.
pub const BOSS_DEATH_STEP: f32 = 0.12;
/// Most live bullets any single boss pattern may have in the air.
pub const BOSS_MAX_BULLETS: usize = 150;
/// Horizontal line the boss holds after flying in.
pub const BOSS_HOLD_X: f32 = 1020.0;
/// Horizontal entry speed of the boss, in logical pixels per second.
pub const BOSS_ENTRY_SPEED: f32 = 140.0;

/// Pickup bounding box, in logical pixels.
pub const PICKUP_SIZE: f32 = 22.0;
/// How fast pickups drift towards the left, in logical pixels per second.
/// Matches the scrolling world so a drop from the right edge still reaches the
/// ship before [`PICKUP_TTL`] runs out.
pub const PICKUP_DRIFT_SPEED: f32 = 180.0;
/// Seconds a pickup stays on screen before it disappears (FR-15).
pub const PICKUP_TTL: f32 = 10.0;
/// One pickup drops for every N enemies destroyed by a bullet.
pub const PICKUP_DROP_EVERY: u32 = 3;
/// Health restored by a health pickup.
pub const HEALTH_PER_PICKUP: i32 = 25;
/// Base points awarded for destroying an enemy (FR-07).
pub const SCORE_PER_ENEMY: u32 = 100;
/// Seconds without a kill before the combo multiplier resets.
pub const COMBO_TIMEOUT: f32 = 3.0;
/// Highest combo multiplier a kill streak can reach.
pub const COMBO_MAX_MULTIPLIER: u32 = 8;

/// Seconds the level banner stays on screen when a sector starts.
pub const LEVEL_BANNER_TIME: f32 = 3.0;

/// Enemy bullet speed multiplier for Mudah, Normal and Sulit, in that order.
pub const DIFFICULTY_BULLET_SPEED: [f32; 3] = [0.80, 1.00, 1.25];
/// Boss health multiplier for Mudah, Normal and Sulit, in that order.
pub const DIFFICULTY_BOSS_HEALTH: [f32; 3] = [0.80, 1.00, 1.30];

/// Sectors in the campaign; also the number of progress slots.
pub const SECTOR_COUNT: usize = 6;
/// Sector unlocks the fast Kilat once cleared (index 1 = sector 2).
pub const KILAT_UNLOCK_SECTOR: usize = 1;
/// Sector unlocks the heavy Benteng once cleared (index 3 = sector 4).
pub const BENTENG_UNLOCK_SECTOR: usize = 3;

/// Font size for menu/screen titles.
pub const TITLE_FONT_SIZE: f32 = 64.0;
/// Font size for body text.
pub const TEXT_FONT_SIZE: f32 = 28.0;
/// Font size for debug/HUD overlays such as the FPS counter.
pub const HUD_FONT_SIZE: f32 = 20.0;
