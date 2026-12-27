# Rustplatypus

A side-scrolling shoot 'em up written in Rust with [macroquad](https://macroquad.rs/),
in the spirit of *Platypus*. The simulation is 2D, but gameplay is presented as
a low-poly 3D scene with a perspective camera: faceted ships, orbiting rings,
glowing plasma, exploding bosses and a real starfield depth. You fly one ship,
shoot wave after wave of enemies, grab power-ups and fight a boss at the end of
each level.

The project has finished **milestones M1 and M2** and most of the M3/M4
content: a fixed-timestep state machine, a 3D gameplay presentation, wave
scripts, three themed sectors with a named boss each, three weapon modes,
bombs, pickups, menus/settings, synthesized sound effects and persistent
scores. Level files, per-level music, gamepad support and key rebinding remain —
see `PRD.md` for the full plan.

## Current state

- 1280×720 window titled "Rustplatypus".
- Fixed-timestep loop at 60 Hz (accumulator, clamped to avoid the spiral of death).
- States: `Boot` → `MainMenu` ⇄ `Settings` → `Playing` ⇄ `Paused` → `GameOver`.
- 3D gameplay presentation: perspective camera, faceted player/enemy/boss
  models, 3D starfield parallax, explosion bursts, camera shake and hit flashes.
- Player ship: 8-direction movement, held fire button shoots to the right.
- Three primary weapons (`Q`/`E` cycles them): **Pulsa** spread bolts that grow
  with weapon level, **Laser** piercing high-damage beams, and **Misil** homing
  projectiles. The HUD shows the equipped mode and weapon level.
- Three bombs (`B`/`K`): clears every enemy bullet, destroys all regular enemies,
  deals heavy boss damage, and triggers a screen flash/shake. Bomb pickups add
  more.
- Health (100), three lives, damage on enemy contact, 1.2 s of invulnerability
  after a hit or respawn (the ship blinks while shielded).
- Losing all health costs a life and respawns the ship; the last life ends the
  run on the game-over screen.
- Three levels, each with its own space theme, wave script and boss: **Nebula
  Fajar** (violet dawn clouds), **Sabuk Asteroid** (rust-coloured dust) and
  **Inti Galaksi** (cold cyan light). Clearing a boss flies straight into the
  next sector, keeping the ship and the score; clearing the last one wins the
  run.
- Scrolling three-layer parallax starfield plus drifting nebula clouds, tinted
  and scrolled per level.
- Data-driven wave scripts with four enemy behaviours: straight, sine, chase and
  stop-and-shoot. Enemies die to a bullet hit or by ramming the ship.
- Enemy fire: stop-and-shoot enemies hold mid-screen and fire bullets aimed at
  the ship, which deal 10 damage on contact.
- Item drops: every third bullet kill drops a pickup that drifts in with the
  scroll — a green health orb restores 25 health, a blue crystal raises the
  weapon level (up to 5), and an orange bomb orb adds one bomb. Ignored pickups
  vanish after 10 s.
- Bosses: after each wave script, a named boss flies in with a warning banner,
  its own health bar and three phases. Every level picks a different attack —
  aimed fans, a spinning spiral, or a bullet wall with a gap — and a different
  station: a centre brawler, a low sweeper or a high sniper. Phase changes are
  announced on screen and with a distinct sound.
- Sound effects: shooting, explosions, boss volleys, pickups, taking damage,
  losing a life and the game-over sting, synthesised at start-up so no audio
  files are needed yet.
- Score: 100 points per enemy destroyed by a bullet, multiplied by the current
  kill streak and shown in the HUD and on the game-over screen.
- Combo multiplier: each kill within 3 s of the last raises the multiplier
  (up to ×8); taking damage or timing out resets it.
- Main menu with keyboard navigation: **Mulai**, **Skor Tertinggi**,
  **Pengaturan** and **Keluar**.
- Settings screen: sound-effect volume, screen shake on/off, and fullscreen.
  Changes apply immediately and persist in `settings.txt`.
