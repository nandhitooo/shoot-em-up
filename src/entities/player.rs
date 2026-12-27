//! Player ship: 8-direction movement, three weapon modes, bombs, health and
//! lives (FR-02, FR-06, FR-10, FR-12).

use macroquad::prelude::*;

use crate::config;
use crate::entities::bullet::BulletKind;
use crate::input::{Action, Input};
use crate::render3d;

/// Primary weapon currently equipped (FR-11/FR-12).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WeaponMode {
    /// The upgradeable spread weapon.
    #[default]
    Pulse,
    /// Piercing high-damage laser.
    Laser,
    /// Homing missiles.
    Missile,
}

impl WeaponMode {
    /// Cycles Pulse -> Laser -> Missile -> Pulse.
    pub fn next(self) -> Self {
        match self {
            Self::Pulse => Self::Laser,
            Self::Laser => Self::Missile,
            Self::Missile => Self::Pulse,
        }
    }

    /// Short name for the HUD.
    pub fn label(self) -> &'static str {
        match self {
            Self::Pulse => "PULSA",
            Self::Laser => "LASER",
            Self::Missile => "MISIL",
        }
    }

    /// Projectile this mode fires.
    pub fn bullet_kind(self) -> BulletKind {
        match self {
            Self::Pulse => BulletKind::Pulse,
            Self::Laser => BulletKind::Laser,
            Self::Missile => BulletKind::Missile,
        }
    }
}

/// Which player ship is being flown.
///
/// The three hulls trade health, speed, fire rate and bombs against each other;
/// the numbers live in [`ShipId::spec`], so ship select only has to pick an id.
/// The hitbox stays [`config::PLAYER_SIZE`] for every hull.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShipId {
    /// Balanced all-rounder.
    #[default]
    Platypus,
    /// Fast and fragile.
    Kilat,
    /// Slow and heavy.
    Benteng,
}

/// One row of the player ship data table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShipSpec {
    /// Name shown on the ship-select screen and the debug HUD.
    pub name: &'static str,
    /// Movement speed, in logical pixels per second.
    pub speed: f32,
    /// Health the ship starts (and respawns) with.
    pub max_health: i32,
    /// Multiplier on every weapon's fire interval: below 1 shoots faster.
    pub fire_interval_multiplier: f32,
    /// Bombs in reserve at the start of a run.
    pub starting_bombs: u32,
    /// Primary hull colour, in RGB, used by the 3D model.
    pub palette: [u8; 3],
}

impl ShipId {
    /// The full tuning row for this ship.
    pub const fn spec(self) -> ShipSpec {
        match self {
            ShipId::Platypus => ShipSpec {
                name: "PLATYPUS",
                speed: config::PLAYER_SPEED,
                max_health: config::PLAYER_MAX_HEALTH,
                fire_interval_multiplier: 1.0,
                starting_bombs: config::BOMB_START,
                palette: [255, 122, 31],
            },
            ShipId::Kilat => ShipSpec {
                name: "KILAT",
                speed: config::SHIP_SPEED_KILAT,
                max_health: config::SHIP_HEALTH_KILAT,
                fire_interval_multiplier: 0.85,
                starting_bombs: 2,
                palette: [26, 158, 204],
            },
            ShipId::Benteng => ShipSpec {
                name: "BENTENG",
                speed: config::SHIP_SPEED_BENTENG,
                max_health: config::SHIP_HEALTH_BENTENG,
                fire_interval_multiplier: 1.15,
                starting_bombs: 4,
                palette: [92, 133, 66],
            },
        }
    }
}

/// The player ship.
pub struct Player {
    /// Which hull is being flown.
    ship: ShipId,
    /// Centre of the ship, in logical pixels.
    position: Vec2,
    /// Seconds until the weapon can fire again.
    cooldown: f32,
    /// Current health. The ship dies when this reaches zero.
    health: i32,
    /// Remaining lives, including the one being flown.
    lives: u32,
    /// Seconds of damage immunity left after a hit or respawn (FR-09).
    invulnerable: f32,
    /// Weapon upgrade level, 1 to [`config::WEAPON_MAX_LEVEL`] (FR-11).
    weapon_level: u32,
    /// Currently equipped primary weapon.
    weapon_mode: WeaponMode,
    /// Screen-clearing bombs in reserve (FR-10).
    bombs: u32,
    /// True while the ship is following the mouse instead of the keyboard.
    mouse_control: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self::new(ShipId::default())
    }
}

