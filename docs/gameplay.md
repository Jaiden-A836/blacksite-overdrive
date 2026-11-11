# Gameplay systems

## Combat loop

Weapons fire from a single ammo pool (Doom-style — no magazine reload). Guns, fist, and chainsaw are first-person **billboard sprites**. Hold **R** to rev the chainsaw (starts with **3** fuel charges); when an enemy enters range it spends one charge — fodder dies instantly, bosses take a chunk but are not oneshot. Refill charges from boss drops, the shop, or rare floor pickups. Chainsaw kills refund mostly ammo, a little health, and solid XP. Low-HP / staggered enemies flash amber — press **F** in range for a glory kill (best health + XP). Tap **F** for a left-hand stun punch; hold **F** to charge a shotgun-style fist blast.

## Floor scale

Combat floors use a compact 44×44 cell grid with fewer, tighter rooms (arenas roughly 11–15 cells across). Layouts favor short connectors over sprawling warehouses so fights stay close and readable.

## Floor 1 airlock

New runs begin in a small empty start pad. Every corridor mouth out of that room is sealed with a smashable door. Nothing else spawns inside the pad (props/enemies/pickups wait outside). Later floors keep the normal start layout.

## Doors

Sealed Storage / Elite / Cache rooms get **at most two** smashable doorways. Each doorway is 1–2 cells wide (wider openings get a 2-cell door centered in the throat; leftover mouth is walled). Door meshes are dual-leaf retro blast doors that span full ceiling height and seat into adjoining walls.

## HUD

Icon-first retro chrome:

- **Bottom-left** — medkit / armor / XP icons with large vitals numbers and meters
- **Bottom-right** — weapon portrait, ammo icon + count, chainsaw fuel, grenade icon, dash, family chips
- **Top** — compact mission + compass, centered score/combo, ops chips (kills / time / level / coins)
- **Top-right** — fog-of-war minimap (explored tiles stay revealed; compass stays for bearing)

## Debug console

Press `` ` `` (backtick) during a run to open a mouse-driven debug panel (cursor unlocks). Esc or `` ` `` closes it.

| Action | Effect |
| --- | --- |
| Toggle God Mode | Ignore player damage |
| Full Heal + Armor | Restore HP/armor |
| +500 Coins | Wallet bump |
| Unlock All Weapons | Own every gun/nade at max ammo |
| Kill All Enemies | Finish every living hostile |
| Open Exit | Unlock the sector portal |
| Reveal Minimap | Clear fog of war |
| Warp To Exit / Start | Teleport |
| Skip Floor | Force sector transition |
| Force Level Up | Open upgrade pick |

## Black Market (shop floors)

Shop floors are safe Ultrakill-style vendor rooms.

- A **CRT terminal** sits on a desk pedestal. The monitor face is a Doom-style billboard sprite.
- **LMB** while aiming at the terminal opens the Black Market catalog (mouse unlocks for UI clicks).
- **Esc** or walking away closes the catalog and re-locks look.
- Stock floats on pedestals as **billboarded item sprites** (medkits, guns, nades, chips).
- Aim at a world stock item and press **LMB** (or **F**) to buy without opening the catalog.

## Pickups

World pickups no longer use glowing cubes. Each kind uses a procedural retro pixel sprite on an upright billboard that yaw-faces the camera (same approach as enemies):

| Kind | Icon |
| --- | --- |
| Health / Max HP | Medkit |
| Armor | Vest plate |
| Ammo | Shell strip |
| Damage / Speed | Boost glyphs |
| Weapons | Family silhouettes (sidearm / scatter / assault / heavy) |
| Grenades | Colored nade shapes |
| Upgrades | Circuit chip |

Pickups still bob and magnetize when usable.

## Billboards

Shared helpers live in `src/item_sprites.rs`:

- `ItemSprites` — procedural texture materials
- `ItemBillboard` — child quads yaw-locked to the game camera
- Enemy billboards remain in `src/enemy/` with the same upright-quad convention
