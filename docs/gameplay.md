# Gameplay guide

How a run of BLACKSITE: OVERDRIVE works. For the code behind these systems, see the [architecture notes](architecture.md).

## The run

A run is an endless sequence of procedurally generated sectors. Each sector is a compact 44×44-cell facility of rooms joined by short corridors.

- **Objective** — kill 55% of the sector's enemies to unlock the exit portal (it turns green), then walk into it. Arena reinforcements count toward the total.
- **Sector clear** — moving on awards a score and a modest coin bounty (`12 + sector×2`), restores 40% health, 20 armor, 40% ammo and some grenades.
- **Difficulty** — rises with sector depth, your level, time survived and kills. Higher difficulty unlocks tougher enemy types, bigger squads, more health and damage, elite variants, and harder procedural boss kits.
- **Lives** — you start with 3 extra lives (cap 3). Hitting 0 HP spends one life, restores 60% health, some armor and brief invulnerability. True death only happens at 0 lives and shows the results screen. Extra lives almost never drop in normal combat, show up uncommonly in secrets (~14%), and bosses drop 0–2 (higher-tier kits lean toward more). The shop can sell one for a very high price. The best score is saved.

### Room types

| Room | Contents |
| --- | --- |
| Start | Safe spawn. On sector 1 it is an empty airlock sealed by smashable doors |
| Combat | A standard squad |
| Arena | Ambushes you on entry, then sends a reinforcement wave once the room is cleared |
| Storage | Many crates and a small squad, behind a door |
| Elite | A squad led by elite enemies, behind a door |
| Cache | A new weapon with ammo, health and a grenade, behind a door |
| Secret | Hidden alcove behind a door: armor, ammo, health and a bonus item |
| Exit | Holds the exit portal |

Doors are smashed with any damage: bullets, explosives, punches or the fist blast. Crates break into occasional pickups; red barrels explode.

## Movement

| Move | How | Notes |
| --- | --- | --- |
| Sprint | `Shift` while moving forward | 30% faster |
| Slide | `Ctrl` / `C` while running | Damages enemies you hit; jump out of a slide for a speed boost |
| Dash | `Q` / `E` | Brief invulnerability; damages enemies you pass through |
| Double jump | `Space` in the air | One air jump, refreshed on landing or wall-running |
| Wall-run | Jump along a wall while moving forward | Jump again to wall-jump away |
| Mantle | Hold `Space` against low cover | Climbs onto cover and platforms |
| Ground slam | `Ctrl` / `C` in the air | Shockwave on landing; finishes weakened enemies |

Sliding or slamming into an enemy below roughly 40% health kills it outright as a finisher; a dash deals double damage to weakened enemies instead.

## Combat

### Weapons

Weapons are grouped into five families selected with `1`–`5` (three guns each); pressing a family key again cycles the variants you own. **Variants in a family share one ammo pool.** Right mouse triggers the secondary fire, which costs extra ammo and has a cooldown.

| Family | Weapon | Secondary |
| --- | --- | --- |
| 1 Sidearm | M9 Sidearm | Triple Tap — three-round burst |
| | Judge Revolver | Piercer — hold to charge a piercing shot |
| | Hand Cannon | Hell Tip — explosive round |
| 2 Scatter | SPAS-12 Shotgun | Core Eject — lobbed grenade |
| | Super Shotgun | Meat Hook — point-blank blast that launches you forward |
| | Flamethrower | Napalm Burst — wide cone blast |
| 3 Assault | MP7 SMG | Divert — short overdrive of faster fire |
| | AR-15 Rifle | UGL — underbarrel grenade |
| | Plasma Rifle | Plasma Ball — charged explosive piercing shot |
| 4 Special | M134 Minigun | Spin Dump — overdrive |
| | Nailgun | Nail Storm — rapid burst |
| | Arc Caster | Arc Burst — explosive tip |
| 5 Heavy | Railgun Sniper | Scope — hold to zoom |
| | Hellfire Launcher | Cluster — five micro-rockets |
| | BFG Hellcannon | Pulse — explosive hitscan |

You start with the M9. New weapons come from caches, secret rooms and the shop. Headshots deal double damage.

### Fists

- **Stun punch** — tap `F`. Staggers the target and opens a short parry window.
- **Parry** — punch a large incoming bolt (heavy, cannon and turret shots) to send it back for heavy damage.
- **Fist blast** — hold `F` until charged, then release for a free, wide shotgun-style blast. `F` must be released before charging again.
- **Glory kill** — enemies that are staggered or below 38% health flash amber. Tap `F` in range to execute them for a large heal, armor and bonus XP.

### Chainsaw

Hold `R` to rev the saw. When an enemy comes into reach it spends one fuel charge: standard enemies die instantly, bosses (Warden, Goliath) take a large chunk. Chainsaw kills refill ammo. You start with three charges; refill them from boss drops (always one, more often two on high-tier kits), rare non-boss drops (~1.5%), and the shop.

### Grenades