impl Player {
    /// A fresh ship of `ship` id at the spawn point.
    pub fn new(ship: ShipId) -> Self {
        let spec = ship.spec();
        Self {
            ship,
            position: spawn_position(),
            cooldown: 0.0,
            health: spec.max_health,
            lives: config::PLAYER_START_LIVES,
            invulnerable: 0.0,
            weapon_level: 1,
            weapon_mode: WeaponMode::default(),
            bombs: spec.starting_bombs,
            mouse_control: false,
        }
    }

    /// Which hull is being flown.
    pub fn ship(&self) -> ShipId {
        self.ship
    }

    /// Full health for this hull.
    pub fn max_health(&self) -> i32 {
        self.ship.spec().max_health
    }
    /// One fixed logic step: moves the ship, ticks the weapon cooldown and the
    /// damage-immunity timer, and returns `true` when the ship fires on this
    /// tick (FR-02: hold to fire).
    pub fn update(&mut self, dt: f32, input: &Input) -> bool {
        let mut direction = Vec2::ZERO;
        if input.is_down(Action::MoveUp) {
            direction.y -= 1.0;
        }
        if input.is_down(Action::MoveDown) {
            direction.y += 1.0;
        }
        if input.is_down(Action::MoveLeft) {
            direction.x -= 1.0;
        }
        if input.is_down(Action::MoveRight) {
            direction.x += 1.0;
        }

        // `normalize_or_zero` keeps diagonals at the same speed as straight
        // movement and survives opposing keys cancelling out.
        let keyboard = direction.normalize_or_zero();
        if keyboard != Vec2::ZERO {
            // Switching to the keyboard releases mouse control so the next
            // cursor twitch cannot teleport the ship away.
            self.mouse_control = false;
            self.position += keyboard * self.ship.spec().speed * dt;
        } else {
            // Moving the cursor takes over; once taken over the ship keeps
            // following it so clicking to fire does not hand control back.
            if input.mouse_moved() {
                self.mouse_control = true;
            }
            if self.mouse_control {
                self.position = input.mouse_position();
            }
        }
        self.clamp_to_screen();

        if input.cycle_weapon_pressed() {
            self.weapon_mode = self.weapon_mode.next();
            self.cooldown = 0.0;
        }

        self.cooldown = (self.cooldown - dt).max(0.0);
        self.invulnerable = (self.invulnerable - dt).max(0.0);

        if (input.is_down(Action::Shoot) || input.left_down()) && self.cooldown <= 0.0 {
            self.cooldown = self.fire_interval();
            return true;
        }
        false
    }

    /// Applies `damage` unless the ship is still invulnerable. Running out of
    /// health costs a life and respawns the ship; the last life ends the run.
    pub fn take_hit(&mut self, damage: i32) {
        if self.invulnerable > 0.0 {
            return;
        }

        self.health -= damage;
        self.invulnerable = config::PLAYER_INVULNERABLE_TIME;
        if self.health > 0 {
            return;
        }

        self.lives = self.lives.saturating_sub(1);
        if self.lives > 0 {
            self.health = self.max_health();
            self.position = spawn_position();
            self.mouse_control = false;
        } else {
            self.health = 0;
        }
    }

    /// True once the last life is gone; the run is over.
    pub fn is_out_of_lives(&self) -> bool {
        self.lives == 0
    }

    /// Current health, for the HUD.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// Remaining lives, for the HUD.
    pub fn lives(&self) -> u32 {
        self.lives
    }

    /// Centre of the ship, used by chasing enemies as their steering target.
    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Muzzle points for the current weapon and its level.
    ///
    /// Pulse fires one more bolt per upgrade; laser always fires one beam;
    /// missile volleys grow every two upgrades.
    pub fn muzzles(&self) -> impl Iterator<Item = Vec2> + '_ {
        let count = self.shot_count();
        let centre_line = count.saturating_sub(1) as f32 * 0.5;
        let nose = self.position + vec2(config::PLAYER_SIZE * 0.5, 0.0);

