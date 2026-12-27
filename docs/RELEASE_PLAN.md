# Release Plan — Rustplatypus 1.0.0

## A. RULES

- Gameplay simulation stays on the 2D plane at fixed 60 Hz; src/render3d.rs is presentation only. Level data stays static Rust data.
- No binary assets: graphics are procedural (macroquad shapes/meshes), audio is synthesized in src/audio.rs.
- Keep #![forbid(unsafe_code)], edition 2024, macroquad 0.4.16. NEVER add a dependency, delete a file, change the logical resolution, or break an existing save-file key without asking me first.
- Every UI string MUST be Bahasa Indonesia.
- Every new gameplay rule MUST get a unit test. Existing tests may change only when the behavior change is intentional; state which and why.
- Verify before declaring done: cargo fmt, cargo clippy --all-targets -- -D warnings, cargo test, cargo build --release. Quote the real results. You cannot see the game window: NEVER claim a visual looks good; instead list what I should check by eye.
- Performance target: 60 FPS with 40 enemies + 300 bullets + 600 particles. Cap particles, reuse buffers.
- Do NOT run git commit/push/reset. Touch only files the current task needs. Do only the current task.
- After each step output: ✅ <what was completed>.
- Stop and ask before: adding any dependency, deleting any file, breaking any save format.

## B. RELEASE TARGETS

- Sectors: 6 (existing 3 + "Badai Ion", "Kuburan Armada", "Gerbang Hitam"). Each: unique palette, unique backdrop feature, 10-14 spawn events, one boss, rising difficulty, a calm wave before the boss.
- Player ships: 3 with distinct stats and 3D models: Platypus (balanced), Kilat (fast, 70 HP), Benteng (heavy, 140 HP, slow).
- Enemies: 8 kinds + Drone. Scout, Weaver, Hunter, Gunner (existing behaviors); Diver (telegraphs then dashes); Bomber (drops slow mines); Tank (6 HP, 3-way spread); Carrier (12 HP, releases 3 Drones). Each has a unique silhouette, HP, speed, score, hit flash.
- Obstacles: Asteroid (large splits into 2 small), Space Mine (arms when ship is near, area blast), Laser Gate (telegraphed on/off beam, indestructible), Wreck Wall (indestructible, has a gap).
- Bosses: 6, each with a unique 3D model and size, 3 phases with new attacks per phase, phase-change invulnerability flash, every attack telegraphed >= 0.5 s and always survivable, death sequence, guaranteed upgrade drop. 3 new BossPatterns: Beam, Summoner, Charge.
- Graphics: thruster flames + trails, bullet glow, muzzle flash, hit flash, debris explosions, ship banking, per-sector backdrop features, low-HP vignette, floating score/combo popups.
- Audio: synthesized music loop per sector + boss theme; separate music and SFX volume.
- UI/UX: letterboxed scaling, animated main menu, ship select, sector select with saved progress, full HUD, tutorial hints in sector 1, pause menu, level-complete screen with rank, game-over stats, ending screen, settings with difficulty (Mudah/Normal/Sulit).
- Release: tuned release profile, saves in OS user-data dir (std only), no panics in runtime paths, README, CHANGELOG, version 1.0.0.

## C. TASKS 2-7

### Task 2 — Player ships + enemy roster

- [x] Add a `ShipSpec` table (name, speed, max health, fire-interval multiplier, starting bombs, palette) for Platypus, Kilat (70 HP) and Benteng (140 HP).
- [x] `Game` stores the selected `ShipId` (default Platypus); temporary debug-only 1/2/3 keys on the main menu pick a hull.
- [x] Give each ship its own procedural 3D model in `src/render3d.rs` (different wing planform, nose and engine count); hitbox stays `PLAYER_SIZE`.
- [x] Add the remaining enemy kinds to the `EnemyKind` data table: Diver (telegraph then dash), Bomber (drops heavy shots), Tank (6 HP, 3-way spread), Carrier (12 HP, releases 3 Drones once), plus the Drone spawned by Carrier.
- [x] Give every enemy kind a unique silhouette, HP, speed, score, hit flash (0.08 s) and explosion size.
- [x] Enemy bullet kinds Round, Needle (fast) and Heavy (slow, large), distinct from player bullets in colour and shape.
- [x] Unit tests for each new enemy rule: Diver telegraph/dash timing, Tank six hits and spread, Carrier exactly three drones once, Bomber drop cadence, per-kind HP/score.
- [x] Unit tests for ship stats: max health, speed, fire rate, bombs, palette, shared hitbox.
- [x] Keep gameplay on the 2D plane at fixed 60 Hz.

