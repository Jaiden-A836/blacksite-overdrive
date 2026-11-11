# Gameplay systems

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
