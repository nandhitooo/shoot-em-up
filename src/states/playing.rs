//! Gameplay state: 3D presentation behind the 2D simulation.
//!
//! Owns the player, projectiles, enemies, pickups, bosses, wave scripts, score
//! and visual effects. Positions and collisions stay on the original logical
//! 2D plane; `render3d` maps them into the perspective scene.

use macroquad::prelude::*;

use crate::audio::{MusicTrack, Sfx};
use crate::config;
use crate::entities::enemy::EnemySpawn;
use crate::entities::obstacle::{Obstacle, ObstacleEvent, ObstacleKind};
use crate::entities::player::{ShipId, WeaponMode};
use crate::entities::{Boss, Bullet, Enemy, EnemyBullet, Pickup, PickupKind, Player};
use crate::input::{Action, Input};
use crate::level::{self, ObstacleRunner, SpaceTheme, WaveRunner};
use crate::render3d;
use crate::settings::Difficulty;
use crate::states::State;
use crate::states::level_complete::LevelResult;
use crate::ui;
use crate::vfx::{Particles, Popups};

/// Horizontal scroll speeds of the parallax layers, in logical pixels/second.
const LAYER_SPEEDS: [f32; 3] = [30.0, 70.0, 130.0];
/// Star count per parallax layer.
const LAYER_COUNTS: [usize; 3] = [40, 30, 20];
/// Depth of each parallax layer in the 3D scene, back to front.
const STAR_DEPTHS: [f32; 3] = [-520.0, -330.0, -150.0];

/// A boss death: a couple of seconds of staggered explosions before the
/// sector-clear flow starts.
struct BossDeath {
    position: Vec2,
    elapsed: f32,
    /// Time of the next staggered explosion.
    next_boom: f32,
}

/// Control hints shown in sector 1 until the player uses each one.
#[derive(Clone, Copy, Debug, Default)]
struct Tutorial {
    /// Moved the ship at least once.
    moved: bool,
    /// Fired at least once.
    shot: bool,
    /// Dropped a bomb at least once.
    bombed: bool,
    /// Switched weapon mode at least once.
    switched: bool,
}

impl Tutorial {
    /// Marks every hint whose key was used this step.
    fn observe(&mut self, input: &Input, shot: bool) {
        self.moved |= input.just_pressed(Action::MoveUp)
            || input.just_pressed(Action::MoveDown)
            || input.just_pressed(Action::MoveLeft)
            || input.just_pressed(Action::MoveRight);
        self.shot |= shot;
        self.bombed |= input.bomb_pressed();
        self.switched |= input.cycle_weapon_pressed();
    }

    /// True once every hint has been used.
    fn finished(&self) -> bool {
        self.moved && self.shot && self.bombed && self.switched
    }
}

/// A short-lived 3D explosion.
struct Effect {
    position: Vec2,
    age: f32,
    lifetime: f32,
    radius: f32,
    tint: [u8; 3],
}

/// Three-layer scrolling starfield (placeholder for the real parallax art).
#[derive(Default)]
struct Background {
    /// Distance each layer has scrolled, wrapped to the screen width.
    offsets: [f32; 3],
}

impl Background {
    /// Scrolls every layer. Pure timing, no drawing.
    fn update(&mut self, dt: f32, scroll_scale: f32) {
        let width = config::LOGICAL_WIDTH as f32;
        for (offset, speed) in self.offsets.iter_mut().zip(LAYER_SPEEDS) {
            *offset = (*offset + speed * scroll_scale * dt).rem_euclid(width);
        }
    }

    /// Draws the flat base colour and soft nebula clouds behind the 3D scene.
    fn draw_sky(&self, theme: &SpaceTheme) {
        let width = config::LOGICAL_WIDTH as f32;
        let height = config::LOGICAL_HEIGHT as f32;

        draw_rectangle(0.0, 0.0, width, height, rgb(theme.background, 1.0));
        draw_nebula(self.offsets[0], theme.nebula[0], 0.30, width, height);
        draw_nebula(self.offsets[0], theme.nebula[1], 0.68, width, height);
    }

    /// Draws the starfield as 3D orbs at different depths, giving the scene
    /// real parallax instead of flat dots.
    fn draw_stars(&self, theme: &SpaceTheme, time: f32) {
        let width = config::LOGICAL_WIDTH as f32;
        let height = config::LOGICAL_HEIGHT as f32;

        for (layer, offset) in self.offsets.iter().enumerate() {
            let radius = 1.3 + layer as f32 * 0.7;
            let quality = 3 + layer;
            for index in 0..LAYER_COUNTS[layer] {
                let base_x = (index as f32 * 197.0 + layer as f32 * 61.0) % width;
                let base_y = (index as f32 * 131.0 + layer as f32 * 47.0) % height;
                let x = (base_x - offset).rem_euclid(width);
                let twinkle = 1.0 + (time * 1.7 + index as f32 * 1.3).sin() * 0.18;
                render3d::draw_star(
                    vec2(x, base_y),
                    STAR_DEPTHS[layer],
                    radius * twinkle,
                    rgb(theme.stars[layer], 1.0),
                    quality,
                );
            }
        }
    }
}

/// Draws one soft nebula cloud as stacked translucent circles, drifting slower
/// than the front star layer so it reads as far away.
fn draw_nebula(scroll: f32, tint: [u8; 3], y_ratio: f32, width: f32, height: f32) {
    let radius = 260.0;
    let span = width + radius * 2.0;
    let x = (width * 0.35 - scroll * 0.25).rem_euclid(span) - radius;
    let y = height * y_ratio;

    for (scale, alpha) in [(1.0, 0.05), (0.7, 0.05), (0.45, 0.05)] {
        draw_circle(x, y, radius * scale, rgb(tint, alpha));
    }
}

/// Centre of a boss hitbox, used for missile targets and explosions.
fn boss_centre(rect: Rect) -> Vec2 {
    vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
}

/// Converts level palette bytes into a drawing colour.
fn rgb(rgb: [u8; 3], alpha: f32) -> Color {
    Color::new(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
        alpha,
    )
}

/// Gameplay screen.
pub struct Playing {
    background: Background,
    player: Player,
    bullets: Vec<Bullet>,
    enemy_bullets: Vec<EnemyBullet>,
    enemies: Vec<Enemy>,
    /// Hazards scrolling with the world (FR-19).
    obstacles: Vec<Obstacle>,
    pickups: Vec<Pickup>,
    /// Enemies destroyed by a bullet in this run; drives the drop cadence.
    kills: u32,
    /// The level boss, present once it has flown in.
    boss: Option<Boss>,
    /// Death animation in progress, if the boss just died.
    boss_death: Option<BossDeath>,
    /// Seconds since the run started; drives the boss schedule.
    run_elapsed: f32,
    /// True once the boss has been spawned for this run.
    boss_spawned: bool,
    /// Sounds queued by this step, drained by the host each frame.
    pending_sfx: Vec<Sfx>,
    /// Runs the level's wave script.
    waves: WaveRunner,
    /// Runs the level's obstacle events.
    obstacle_script: ObstacleRunner,
    /// Index into `level::LEVELS` of the sector being played.
    level_index: usize,
    /// Seconds left showing the level banner at the start of a sector.
    banner_timer: f32,
    /// Difficulty multipliers for this run.
    difficulty: Difficulty,
    /// Damage the ship has taken in the whole run.
    damage_taken: u32,
    /// Damage taken inside the current sector.
    level_damage: u32,
    /// Seconds spent in the current sector.
    level_elapsed: f32,
    /// Seconds played in the whole run.
    total_elapsed: f32,
    /// Score when the current sector started.
    level_score_start: u32,
    /// Kills when the current sector started.
    level_kills_start: u32,
    /// Wreck position for the guaranteed drop, held until the next sector.
    reward_at: Option<Vec2>,
    /// Set when the sector is cleared; taken by the game loop.
    level_result: Option<LevelResult>,
    /// Sector-1 control hints already used.
    tutorial: Tutorial,
    /// Points earned in this run.
    score: u32,
    /// Consecutive kills, also the current score multiplier (FR-07).
    combo: u32,
    /// Seconds left before a kill streak expires.
    combo_timer: f32,
    /// Short-lived explosion visuals.
    effects: Vec<Effect>,
    /// Remaining camera shake, in logical pixels.
    shake: f32,
    /// Remaining full-screen flash, from 0 to 1.
    flash: f32,
    /// Tint of the current flash.
    flash_tint: [u8; 3],
    /// Seconds left showing the boss warning.
    boss_warning_timer: f32,
    /// Last observed boss phase, used to announce phase changes.
    boss_phase: u32,
    /// Seconds left showing the new boss phase.
    boss_phase_timer: f32,
    /// Live particle effects, in a fixed-size pool.
    particles: Particles,
    /// Floating "+300" and "x4" popups.
    popups: Popups,
    /// Music the host should start, taken once per cue.
    pending_music: Option<MusicTrack>,
    /// Visual roll of the ship, derived from its vertical speed.
    player_bank: f32,
    /// Ship height last step, used to derive the bank angle.
    last_player_y: f32,
    /// Step counter, used to throttle trail emission.
    ticks: u32,
}

impl Default for Playing {
    fn default() -> Self {
        Self::new()
    }
}

impl Playing {
    /// Fresh world, ready to play: gives the player a moment before the first
    /// enemy arrives.
    fn new() -> Self {
        Self::with_ship(ShipId::default())
    }

    /// Fresh run flown with `ship`, starting in the first sector.
    pub fn with_ship(ship: ShipId) -> Self {
        Self::at_level(0, ship, Difficulty::Normal)
    }