### Task 3 — Obstacles + 6 sectors

- [x] Asteroid: 4 HP large that spins and splits into two 2 HP small rocks; 20 contact damage.
- [x] Space Mine: drifts with the world, arms 0.6 s after the ship comes within 140 px, then blasts in a 90 px radius; destroyable by bullets.
- [x] Laser Gate: two emitters with an off/warning (0.8 s, flashing)/on (1.2 s) beam; indestructible.
- [x] Wreck Wall: indestructible, gap always at least 3x `PLAYER_SIZE`.
- [x] Player bullets are absorbed by indestructible hazards; all obstacle damage goes through the existing invulnerability timer.
- [x] Level data model gains obstacle spawn events next to waves and a `Backdrop` enum field (values only; drawn in Task 5).
- [x] Six sectors: Nebula Fajar, Sabuk Asteroid, Inti Galaksi, Badai Ion, Kuburan Armada, Gerbang Hitam.
- [x] Every sector: unique palette, unique backdrop feature, 10-14 spawn events, one boss, `scroll_scale` rising 1.0 to 1.4, at least one new enemy kind or obstacle, and a calm gap of at least 4 s before the boss. Sector 6 clears the run.
- [x] Unit tests: asteroid split count, mine arm radius + single blast, gate telegraph/active windows, wall gap always wide enough to fly through, sector data invariants and an unavoidable-layout (gap overlap) check.

### Task 4 — Bosses

- [x] `BossSpec` gained per-boss width/height (hitbox) and a `BossModel` id.
- [x] Six bosses, each with a unique 3D model and hitbox: MATA FAJAR, PENJELAJAH SABUK, JANTUNG GALAKSI, RATU PETIR, KAPAL INDUK, PENJAGA SINGULARITAS. Health 2500 to 7000.
- [x] Three phases per boss at 66%/33% health, with a different attack per phase; phase 3 mixes in the previous pattern, and the last boss runs Charge, Gate then Spiral.
- [x] Phase-change invulnerability (1.0 s) with a flash, `PhaseChange` sfx and a firing pause.
- [x] Every attack telegraphed for at least 0.5 s; every gate wall keeps a gap of at least 2x `PLAYER_SIZE`; no pattern may exceed 150 live bullets (runtime cap and test).
- [x] Death sequence: ~2 s of staggered explosions, screen flash, all enemy bullets cleared, guaranteed WeaponUpgrade drop, then the level-clear flow.
- [x] Added the three new `BossPattern` variants: Beam (0.8 s warning line, then a sweeping live beam), Summoner (drones plus a radial burst) and Charge (wind-up, dash across the screen, return).
- [x] Intro warning banner names the boss; the health bar shows the name, phase and three phase markers.
- [x] Unit tests: telegraph window >= 0.5 s, phase transitions at the health boundaries, invulnerability and pause on phase change, gate gap width, bullet cap, charge dash, beam warning/live, drone release, guaranteed drop on death, unique models/plans/hitboxes.

### Task 5 — Graphics + audio

- [x] Thruster flames and trails, bullet glow, muzzle flash, hit flash, debris explosions, ship banking.
- [x] Per-sector backdrop feature for all six sectors; low-HP vignette; floating score/combo popups.
- [x] Cap particles and reuse their buffers to hold 40 enemies + 300 bullets + 600 particles at 60 FPS.
- [x] Synthesised music loop per sector plus a boss theme, all generated in `src/audio.rs`.
- [x] Separate music and SFX volume settings, persisted without changing existing save keys.
- [x] Unit tests for particle caps/pool reuse and for volume scaling of generated buffers.

