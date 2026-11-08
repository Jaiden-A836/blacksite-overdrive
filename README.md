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
| LMB | Fire |
| RMB | Aim |
| R | Reload |
| F / V | Melee |
| 1–7 / Wheel | Weapons |
| Esc | Pause |
| M | Return to menu (from pause / game over) |

Menu: **W/S** (or arrows) to move, **Enter/Space** to confirm, **A/D** to adjust settings.

## Features

- Procedural floors with themed rooms, exits, ambushes, and arena clears
- Enemy roster including rushers, marksmen, heavies, bombers, and elites
- Weapon arsenal with hitscan, shotguns, rockets, and melee
- Combo scoring, headshots, executions, and level-up upgrades
- Procedural SFX/music and a terminal-style HUD

## Bot / test mode

Optional env vars for automated runs:

```bash
BLACKSITE_BOT=1 cargo run
BLACKSITE_BOT=1 BLACKSITE_GOD=1 cargo run
BLACKSITE_BOT=1 BLACKSITE_SECS=60 cargo run
```

- `BLACKSITE_BOT` — enable bot input
- `BLACKSITE_GOD` — god mode while botting
- `BLACKSITE_SECS` — optional run time limit (seconds)

## License

MIT. See [LICENSE](LICENSE).