    /// Starts a run in the sector at `index` with `ship` and `difficulty`.
    pub fn at_level(index: usize, ship: ShipId, difficulty: Difficulty) -> Self {
        Self {
            background: Background::default(),
            player: Player::new(ship),
            bullets: Vec::new(),
            enemy_bullets: Vec::new(),
            enemies: Vec::new(),
            obstacles: Vec::new(),
            pickups: Vec::new(),
            kills: 0,
            boss: None,
            boss_death: None,
            run_elapsed: 0.0,
            boss_spawned: false,
            pending_sfx: Vec::new(),
            waves: WaveRunner::new(level::level(index).waves),
            obstacle_script: ObstacleRunner::new(level::level(index).obstacles),
            level_index: index,
            banner_timer: config::LEVEL_BANNER_TIME,
            score: 0,
            combo: 0,
            combo_timer: 0.0,
            effects: Vec::new(),
            shake: 0.0,
            flash: 0.0,
            flash_tint: [255, 240, 190],
            boss_warning_timer: 0.0,
            boss_phase: 1,
            boss_phase_timer: 0.0,
            particles: Particles::new(),
            popups: Popups::new(),
            pending_music: Some(MusicTrack::for_sector(index)),
            player_bank: 0.0,
            last_player_y: config::LOGICAL_HEIGHT as f32 / 2.0,
            ticks: 0,
            difficulty,
            damage_taken: 0,
            level_damage: 0,
            level_elapsed: 0.0,
            total_elapsed: 0.0,
            level_score_start: 0,
            level_kills_start: 0,
            reward_at: None,
            level_result: None,
            tutorial: Tutorial::default(),
        }
    }

    /// Test/legacy constructor pinned to Normal difficulty.
    #[cfg(test)]
    fn at_level_with_ship(index: usize, ship: ShipId) -> Self {
        Self::at_level(index, ship, Difficulty::Normal)
    }