        (0..count).map(move |index| {
            nose + vec2(
                0.0,
                (index as f32 - centre_line) * config::WEAPON_SPREAD_STEP,
            )
        })
    }

    /// How many projectiles the next trigger pull produces.
    pub fn shot_count(&self) -> usize {
        match self.weapon_mode {
            WeaponMode::Pulse => self.weapon_level as usize,
            WeaponMode::Laser => 1,
            WeaponMode::Missile => (1 + (self.weapon_level - 1) / 2) as usize,
        }
    }

    /// Damage each projectile of the current weapon deals.
    pub fn shot_damage(&self) -> i32 {
        self.weapon_mode.bullet_kind().damage(self.weapon_level)
    }

    /// Damage per second the current weapon deals while the trigger is held,
    /// assuming every projectile hits its target.
    ///
    /// Read by the balance tests in `crate::level` only.
    #[cfg(test)]
    pub fn sustained_dps(&self) -> f32 {
        let interval = self.fire_interval();
        if interval <= 0.0 {
            return 0.0;
        }
        let volley = self.shot_damage() as f32 * self.shot_count() as f32;
        volley / interval
    }

    /// Equipped weapon, for firing and the HUD.
    pub fn weapon_mode(&self) -> WeaponMode {
        self.weapon_mode
    }

    /// Raises the weapon level by one, up to [`config::WEAPON_MAX_LEVEL`].
    pub fn upgrade_weapon(&mut self) {
        self.weapon_level = (self.weapon_level + 1).min(config::WEAPON_MAX_LEVEL);
    }

    /// Current weapon level, for the HUD.
    pub fn weapon_level(&self) -> u32 {
        self.weapon_level
    }

    /// Bombs left in reserve.
    pub fn bombs(&self) -> u32 {
        self.bombs
    }

    /// Adds one bomb, for bomb pickups.
    pub fn add_bomb(&mut self) {
        self.bombs = (self.bombs + 1).min(9);
    }

    /// Spends a bomb. False when the reserve is empty.
    pub fn use_bomb(&mut self) -> bool {
        if self.bombs == 0 {
            return false;
        }
        self.bombs -= 1;
        true
    }

    /// Seconds between shots for the equipped weapon, scaled by the hull's
    /// fire-rate multiplier.
    fn fire_interval(&self) -> f32 {
        let base = match self.weapon_mode {
            WeaponMode::Pulse => config::FIRE_INTERVAL,
            WeaponMode::Laser => config::LASER_FIRE_INTERVAL,
            WeaponMode::Missile => config::MISSILE_FIRE_INTERVAL,
        };
        base * self.ship.spec().fire_interval_multiplier
    }

    /// Restores health without exceeding this hull's maximum.
    pub fn heal(&mut self, amount: i32) {
        self.health = (self.health + amount).min(self.max_health());
    }

    /// Axis-aligned hitbox, used for collisions with enemies (PRD 7.5).
    ///
    /// Every hull uses the same [`config::PLAYER_SIZE`] box, so the ship models
    /// can differ without changing how forgiving the game feels.
    pub fn rect(&self) -> Rect {
        let half = config::PLAYER_SIZE * 0.5;
        Rect::new(
            self.position.x - half,
            self.position.y - half,
            config::PLAYER_SIZE,
            config::PLAYER_SIZE,
        )
    }

    /// Keeps the whole ship inside the logical play area.
    fn clamp_to_screen(&mut self) {
        let half = config::PLAYER_SIZE * 0.5;
        let max_x = config::LOGICAL_WIDTH as f32 - half;
        let max_y = config::LOGICAL_HEIGHT as f32 - half;
        self.position.x = self.position.x.clamp(half, max_x);
        self.position.y = self.position.y.clamp(half, max_y);
    }

    /// Draws the 3D ship, blinking while invulnerable so the player can see the
    /// shield window.
    pub fn draw(&self, time: f32, bank: f32) {
        if self.is_blinking() {
            return;
        }

        render3d::draw_player(self.position, self.ship(), time, bank);
    }

    /// Alternates visibility while invulnerable (roughly 8 blinks/second).
    fn is_blinking(&self) -> bool {
        self.invulnerable > 0.0 && ((self.invulnerable * 16.0) as u32).is_multiple_of(2)
    }
}

/// Where the ship starts and respawns.
fn spawn_position() -> Vec2 {
    vec2(config::PLAYER_START_X, config::LOGICAL_HEIGHT as f32 / 2.0)
}

#[cfg(test)]
mod tests {
    use super::{Player, ShipId, WeaponMode};
    use crate::config;
    use crate::input::{Action, Input};
    use macroquad::prelude::vec2;

    const DT: f32 = 1.0 / 60.0;
    /// Every hull, in select order.
    const SHIPS: [ShipId; 3] = [ShipId::Platypus, ShipId::Kilat, ShipId::Benteng];

    #[test]
    fn diagonal_movement_is_not_faster_than_straight() {
        let mut straight = Player::default();
        let mut diagonal = Player::default();
        let start = straight.position;

        straight.update(DT, &Input::with_down(&[Action::MoveRight]));
        diagonal.update(
            DT,
            &Input::with_down(&[Action::MoveRight, Action::MoveDown]),
        );

        let straight_distance = (straight.position - start).length();
        let diagonal_distance = (diagonal.position - start).length();
        assert!((straight_distance - diagonal_distance).abs() < 1e-3);
    }