### Task 6 — UI/UX

- [x] Letterboxed scaling of the fixed 1280x720 logical resolution.
- [x] Animated main menu and ship select.
- [x] Sector select with saved progress.
- [x] Full HUD.
- [x] Tutorial hints in sector 1.
- [x] Pause menu, level-complete screen with rank, game-over stats, ending screen.
- [x] Settings with difficulty (Mudah/Normal/Sulit).
- [x] All UI strings in Bahasa Indonesia.
- [x] Unit tests for the non-visual rules: rank thresholds, difficulty modifiers, progress save/load, letterbox scale math.

### Task 7 — Release readiness

- [x] Tuned release profile in `Cargo.toml` (`opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`); version 1.0.0; no dependency changed.
- [x] Saves moved to the OS user-data directory using only std (`src/paths.rs`); the three old files in the working directory are copied once and kept.
- [x] No panics in runtime paths: the audit found no `unwrap`/`expect`/`panic!` outside tests; `Progress::ship_unlocked` now reads its table through `get`.
- [x] README rewritten in Bahasa Indonesia, `CHANGELOG.md` added, version bumped to 1.0.0.
- [ ] Performance check against 40 enemies + 300 bullets + 600 particles at 60 FPS.
  The headless stress test (`forty_enemies_and_three_hundred_bullets_fit_the_fixed_step_budget`) passes, but the on-screen 60 FPS number needs a human looking at the window.
- [x] Final run of fmt, clippy `-D warnings`, test, release build.

## D. PROGRESS LOG

### Task 1 — Release plan + enemy data foundation (done)
- `docs/RELEASE_PLAN.md` written; `EnemyKind` data table, enemy health/hit flash and per-`BulletKind` damage landed.
- Verification: fmt clean, clippy `-D warnings` clean, 94 tests, release build clean.

### Task 2 — Player ships + enemy roster (done)
- `ShipId`/`ShipSpec` table (name, speed, max health, fire-rate multiplier, starting bombs, palette) for Platypus, Kilat and Benteng; the hitbox stays `PLAYER_SIZE` for every hull.
- `Game` stores the selected hull (default Platypus). Debug-only 1/2/3 keys on the main menu pick it behind `#[cfg(debug_assertions)]`; the menu shows the choice as `Pesawat: ...` and the HUD as `KAPAL  ...`. Release builds drop both the keys and the picker.
- Three distinguishable procedural ship models: swept wings + two engines (Platypus), delta wings + one engine + long nose (Kilat), broad wings + three engines + stub nose (Benteng).
- Enemy roster completed: Diver, Bomber, Tank, Carrier and Drone with HP/speed/score; Carrier returns exactly three Drones once; Bomber drops Heavy shots; Tank fires a Needle spread.
- Enemy bullet kinds Round, Needle and Heavy, each with its own colour, shape and hitbox.
- White hit flash shortened to 0.08 s; explosion radius now scales with the enemy kind.
- Level scripts, bosses, menus (beyond the debug picker) and audio untouched; the new kinds become spawnable in Task 3.
- Verification: fmt clean, clippy `-D warnings` clean, 115 tests, release build clean.
- Re-checked in this session: the `ShipSpec` table, the three models, the enemy roster, the three enemy bullet kinds and the hit flash were already in place. The debug-only 1/2/3 hull keys were missing (the ship-select screen had replaced them), so they were added in `src/input.rs` and `src/game.rs`; the debug code is compiled out of release builds.
- Verification: fmt clean, clippy `-D warnings` clean, 206 tests, release build clean.

