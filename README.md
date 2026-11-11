# BLACKSITE: OVERDRIVE

An endless, procedurally generated retro arcade FPS written in Rust with [Bevy](https://bevyengine.org/) 0.16.

Fight through randomly built facility sectors, chain kills into combo multipliers, pick upgrades as you level, spend coins at the Black Market, and see how deep you can push before the pressure wins. Everything on screen and everything you hear — levels, textures, sprites, sound effects and music — is generated in code. The repository ships no asset files.

## Features

- **Procedural floors** — compact room-and-corridor layouts across six facility themes, with arenas, sealed storage and elite rooms, weapon caches, and secret alcoves behind smashable doors.
- **Fast movement** — sprint, slide, dash, double jump, wall-run, wall-jump, mantle, and an aerial ground slam.
- **15 weapons in five families** — keys `1`–`5`, three guns each; every gun has its own secondary fire (burst, charged piercer, explosive tip, grenade launcher, overdrive, heat blast, cluster rockets, scope). Ammo is a single pool per weapon with no reloading.
- **Close combat** — stun punch, charged fist blast, projectile parry, glory kills on staggered enemies, and a charge-limited chainsaw.
- **21 enemy types** — rushers, marksmen, bombers, shield bearers, flyers, wall-crawlers, turrets and bosses, each with distinct behavior, plus elite variants.
- **Run progression** — XP levels with a pick-one-of-three upgrade draft (20 upgrades), combo scoring, style bonuses, three extra lives before true death, and a saved high score.
- **Black Market floors** — safe shop sectors with a CRT terminal catalog (aim + LMB to open, click rows to buy, deals and paid stock rerolls).
- **Retro presentation** — Doom-style billboard sprites, an icon-first HUD with a fog-of-war minimap, and a PS2/CRT post-processing stack.

## Requirements

- A recent stable [Rust toolchain](https://rustup.rs/) (edition 2021)
- A GPU and driver supported by Bevy / wgpu
- On Linux, the [system packages Bevy needs](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md)

## Quick start

```bash
git clone https://github.com/Jaiden-A836/blacksite-overdrive.git
cd blacksite-overdrive
cargo run --release
```

The first build compiles Bevy and takes several minutes. For faster rebuilds while developing, use the dev profile, which is already configured to optimize dependencies:

```bash
cargo run
```

## Controls

| Input | Action |
| --- | --- |
| `W` `A` `S` `D` | Move |
| Mouse | Look |
| `Space` | Jump, double jump, wall-jump; hold near a ledge to mantle |
| `Shift` | Sprint |
| `Ctrl` / `C` | Slide on the ground; ground slam in the air |
| `Q` / `E` | Dash |
| Left mouse | Fire; open the shop terminal; buy from catalog rows when it is open |
| Right mouse | Secondary fire (scope on the sniper) |
| `1`–`5` | Select a weapon family; press again to cycle its variants |
| Mouse wheel | Cycle weapons |
| `R` (hold) | Rev the chainsaw |
| `F` / `V` | Tap: stun punch, parry, or glory kill a flashing enemy. Hold and release: fist blast |
| `G` | Tap to cycle grenade type; hold and release to throw |
| `Tab` (hold) | Free the mouse cursor |
| `Esc` | Pause; close the shop terminal, full map, or debug console |
| `M` | Full-screen sector map (pauses); from pause/game-over, return to menu |
| `` ` `` | Toggle the debug console |

Menus are mouse-driven. On the level-up screen, `1`–`3` select a card and `Enter` confirms.

## Documentation

- [Gameplay guide](docs/gameplay.md) — combat, movement, weapons, enemies, progression, and the shop
- [Architecture](docs/architecture.md) — module layout, system ordering, and conventions for contributors

## Development

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

### Automated runs

Environment variables drive scripted runs for smoke testing. Each run exits on its own when its time limit passes.

| Variable | Effect |
| --- | --- |
| `BLACKSITE_BOT=1` | A built-in bot starts a run and plays it |
| `BLACKSITE_GOD=1` | The bot takes no damage |
| `BLACKSITE_SHOP=1` | Makes the first floor a Black Market and frames the terminal |
| `BLACKSITE_DOOR=1` | Starts a run and frames a smashable door |
| `BLACKSITE_DEBUG=1` | Starts a run and opens the debug console |
| `BLACKSITE_SECS=<seconds>` | Time limit for the run (default 60 for the bot, 8–10 otherwise) |
| `BLACKSITE_SHOTS=<dir>` | Saves periodic screenshots into an existing directory |

```bash
BLACKSITE_BOT=1 BLACKSITE_GOD=1 BLACKSITE_SECS=60 cargo run
BLACKSITE_SHOP=1 BLACKSITE_SECS=10 cargo run
```

### Saved data

The best score is written to `highscore.txt` in the directory the game is launched from.

## License

MIT. See [LICENSE](LICENSE).