- Pause overlay (`Esc`/`P`): resumes or returns to the main menu.
- Game-over screen: retry the run or return to the menu, with the score summary
  and high score.
- High score: persisted to `highscore.txt` in the working directory and shown on
  the main menu's high-score page and the game-over screen.
- Keyboard and mouse input mapped to game actions through an `Action` enum,
  with the cursor scaled to the fixed logical resolution.
- Game logic is kept free of rendering calls so the framework can be swapped.
- Visual style: low-poly 3D geometry generated in code — no external models or
  textures yet.

Not implemented yet: level files, per-level score summaries, music, level select,
gamepad support and key rebinding. The save file is still a placeholder until
the proper save system (M5) lands.

## Waves and enemies

Waves are data, not code. `src/level/mod.rs` holds the level table: each
`Level` has a name, a `SpaceTheme`, a wave script (a list of `Wave` rows with
`time`, `count`, `interval`, `y` and `pattern`) and a `BossSpec`. `WaveRunner`
consumes the active script on the fixed step and hands spawn requests to the
`Playing` state, which puts each enemy just off the right edge. Spawn times are
computed as `time + n * interval` (not accumulated), so a long run cannot drift.

| Level | Sector | Backdrop | Enemies | Boss |
| --- | --- | --- | --- | --- |
| 1 | Nebula Fajar | violet and indigo nebulae on navy | 6 waves, gentle spacing | 2500 HP at 26 s |
| 2 | Sabuk Asteroid | amber stars on rust-black dust | 7 waves with chasers | 3200 HP at 29 s |
| 3 | Inti Galaksi | cyan and blue light, fastest scroll | 8 dense waves | 4200 HP at 28 s |

Each level loops its script once everything has spawned, which is harmless
because the boss ends the sector. Defeating a boss loads the next level's theme
and script in place — leftover enemies, bullets and pickups are cleared, the
ship and score carry over, and the level banner names the new sector for three
seconds. Beating the last boss shows `SEMUA LEVEL SELESAI` on the end screen.

The table is plain data, so adding a fourth sector is one more `Level` entry; a
data test keeps each boss scheduled after its own script finishes, and another
keeps backdrops distinct and later levels harder.

Movement patterns:

| Pattern | Behaviour |
| --- | --- |
| `Straight` | flies straight left |
| `Sine { amplitude, frequency }` | weaves around its spawn line |
| `Chase` | steers towards the player's height |
| `StopAndShoot { fire_interval }` | halts at `ENEMY_STOP_X` and fires aimed bullets |

## Boss

Each level's `BossSpec` schedules its boss (`time`, `health`, `attack`) after
the last wave, and a data test keeps that time later than the end of the script.
Every boss flies in to `BOSS_HOLD_X`, takes up the station its level picked,
and then repeats its own attack, which gets busier as its health drops through
the three phases:

| Level | Station | Attack | Phases 1 → 3 |
| --- | --- | --- | --- |
| Nebula Fajar | centre, `hold_y` 360, sweep ±70 | `AimedFans` | aimed shot → 3-shot fan → 5-shot fan, every 1.5 / 1.1 / 0.85 s |
| Sabuk Asteroid | low sweeper, `hold_y` 490, sweep ±160 | `Spiral` | rotating ring of 2 → 2 → 3 arms every 0.6 / 0.5 / 0.4 s |
| Inti Galaksi | high sniper, `hold_y` 150, sweep ±26 | `Gate` | wall of shots across the screen with a gap at the ship's height, gap 180 → 150 → 110 px, every 1.4 / 1.1 / 0.9 s |

The station (`BossStation { hold_y, sweep }`) is level data, so the fight also
changes where the ship has to be: the centre boss is met head on, the low
sweeper forces the ship down and must be tracked as it rises, and the high
sniper sits near the ceiling, leaving the lower screen free for dodging its
walls. Stations are checked to keep the boss hitbox on screen.

