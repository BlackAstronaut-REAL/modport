# Lost Infinity weapon parity inventory

Last audited: 2026-12-09

This is a source-recovery inventory, not an in-game certification. A weapon is only marked **implemented (source-backed)** when the Rust discovery/generation path and a focused regression test or committed fixture exist. All recovered abilities still require comparison in a generated NeoForge world.

## Implemented (source-backed)

| Weapon / family | Recovered behavior | Status |
|---|---|---|
| Avenger | Max-health-scaled melee true damage, lifesteal, kill rewards/cleansing | Implemented; in-game verification pending |
| Life Reaver | Percentage/max-health melee true damage and lifesteal | Implemented; in-game verification pending |
| Abyssal Curse | Compiled-class max-health melee attack discovery | Implemented; compiled fixture test |
| Vitalitus | Player/target health-percentage exchange on hit | Implemented; regression test |
| Multiversal Blade | Ghost-strike true damage against living entities | Implemented; regression test |
| Sword of Selection | Name/group cycling, timed selection and damage behavior | Implemented; regression test |
| Blades of Duality / Convergence | Mode switching, mode-dependent melee damage and launch effects | Implemented; launch regression coverage; in-game verification pending |
| Cane of Venoms | Bane-mode switching, potion-scaled melee damage and right-click mode behavior | Implemented; regression tests |
| Chain of Venoms | Right-click chain targeting and recovered damage profile | Implemented; regression test |
| Phantom Blade | Teleport/targeting behavior and potion/effect transfer | Implemented; regression test |
| HeadHunter | Right-click true damage and held-player tracking | Implemented; regression test |
| Forgefire Pickaxe | Correct item identity, crystal progression/mining behavior and lava-contact transfer | Implemented across native tool-charge and item-action paths; in-game verification pending |
| Ranged launcher family | Source-driven bow charge vs click-fire gun classification, launcher/projectile binding and projectile visual separation | Generic support implemented; per-weapon verification pending |
| Melee potion-effect family | Source-driven potion effects applied by melee hits | Generic support implemented; per-weapon verification pending |
| Razor of Infinity | Full-target-max-health true damage and a returning disc with item lock/reset | Implemented; focused regression test; in-game verification pending |
| Cluster Knives | Six-knife volley, randomized four-form selection, and double-damage state | Implemented; source discovery/generation regression tests |
| The Apex | Accumulates pierced targets and applies target-count-scaled max-health damage on block impact | Implemented; focused regression test; in-game verification pending |
| Solar Spear | Consumes the target's Shocked effect and scales true damage by effect level and target max health | Implemented; focused regression test; in-game verification pending |
| Hyper Knuckle | Max-health melee damage with damage-based lifesteal; offhand-gated low-health execute with target teleport, full heal, and double-current-health true damage | Implemented; compiled-class discovery and generator regression tests; in-game verification pending |
| Fury of the Feared | Radius-four area damage, target-count scaling, and Particle Trojan exclusion | Core impact path implemented; delayed split flag and 12-child / 15-tick behavior recovered, but its activation path remains unresolved |

## Partial / needs in-game verification

- **Hyper Knuckle:** the compiled right-click hook is now recovered as a separate ability. It requires a Hyper Knuckle or Hypercron offhand, traces living targets within 10 blocks, requires the target below one-third health, applies a 10-tick cooldown, teleports to the target, heals to full, and deals twice the target's current health as true damage. Sound/particle parity and in-game timing still need verification.
- **Fury of the Feared:** the compiled bomb entity has a delayed split state: while enabled, every 15 ticks it spawns 12 child bombs using the original thrower and motion, then removes the parent. The base Fury right-click hook only creates and throws the bomb; it does not enable that state. The caller/activation condition for `setSplitting()` is not yet identified, so this mode remains partial rather than being guessed or automatically enabled.
- **Infinity Trident / Infinity Trident MKII:** ranged/projectile infrastructure exists, but MKI throwing has been reported broken while MKII can throw. Do not mark the family complete until both variants, return/impact behavior, and item-state visuals are checked.
- **Astral Bow and other recovered bows/guns:** launcher classification and projectile binding have regression coverage, but individual charge timing, ammo, projectile models, impact effects, and sounds still need in-game checks.
- **All entries above:** regression tests establish discovery/generation behavior, not complete gameplay parity. Check activation gates, cooldowns, target selection, damage, potion effects, animations, and multiplayer behavior.

## Not yet individually verified / next candidates

The compiled reference classes have now been located and inspected. Sniper of Selection has a partial generated shot adapter; the remaining abilities below are source-backed findings but are not yet wired into the NeoForge port or covered by regression tests:

- **Sabre of the Pickle Lord** (`ItemPickleSabre`): max-health melee damage; tracks saved lethal-hit stacks; right-click buffs a nearby `EntityPickleMan` with true-damage attacks, scale, and extra lives.
- **World Splitter** (`ItemWorldSplitter`): 40-block block trace that spawns an owned `EntityTotemSplitter` at the hit block; the spawned entity owns the Phased / Intangible / Ultraheavy effects.
- **Sniper of Selection** (`ItemSniperOfSelection`): the primary right-click shot has a compiled-class discovery/generation adapter for the 100-block trace, 150% max-health damage, 50-tick cooldown, and prefix filtering. Selecting/cycling the four groups and removing four MultiLife counts remain partial. The legacy class's `takeawayNumLives(4)` hook is detected but not yet reproduced.
- **Ray of Selection** (`ItemRayOfSelection` / `EntitySelectionLaser`): throws a selection laser with the selected prefix group; matching impact targets receive 150% max-health damage.
- **Blade of the Forbidden** (`ItemBladeOfTheForbidden`): two modes; Purple equalizes nearby living entities to the lowest health found, while Red damages nearby entities according to missing health, capped at 200%.
- **Incarnation of the Knife**: the language entry describes a Nonexistence boss-room unlock / knife icon, and no matching weapon class exists in the weapon package. Treat this as progression content unless a separate source class proves otherwise; it is not currently counted as a missing combat weapon.
- **Rapier of Revenge** (`ItemRapierOfRevenge`): chooses between 80% max-health damage and 80% max-health true damage based on its cooldown state; a kill while its bar is hidden resets the timer, fully heals, and applies Racing Heart.

These are investigated candidates, not implemented claims. The next porting pass should add behavior adapters and compiled fixtures per class before changing their status.

## Recent parity commits

- `a9e72ec` — recognized modern NBT boolean setters for weapon modes
- `db49552` — preserved blade launches and Phantom Blade potion transfer
- `f0bc014` — improved LIS ranged weapon and custom projectile parity
- `3528b3f` — improved bow and gun parity
- `94fcbe1` — fixed Forgefire Pickaxe identity and added melee potion abilities
- `84cc4c7`, `5b3bd4e` — recovered Solar Spear effect consumption and Hyper Knuckle lifesteal rules
- `d2d296d`, `1b3ba47`, `e56941a`, `811a9f1` — added projectile impact, volley, return, area, and piercing behavior coverage
- `6e4077` — fixed projectile profile metadata declarations and compiled launcher defaults

## Completion rule

Move a candidate into **Implemented (source-backed)** only after the behavior is recovered from the compiled/decompiled/source class, emitted by the generic Rust porting path, and covered by a focused regression test. Move it to **Verified in-game** only after testing the generated NeoForge port against the original mod. Avoid item-name-specific hardcoding when the behavior can be recovered generically.