    #[test]
    fn ship_stays_inside_the_play_area() {
        let mut player = Player::default();

        // Hold up-left long enough to fly past both edges.
        for _ in 0..120 {
            player.update(DT, &Input::with_down(&[Action::MoveUp, Action::MoveLeft]));
        }

        let half = config::PLAYER_SIZE * 0.5;
        assert!(player.position.x >= half);
        assert!(player.position.y >= half);
    }

    #[test]
    fn invulnerability_blocks_back_to_back_hits() {
        let mut player = Player::default();
        let start = player.health();

        player.take_hit(config::ENEMY_DAMAGE);
        player.take_hit(config::ENEMY_DAMAGE);

        assert_eq!(player.health(), start - config::ENEMY_DAMAGE);
    }

    #[test]
    fn weapon_upgrades_are_capped_and_add_bullets() {
        let mut player = Player::default();
        assert_eq!(player.muzzles().count(), 1, "level 1 fires one bullet");

        player.upgrade_weapon();
        assert_eq!(player.muzzles().count(), 2);

        for _ in 0..10 {
            player.upgrade_weapon();
        }

        assert_eq!(player.weapon_level(), config::WEAPON_MAX_LEVEL);
        assert_eq!(
            player.muzzles().count() as u32,
            config::WEAPON_MAX_LEVEL,
            "one bullet per level"
        );
    }

    #[test]
    fn cycle_weapon_switches_between_all_three_modes() {
        let mut player = Player::default();
        assert_eq!(player.weapon_mode(), WeaponMode::Pulse);

        for expected in [WeaponMode::Laser, WeaponMode::Missile, WeaponMode::Pulse] {
            player.update(DT, &Input::with_pressed(&[Action::CycleWeapon]));
            assert_eq!(player.weapon_mode(), expected);
        }
    }

    #[test]
    fn bombs_are_limited_and_spent_one_at_a_time() {
        let mut player = Player::default();
        assert_eq!(player.bombs(), config::BOMB_START);

        for expected in (0..config::BOMB_START).rev() {
            assert!(player.use_bomb());
            assert_eq!(player.bombs(), expected);
        }

        assert!(!player.use_bomb(), "an empty reserve cannot fire");
        player.add_bomb();
        assert_eq!(player.bombs(), 1);
    }

    #[test]
    fn mouse_moves_the_ship_and_left_click_fires() {
        let mut player = Player::default();
        let target = vec2(600.0, 200.0);
        player.update(DT, &Input::with_mouse(target, true, false));
        assert!(
            (player.position() - target).length() < 0.01,
            "the ship follows the cursor"
        );

        let mut firing = Player::default();
        assert!(
            firing.update(DT, &Input::with_mouse(target, true, true)),
            "left click fires"
        );

        // Pressing a movement key hands control back to the keyboard.
        player.update(DT, &Input::with_down(&[Action::MoveLeft]));
        assert!(player.position().x < target.x);
    }

    #[test]
    fn healing_never_exceeds_max_health() {
        let mut player = Player::default();
        player.take_hit(30);

        player.heal(1000);

        assert_eq!(player.health(), config::PLAYER_MAX_HEALTH);
    }

    #[test]
    fn ships_have_distinct_stats() {
        let platypus = ShipId::Platypus.spec();
        let kilat = ShipId::Kilat.spec();
        let benteng = ShipId::Benteng.spec();

        // Block B fixes the health values.
        assert_eq!(platypus.max_health, config::PLAYER_MAX_HEALTH);
        assert_eq!(kilat.max_health, 70);
        assert_eq!(benteng.max_health, 140);
        assert!(kilat.max_health < platypus.max_health);
        assert!(benteng.max_health > platypus.max_health);

        assert!(kilat.speed > platypus.speed, "Kilat is the fast one");
        assert!(benteng.speed < platypus.speed, "Benteng is the slow one");

        // Fire rate and bomb load are the other two trade-offs.
        assert!(
            kilat.fire_interval_multiplier < platypus.fire_interval_multiplier,
            "Kilat shoots faster"
        );
        assert!(
            benteng.fire_interval_multiplier > platypus.fire_interval_multiplier,
            "Benteng shoots slower"
        );
        assert!(benteng.starting_bombs > platypus.starting_bombs);

        // Every hull has its own name and palette for the 3D model.
        let names: Vec<&str> = SHIPS.iter().map(|ship| ship.spec().name).collect();
        let palettes: Vec<[u8; 3]> = SHIPS.iter().map(|ship| ship.spec().palette).collect();
        for (index, name) in names.iter().enumerate() {
            assert!(
                !names.iter().skip(index + 1).any(|other| other == name),
                "two ships share a name"
            );
            assert!(
                !palettes
                    .iter()
                    .skip(index + 1)
                    .any(|other| *other == palettes[index]),
                "two ships share a palette"
            );
        }
    }