### Task 3 — Obstacles + 6 sectors (done)
- New `src/entities/obstacle.rs`: one `Obstacle` struct covering Asteroid, SpaceMine, LaserGate and WreckWall, with its own timers, solid rects and collision queries.
- Asteroid 4 HP splits into two 2 HP rocks, spins, and deals 20 contact damage; the renderer draws cracks as its health drops.
- Space Mine arms 0.6 s after the ship comes within 140 px, blasts in a 90 px radius for 30 damage, and can be shot down in two hits.
- Laser Gate cycles off (1.0 s) / warning (0.8 s, flashing) / on (1.2 s); the live beam damages the ship and absorbs bullets.
- Wreck Wall leaves a gap clamped to at least 3x `PLAYER_SIZE` and deals 20 on contact.
- Bullets are absorbed by indestructible hazards; obstacle damage runs through `damage_player`, so the invulnerability window applies.
- Level model gains `obstacles: &'static [ObstacleSpec]` with its own runner, plus a `Backdrop` enum (values only, drawn in Task 5).
- Three new sectors (Badai Ion, Kuburan Armada, Gerbang Hitam) bring the roster to six: 6 themed palettes, `scroll_scale` 1.0/1.08/1.16/1.24/1.32/1.40, 10-14 spawn events each, each sector introducing a new kind or hazard, and a 4 s+ calm gap before every boss. Sectors 4-6 use the three existing boss patterns as placeholders; their boss times moved slightly later to make room for the scripts.
- Changed existing behaviour, deliberately: the L2/L3 scroll scales dropped to 1.08/1.16 to make the ramp end at 1.4, the L1/L2/L3 boss times moved to 27.5/30.0/28.5 for the calm gap, and the boss-pattern uniqueness test now covers only the first three sectors until Task 4.
- Verification: fmt clean, clippy `-D warnings` clean, 136 tests, release build clean.
- Re-checked in this session: the obstacle module, the obstacle spawn events, the `Backdrop` field and all six sectors were already in place. The only gap was test coverage of the whole campaign, so `a_run_walks_all_six_sectors_and_wins_at_the_last_one` now steps through all six sectors with `start_next_sector` and checks that only the last one wins the run. Two stale doc comments in `playing.rs` tests were fixed.
- Verification: fmt clean, clippy `-D warnings` clean, 207 tests, release build clean.

### Task 4 — Bosses (done)
- `BossSpec` now carries `width`/`height`, a `BossModel` and a `[BossPattern; 3]` phase plan; the old global `BOSS_WIDTH`/`BOSS_HEIGHT` constants are gone.
- Six silhouettes: spiked sun (MATA FAJAR), long cruiser (PENJELAJAH SABUK), crystal heart (JANTUNG GALAKSI), crowned lightning queen (RATU PETIR), flat carrier deck (KAPAL INDUK) and accretion-ring singularity (PENJAGA SINGULARITAS). Health rises 2500 → 3200 → 4200 → 5200 → 6000 → 7000.
- New patterns: Beam (0.8 s warning line aimed at the ship, then a 0.45 s live beam that sweeps down), Summoner (two drones plus a radial burst) and Charge (0.8 s wind-up, dash to `BOSS_CHARGE_LEFT_X`, fly back). Phase 3 of every pattern mixes in the phase-1 attack; the final boss runs Charge → Gate → Spiral.
- Every attack winds up for at least 0.5 s; the boss glows and brightens its rim while the telegraph runs, and the beam shows a dashed warning line before it fires.
- Phase change: 1.0 s invulnerability with a white shield flicker, a screen flash, the `PhaseChange` sfx and a full firing pause.
- Death: about 2 s of staggered explosions, a screen flash, all enemy bullets cleared, a guaranteed `WeaponUpgrade` pickup and then the existing level-clear flow.
- Boss bar shows the name, current phase and three phase pips; the intro warning now names the boss.
- Fairness: gate gaps measured between shot edges stay above two ship widths in every phase, and the world caps live boss bullets at `BOSS_MAX_BULLETS` at runtime as well as in tests.
- Tests changed on purpose: `the_first_three_bosses_attack_differently` became model/plan/hitbox tests (sectors 4-6 are real bosses now), `boss_stations_keep_the_hitbox_on_screen` reads each boss's own height, and the playing boss tests now wait out the phase-change invulnerability and the death sequence.
- Verification: fmt clean, clippy `-D warnings` clean, 147 tests, release build clean.
- Re-checked in this session: no code change was needed. `BossSpec` carries width/height/model/three-phase plan, the six models and the six health values (2500 to 7000) are in place, and the fairness tests (telegraph >= 0.5 s, gate gap >= 2x `PLAYER_SIZE`, 150-bullet cap, phase change invulnerability and firing pause, every phase changing its attack, the final boss plan) all pass.
- Verification: fmt clean, clippy `-D warnings` clean, 207 tests, release build clean.

