# BLACKSITE: OVERDRIVE

Endless procedural retro arcade FPS built with [Bevy](https://bevyengine.org/) 0.16. Clear procedurally generated sectors, chain kills for combo multipliers, pick mid-run upgrades, and push deeper floors as the pressure ramps.

## Requirements

- Rust toolchain (edition 2021)
- A GPU/driver setup that can run Bevy / WGPU

## Run

```bash
cargo run --release
```

For faster iteration during development:

```bash
cargo run
```

## Controls

| Input | Action |
| --- | --- |
| WASD | Move |
| Mouse | Look |
| Space | Jump |
| Shift | Sprint |
| Ctrl / C | Slide |
| Q / E | Dash |
| LMB | Fire / use shop terminal / buy aimed stock |
| RMB | Aim |
| R | Hold to rev chainsaw (3 charges; oneshots fodder, chunk damage on bosses) |
| F / V | Stun punch / glory kill on flashing foes (F also buys shop stock) |
| G | Throw grenade (5 cycles nade type) |
| 1–4 / Wheel | Weapon families |
| Tab | Hold for free cursor peek |
| `` ` `` | Toggle debug console (mouse menu) |
| Esc | Pause / close shop terminal / close debug |
| M | Return to menu (from pause / game over) |

Menu: **W/S** (or arrows) to move, **Enter/Space** to confirm, **A/D** to adjust settings.

## Features

- Compact procedural floors with themed rooms, exits, ambushes, and arena clears
- Floor-1 empty airlock spawn sealed by smashable blast doors
- Fog-of-war tactical minimap (compass arrow kept for bearings)
- Enemy roster as Doom-style billboard sprites (rushers, marksmen, heavies, bombers, elites)
- Doom-style ammo (no reload), billboard gun/fist/saw viewmodels, charge chainsaw, stun/glory-kill finishers
- Billboarded world pickups (medkits, armor, ammo, guns, nades) instead of blank cubes
- Ultrakill-style Black Market: CRT terminal opens a catalog; pedestals show buyable stock
- Combo scoring, headshots, executions, and level-up upgrades
- Procedural SFX/music, icon-first retro HUD, and PS2/CRT post stack
- In-run debug console (` key) with mouse cheats (god, heal, warp, skip floor, etc.)

## Docs

- [Gameplay systems](docs/gameplay.md) — shop terminal, pickups, billboards, debug console

## Bot / test mode

Optional env vars for automated runs:

```bash
BLACKSITE_BOT=1 cargo run
BLACKSITE_BOT=1 BLACKSITE_GOD=1 cargo run
BLACKSITE_BOT=1 BLACKSITE_SECS=60 cargo run
BLACKSITE_SHOP=1 BLACKSITE_SECS=10 cargo run   # force floor-1 shop smoke
BLACKSITE_DEBUG=1 BLACKSITE_SECS=8 cargo run   # open debug console smoke
```

- `BLACKSITE_BOT` — enable bot input
- `BLACKSITE_GOD` — god mode while botting
- `BLACKSITE_SECS` — optional run time limit (seconds)
- `BLACKSITE_SHOTS=<dir>` — save periodic screenshots
- `BLACKSITE_SHOP=1` — force the first floor to be a Black Market
- `BLACKSITE_DEBUG=1` — auto-open the debug console for smoke shots

## License

MIT. See [LICENSE](LICENSE).