    #[test]
    fn every_hull_keeps_the_same_hitbox() {
        for kind in SHIPS {
            let player = Player::new(kind);
            assert_eq!(player.rect().w, config::PLAYER_SIZE);
            assert_eq!(player.rect().h, config::PLAYER_SIZE);
        }
    }

    #[test]
    fn the_fast_hull_fires_sooner_than_the_heavy_one() {
        let input = Input::with_down(&[Action::Shoot]);
        // The first shot is immediate; the multiplier shows up between shots.
        let ticks_between_shots = |kind: ShipId| {
            let mut player = Player::new(kind);
            assert!(player.update(DT, &input), "the first shot is immediate");
            let mut ticks = 0;
            while !player.update(DT, &input) {
                ticks += 1;
                assert!(ticks < 120, "the ship should fire again eventually");
            }
            ticks
        };

        assert!(
            ticks_between_shots(ShipId::Kilat) < ticks_between_shots(ShipId::Benteng),
            "Kilat's fire-rate multiplier should shorten the gap"
        );
    }

    #[test]
    fn each_hull_starts_with_its_own_bomb_load() {
        for kind in SHIPS {
            let player = Player::new(kind);
            assert_eq!(player.bombs(), kind.spec().starting_bombs);
        }
    }

    #[test]
    fn a_ship_starts_and_heals_to_its_own_max_health() {
        for kind in SHIPS {
            let mut player = Player::new(kind);
            assert_eq!(player.health(), kind.spec().max_health);
            assert_eq!(player.max_health(), kind.spec().max_health);
            assert_eq!(player.ship(), kind);

            player.take_hit(20);
            player.heal(10_000);
            assert_eq!(player.health(), kind.spec().max_health, "{kind:?} heal cap");
        }
    }

    #[test]
    fn the_fast_ship_outruns_the_heavy_one() {
        let travel = |kind: ShipId| {
            let mut player = Player::new(kind);
            let start = player.position();
            player.update(DT, &Input::with_down(&[Action::MoveRight]));
            (player.position() - start).length()
        };

        assert!(
            travel(ShipId::Kilat) > travel(ShipId::Platypus),
            "Kilat should move further per step than Platypus"
        );
        assert!(
            travel(ShipId::Platypus) > travel(ShipId::Benteng),
            "Benteng should move less per step than Platypus"
        );
    }

    #[test]
    fn the_heavy_ship_absorbs_more_damage_before_losing_a_life() {
        let idle = Input::with_down(&[]);
        let hits_per_life = |kind: ShipId| {
            let mut player = Player::new(kind);
            let mut hits = 0;
            while player.lives() == config::PLAYER_START_LIVES {
                player.take_hit(20);
                hits += 1;
                // Burn off the invulnerability window before the next blow.
                for _ in 0..80 {
                    player.update(DT, &idle);
                }
            }
            hits
        };

        assert!(
            hits_per_life(ShipId::Benteng) > hits_per_life(ShipId::Kilat),
            "the heavy hull should soak more hits per life"
        );
    }

    #[test]
    fn spread_bullets_stay_centred_on_the_ship() {
        let mut player = Player::default();
        player.upgrade_weapon(); // two bullets
        player.upgrade_weapon(); // three bullets

        let offsets: Vec<f32> = player
            .muzzles()
            .map(|origin| origin.y - player.position().y)
            .collect();

        let sum: f32 = offsets.iter().sum();
        assert!(sum.abs() < 1e-3, "spread should be symmetric: {offsets:?}");
    }

    #[test]
    fn losing_a_life_refills_health_until_the_last_life_runs_out() {
        let mut player = Player::default();
        let idle = Input::with_down(&[]);
        let fatal = config::PLAYER_MAX_HEALTH;

        for expected_lives in (0..config::PLAYER_START_LIVES).rev() {
            assert!(!player.is_out_of_lives());
            player.take_hit(fatal);

            assert_eq!(player.lives(), expected_lives);
            if expected_lives > 0 {
                assert_eq!(
                    player.health(),
                    config::PLAYER_MAX_HEALTH,
                    "respawn should restore health"
                );
            }

            // Burn off the invulnerability window before the next fatal hit.
            for _ in 0..75 {
                player.update(DT, &idle);
            }
        }

        assert!(player.is_out_of_lives());
        assert_eq!(player.health(), 0);
    }
}
