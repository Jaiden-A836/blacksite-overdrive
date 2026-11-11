# Architecture

A map of the codebase for anyone changing it. The game is a single binary crate built on Bevy's ECS: each module owns one area of the game and exposes it as a plugin registered in `src/main.rs`.

## Module layout

```text
src/
├── main.rs            App setup: window, camera, system-set ordering, plugin list
├── core.rs            Shared vocabulary: states, system sets, events, Player, Vitals, RunStats
├── assets.rs          Shared meshes and flat materials
├── sprite.rs          Pixel canvas, cutout material and yaw-locked billboards
├── spatial.rs         Uniform grid for neighbor queries
│
├── level.rs           Tile grid, collision, raycasts and flow fields
│   └── level/         generate, decorate, mesh, texture, theme, tests
├── director.rs        Floor state, exit unlock and arena waves
│   └── director/      build (floor construction), encounters, lifecycle, lighting
│
├── player.rs          Input, movement, damage intake and the camera rig
├── weapons.rs         Weapon plugin and system order
│   └── weapons/       defs, arsenal, fire, hitscan, punch, melee, chainsaw, grenades, viewmodel
├── projectile.rs      Pooled rockets and bolts
│   └── projectile/    sprites, explosion
├── enemy.rs           Enemy component and plugin
│   └── enemy/         spec, spawn, boss (procedural kits), ai, combat, model, sprite
│
├── doors.rs           Smashable doors
├── props.rs           Crates and explosive barrels
├── pickups.rs         World pickups
├── shop.rs            Black Market stock resource, CRT terminal and purchases
├── progression.rs     XP, upgrades, combo, score and coins
│
├── fx.rs              Effects plugin
│   └── fx/            emit (the Fx handle), pool, screen
├── audio.rs           Sound bank and playback
│   └── audio/         synth (sample generation)
├── item_sprites.rs    Item icon and viewmodel sprite registry
│   └── item_sprites/  icons, viewmodels
├── render.rs          Retro surface material
│   └── render/        post (PS2/CRT post stack) and WGSL shaders
│
├── ui.rs              UI plugin, cursor control and high score
│   └── ui/            style, menu, hud (+ layout), minimap, overlays, shop_ui, debug, smoke
└── bot.rs             Test bot, enabled by BLACKSITE_BOT
```

Modules use the `name.rs` plus `name/` layout; there are no `mod.rs` files.

## States

Two state machines in `core.rs` gate everything:

- `AppState` — `Menu`, `Run`, `Restart`. `Restart` immediately re-enters `Run` so a new run goes through the normal enter and exit hooks.
- `Phase` — a sub-state of `Run`: `Playing`, `LevelUp`, `Paused`, `Map`, `Transition`, `Dead`.

Gameplay only advances in `Phase::Playing` with a `Level` resource present. That condition is the `playing` run condition, applied to the whole simulation.

## Frame order

`main.rs` chains the `Update` system sets so every frame runs in a fixed order:

| Set | Purpose |
| --- | --- |
| `Boot::Generate` | Build a new floor when `GenRequest` is set |
| `Boot::Recycle` | Park and refill the effect and projectile pools |
| `Sim::Input` | Read devices (or the bot) into `PlayerInput` |
| `Sim::Move` | Player and prop movement |
| `Sim::Combat` | Weapons, projectiles and enemy AI |
| `Sim::Resolve` | Apply hits and explosions, kills, pickups, shop, floor logic |
| `Sim::Fx` | Particles, decals, lights, camera feedback decay |
| `Sim::Camera` | Camera rig and first-person viewmodel |

Because damage is resolved one set after it is dealt, combat systems never mutate their targets directly.

## Communication

Modules talk through events declared in `core.rs` rather than calling into each other:

| Event | Written by | Read by |
| --- | --- | --- |
| `Hit` | Weapons, projectiles, explosions, player movement | Enemies, props, doors — each handles the targets it owns |
| `PlayerHit` | Enemy AI, projectiles, explosions | `player` |
| `Explode` | Rockets, grenades, barrels, bombers | `projectile::explosion` (damage) and `fx` (visuals) |
| `Kill` | `enemy::combat` | `progression` |
| `PlaySfx` | Everything | `audio` |
| `Noise` | Gunfire, explosions | Enemy AI, to wake sleeping enemies |

Shared run state lives in resources: `Vitals` (including extra lives), `RunStats`, `CameraFx`, `Arsenal`, `Upgrades`, `FloorState` and `Level`. Hitting 0 HP calls `Vitals::spend_life`; only a failed spend enters `Phase::Dead`.

## System parameters

A few custom `SystemParam` types bundle the resources that always travel together. Prefer them over threading the parts through function arguments.

| Parameter | Module | Provides |
| --- | --- | --- |
| `Fx` | `fx` | Every world-space effect: `burst`, `tracer`, `gore_burst`, `kill_burst`, decals, flashes |
| `Projectiles` | `projectile` | Pooled spawning of enemy bolts, rockets, grenades and the BFG orb |
| `EnemySpawner` | `enemy` | Enemy construction scaled to the current difficulty (bosses also get a rolled `BossKit`) |
| `Checkout` | `shop` | A purchase or stock reroll from the CRT catalog UI |

Each of these holds mutable access to its own resources. A system must not also request those resources directly (for example `Fx` together with `ResMut<FxPool>`); Bevy rejects the conflict at startup.

## Conventions

- **Entity lifetimes** — tag floor contents with `LevelEntity` and run-long entities with `RunEntity`. They are despawned when the floor or run ends, so nothing needs manual cleanup.
- **Pooling** — particles, tracers, decals and projectiles are fixed pools of hidden entities that are reused. Emit through `Fx` and `Projectiles`; do not spawn these directly.
- **Procedural art** — sprites are painted onto a `sprite::Canvas` and wrapped with `sprite::cutout_material`. A root entity with `sprite::Billboard` stays upright and turns to face the camera.
- **Static data** — weapons (`weapons/defs.rs`), the single grenade plus upgrade-driven mods (`weapons/grenades.rs` + `Upgrades`), enemy archetypes (`enemy/spec.rs`), boss kit mutators (`enemy/boss.rs`) and themes (`level/theme.rs`) are plain tables. Balance changes belong there. Family ammo lives on `Arsenal.family_ammo`.
- **Collision** — the world is a tile grid. Use the `Level` queries (`solid_at`, `slide_move`, `ray`, `los`, `flow_step`); there is no physics engine.

## Adding content

- **Weapon** — add a `WeaponKind` variant, its `WeaponDef` row and `ALL` entry in `weapons/defs.rs`, list it in a `WeaponFamily` (five families, three guns each), and grow `Arsenal.slots` if needed. Give it a sprite in `item_sprites/viewmodels.rs`. The compiler flags every `match` that needs a new arm.
- **Enemy** — add an `EnemyKind` variant and `ALL` entry in `core.rs`, then fill in `enemy/spec.rs`, `enemy/sprite.rs`, `enemy/model.rs`, a behavior arm in `enemy/ai.rs`, and its cost and rewards in `director/encounters.rs` and `progression.rs`.
- **Boss kit** — Warden/Goliath spawn rolls a `BossKit` in `enemy/boss.rs` from difficulty; AI reads kit fields instead of hardcoding every pattern. Prefer new mutators there over new boss kinds.
- **Upgrade** — add an `UpgradeId` variant with its name, description and effect in `progression.rs`.

## Testing

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

Unit tests cover level generation invariants (connectivity, door placement, raycasts), audio synthesis, the grenade loadout, boss kit scaling, and cursor rules. Rendering and gameplay are checked with the bot and smoke runs described in the [README](../README.md#automated-runs).