There is one grenade, shown as a retro upright billboard like other items. Tap `G` for a short lob; hold `G` to charge and release for a harder, flatter throw. Sticky / cluster / concussion behavior and capacity come from level-up skills and Black Market mods (Sticky Mod, Cluster Mod, Concuss Mod, Nade Satchel, Short Fuse, etc.).

## Enemies

Twenty-one enemy types appear as difficulty rises.

| Role | Types |
| --- | --- |
| Fodder | Grunt, Swarm, Rusher, Leaper, Crawler |
| Flankers | Stalker, Phantom (blinks), Bomber (explodes on contact) |
| Ranged | Spitter, Drone, Flayer, Marksman, Virt, Sentry (stationary turret) |
| Heavy | Berserker (enrages below half health), Shield (resists frontal bullets), Cannon, Bruiser, Heavy |
| Boss | Warden, Goliath — ground slams, and deeper kits can add bolts, twin pulses, enrage, etc. |

**Bosses** unlock around mid-run and keep returning with **procedural kits** rolled from sector difficulty (IRON, FRENZY, QUAKE, SIEGE, RAGE, TWIN, VOLT, HUNT, …). Stats, slam timing, ranges, bolt loadouts and tint shift per spawn; mid/late arenas and elite rooms bias toward tougher kits. Waking a boss flashes its epithet on the banner. High-tier kills lean toward a second saw fuel and sometimes a heavier ammo/damage cache.

**Elites** are larger, gold-tinted variants with 2.4× health and more damage. They pay triple coins and score and drop extra pickups.

## Progression

- **XP and levels** — kills grant XP. Each level pauses the game for a choice of three upgrades from a pool of 32. Upgrades stack.
- **Combo** — kills within 4.5 seconds build a multiplier of up to ×5 on score. Long streaks grant a temporary damage boost, ammo and health.
- **Style** — melee, slide, dash, slam, chainsaw, parry and glory kills earn bonus score.
- **Coins** — every kill pays a small coin bounty (fodder ~1–3, elites ×3). Sector clears and shop arrivals add a modest bonus. Starting wallet is 10. Income is tuned so the Black Market forces choices rather than buying out the catalog.

## Pickups

Pickups are floating billboard icons that magnetize toward you when usable. Health, armor and saw fuel are left on the floor if you are already full.

| Pickup | Effect |
| --- | --- |
| Medkit | +30 health |
| Armor | +40 armor (armor absorbs 60% of incoming damage) |
| Ammo | Refills 45% of every owned weapon and some grenades |
| Damage boost | +60% damage for 14 seconds |
| Speed boost | +35% speed for 12 seconds |
| Rapid fire | Faster fire rate for 10 seconds |
| Hardened | Take less damage for 12 seconds |
| Magnet field | Longer pickup pull for 16 seconds |
| Spring legs | Higher jumps for 14 seconds |
| Greed surge | Double kill coins for 20 seconds |
| Weapon | Unlocks the weapon, or adds ammo to that family's shared pool |
| Grenade | Restocks grenades |
| Saw fuel | +1 chainsaw charge |
| Extra life | +1 life (cap 3); rare outside secrets/bosses |

## Black Market

Sector 3 or 4 is the first safe shop floor, and another follows every 3–5 sectors after that. Shop floors have no enemies, no crates or barrels, an open exit, and the normal HUD stays visible.

- Aim at the **CRT terminal** and press left mouse to open the catalog. Click a stock row with left mouse to buy it. `Esc` or walking away closes it.
- Stock is **seven** random offers: consumables, timed boosts, grenade packs/mods, upgrade chips, and expensive weapons (guns cost far more than kits). Extra Life is offered only when under the cap and costs a lot (~360c).
- One listing per stock roll is a **DEAL** (25% off). Use **Reroll Stock** to reshuffle for coins (cost starts at 18c and rises each reroll on that floor).

## HUD

- **Top-left** — sector and theme, objective progress, and a compass arrow to the nearest enemy, the exit, or the shop terminal
- **Top-center** — score and combo meter
- **Top-right** — kills, time, level, coins and lives, with the fog-of-war minimap below. Press `M` during play for a full-screen map (pauses the run; `M` / `Esc` closes).
- **Bottom-left** — health, armor, XP bar and active boost timers
- **Bottom-right** — current weapon, ammo, secondary-fire status, saw fuel, grenades, dash cooldown and the five family buttons (`1`–`5`)

## Debug console

Press `` ` `` during a run to open a mouse-driven cheat panel. `` ` `` or `Esc` closes it.

| Action | Effect |
| --- | --- |
| Toggle God Mode | Ignore all damage for the rest of the run |
| Full Heal + Armor | Restore health and armor |
| +500 Coins | Add coins |
| Unlock All Weapons | Own every weapon and grenade at full ammo, and refill saw fuel |
| Kill All Enemies | Kill every living enemy |
| Open Exit | Unlock the exit portal |
| Reveal Minimap | Clear the fog of war |
| Warp To Exit / Start | Teleport |
| Skip Floor | Move to the next sector |
| Goto Black Market | Force the next sector to be a shop floor and enter it |
| Force Level Up | Open the upgrade draft |