Aimed and spiral bullets are aimed or radial at `ENEMY_BULLET_SPEED`; gate
bullets fly straight left a little slower (240 px/s) so the gap stays readable.
The marker in the middle of the boss shows its pattern (filled circle, ring,
vertical bar). Player bullets deal 10 damage; the bar at the top of the screen
shows the remaining health.

## Items

Pickups drop from enemies destroyed by bullets. The drop cadence is currently
deterministic — one pickup per `PICKUP_DROP_EVERY` kills, alternating health and
weapon upgrade — because the project has no random-number dependency yet. When a
random source lands, only `Playing::drop_pickup` needs to change.

| Pickup | 3D model | Effect |
| --- | --- | --- |
| Health | green orb with a cross | +25 health, never above the maximum |
| Weapon upgrade | blue rotating crystal | weapon level +1, up to 5 |
| Bomb | orange orb with a ring | +1 bomb |

Weapon level 1 fires one Pulse bullet; each level adds a bullet, spread evenly
around the ship's centre line (`WEAPON_SPREAD_STEP`). Laser always fires one
piercing beam whose damage grows with the level, while Missile adds a projectile
every two levels.

Designing a new wave is an edit to a level's script in `src/level/mod.rs`.
Loading scripts from RON files (FR-20) needs a serialisation dependency and is
still open work.

## Build and run

Requires a Rust toolchain with support for edition 2024 (Rust 1.85 or newer).

```sh
cargo build          # debug build
cargo run            # build and launch the game
cargo run --release  # optimised build
```

On Linux the build needs the X11/GL development headers and ALSA development
headers (macroquad's audio backend), for example on Debian/Ubuntu:

```sh
sudo apt-get install pkg-config libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev libudev-dev
```

Logging goes through `env_logger`; set `RUST_LOG` to see state transitions:

```sh
RUST_LOG=info cargo run
```

### Checks

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

The same three commands run in CI on every push and pull request
(`.github/workflows/ci.yml`).

## Controls

| Action        | Key                        |
| ------------- | -------------------------- |
| Move          | Mouse / `W` `A` `S` `D` / arrow keys |
| Shoot         | Hold left click / `Space` / `J` |
| Switch weapon | Mouse wheel / `Q` / `E` |
| Bomb          | Right click / `B` / `K` |
| Pause / resume | `Esc` / `P` |
| Menu navigate | Mouse hover / `W` `S` / arrow keys |
| Menu confirm  | Left click / `Enter` |
| Settings edit | Left click / `A` `D` / arrow left-right |

The ship follows the cursor after the first mouse movement; pressing a
movement key hands control back to the keyboard.

Gamepad support and key rebinding are planned for later milestones.

## Sound

macroquad is built with its `audio` feature enabled. The eleven effects are
generated in code (`src/audio.rs`) as short 16-bit mono WAV buffers:

| Cue | Sound |
| --- | --- |
| Shooting | rising square sweep |
| Explosions | noise burst with a cubic decay |
| Boss volleys | low falling sweep |
| Pickups | two-note rising chime |
| Taking damage | short dull thud |
| Losing a life | long falling sweep |
| Game over | three descending notes |
| Bomb | deep noise burst and low thump |
| Boss warning | two low warning tones |
| Phase change | rising urgency sweep |
| Sector clear | ascending fanfare |

An eight-second ambient pad is generated in code and looped quietly under the
game. Sound effects and music are scaled by the volume option in the settings
screen, which is saved to `settings.txt`.

This keeps the repository asset-free until real audio lands in M4. If a sound
cannot be loaded (no audio device, for example) the game logs a warning and
keeps running silently.

Game logic never calls the audio API: `Playing` queues `Sfx` values and `main`
drains and plays them once per frame, which keeps the logic layer testable and
framework-independent.

## Asset attribution

No third-party assets are bundled yet. The placeholder sound effects are
generated procedurally at runtime, so they are original works with no external
source or licence to credit. Every asset added from now on must be listed here
with its source and licence (CC0 / CC-BY preferred).