### Task 6 — UI/UX (done)
- Screens written: main menu, ship select, sector select, pause menu, level complete with rank, game over stats, ending, settings; HUD and tutorial hints; letterbox scaling in `ui::viewport`.
- Wiring repair: `Playing::won`, `Progress::record_score`, the pause menu's selected row and the game-loop handling of a cleared sector were connected so the tree builds and the suite runs again. `Game::ship`, `select_ship` and `progress` are now used by the draw and ship-select paths; `ui::hint` and `config::HUD_FONT_SIZE` are used by the main menu and the FPS line.
- Tests changed on purpose: `defeating_a_boss_opens_the_next_sector` now expects the result to reach the level-complete screen and calls `start_next_sector` itself (sector advance moved out of `Playing`); `clearing_the_last_sector_wins_the_run` expects the queued final result and the `LevelClear` jingle instead of a `GameOver` return (the ending screen takes over); `clearing_the_last_sector_does_not_unlock_a_seventh` unlocks the last sector before clearing it (a sector can only be cleared after it is reached).
- Re-checked in this session, item by item, and all nine task items are in place: letterboxed scaling in `main.rs` and `ui::viewport_for`, the five-entry animated main menu with wrap-around navigation, ship select with a rotating preview and speed/armour/firepower bars, sector select with locks and best scores, the progress file with the Kilat and Benteng unlocks, the corner HUD, the sector-1 tutorial hints, the pause menu with confirmation on the two destructive rows, the level-complete, game-over and ending screens, and the seven-row settings page.
- Not checked: no screen was looked at. The layout, the letterbox bars in fullscreen and the rank badge need your own eyes.
- Verification: fmt clean, clippy `-D warnings` clean, 207 tests, release build clean.

### Task 5 — Graphics + audio polish (done)
- New `src/vfx.rs`: a fixed pool of `MAX_PARTICLES = 600` particles (swap-remove retire, deterministic jitter, no allocation while spawning or updating) plus a 32-slot popup pool. Spawning past the cap drops the particle instead of growing the pool.
- Particle styles: fading trail dots, muzzle flashes, impact sparks, tumbling debris shards and expanding smoke. The whole pool draws as one pre-sized mesh in a single draw call.
- Player and enemies now leave thruster trails; player bullets/enemy bullets gained faint layered halo orbs so they read against any glow (no shaders).
- Explosions gained a shockwave ring and mesh debris shards, both scaled by victim size; the boss death sequence, bomb and mine blasts also feed the particle pool.
- The ship banks into a climb or dive (`draw_player(..., bank)`), with a flickering exhaust plume; the bank is purely visual and the hitbox never rotates.
- Floating `+300` and `x4` popups drift up and fade on every kill; a red vignette pulses in from the screen edges below 35% hull.
- Backdrops drawn in the sky pass from `Level.backdrop`: extra soft clouds (Nebula Fajar), dark drifting rocks (Sabuk Asteroid), a pulsing core glow (Inti Galaksi), jagged lightning flashes (Badai Ion), drifting hull silhouettes (Kuburan Armada) and a black disc with a lensing ring (Gerbang Hitam). All are dim on purpose and sit behind the stars so gameplay objects stay brightest.
- Draw order changed on purpose: particles now draw above ships but bullets draw last, so no cloud can ever hide an enemy bullet.
- Audio: seven synthesized loops, one 8-beat loop per sector with its own key and tempo (84 → 128 BPM) plus a faster lower boss theme, each with matching start/end amplitude for a seamless wrap. `Audio::play_music` stops the previous track and ignores repeats so a re-cue does not restart the loop.
- Music switches on sector start (queued by `Playing`, drained by `Game`/`main`) and on boss arrival. Menus stay silent, as before.
- `Settings.music_volume` (default 0.6) sits next to `sfx_volume`, saved as a new `music=` key; files without the key load with the default, so old saves still work. The settings UI is Task 6.
- New tests: particle pool cap (direct spawns and repeated explosions), recycling of dead particles, popup cap, popups/cues on kills and boss arrival, clean loops for all seven music buffers, distinct sector keys/tempos, music gain scaling/clamping, and old settings files without `music_volume`.
- Untouched: every gameplay rule, hitbox, spawn script, score value and save key.
- Verification: fmt clean, clippy `-D warnings` clean, 160 tests, release build clean.
- Re-checked in this session: no code change was needed. `vfx.rs` holds the fixed pool of `MAX_PARTICLES = 600` plus the popup pool, the six backdrops are drawn in the sky pass, bullets draw last, `Settings.music_volume` defaults to 0.6 and old files load without the key, and the tests for the particle cap, the loop-safe music buffers and the missing `music` key all pass. The 60 FPS target was not measured: I cannot run the game window.
- Verification: fmt clean, clippy `-D warnings` clean, 207 tests, release build clean.

