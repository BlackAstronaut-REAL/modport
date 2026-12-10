# Lost Infinity weapon parity inventory

Last audited: 2026-12-10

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
| Hyper Knuckle | Max-health melee damage with damage-based lifesteal | Implemented for the primary melee hit; secondary execute remains partial |
| Fury of the Feared | Radius-four area damage, target-count scaling, and Particle Trojan exclusion | Core impact path implemented; delayed bomb splitting remains partial because its activation path is unresolved |

## Partial / needs in-game verification

- **Hyper Knuckle:** the primary melee hit and its damage-based lifesteal have regression coverage. The compiled secondary right-click hook is recovered separately: it requires a Hyper Knuckle or Hypercron offhand, traces living targets within 10 blocks, requires the target below one-third health, applies a 10-tick cooldown, teleports to the target, heals to full, and deals twice the target's current health as true damage. It remains partial until sound/particle parity and in-game timing are verified.
- **Fury of the Feared:** the compiled bomb entity has a delayed split state: while enabled, every 15 ticks it spawns 12 child bombs using the original thrower and motion, then removes the parent. The base Fury right-click hook only creates and throws the bomb; it does not enable that state. The caller/activation condition for `setSplitting()` is still unidentified, so this mode remains partial rather than being guessed or automatically enabled.
- **Infinity Trident / Infinity Trident MKII:** compiled projectile impact and return profiles exist for both variants. A new MK1 launcher regression now checks its recovered 2.0 launch velocity, zero inaccuracy, `empty_data` throw lock, return-item binding, and essence handoff. This is still code-level coverage only: the previously reported MK1 failure and both variants' item-state visuals require in-game verification.
- **Astral Bow and other recovered bows/guns:** launcher classification and projectile binding have regression coverage, but individual charge timing, ammo, projectile models, impact effects, and sounds still need in-game checks.
- **All entries above:** regression tests establish discovery/generation behavior, not complete gameplay parity. Check activation gates, cooldowns, target selection, damage, potion effects, animations, and multiplayer behavior.

## Remaining candidates and partial adapters

The seven candidates below remain on the audit list. New adapters are deliberately marked partial until their full source behavior and generated NeoForge runtime are covered:

- **Sabre of the Pickle Lord** (`ItemPickleSabre`): the `IHotbarDeath` save is discovered and emitted (20-second gate, full heal, capped `PickleStacks` gain), and the 200% max-health melee hit uses the existing damage path. A compiled-only adapter now recovers the 45-block `EntityPickleMan` trace and 20-second right-click cooldown, then applies +2.5% max-health true damage per stack, +0.2 scale per stack, and one extra life per stack through the shared multi-life handler. Compiled fixtures and a focused discovery/generation regression were added. Original sound and generated-world runtime verification remain pending.
- **World Splitter** (`ItemWorldSplitter`): a compiled-only summon/aura adapter now recovers the 40-block block trace, 22-second cooldown, and owned `EntityTotemSplitter` spawn. Its source-backed aura uses a 20-block radius every 7 ticks, refreshes 10-tick Phased, Intangible, and Ultraheavy III effects, excludes the owner and creative players, and expires after 400 ticks. The compiled tick adapter now also recovers the `INFUSER` sound at 40-tick intervals, its `BLOCKS` category, 1.5 volume, and 0.5–1.5 randomized pitch; aura and sound intervals execute independently. Compiled fixture and generation assertions cover both. No explicit particle call appears in the recovered entity tick method; generated-world runtime verification remains pending.
- **Sniper of Selection** (`ItemSniperOfSelection`): the compiled shot adapter covers the 100-block trace, 150% max-health damage, 50-tick cooldown, and four prefix groups. The recovered `takeawayNumLives(4)` call now feeds the generated selection-hit path, which replays four deaths through the shared MultiLife event handler after a successful qualifying hit. Compiled-only item classes now also recover the `cycling_style` toggle, `characters_data` group, ordered regex patterns, and five-tick held rotation; a fixture regression was added. Runtime/in-game parity remains unverified.
- **Ray of Selection** (`ItemRayOfSelection` / `EntitySelectionLaser`): the projectile path carries the selected `characters_data` group from the item into the shot, applies the four original name-prefix patterns on impact, retains the 150% max-health hit, and disables projectile gravity. The compiled regex parser now resolves the helper declaration instead of the earlier invocation site. In-game verification remains outstanding.
- **Blade of the Forbidden** (`ItemBladeOfTheForbidden`): a source-backed two-mode area adapter and regression test now cover the 25 × 15 × 25 area. Purple sets nearby living entities to the lowest nearby health (including the wielder in the minimum); Red applies the source's missing-health-derived max-health multiplier. The source tooltip's stated 200% ceiling does not line up with the recovered arithmetic, so the adapter preserves the code expression rather than silently capping it. Mode input currently maps to shift-right-click; original audio/particle effects and in-game verification remain outstanding.
- **Incarnation of the Knife**: the language entry describes a Nonexistence boss-room unlock / knife icon, and no matching weapon class exists in the weapon package. Treat this as progression content, not an unimplemented combat weapon, unless a separate source class proves otherwise.
- **Rapier of Revenge** (`ItemRapierOfRevenge`): the `IHotbarDeath` save remains source-backed (33-second reset, full heal, and 400-tick Racing Heart). The melee adapter now switches to 80% max-health true damage when the saved `lastUse` timestamp is within one-third of the 33-second cooldown (11 seconds); ordinary hits retain the 80% max-health damage branch. In-game verification remains outstanding.

The death-save, area-mode, and Pickle Man buff adapters have focused source/generator regression tests. These remain partial gameplay ports until runtime behavior, original effects, and multiplayer interactions are checked in-game.

## Recent parity commits

- `a9e72ec` — recognized modern NBT boolean setters for weapon modes
- `db49552` — preserved blade launches and Phantom Blade potion transfer
- `f0bc014` — improved LIS ranged weapon and custom projectile parity
- `3528b3f` — improved bow and gun parity
- `94fcbe1` — fixed Forgefire Pickaxe identity and added melee potion abilities
- `84cc4c7`, `5b3bd4e` — recovered Solar Spear effect consumption and Hyper Knuckle lifesteal rules
- `d2d296d`, `1b3ba47`, `e56941a`, `811a9f1` — added projectile impact, volley, return, area, and piercing behavior coverage
- `6e4077` — fixed projectile profile metadata declarations and compiled launcher defaults
- `8411fa6`, `e3b92ac` — recovered inline selection-cycle toggles and fixed compiled Ray pattern-helper discovery
- `ceacd64`, `3ef1b92`, `c458ba5`, `c0b9b97`, `4763f88` — added compiled-only Sniper cycle discovery and fixture coverage for MK1 Trident launching/return state
- `a34f6a0`, `c537f13` — restored World Splitter periodic `INFUSER` sound playback with independent aura/sound timers and recovered sound category/volume/pitch from compiled bytecode

## Completion rule

Move a candidate into **Implemented (source-backed)** only after the behavior is recovered from the compiled/decompiled/source class, emitted by the generic Rust porting path, and covered by a focused regression test. Move it to **Verified in-game** only after testing the generated NeoForge port against the original mod. Avoid item-name-specific hardcoding when the behavior can be recovered generically.