    /// The sector being played.
    fn level(&self) -> &'static level::Level {
        level::level(self.level_index)
    }

    /// Hull this run is flown with.
    pub fn ship(&self) -> ShipId {
        self.player.ship()
    }

    /// Takes the sounds queued since the last call. The host plays them, which
    /// keeps audio playback out of the game logic.
    pub fn drain_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.pending_sfx)
    }

    /// Takes the music track the host should switch to, if a cue is waiting.
    pub fn drain_music(&mut self) -> Option<MusicTrack> {
        self.pending_music.take()
    }

    /// Points earned in this run, for the HUD and the game-over screen.
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Current kill streak / score multiplier, for the HUD.
    #[cfg(test)]
    pub fn combo(&self) -> u32 {
        self.combo
    }

    /// One fixed logic step of the world, in the order from PRD section 7.4:
    /// input → spawn → movement → weapon → collision → cleanup.
    pub fn update(&mut self, dt: f32, input: &Input) -> Option<State> {
        if input.just_pressed(Action::Pause) {
            return Some(State::Paused);
        }

        self.ticks = self.ticks.wrapping_add(1);
        self.level_elapsed += dt;
        self.total_elapsed += dt;
        self.tick_combo(dt);
        self.tick_effects(dt);
        self.particles.update(dt);
        self.popups.update(dt);
        self.banner_timer = (self.banner_timer - dt).max(0.0);
        self.background.update(dt, self.level().theme.scroll_scale);
        self.spawn_enemies(dt);
        self.spawn_obstacles(dt);
        self.spawn_boss(dt);
        self.update_boss_death(dt);

        if input.bomb_pressed() && self.player.use_bomb() {
            self.detonate_bomb();
        }

        let thrusting = self.player.update(dt, input);
        if self.level_index == 0 {
            self.tutorial.observe(input, thrusting);
        }
        let player_y = self.player.position().y;
        let vertical = (player_y - self.last_player_y) / dt.max(0.000_1) / config::PLAYER_SPEED;
        self.last_player_y = player_y;
        let target_bank = vertical.clamp(-1.0, 1.0) * 0.55;
        self.player_bank += (target_bank - self.player_bank) * (dt * 12.0).min(1.0);

        // Engine trail behind the ship, one dot every step.
        self.particles.trail(
            self.player.position() - vec2(config::PLAYER_SIZE * 0.9, 0.0),
            [255, 152, 64],
            4.0,
        );

        if thrusting {
            let mode = self.player.weapon_mode();
            let damage = self.player.shot_damage();
            for origin in self.player.muzzles() {
                self.particles.muzzle(origin, [255, 214, 130]);
                let bullet = match mode {
                    WeaponMode::Pulse => Bullet::new(origin),
                    WeaponMode::Laser => Bullet::laser(origin, damage),
                    WeaponMode::Missile => Bullet::missile(origin, damage),
                };
                self.bullets.push(bullet);
            }
            self.pending_sfx.push(Sfx::Shoot);
        }

        let player_position = self.player.position();
        let bullets_before = self.enemy_bullets.len();
        let mut released: Vec<EnemySpawn> = Vec::new();
        for enemy in &mut self.enemies {
            enemy.update(dt, player_position, &mut self.enemy_bullets, &mut released);
        }
        for spawn in released {
            self.enemies
                .push(Enemy::new(spawn.position, spawn.kind, spawn.pattern));
        }

        // Enemy thrusters: every third step, so the pool stays inside its cap.
        if self.ticks.is_multiple_of(3) {
            for enemy in &self.enemies {
                let tail = enemy.position() - vec2(enemy.kind().size() * 0.7, 0.0);
                self.particles.trail(tail, [255, 112, 68], 3.0);
            }
        }

        if let Some(boss) = &mut self.boss {
            let attack = boss.update(dt, player_position);
            if !attack.bullets.is_empty() || !attack.drones.is_empty() {
                self.pending_sfx.push(Sfx::BossVolley);
            }
            // Hard fairness cap: the fleet may never fill the screen past it.
            let room = config::BOSS_MAX_BULLETS.saturating_sub(self.enemy_bullets.len());
            self.enemy_bullets
                .extend(attack.bullets.into_iter().take(room));
            for drone in attack.drones {
                self.enemies
                    .push(Enemy::new(drone.position, drone.kind, drone.pattern));
            }
        }

        // Difficulty scales the speed of every hostile bullet fired this step.
        let speed_scale = self.difficulty.bullet_speed_multiplier();
        if (speed_scale - 1.0).abs() > f32::EPSILON {
            for bullet in self.enemy_bullets.iter_mut().skip(bullets_before) {
                bullet.scale_speed(speed_scale);
            }
        }

        if let Some(boss) = &self.boss {
            let phase = boss.phase();
            if phase != self.boss_phase {
                self.boss_phase = phase;
                self.boss_phase_timer = config::BOSS_PHASE_INVULN;
                self.pending_sfx.push(Sfx::PhaseChange);
                self.add_shake(10.0);
                self.flash = 0.45;
                self.flash_tint = [255, 240, 210];
            }
        }

        let target = self.missile_target();
        for bullet in &mut self.bullets {
            bullet.update(dt, target);
        }
        for bullet in &mut self.enemy_bullets {
            bullet.update(dt);
        }
        for pickup in &mut self.pickups {
            pickup.update(dt);
        }

        self.update_obstacles(dt);
        self.resolve_obstacle_bullet_hits();
        self.resolve_bullet_hits();
        self.resolve_boss_beam();
        self.resolve_obstacle_hits();
        self.resolve_player_hits();
        self.resolve_enemy_bullet_hits();
        self.resolve_pickups();

        self.bullets.retain(|bullet| !bullet.is_offscreen());
        self.enemy_bullets.retain(|bullet| !bullet.is_offscreen());
        self.enemies.retain(|enemy| !enemy.is_offscreen());
        self.obstacles
            .retain(|obstacle| !obstacle.is_spent() && !obstacle.is_offscreen());
        self.pickups.retain(|pickup| !pickup.is_gone());

        if self.player.is_out_of_lives() {
            self.pending_sfx.push(Sfx::GameOver);
            return Some(State::GameOver);
        }
        None
    }

    /// Asks the level's wave script what to spawn this step and adds it just
    /// off the right edge of the play area.
    fn spawn_enemies(&mut self, dt: f32) {
        for request in self.waves.update(dt) {
            let spawn_x = config::LOGICAL_WIDTH as f32 + request.kind.size() * 0.5;
            self.enemies.push(Enemy::new(
                vec2(spawn_x, request.y),
                request.kind,
                request.pattern,
            ));
        }
    }

    /// Asks the level's obstacle script what to place this step and adds it
    /// just off the right edge of the play area.
    fn spawn_obstacles(&mut self, dt: f32) {
        for spec in self.obstacle_script.update(dt) {
            let x = config::LOGICAL_WIDTH as f32 + spec.kind.width() * 0.5;
            let position = vec2(x, spec.y);
            let obstacle = match spec.kind {
                ObstacleKind::Asteroid => Obstacle::asteroid(position, true),
                ObstacleKind::SpaceMine => Obstacle::space_mine(position),
                ObstacleKind::LaserGate => Obstacle::laser_gate(position),
                ObstacleKind::WreckWall => Obstacle::wreck_wall(position, spec.gap),
            };
            self.obstacles.push(obstacle);
        }
    }

    /// Scrolls the hazards, runs their timers and applies mine blasts.
    fn update_obstacles(&mut self, dt: f32) {
        let player_position = self.player.position();
        let scroll = self.level().theme.scroll_scale;
        let mut blasts = Vec::new();

        for obstacle in &mut self.obstacles {
            if let ObstacleEvent::Blast { position, radius } =
                obstacle.update(dt, player_position, scroll)
            {
                blasts.push((position, radius));
            }
        }

        for (position, radius) in blasts {
            if (player_position - position).length() <= radius {
                self.damage_player(config::MINE_BLAST_DAMAGE);
            }
            self.particles.explosion(position, radius, [255, 160, 70]);
            self.add_explosion(position, radius, [255, 160, 70]);
            self.add_shake(8.0);
            self.pending_sfx.push(Sfx::Explosion);
        }
    }

    /// Player bullets stop at hazards. Destructible ones take damage and may
    /// split; indestructible ones simply absorb the shot.
    fn resolve_obstacle_bullet_hits(&mut self) {
        let mut index = 0;

        while index < self.bullets.len() {
            let rect = self.bullets[index].rect();
            let damage = self.bullets[index].kind().enemy_damage();
            let piercing = self.bullets[index].is_piercing();
            let hit = self
                .obstacles
                .iter()
                .position(|obstacle| obstacle.blocks(&rect));

            let Some(obstacle_index) = hit else {
                index += 1;
                continue;
            };

            let position = self.obstacles[obstacle_index].position();
            if self.obstacles[obstacle_index].is_indestructible() {
                self.bullets.remove(index);
                self.particles.impact(position, [220, 232, 244]);
                self.add_explosion(position, 14.0, [186, 206, 226]);
                continue;
            }

            let destroyed = self.obstacles[obstacle_index].take_damage(damage);
            if destroyed {
                let piece = self.obstacles.remove(obstacle_index);
                let kind = piece.kind();
                let size = piece.size();
                if kind == ObstacleKind::Asteroid && size >= config::ASTEROID_LARGE_SIZE {
                    for shard in piece.split() {
                        self.obstacles.push(shard);
                    }
                }
                self.particles
                    .explosion(position, size * 1.1, [210, 180, 146]);
                self.add_explosion(position, size * 0.9, [210, 180, 146]);
                self.add_shake(5.0);
                self.pending_sfx.push(Sfx::Explosion);
            }

            if piercing {
                index += 1;
            } else {
                self.bullets.remove(index);
            }
        }
    }

    /// Hazards that touch the ship hurt it, through the usual invulnerability
    /// window. Asteroids, walls and live beams grind; mines blast instead.
    fn resolve_obstacle_hits(&mut self) {
        let player_rect = self.player.rect();
        let damage = self
            .obstacles
            .iter()
            .filter(|obstacle| obstacle.damages_ship(&player_rect))
            .map(|obstacle| obstacle.contact_damage())
            .max()
            .unwrap_or(0);

        if damage > 0 {
            self.damage_player(damage);
        }
    }

    /// Spawns the boss once its scheduled time arrives.
    fn spawn_boss(&mut self, dt: f32) {
        self.run_elapsed += dt;
        if self.boss_spawned || self.run_elapsed < self.level().boss.time {
            return;
        }

        self.boss_spawned = true;
        self.boss_phase = 1;
        self.boss_warning_timer = 2.5;
        self.pending_music = Some(MusicTrack::Boss);
        self.pending_sfx.push(Sfx::BossWarning);
        let spec = self.level().boss;
        let x = config::LOGICAL_WIDTH as f32 + spec.width * 0.5;
        let health = (spec.health as f32 * self.difficulty.boss_health_multiplier()).round() as i32;
        self.boss = Some(Boss::new(
            vec2(x, spec.station.hold_y),
            health.max(1),
            vec2(spec.width, spec.height),
            spec.model,
            spec.phases,
            spec.station,
        ));
    }

    /// Removes bullet/enemy pairs whose AABBs overlap. Lasers pierce through
    /// targets on a short cooldown; other projectiles are consumed on a hit.
    fn resolve_bullet_hits(&mut self) {
        let mut bullet_index = 0;
        while bullet_index < self.bullets.len() {
            if !self.bullets[bullet_index].can_hit() {
                bullet_index += 1;
                continue;
            }

            let bullet_rect = self.bullets[bullet_index].rect();
            let damage = self.bullets[bullet_index].damage();
            let enemy_damage = self.bullets[bullet_index].kind().enemy_damage();
            let piercing = self.bullets[bullet_index].is_piercing();

            let boss_position = self.boss.as_ref().and_then(|boss| {
                boss.rect()
                    .overlaps(&bullet_rect)
                    .then(|| boss_centre(boss.rect()))
            });
            if let Some(position) = boss_position {
                if let Some(boss) = &mut self.boss {
                    boss.take_damage(damage);
                }
                self.bullets[bullet_index].on_hit();
                self.particles.impact(position, [255, 236, 190]);
                self.add_explosion(position, 22.0, [255, 188, 92]);
                if !piercing {
                    self.bullets.remove(bullet_index);
                }
                self.retire_defeated_boss();
                if piercing {
                    bullet_index += 1;
                }
                continue;
            }

            let hit = self
                .enemies
                .iter()
                .position(|enemy| enemy.rect().overlaps(&bullet_rect));

            match hit {
                Some(enemy_index) => {
                    let wreck = self.enemies[enemy_index].position();
                    let score = self.enemies[enemy_index].kind().score();
                    // Bullets are consumed by a hit; lasers pierce on a cooldown.
                    if piercing {
                        self.bullets[bullet_index].on_hit();
                        bullet_index += 1;
                    } else {
                        self.bullets.remove(bullet_index);
                    }

                    // Rank-and-file enemies die in one hit; tougher kinds flash
                    // and stay alive until their health reaches zero.
                    if self.enemies[enemy_index].take_damage(enemy_damage) {
                        let blast = self.enemies[enemy_index].kind().blast_radius();
                        self.enemies.remove(enemy_index);
                        self.register_kill(score);
                        self.drop_pickup(wreck);
                        self.particles.explosion(wreck, blast, [255, 150, 70]);
                        self.add_explosion(wreck, blast, [255, 120, 44]);
                        let awarded = score * self.combo;
                        self.popups
                            .push(wreck + vec2(0.0, -blast * 0.6), awarded, false);
                        if self.combo >= 2 {
                            self.popups.push(
                                wreck + vec2(0.0, -blast * 0.6 - 22.0),
                                self.combo,
                                true,
                            );
                        }
                        self.add_shake(4.0);
                        self.pending_sfx.push(Sfx::Explosion);
                    } else {
                        self.particles.impact(wreck, [255, 255, 255]);
                    }
                }
                None => bullet_index += 1,
            }
        }
    }

    /// Starts the death sequence once the boss's health is gone.
    fn retire_defeated_boss(&mut self) {
        if !self.boss.as_ref().is_some_and(|boss| !boss.is_alive()) {
            return;
        }

        let Some(boss) = self.boss.take() else {
            return;
        };
        self.boss_death = Some(BossDeath {
            position: boss_centre(boss.rect()),
            elapsed: 0.0,
            next_boom: 0.0,
        });

        // The fight is over: clear the screen so the death plays cleanly.
        self.enemy_bullets.clear();
        self.add_explosion(boss_centre(boss.rect()), 150.0, [255, 190, 90]);
        self.add_shake(22.0);
        self.flash = 0.9;
        self.flash_tint = [255, 228, 170];
        self.pending_sfx.push(Sfx::Explosion);
    }

    /// Runs the staggered explosions, then drops the guaranteed upgrade and
    /// hands over to the level-clear flow.
    fn update_boss_death(&mut self, dt: f32) {
        let Some(death) = self.boss_death.as_mut() else {
            return;
        };

        death.elapsed += dt;
        let mut bursts = Vec::new();
        while death.elapsed >= death.next_boom {
            let step = (death.next_boom / config::BOSS_DEATH_STEP) as i32;
            let offset = vec2(
                ((step * 37) % 90) as f32 - 45.0,
                ((step * 53) % 70) as f32 - 35.0,
            );
            bursts.push((death.position + offset, 34.0 + ((step * 17) % 44) as f32));
            death.next_boom += config::BOSS_DEATH_STEP;
        }
        let finished = death.elapsed >= config::BOSS_DEATH_TIME;
        let position = death.position;

        for (at, radius) in bursts {
            self.particles.explosion(at, radius, [255, 190, 90]);
            self.add_explosion(at, radius, [255, 190, 90]);
            self.add_shake(6.0);
            self.pending_sfx.push(Sfx::Explosion);
        }

        if finished {
            self.boss_death = None;
            self.complete_level(position);
        }
    }

    /// A live boss beam hurts the ship if it crosses the beam's band.
    fn resolve_boss_beam(&mut self) {
        let Some(beam) = self.boss.as_ref().and_then(|boss| boss.beam()) else {
            return;
        };
        if !beam.live {
            return;
        }

        let band = Rect::new(
            0.0,
            beam.y - config::BOSS_BEAM_HALF,
            config::LOGICAL_WIDTH as f32,
            config::BOSS_BEAM_HALF * 2.0,
        );
        if band.overlaps(&self.player.rect()) {
            self.damage_player(config::BOSS_BEAM_DAMAGE);
        }
    }

    /// Ends the sector: clears the screen, queues the clear jingle and hands the
    /// result to the game loop, which shows the level-complete screen.
    fn complete_level(&mut self, wreck: Vec2) {
        self.enemy_bullets.clear();
        self.bullets.clear();
        self.enemies.clear();
        self.combo = 0;
        self.combo_timer = 0.0;
        self.reward_at = Some(wreck);
        self.pending_sfx.push(Sfx::LevelClear);

        self.level_result = Some(LevelResult {
            sector: self.level_index,
            name: self.level().name,
            score: self.score.saturating_sub(self.level_score_start),
            kills: self.kills.saturating_sub(self.level_kills_start),
            damage: self.level_damage,
            time: self.level_elapsed,
            last: self.level_index + 1 >= level::level_count(),
        });
    }

    /// Takes the sector result once, for the level-complete screen.
    pub fn take_level_result(&mut self) -> Option<LevelResult> {
        self.level_result.take()
    }

    /// True when the cleared sector was the last of the campaign, so the run
    /// ends in victory at the results screen.
    #[cfg(test)]
    pub fn won(&self) -> bool {
        self.level_result.as_ref().is_some_and(|result| result.last)
    }

    /// Queues `result` as if the boss just died, for the game-loop tests.
    #[cfg(test)]
    pub fn queue_level_result_for_test(&mut self, result: LevelResult) {
        self.level_result = Some(result);
    }

    /// Loads the next sector, keeping the ship and the score. Called by the
    /// game loop after the level-complete screen.
    pub fn start_next_sector(&mut self) {
        let next = self.level_index + 1;
        if next >= level::level_count() {
            return;
        }

        let spec = level::level(next);
        self.level_index = next;
        self.waves = WaveRunner::new(spec.waves);
        self.obstacle_script = ObstacleRunner::new(spec.obstacles);
        self.run_elapsed = 0.0;
        self.boss_spawned = false;
        self.enemies.clear();
        self.obstacles.clear();
        self.enemy_bullets.clear();
        self.bullets.clear();
        self.pickups.clear();
        self.level_damage = 0;
        self.level_elapsed = 0.0;
        self.level_score_start = self.score;
        self.level_kills_start = self.kills;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.banner_timer = config::LEVEL_BANNER_TIME;
        self.particles.clear();
        self.popups.clear();
        self.pending_music = Some(MusicTrack::for_sector(next));
        self.pending_sfx.push(Sfx::LevelClear);

        // Guaranteed reward for the fight, kept across the sector change.
        if let Some(at) = self.reward_at.take() {
            self.pickups
                .push(Pickup::new(at, PickupKind::WeaponUpgrade));
        }
    }

    /// Restarts the current sector with the same ship, keeping the run score.
    pub fn restart_sector(&mut self) {
        let score = self.score;
        let ship = self.ship();
        let difficulty = self.difficulty;
        *self = Self::at_level(self.level_index, ship, difficulty);
        self.score = score;
        self.level_score_start = score;
    }

    /// Ground cleared in this run, for the results screens.
    pub fn kills(&self) -> u32 {
        self.kills
    }

    /// Damage the ship has taken in this run.
    pub fn damage_taken(&self) -> u32 {
        self.damage_taken
    }

    /// Seconds played in this run.
    pub fn total_elapsed(&self) -> f32 {
        self.total_elapsed
    }

    /// Sector index the run is in.
    pub fn sector(&self) -> usize {
        self.level_index
    }

    /// Live entity counts for the debug overlay: enemies, player bullets, enemy
    /// bullets and particles.
    pub fn debug_counts(&self) -> [usize; 4] {
        [
            self.enemies.len(),
            self.bullets.len(),
            self.enemy_bullets.len(),
            self.particles.len(),
        ]
    }

    /// Enemies that touch the ship are destroyed and damage it (FR-05).
    fn resolve_player_hits(&mut self) {
        let player_rect = self.player.rect();

        let touching_boss = self
            .boss
            .as_ref()
            .is_some_and(|boss| boss.rect().overlaps(&player_rect));
        if touching_boss {
            self.damage_player(config::ENEMY_DAMAGE);
        }

        let mut enemy_index = 0;

        while enemy_index < self.enemies.len() {
            if self.enemies[enemy_index].rect().overlaps(&player_rect) {
                self.enemies.remove(enemy_index);
                self.damage_player(config::ENEMY_DAMAGE);
            } else {
                enemy_index += 1;
            }
        }
    }

    /// Enemy bullets that reach the ship are absorbed and damage it (FR-05).
    fn resolve_enemy_bullet_hits(&mut self) {
        let player_rect = self.player.rect();
        let mut bullet_index = 0;

        while bullet_index < self.enemy_bullets.len() {
            if self.enemy_bullets[bullet_index]
                .rect()
                .overlaps(&player_rect)
            {
                self.enemy_bullets.remove(bullet_index);
                self.damage_player(config::ENEMY_BULLET_DAMAGE);
            } else {
                bullet_index += 1;
            }
        }
    }

    /// Applies damage to the ship. Damage is ignored while it is invulnerable;
    /// taking an actual hit breaks the kill streak.
    fn damage_player(&mut self, damage: i32) {
        let health_before = self.player.health();
        let lives_before = self.player.lives();
        self.player.take_hit(damage);

        let lost_life = self.player.lives() != lives_before;
        if !lost_life && self.player.health() == health_before {
            return; // Still invulnerable: nothing happened.
        }

        self.combo = 0;
        self.combo_timer = 0.0;
        self.particles
            .explosion(self.player.position(), 46.0, [255, 92, 66]);
        self.add_explosion(self.player.position(), 56.0, [255, 92, 66]);
        self.add_shake(if lost_life { 18.0 } else { 9.0 });
        self.flash = 0.55;
        self.flash_tint = [255, 94, 74];
        if lost_life {
            // The final death is announced by the game-over sting instead.
            if !self.player.is_out_of_lives() {
                self.pending_sfx.push(Sfx::LifeLost);
            }
        } else {
            self.pending_sfx.push(Sfx::Damage);
        }
    }

    /// Awards `points` for one destroyed enemy, raising the multiplier for each
    /// kill landed inside the combo window. The points come from the enemy's
    /// kind, so a tougher kind can be worth more.
    fn register_kill(&mut self, points: u32) {
        self.combo = (self.combo + 1).min(config::COMBO_MAX_MULTIPLIER);
        self.combo_timer = config::COMBO_TIMEOUT;
        self.score += points * self.combo;
    }

    /// Drops a pickup on a fixed kill cadence, alternating kinds.
    ///
    /// Deterministic until a random source is added, which keeps the prototype
    /// testable; the cadence is data in `config`.
    fn drop_pickup(&mut self, at: Vec2) {
        self.kills += 1;
        if !self.kills.is_multiple_of(config::PICKUP_DROP_EVERY) {
            return;
        }

        let batches = self.kills / config::PICKUP_DROP_EVERY;
        let kind = match batches % 3 {
            1 => PickupKind::Health,
            2 => PickupKind::WeaponUpgrade,
            _ => PickupKind::Bomb,
        };
        self.pickups.push(Pickup::new(at, kind));
    }

    /// Gives the ship whatever pickups it has flown into.
    fn resolve_pickups(&mut self) {
        let player_rect = self.player.rect();
        let mut index = 0;

        while index < self.pickups.len() {
            if self.pickups[index].rect().overlaps(&player_rect) {
                let kind = self.pickups[index].kind();
                self.pickups.remove(index);

                match kind {
                    PickupKind::Health => self.player.heal(config::HEALTH_PER_PICKUP),
                    PickupKind::WeaponUpgrade => self.player.upgrade_weapon(),
                    PickupKind::Bomb => self.player.add_bomb(),
                }
                self.pending_sfx.push(Sfx::Pickup);
            } else {
                index += 1;
            }
        }
    }

    /// Expires a kill streak that has gone too long without a kill.
    fn tick_combo(&mut self, dt: f32) {
        self.combo_timer = (self.combo_timer - dt).max(0.0);
        if self.combo_timer <= 0.0 {
            self.combo = 0;
        }
    }

    /// Ages explosions and fades the camera shake/flash.
    fn tick_effects(&mut self, dt: f32) {
        for effect in &mut self.effects {
            effect.age += dt;
        }
        self.effects.retain(|effect| effect.age < effect.lifetime);
        self.shake = (self.shake - dt * 42.0).max(0.0);
        self.flash = (self.flash - dt * 2.6).max(0.0);
        self.boss_warning_timer = (self.boss_warning_timer - dt).max(0.0);
        self.boss_phase_timer = (self.boss_phase_timer - dt).max(0.0);
    }

    /// Queues a short explosion at `position`.
    fn add_explosion(&mut self, position: Vec2, radius: f32, tint: [u8; 3]) {
        self.effects.push(Effect {
            position,
            age: 0.0,
            lifetime: 0.5,
            radius,
            tint,
        });
    }

    /// Adds camera shake, capped so a bomb cannot spin the view out of control.
    fn add_shake(&mut self, amount: f32) {
        self.shake = (self.shake + amount).min(28.0);
    }

    /// Clears every enemy bullet, destroys all enemies and damages the boss.
    fn detonate_bomb(&mut self) {
        self.enemy_bullets.clear();

        let wrecks: Vec<(Vec2, u32)> = self
            .enemies
            .iter()
            .map(|enemy| (enemy.position(), enemy.kind().score()))
            .collect();
        self.enemies.clear();
        for (wreck, points) in wrecks {
            self.register_kill(points);
            self.particles.explosion(wreck, 70.0, [255, 168, 56]);
            self.add_explosion(wreck, 70.0, [255, 168, 56]);
        }

        let boss_position = self.boss.as_ref().map(|boss| boss_centre(boss.rect()));
        if let Some(position) = boss_position {
            if let Some(boss) = &mut self.boss {
                boss.take_damage(config::BOMB_BOSS_DAMAGE);
            }
            self.add_explosion(position, 120.0, [255, 210, 96]);
        }

        self.shake = 28.0;
        self.flash = 0.9;
        self.flash_tint = [255, 235, 180];
        self.pending_sfx.push(Sfx::Bomb);
        self.retire_defeated_boss();
    }

    /// Nearest target for homing missiles: the boss when it is on screen, or
    /// otherwise the closest regular enemy to the ship.
    fn missile_target(&self) -> Option<Vec2> {
        if let Some(boss) = &self.boss {
            return Some(boss_centre(boss.rect()));
        }

        let player = self.player.position();
        self.enemies
            .iter()
            .map(|enemy| enemy.position())
            .min_by(|a, b| {
                (*a - player)
                    .length_squared()
                    .total_cmp(&(*b - player).length_squared())
            })
    }

    /// Pulses a red vignette in from the screen edges when the hull is badly
    /// damaged, so low health is felt without a gameplay change.
    fn draw_low_health_vignette(&self, time: f32) {
        let ratio = self.player.health() as f32 / self.player.max_health().max(1) as f32;
        if ratio > 0.35 {
            return;
        }

        let pulse = 0.6 + (time * 4.5).sin() * 0.4;
        let strength = (1.0 - ratio / 0.35).clamp(0.0, 1.0) * pulse;
        let width = config::LOGICAL_WIDTH as f32;
        let height = config::LOGICAL_HEIGHT as f32;
        let depth = 130.0;
        let bands = 12;
        let step = depth / bands as f32;

        for band in 0..bands {
            let t = band as f32 / bands as f32;
            let alpha = strength * (1.0 - t).powi(2) * 0.13;
            if alpha <= 0.002 {
                continue;
            }
            let color = Color::new(0.86, 0.06, 0.12, alpha);
            let inset = t * depth;
            draw_rectangle(inset, 0.0, step + 1.0, height, color);
            draw_rectangle(width - inset - step - 1.0, 0.0, step + 1.0, height, color);
            draw_rectangle(0.0, inset, width, step + 1.0, color);
            draw_rectangle(0.0, height - inset - step - 1.0, width, step + 1.0, color);
        }
    }

    /// Draws the boss health bar across the top centre (FR-26), only while a
    /// boss is alive. It sits between the HUD panels, never over the play area.
    fn draw_boss_bar(&self) {
        let Some(boss) = &self.boss else {
            return;
        };

        let width = 500.0;
        let height = 16.0;
        let x = (ui::width() - width) * 0.5;
        let y = 104.0;
        let ratio = boss.health() as f32 / boss.max_health().max(1) as f32;
        let fill = match boss.phase() {
            1 => ui::DANGER,
            2 => ui::ACCENT,
            _ => Color::new(1.0, 0.55, 0.25, 1.0),
        };

        ui::text_center(
            &format!("{}  -  FASE {}", self.level().boss.name, boss.phase()),
            ui::width() * 0.5,
            y - 10.0,
            ui::SMALL_SIZE,
            ui::TEXT,
        );
        ui::bar(Rect::new(x, y, width, height), ratio, fill, 0.0);

        // Phase boundaries at 66% and 33% health.
        for fraction in [0.66, 0.33] {
            draw_line(
                x + width * fraction,
                y,
                x + width * fraction,
                y + height,
                1.5,
                ui::with_alpha(ui::TEXT, 0.6),
            );
        }

        // Three phase markers under the bar, filled up to the current phase.
        for phase in 1..=3 {
            let marker_x = x + width * (phase as f32 - 0.5) / 3.0;
            draw_circle(
                marker_x,
                y + height + 9.0,
                4.0,
                if phase <= boss.phase() {
                    fill
                } else {
                    Color::new(0.16, 0.19, 0.26, 1.0)
                },
            );
        }
    }

    /// Control hints for sector 1. Each line disappears once its key has been
    /// used, and the whole panel vanishes after the last one.
    fn draw_tutorial(&self) {
        if self.level_index != 0 || self.tutorial.finished() {
            return;
        }

        let hints = [
            (self.tutorial.moved, "WASD / Panah  -  Bergerak"),
            (self.tutorial.shot, "Spasi / J  -  Tembak"),
            (self.tutorial.bombed, "B / K  -  Bom"),
            (self.tutorial.switched, "Q / E  -  Ganti senjata"),
        ];
        let remaining = hints.iter().filter(|(used, _)| !used).count();
        let rect = Rect::new(
            ui::SAFE_MARGIN,
            ui::height() - 78.0 - remaining as f32 * 30.0,
            360.0,
            34.0 + remaining as f32 * 30.0,
        );
        ui::panel(rect, 1.0);
        draw_text(
            "KENDALI",
            rect.x + 16.0,
            rect.y + 24.0,
            ui::SMALL_SIZE,
            ui::ACCENT,
        );
        let mut row = 0;
        for (used, text) in hints {
            if used {
                continue;
            }
            draw_text(
                text,
                rect.x + 16.0,
                rect.y + 50.0 + row as f32 * 30.0,
                ui::SMALL_SIZE,
                ui::TEXT,
            );
            row += 1;
        }
    }

    /// Draws the 3D world, then the HUD. `alpha` is unused: entities render at
    /// their fixed-step positions until interpolation lands.
    pub fn draw(&self, _alpha: f32, shake_enabled: bool) {
        let time = get_time() as f32;
        let theme = &self.level().theme;
        self.background.draw_sky(theme);
        // Sector backdrop goes behind the stars: dim on purpose, so gameplay
        // objects always stay the brightest thing on screen.
        render3d::draw_backdrop(
            self.level().backdrop,
            theme,
            self.background.offsets[0],
            time,
        );

        let shake = if shake_enabled { self.shake } else { 0.0 };
        render3d::begin_scene(shake);
        self.background.draw_stars(theme, time);

        for obstacle in &self.obstacles {
            render3d::draw_obstacle(obstacle, time);
        }
        for enemy in &self.enemies {
            enemy.draw(time);
        }
        if let Some(boss) = &self.boss {
            boss.draw(time);
        }
        if !self.particles.is_empty() {
            render3d::draw_particles(&self.particles);
        }
        for effect in &self.effects {
            render3d::draw_explosion(
                effect.position,
                effect.age / effect.lifetime,
                effect.radius,
                effect.tint,
            );
        }
        for pickup in &self.pickups {
            pickup.draw(time);
        }
        self.player.draw(time, self.player_bank);
        // Bullets are drawn last: no particle cloud may ever hide one.
        for bullet in &self.bullets {
            bullet.draw();
        }
        for bullet in &self.enemy_bullets {
            bullet.draw();
        }
        render3d::end_scene();

        for popup in self.popups.iter() {
            let fade = 1.0 - (popup.age / popup.lifetime).clamp(0.0, 1.0);
            let text = if popup.combo {
                format!("x{}", popup.value)
            } else {
                format!("+{}", popup.value)
            };
            let size = if popup.combo { 26.0 } else { 20.0 };
            let color = if popup.combo {
                Color::new(1.0, 0.86, 0.26, fade)
            } else {
                Color::new(1.0, 0.97, 0.86, fade)
            };
            let width = measure_text(&text, None, size as u16, 1.0).width;
            draw_text(
                &text,
                popup.position.x - width * 0.5,
                popup.position.y,
                size,
                color,
            );
        }

        self.draw_low_health_vignette(time);

        if self.flash > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                ui::width(),
                ui::height(),
                Color::new(
                    self.flash_tint[0] as f32 / 255.0,
                    self.flash_tint[1] as f32 / 255.0,
                    self.flash_tint[2] as f32 / 255.0,
                    self.flash * 0.42,
                ),
            );
        }

        self.draw_boss_bar();

        // HUD, kept inside the safe margin: two corner panels and a footer, so
        // the centre of the screen stays clear for the fight.
        let margin = ui::SAFE_MARGIN;

        let status = Rect::new(margin, margin, 300.0, 152.0);
        ui::panel(status, 1.0);
        draw_text(
            format!("KAPAL  {}", self.ship().spec().name),
            status.x + 16.0,
            status.y + 26.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );

        let health_ratio = self.player.health() as f32 / self.player.max_health().max(1) as f32;
        let low = health_ratio <= 0.35;
        let pulse = if low { (time * 6.0).sin().abs() } else { 0.0 };
        ui::bar(
            Rect::new(status.x + 16.0, status.y + 38.0, 268.0, 18.0),
            health_ratio,
            if low { ui::DANGER } else { ui::GOOD },
            pulse,
        );
        draw_text(
            format!("{}/{}", self.player.health(), self.player.max_health()),
            status.x + 16.0,
            status.y + 76.0,
            ui::SMALL_SIZE,
            if low { ui::DANGER } else { ui::TEXT },
        );

        draw_text(
            "NYAWA",
            status.x + 16.0,
            status.y + 104.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        for index in 0..self.player.lives() {
            let x = status.x + 96.0 + index as f32 * 22.0;
            let y = status.y + 98.0;
            draw_triangle(
                vec2(x, y - 8.0),
                vec2(x - 7.0, y + 6.0),
                vec2(x + 7.0, y + 6.0),
                ui::GOOD,
            );
        }

        draw_text(
            "BOM",
            status.x + 16.0,
            status.y + 134.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        for index in 0..self.player.bombs() {
            draw_circle(
                status.x + 96.0 + index as f32 * 22.0,
                status.y + 127.0,
                7.0,
                ui::ACCENT,
            );
        }

        let weapon = Rect::new(margin, margin + 168.0, 300.0, 58.0);
        ui::panel(weapon, 1.0);
        draw_text(
            format!("SENJATA  {}", self.player.weapon_mode().label()),
            weapon.x + 16.0,
            weapon.y + 24.0,
            ui::SMALL_SIZE,
            ui::TEXT,
        );
        for level in 0..config::WEAPON_MAX_LEVEL {
            let x = weapon.x + 16.0 + level as f32 * 26.0;
            draw_rectangle(
                x,
                weapon.y + 34.0,
                20.0,
                10.0,
                if level < self.player.weapon_level() {
                    ui::ACCENT
                } else {
                    Color::new(0.14, 0.17, 0.24, 1.0)
                },
            );
        }

        let tally = Rect::new(ui::width() - margin - 300.0, margin, 300.0, 140.0);
        ui::panel(tally, 1.0);
        draw_text(
            "SKOR",
            tally.x + 16.0,
            tally.y + 26.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        let score_text = format!("{}", self.score);
        let score_width = ui::text_width(&score_text, ui::HEADING_SIZE);
        draw_text(
            &score_text,
            tally.x + tally.w - 16.0 - score_width,
            tally.y + 64.0,
            ui::HEADING_SIZE,
            ui::ACCENT,
        );
        if self.combo >= 2 {
            draw_text(
                format!("KOMBO x{}", self.combo),
                tally.x + 16.0,
                tally.y + 62.0,
                ui::SMALL_SIZE,
                ui::ACCENT,
            );
        }
        ui::bar(
            Rect::new(tally.x + 16.0, tally.y + 78.0, 268.0, 8.0),
            (self.combo_timer / config::COMBO_TIMEOUT).clamp(0.0, 1.0),
            ui::ACCENT,
            0.0,
        );
        draw_text(
            format!("SEKTOR {}/{}", self.level_index + 1, level::level_count()),
            tally.x + 16.0,
            tally.y + 122.0,
            ui::SMALL_SIZE,
            ui::MUTED,
        );
        let name_width = ui::text_width(self.level().name, ui::SMALL_SIZE);
        draw_text(
            self.level().name,
            tally.x + tally.w - 16.0 - name_width,
            tally.y + 122.0,
            ui::SMALL_SIZE,
            ui::TEXT,
        );

        // Sector name announced for a few seconds when a level starts.
        if self.banner_timer > 0.0 {
            let banner = format!("LEVEL {} - {}", self.level_index + 1, self.level().name);
            ui::text_center(
                &banner,
                ui::width() * 0.5,
                ui::height() * 0.4,
                config::TITLE_FONT_SIZE,
                ui::ACCENT,
            );
        }

        if self.boss_warning_timer > 0.0 {
            let blink = ((time * 7.0) as i32) % 2 == 0;
            let color = if blink { ui::DANGER } else { ui::ACCENT };
            let warning = format!("WARNING: {} MENDEKAT", self.level().boss.name);
            ui::text_center(
                &warning,
                ui::width() * 0.5,
                ui::height() * 0.28,
                44.0,
                color,
            );
        }

        if self.boss_phase_timer > 0.0 {
            let phase = format!("FASE {}", self.boss_phase);
            ui::text_center(
                &phase,
                ui::width() * 0.5,
                ui::height() * 0.55,
                config::TEXT_FONT_SIZE,
                ui::DANGER,
            );
        }

        self.draw_tutorial();

        draw_text(
            format!("FPS {}", get_fps()),
            ui::width() - margin - 52.0,
            ui::height() - 12.0,
            config::HUD_FONT_SIZE,
            ui::with_alpha(ui::MUTED, 0.7),
        );
        ui::footer("Spasi/J: tembak  |  B/K: bom  |  Q/E: senjata  |  Esc/P: jeda");
    }
}

#[cfg(test)]
mod tests {
    use super::Playing;
    use crate::audio::Sfx;
    use crate::config;
    use crate::entities::boss::{BossModel, BossPattern, BossStation};
    use crate::entities::enemy::EnemyKind;
    use crate::entities::enemy::MovementPattern;
    use crate::entities::obstacle::Obstacle;
    use crate::entities::player::ShipId;
    use crate::entities::{Boss, Bullet, Enemy, EnemyBullet, Pickup, PickupKind};
    use crate::input::{Action, Input};
    use crate::level::{ObstacleRunner, WaveRunner};
    use crate::states::State;
    use macroquad::prelude::vec2;

    /// Replaces the level script with an empty one so scripted spawns cannot
    /// interfere with a test.
    fn without_spawns(playing: &mut Playing) {
        playing.waves = WaveRunner::new(&[]);
        playing.obstacle_script = ObstacleRunner::new(&[]);
    }

    /// Parked test boss with the given health, using aim fans in every phase.
    fn test_boss(position: macroquad::prelude::Vec2, health: i32) -> Boss {
        Boss::new(
            position,
            health,
            vec2(140.0, 100.0),
            BossModel::MataFajar,
            [BossPattern::AimedFans; 3],
            BossStation {
                hold_y: position.y,
                sweep: 0.0,
            },
        )
    }

    /// Centre of the ship, for placing things on top of it.
    fn player_centre(playing: &Playing) -> macroquad::prelude::Vec2 {
        let rect = playing.player.rect();
        vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5)
    }

    #[test]
    fn bullet_destroys_enemy_on_contact() {
        let mut playing = Playing::new();
        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));

        playing.update(0.0, &Input::with_down(&[]));

        assert!(playing.bullets.is_empty(), "bullet is consumed on hit");
        assert!(playing.enemies.is_empty(), "enemy is destroyed on hit");
        assert_eq!(playing.score(), crate::config::SCORE_PER_ENEMY);
    }

    #[test]
    fn a_new_run_cues_its_sector_music_once() {
        let mut playing = Playing::with_ship(ShipId::Platypus);

        assert_eq!(
            playing.drain_music(),
            Some(crate::audio::MusicTrack::for_sector(0))
        );
        assert_eq!(playing.drain_music(), None, "a cue is only played once");
    }

    #[test]
    fn the_boss_arrival_switches_the_music() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.drain_music();
        let idle = Input::with_down(&[]);
        let ticks = (crate::level::level(0).boss.time * 60.0) as u32 + 2;

        for _ in 0..ticks {
            playing.update(1.0 / 60.0, &idle);
        }

        assert_eq!(playing.drain_music(), Some(crate::audio::MusicTrack::Boss));
    }

    #[test]
    fn a_kill_pops_up_the_points_it_awarded() {
        let mut playing = Playing::new();
        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));

        playing.update(0.0, &Input::with_down(&[]));

        let popup = playing.popups.iter().next().expect("a score popup");
        assert!(!popup.combo);
        assert_eq!(popup.value, crate::config::SCORE_PER_ENEMY);
    }

    #[test]
    fn kills_leave_particles_behind() {
        let mut playing = Playing::new();
        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));

        playing.update(0.0, &Input::with_down(&[]));

        assert!(!playing.particles.is_empty(), "the wreck throws sparks");
    }

    #[test]
    fn a_hit_short_of_zero_health_keeps_the_enemy_in_play() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 300.0),
            EnemyKind::Tank,
            MovementPattern::Spread { fire_interval: 1.0 },
        ));

        playing.update(0.0, &Input::with_down(&[]));

        assert_eq!(playing.enemies.len(), 1, "the tank survives one bolt");
        assert_eq!(
            playing.enemies[0].health(),
            5,
            "one of its six hits is gone"
        );
        assert_eq!(playing.score(), 0, "no points without a kill");
    }

    #[test]
    fn a_carrier_releases_drones_into_the_world() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.enemies.push(Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Carrier,
            MovementPattern::Carrier { release_delay: 0.2 },
        ));
        let idle = Input::with_down(&[]);

        for _ in 0..30 {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(
            playing
                .enemies
                .iter()
                .any(|enemy| enemy.kind() == EnemyKind::Drone),
            "the carrier should have released drones"
        );
    }

    #[test]
    fn bullet_misses_enemy_far_away() {
        let mut playing = Playing::new();
        playing.bullets.push(Bullet::new(vec2(600.0, 100.0)));
        playing.enemies.push(Enemy::new(
            vec2(900.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));

        playing.update(0.0, &Input::with_down(&[]));

        assert_eq!(playing.bullets.len(), 1);
        assert_eq!(playing.enemies.len(), 1);
        assert_eq!(playing.score(), 0, "no points without a kill");
    }

    #[test]
    fn enemy_collision_damages_the_ship_and_destroys_the_enemy() {
        let mut playing = Playing::new();
        let rect = playing.player.rect();
        let start_health = playing.player.health();
        let centre = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);

        playing.enemies.push(Enemy::new(
            centre,
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.update(0.0, &Input::with_down(&[]));

        assert!(playing.enemies.is_empty(), "ramming enemy is destroyed");
        assert_eq!(
            playing.player.health(),
            start_health - crate::config::ENEMY_DAMAGE
        );
    }

    #[test]
    fn losing_all_lives_ends_the_run() {
        let mut playing = Playing::new();
        let idle = Input::with_down(&[]);

        while !playing.player.is_out_of_lives() {
            playing.player.take_hit(crate::config::PLAYER_MAX_HEALTH);
            // Wait out the invulnerability window before the next hit.
            for _ in 0..75 {
                playing.player.update(1.0 / 60.0, &idle);
            }
        }

        assert_eq!(playing.update(0.0, &idle), Some(State::GameOver));
        assert!(
            playing.drain_sfx().contains(&Sfx::GameOver),
            "the end of the run is audible"
        );
    }

    #[test]
    fn taking_a_hit_is_audible() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);

        playing.damage_player(crate::config::ENEMY_BULLET_DAMAGE);

        assert_eq!(playing.drain_sfx(), vec![Sfx::Damage]);
    }

    #[test]
    fn losing_a_life_has_its_own_sound() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        let lives_before = playing.player.lives();

        // A killing blow, then enough idle steps to clear invulnerability.
        playing.damage_player(crate::config::PLAYER_MAX_HEALTH);
        let mut heard = playing.drain_sfx();
        for _ in 0..90 {
            playing.update(1.0 / 60.0, &idle);
            heard.extend(playing.drain_sfx());
        }

        assert_eq!(playing.player.lives(), lives_before - 1);
        assert!(heard.contains(&Sfx::LifeLost), "losing a life is audible");
        assert!(
            !heard.contains(&Sfx::GameOver),
            "the run is still going, so no game-over sting"
        );
    }

    #[test]
    fn consecutive_kills_raise_the_multiplier() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.bullets.push(Bullet::new(vec2(600.0, 50.0)));
        playing.bullets.push(Bullet::new(vec2(600.0, 600.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 50.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 600.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));

        playing.update(0.0, &Input::with_down(&[]));

        assert_eq!(playing.combo(), 2);
        assert_eq!(
            playing.score(),
            300,
            "100 for the first kill plus 200 for the second"
        );
    }

    #[test]
    fn combo_expires_after_the_timeout() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.bullets.push(Bullet::new(vec2(600.0, 50.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 50.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.update(0.0, &Input::with_down(&[]));
        assert_eq!(playing.combo(), 1);

        let ticks = (crate::config::COMBO_TIMEOUT * 60.0) as u32 + 2;
        for _ in 0..ticks {
            playing.update(1.0 / 60.0, &Input::with_down(&[]));
        }

        assert_eq!(playing.combo(), 0, "streak should have expired");
    }

    #[test]
    fn taking_a_hit_breaks_the_kill_streak() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.bullets.push(Bullet::new(vec2(600.0, 50.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 50.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.update(0.0, &Input::with_down(&[]));
        assert_eq!(playing.combo(), 1);

        let rect = playing.player.rect();
        let centre = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
        playing.enemies.push(Enemy::new(
            centre,
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.update(0.0, &Input::with_down(&[]));

        assert_eq!(playing.combo(), 0, "damage should end the streak");
    }

    #[test]
    fn logic_queues_sound_effects_for_the_host() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);

        playing.update(0.0, &Input::with_down(&[Action::Shoot]));
        assert_eq!(playing.drain_sfx(), vec![Sfx::Shoot], "firing is audible");

        playing.bullets.push(Bullet::new(vec2(600.0, 50.0)));
        playing.enemies.push(Enemy::new(
            vec2(605.0, 50.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.update(0.0, &Input::with_down(&[]));
        assert!(
            playing.drain_sfx().contains(&Sfx::Explosion),
            "a kill is audible"
        );

        let centre = player_centre(&playing);
        playing
            .pickups
            .push(Pickup::new(centre, PickupKind::Health));
        playing.update(0.0, &Input::with_down(&[]));
        assert!(
            playing.drain_sfx().contains(&Sfx::Pickup),
            "collecting is audible"
        );
    }

    #[test]
    fn draining_sounds_empties_the_queue() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);

        playing.update(0.0, &Input::with_down(&[Action::Shoot]));
        assert!(!playing.drain_sfx().is_empty());
        assert!(playing.drain_sfx().is_empty(), "queue must not repeat");
    }

    #[test]
    fn boss_volleys_are_audible() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.boss = Some(test_boss(vec2(crate::config::BOSS_HOLD_X, 360.0), 300));

        let mut heard = false;
        for _ in 0..180 {
            playing.update(1.0 / 60.0, &Input::with_down(&[]));
            if playing.drain_sfx().contains(&Sfx::BossVolley) {
                heard = true;
                break;
            }
        }

        assert!(heard, "boss volleys should queue a sound");
    }

    #[test]
    fn boss_arrives_on_schedule() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        let ticks = (crate::level::level(0).boss.time * 60.0) as u32 + 2;

        for _ in 0..ticks {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(playing.boss.is_some(), "boss should have flown in");
    }

    #[test]
    fn player_bullets_damage_and_defeat_the_boss() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        playing.boss = Some(test_boss(vec2(600.0, 300.0), 20));

        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.update(0.0, &idle);

        assert!(playing.bullets.is_empty(), "bullet is consumed by the boss");
        assert_eq!(
            playing.boss.as_ref().map(|boss| boss.health()),
            Some(10),
            "boss takes bullet damage"
        );

        // Dropping to half health starts phase 2, which is briefly invulnerable.
        for _ in 0..(config::BOSS_PHASE_INVULN * 60.0) as u32 + 2 {
            playing.update(1.0 / 60.0, &idle);
        }

        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.update(0.0, &idle);

        assert!(playing.boss.is_none(), "defeated boss is removed");
        assert!(
            playing.boss_death.is_some(),
            "the death sequence starts when the boss falls"
        );
    }

    #[test]
    fn defeating_a_boss_opens_the_next_sector() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        playing.score = 500;
        playing.boss = Some(test_boss(vec2(600.0, 300.0), 10));
        playing.enemies.push(Enemy::new(
            vec2(900.0, 100.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing
            .pickups
            .push(Pickup::new(vec2(700.0, 100.0), PickupKind::Health));

        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.update(0.0, &idle);
        assert!(playing.boss.is_none(), "the sector boss is gone");

        // The death sequence holds the clear for about two seconds; the result
        // is then handed to the level-complete screen instead of advancing.
        let death_ticks = (config::BOSS_DEATH_TIME * 60.0) as u32 + 4;
        for _ in 0..death_ticks {
            playing.update(1.0 / 60.0, &idle);
        }

        assert_eq!(playing.level_index, 0, "the sector waits for the screen");
        let result = playing
            .take_level_result()
            .expect("the clear is queued for the results screen");
        assert!(!result.last, "sector 1 is not the last of the campaign");

        playing.start_next_sector();

        assert_eq!(playing.level_index, 1, "continue loads the next sector");
        assert_eq!(playing.level().name, crate::level::LEVELS[1].name);
        assert!(!playing.won(), "the run continues");
        assert!(
            !playing.boss_spawned,
            "the new sector schedules its own boss"
        );
        assert!(
            playing.banner_timer > 0.0,
            "the new sector announces itself"
        );
        assert_eq!(playing.score, 500, "the score carries over");
        assert!(playing.enemies.is_empty(), "leftovers are cleared");
        assert_eq!(playing.pickups.len(), 1, "the boss drops one reward");
        assert_eq!(
            playing.pickups[0].kind(),
            PickupKind::WeaponUpgrade,
            "the boss guarantees a weapon upgrade"
        );
    }

    #[test]
    fn forty_enemies_and_three_hundred_bullets_fit_the_fixed_step_budget() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);

        for lane in 0..40 {
            let y = 40.0 + (lane % 20) as f32 * 32.0;
            playing.enemies.push(Enemy::new(
                vec2(1200.0 - (lane / 20) as f32 * 60.0, y),
                EnemyKind::Scout,
                MovementPattern::Straight,
            ));
        }
        for index in 0..150 {
            let y = 20.0 + (index % 30) as f32 * 22.0;
            playing.bullets.push(Bullet::new(vec2(700.0, y)));
            playing.enemy_bullets.push(EnemyBullet::aimed_at(
                vec2(1100.0, y),
                vec2(100.0, y),
                300.0,
            ));
        }

        let idle = Input::with_down(&[]);
        // One warm-up step so the first allocation is not measured.
        playing.update(config::FIXED_DT, &idle);

        let steps = 20;
        let start = std::time::Instant::now();
        for _ in 0..steps {
            playing.update(config::FIXED_DT, &idle);
        }
        let per_step = start.elapsed().as_secs_f64() / steps as f64;

        assert!(
            per_step < config::FIXED_DT as f64,
            "one update took {:.3} ms, over the {:.2} ms fixed-step budget",
            per_step * 1000.0,
            config::FIXED_DT * 1000.0
        );
    }

    #[test]
    fn a_run_walks_all_six_sectors_and_wins_at_the_last_one() {
        use crate::settings::Difficulty;
        use crate::states::level_complete::LevelResult;

        let mut playing = Playing::at_level(0, ShipId::default(), Difficulty::Normal);
        let count = crate::level::level_count();
        assert_eq!(count, 6, "the campaign has six sectors");

        for sector in 0..count {
            assert_eq!(playing.sector(), sector, "sector {sector} is loaded");
            assert_eq!(playing.level().name, crate::level::LEVELS[sector].name);
            assert!(!playing.won(), "sector {} is not the final one", sector + 1);

            let last = sector + 1 == count;
            playing.queue_level_result_for_test(LevelResult {
                sector,
                name: playing.level().name,
                score: 500,
                kills: 3,
                damage: 0,
                time: 20.0,
                last,
            });

            assert_eq!(playing.won(), last, "only the last sector wins the run");
            assert!(
                playing.take_level_result().is_some(),
                "the result is handed to the screen"
            );
            playing.start_next_sector();
        }

        assert_eq!(
            playing.sector(),
            count - 1,
            "the last sector has no successor"
        );
    }

    #[test]
    fn clearing_the_last_sector_wins_the_run() {
        let mut playing = Playing::at_level_with_ship(
            crate::level::level_count() - 1,
            crate::entities::player::ShipId::default(),
        );
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        playing.boss = Some(test_boss(vec2(600.0, 300.0), 10));

        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        let death_ticks = (config::BOSS_DEATH_TIME * 60.0) as u32 + 4;
        let mut next = None;
        for _ in 0..death_ticks {
            next = playing.update(1.0 / 60.0, &idle);
        }

        assert!(playing.won(), "the last sector ends the run in victory");
        assert_eq!(next, None, "the level-complete screen takes over");
        let result = playing
            .take_level_result()
            .expect("the last sector queues its result");
        assert!(result.last, "the result is flagged as the final sector");
        assert!(playing.drain_sfx().contains(&Sfx::LevelClear));
    }

    #[test]
    fn weapon_pickup_upgrades_the_ship() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let centre = player_centre(&playing);
        let before = playing.player.weapon_level();
        playing
            .pickups
            .push(Pickup::new(centre, PickupKind::WeaponUpgrade));

        playing.update(0.0, &Input::with_down(&[]));

        assert!(playing.pickups.is_empty(), "pickup is collected");
        assert_eq!(playing.player.weapon_level(), before + 1);
    }

    #[test]
    fn health_pickup_restores_health() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.player.take_hit(30);
        let centre = player_centre(&playing);
        playing
            .pickups
            .push(Pickup::new(centre, PickupKind::Health));

        playing.update(0.0, &Input::with_down(&[]));

        assert_eq!(
            playing.player.health(),
            crate::config::PLAYER_MAX_HEALTH - 30 + crate::config::HEALTH_PER_PICKUP
        );
    }

    #[test]
    fn every_third_bullet_kill_drops_a_pickup() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);

        for round in 1..=crate::config::PICKUP_DROP_EVERY {
            playing.bullets.push(Bullet::new(vec2(600.0, 50.0)));
            playing.enemies.push(Enemy::new(
                vec2(605.0, 50.0),
                EnemyKind::Scout,
                MovementPattern::Straight,
            ));
            playing.update(0.0, &idle);

            let expected = if round == crate::config::PICKUP_DROP_EVERY {
                1
            } else {
                0
            };
            assert_eq!(playing.pickups.len(), expected, "after {round} kills");
        }
    }

    #[test]
    fn enemy_bullet_damages_the_ship() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);

        let rect = playing.player.rect();
        let centre = vec2(rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
        let start_health = playing.player.health();
        playing
            .enemy_bullets
            .push(EnemyBullet::aimed_at(centre, centre, 320.0));

        playing.update(0.0, &Input::with_down(&[]));

        assert!(playing.enemy_bullets.is_empty(), "bullet is absorbed");
        assert_eq!(
            playing.player.health(),
            start_health - crate::config::ENEMY_BULLET_DAMAGE
        );
    }

    #[test]
    fn enemy_bullets_that_miss_fly_away_without_damage() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);

        playing.enemy_bullets.push(EnemyBullet::aimed_at(
            vec2(900.0, 60.0),
            vec2(900.0, 60.0),
            320.0,
        ));

        for _ in 0..300 {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(playing.enemy_bullets.is_empty(), "bullet flew off screen");
        assert_eq!(
            playing.player.health(),
            crate::config::PLAYER_MAX_HEALTH,
            "a miss must not hurt the ship"
        );
    }

    #[test]
    fn bomb_clears_the_screen_and_hurts_the_boss() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.enemies.push(Enemy::new(
            vec2(800.0, 300.0),
            EnemyKind::Scout,
            MovementPattern::Straight,
        ));
        playing.enemy_bullets.push(EnemyBullet::heading(
            vec2(700.0, 300.0),
            vec2(-1.0, 0.0),
            300.0,
        ));
        playing.boss = Some(test_boss(vec2(crate::config::BOSS_HOLD_X, 360.0), 1000));

        playing.update(0.0, &Input::with_pressed(&[Action::Bomb]));

        assert!(playing.enemies.is_empty(), "the bomb clears enemies");
        assert!(
            playing.enemy_bullets.is_empty(),
            "the bomb clears enemy bullets"
        );
        assert_eq!(
            playing.boss.as_ref().map(|boss| boss.health()),
            Some(1000 - crate::config::BOMB_BOSS_DAMAGE)
        );
        assert_eq!(
            playing.player.bombs(),
            crate::config::BOMB_START - 1,
            "one bomb is spent"
        );
    }

    #[test]
    fn level_script_spawns_enemies_on_schedule() {
        let mut playing = Playing::new();
        let idle = Input::with_down(&[]);
        assert!(playing.enemies.is_empty());

        // The first wave of the first level starts 2 s into the run.
        for _ in 0..140 {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(
            !playing.enemies.is_empty(),
            "first wave should have spawned"
        );
    }

    #[test]
    fn shooting_an_asteroid_apart_leaves_two_small_rocks() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing
            .obstacles
            .push(Obstacle::asteroid(vec2(900.0, 360.0), true));

        for _ in 0..config::ASTEROID_LARGE_HEALTH {
            playing.bullets.push(Bullet::new(vec2(900.0, 360.0)));
            playing.resolve_obstacle_bullet_hits();
        }

        assert_eq!(playing.obstacles.len(), 2, "one rock becomes two");
        for rock in &playing.obstacles {
            assert_eq!(rock.size(), config::ASTEROID_SMALL_SIZE);
        }
    }

    #[test]
    fn indestructible_obstacles_absorb_bullets() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing
            .obstacles
            .push(Obstacle::wreck_wall(vec2(900.0, 360.0), 120.0));
        playing.bullets.push(Bullet::new(vec2(900.0, 60.0)));

        playing.resolve_obstacle_bullet_hits();

        assert!(playing.bullets.is_empty(), "the wall swallowed the shot");
        assert_eq!(playing.obstacles.len(), 1, "the wall is untouched");
    }

    #[test]
    fn a_mine_blasts_the_ship_when_it_arms() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let centre = player_centre(&playing);
        // Just ahead of the ship: it drifts close enough to arm and blast.
        playing
            .obstacles
            .push(Obstacle::space_mine(centre + vec2(60.0, 0.0)));
        let start = playing.player.health();
        let idle = Input::with_down(&[]);

        for _ in 0..120 {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(
            playing.player.health() < start || playing.player.lives() < config::PLAYER_START_LIVES,
            "the blast should hurt"
        );
        assert!(
            playing
                .obstacles
                .iter()
                .all(|obstacle| !obstacle.is_spent()),
            "a spent mine is removed from the world"
        );
    }

    #[test]
    fn obstacle_damage_respects_the_invulnerability_window() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let centre = player_centre(&playing);
        playing.obstacles.push(Obstacle::asteroid(centre, true));
        playing.obstacles.push(Obstacle::asteroid(centre, true));

        playing.resolve_obstacle_hits();

        assert_eq!(
            playing.player.health(),
            playing.player.max_health() - config::ASTEROID_DAMAGE,
            "two overlapping hazards only hit once"
        );
    }

    #[test]
    fn a_wreck_wall_hurts_the_ship_outside_its_gap() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let centre = player_centre(&playing);
        // The gap sits near the ceiling, so the ship is against the wall.
        playing.obstacles.push(Obstacle::wreck_wall(
            vec2(centre.x, 90.0),
            config::WALL_GAP_MIN,
        ));
        let start = playing.player.health();

        playing.resolve_obstacle_hits();

        assert!(playing.player.health() < start, "the wall hurts");
    }

    #[test]
    fn obstacles_spawn_from_the_level_script() {
        let mut playing = Playing::new();
        let idle = Input::with_down(&[]);
        assert!(playing.obstacles.is_empty());

        // The first hazard of the first sector enters 8 s into the run.
        for _ in 0..500 {
            playing.update(1.0 / 60.0, &idle);
        }

        assert!(
            !playing.obstacles.is_empty(),
            "the sector script should have spawned a hazard"
        );
    }

    /// Parked boss that fires beams in every phase.
    fn beam_boss() -> Boss {
        Boss::new(
            vec2(crate::config::BOSS_HOLD_X, 360.0),
            300,
            vec2(140.0, 100.0),
            BossModel::MataFajar,
            [BossPattern::Beam; 3],
            BossStation {
                hold_y: 360.0,
                sweep: 0.0,
            },
        )
    }

    #[test]
    fn a_live_boss_beam_hurts_the_ship() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        playing.boss = Some(beam_boss());
        let idle = Input::with_down(&[]);
        let start = playing.player.health();

        for _ in 0..240 {
            playing.update(1.0 / 60.0, &idle);
            let live = playing
                .boss
                .as_ref()
                .and_then(|boss| boss.beam())
                .is_some_and(|beam| beam.live);
            if live {
                break;
            }
        }

        playing.resolve_boss_beam();
        assert!(
            playing.player.health() < start,
            "a live beam crossing the ship should hurt"
        );
    }

    #[test]
    fn a_dying_boss_clears_the_screen() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        playing.boss = Some(test_boss(vec2(600.0, 300.0), 10));
        playing.enemy_bullets.push(EnemyBullet::aimed_at(
            vec2(900.0, 300.0),
            vec2(0.0, 300.0),
            120.0,
        ));

        playing.bullets.push(Bullet::new(vec2(600.0, 300.0)));
        playing.update(0.0, &idle);

        assert!(playing.boss.is_none());
        assert!(
            playing.enemy_bullets.is_empty(),
            "the death clears every enemy shot"
        );
        assert!(
            playing.boss_death.is_some(),
            "the staggered explosion starts"
        );
        assert!(playing.flash > 0.0, "the screen flashes");
    }

    #[test]
    fn a_phase_change_is_announced_and_shields_the_boss() {
        let mut playing = Playing::new();
        without_spawns(&mut playing);
        let idle = Input::with_down(&[]);
        playing.boss = Some(test_boss(vec2(crate::config::BOSS_HOLD_X, 360.0), 300));

        playing
            .boss
            .as_mut()
            .expect("boss placed above")
            .take_damage(120);
        playing.update(1.0 / 60.0, &idle);

        let boss = playing.boss.as_ref().expect("boss is still alive");
        assert_eq!(boss.phase(), 2);
        assert!(boss.invulnerable(), "the phase change shields the boss");
        assert!(
            playing.boss_phase_timer > 0.0,
            "the HUD announces the new phase"
        );
        assert!(
            playing.drain_sfx().contains(&Sfx::PhaseChange),
            "the phase change is audible"
        );
    }
}