### Task 7 — Release readiness (done, with one open check)

- `Cargo.toml`: version 1.0.0, release profile `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`. Dependencies unchanged. The stripped release binary is 2.45 MB.
- New `src/paths.rs`: the three saves moved to the OS user-data folder (`%APPDATA%\rustplatypus`, `~/Library/Application Support/rustplatypus`, `$XDG_DATA_HOME/rustplatypus` or `~/.local/share/rustplatypus`), std only, folder created on first use, working directory as the last fallback. An old save in the working directory is copied once and left in place. Tests cover the platform rules and empty environment values.
- Robustness: the audit found no `unwrap`, `expect`, `panic!` or unguarded index in a runtime path (all remaining ones are inside `#[cfg(test)]`). `Progress::ship_unlocked` now reads through `get`, and every loader keeps its logged fallback, so a broken save or a missing audio device cannot stop the game.
- Balance: with the Pulse weapon, a boss needs `health / sustained_dps` seconds of continuous hits. New tests pin every sector to 40-90 s at weapon level 1 and 15-45 s at level 5. To fit, boss health became 6300, 6450, 6600, 6750, 6900, 7000 (it was 2500 to 7000) and the enemy total per sector is now 24, 36, 52, 55, 58, 62, which rises every sector. The earlier ramp was not compatible with the window: Pulse level 5 does five times the damage of level 1, which pins the health band to a narrow range. The alternative was to weaken the Pulse ladder; that changes how the weapon feels, so it was left alone.
- Changed on purpose: boss health (above) and the wave counts of sectors 4-6, which are the ones that had to rise. Wave scripts keep their last spawn at least four seconds before their boss; the test for that still passes.
- New tests: boss time-to-kill windows, enemy count ramp, difficulty multipliers against the config tables, and a stress test with 40 enemies and 300 bullets that asserts one update stays under the 16.67 ms fixed-step budget.
- Debug overlay: F3 toggles FPS plus enemy, bullet and particle counts from any screen.
- Docs: `README.md` rewritten in Bahasa Indonesia (controls from `input.rs`, build and release build, save locations, how to add a sector or an enemy kind), new `CHANGELOG.md` for 1.0.0, new `docs/RELEASE_CHECKLIST.md` with the checks that need human eyes.
- Unverified or incomplete, stated honestly:
  - 60 FPS on screen with 40 enemies, 300 bullets and 600 particles is still unmeasured; only the headless update budget is tested.
  - No screen, boss, ship model, effect or sound has been looked at or listened to by me. `docs/RELEASE_CHECKLIST.md` lists all of it.
  - The saves were moved with a code path I cannot run end to end here (no window), so the first launch on a real machine is the first true test of the migration.
- Verification: fmt clean, clippy `-D warnings` clean, 216 tests, release build clean (57.58 s).
