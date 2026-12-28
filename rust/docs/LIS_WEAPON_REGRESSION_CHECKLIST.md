# LIS weapon and item regression checklist

Last reopened: 2026-12-24

This checklist supersedes any assumption that a behavior is working merely because it appears in the older source-recovery inventory. The user reports a broad gameplay regression: weapons and abilities that previously worked now do not. Treat every listed behavior as **unverified / suspected broken** until it has been exercised in a generated NeoForge 1.21.1 world.

## Non-negotiable implementation rules

- Fix shared discovery, state, interaction, projectile, effect, or render infrastructure. Do not add item-name-specific patches when a generic behavior adapter can cover the affected family.
- Every completed fix must name the affected registry items/classes and include shared regression coverage plus generated-runtime verification.
- Preserve behavior for unrelated items. Add regression tests for previously working families before changing shared code.
- A passing Rust test or Java compile proves only that layer; it does not certify gameplay.
- Do not mark an item functional until its complete behavior works in-game, including activation, state, visuals, effects, damage, cooldowns, and multiplayer behavior where applicable.

## Universal decompiled weapon reference — applies to every weapon

**Reference-only source:** [Complete decompiled `item/weapon` package](https://github.com/BlackAstronaut-REAL/modport-examples/tree/main/1.12.2/Lost%20Infinity/Decompiled/lostinfinity-1.16.4.jar_Decompiler.com/xol/lostinfinity/item/weapon) in `modport-examples`. This is the shared source baseline for **every Lost Infinity weapon**, including classes not yet named in this checklist or the older parity inventory. It is not an optional example or a reference for only the already-audited items. Keep `modport-examples` read-only.

The package currently contains **156 top-level Java files**, plus `data/IonizerNode.java` and six files under `droid/` (**163 Java files total**). See the [per-file source index](LIS_WEAPON_SOURCE_INDEX.md) for every class and its registry-mapping, source-audit, and runtime-verification status. Some files may be support/data classes rather than standalone registered items, so map each class to its actual registry entry instead of assuming one file equals one weapon.

For every weapon class, compare the port against the recovered source for:
- Activation inputs and guards: right-click, held use/ticks, finish-use, block-use, attack/hit hooks, hand/offhand, sneaking, target/range/ray-trace checks, and cooldowns.
- Stack and state behavior: consumption amounts, durability, NBT/custom data, charges/essence/modes/selections, defaults, persistence, synchronization, and state-dependent tooltip/model changes.
- Combat and effects: damage type/formula, target filtering, healing/lifesteal, potion effects, area/radial behavior, lethal effects, sounds, and particles.
- Projectile lifecycle: entity type, model/texture, launch offset/orientation/velocity/gravity, tick timing, child counts, collision/impact, return/ownership, item lock/reset, and cleanup.
- Summons, block interactions, visuals, and multiplayer behavior: placement/harvest semantics, ownership/lifetime/AI, render state, and logical-side execution.

The existing candidate table is only a progress index, **not the complete weapon scope**. Every registered weapon must eventually have a source-to-generated-behavior record and an explicit verification status.

## Status key

- [ ] Open / not yet fixed
- [~] In progress; not gameplay-certified
- [x] Verified in a generated game world

## Checklist

### 0. Establish the complete item inventory and baseline

- [ ] Enumerate every Lost Infinity registered item and cross-reference it against every Java class in the universal decompiled weapon reference above (156 top-level files plus 7 nested files). Map classes to registry IDs and distinguish actual item classes from support/data classes; classify each registered item by behavior.
- [ ] Build a per-item behavior matrix from source/decompiled/compiled evidence for the complete registry, not just the current ModPort fixtures or older parity candidates. Record activation input, state tags/components, cooldown, projectile/entity, effects, sounds, particles, visuals, and block interactions.
- [ ] Re-test the previously working items listed below before making broad shared-pipeline changes. Record exact failures and working behavior.
- [ ] Keep a separate **Verified functional items** list. It starts empty; source-backed or compile-only coverage is not enough.

### 1. Item interaction and persistent state

- [~] The generic source/compiled held-item use adapter now returns PASS when cooldown or activation guards reject an action, preserves true vs inverse sneaking gates, and keeps both hands bound to the active use. Remaining interaction shapes still need recovery and in-game verification.
- [~] Source-backed `itemInteractionForEntity` maps literal `true`/`false` to `InteractionResult.SUCCESS`/`PASS` and preserves direct registered effects on target/player, one fixed stack decrement, and one fixed durability hit. Simple source-local `void` helpers are inlined. Compiled callbacks preserve literal results, route registered effects by proven target/player local slots, recover fixed stack shrink and fixed `damageItem`, and inline one same-class `void` helper with direct local arguments. Branches, helper chains, unknown calls, offhand/multiplayer behavior, and runtime verification remain open.
- [~] Source and compiled block-placement recovery now preserve the originating callback: legacy `onItemUseFirst` emits pre-block `IItemExtension#onItemUseFirst(ItemStack, UseOnContext)`, while `onItemUse` emits post-block `Item#useOn(UseOnContext)`. A single literal `EnumActionResult.SUCCESS`/`PASS`/`FAIL` is preserved; mixed enum return sets and classes with both callbacks performing block placement are rejected. Registered-block, clicked/adjacent position, air, sneak, stack-consumption, and fixed-durability recovery remains partial pending generated-world verification.
- [~] `onLeftClickEntity` now maps to `IItemExtension#onLeftClickEntity(ItemStack, Player, Entity)` and preserves the legacy boolean (`true` cancels the attack, `false` continues). Source recovery includes direct target/player potion effects, fixed stack shrink, fixed durability and simple local `void` helpers. Supported left-click effects are owned by the generated item override and are excluded from the post-damage potion fallback to prevent double application; durability selects MAINHAND/OFFHAND by checking the exact passed stack. Compiled recovery now also inlines one same-class `void` helper with direct local arguments. Conditional callbacks, helper chains, unsupported side effects, and runtime attack/multiplayer verification remain open.
- [~] Source and straight-line compiled `hitEntity` / `func_77644_a` callbacks now emit `Item#hurtEnemy(ItemStack, LivingEntity, LivingEntity)`, preserving a literal result, direct PotionInit effects on target/attacker, exact stack shrink, and fixed durability when the source stack/attacker hand or compiled stack local 1/attacker local 3 are proven. Compiled recovery also inlines one same-class `void` helper whose arguments are direct local-variable loads, remapping helper target/attacker/stack locals back to the callback's original slots. Helper chains, computed arguments, branches, unknown side effects, alternate compiled local layouts, and in-game attack timing remain open.
- [~] Full-duration `finishUsingItem` preserves multiple registered effects and fixed consumption in source order, including source-local helpers and one same-class compiled `void` helper with direct local arguments. Conditional completion branches, helper chains, complex helper arguments, replacement-stack transformations, and live completion timing remain open.
- [~] The shared source/compiled adapter detects explicit legacy active-hand starts (`setActiveHand` / `func_184598_c`) and emits NeoForge `player.startUsingItem(hand)` only for those items. The method map distinguishes elapsed legacy `onUsingTick` from remaining `onUseTick` and maps early-release `onPlayerStoppedUsing` to `Item#releaseUsing`. `canContinueUsing` emits whole-method literal booleans from source/straight-line bytecode and preserves direct source or compiled `oldStack.getItem()` / `newStack.getItem()` identity comparisons (`==` / `!=`) without changing empty-stack semantics. Source and compiled tick/early-release callbacks preserve ordered registered effects and fixed consumption; compiled held-use ticks also preserve a single `count % N == 0` cadence guard against the elapsed-count argument. Source-local helpers and one same-class compiled `void` helper with direct local arguments are inlined. Compiled early-release also preserves one direct forward `if_icmp*` comparison of the `timeLeft` argument against a literal threshold when the branch skips to the callback's final return. Conditional compiled helper expansion remains unsupported until branch offsets can be relocated. Compound/else branches, multiple stack decrements, helper chains, non-void/overloaded or complex helper shapes, dynamic stack-sensitive continuation, hand/stack identity, logical-side behavior, and generated-world timing remain open.
- [~] Static and source-recovered mode-dependent `ItemCooldown` subclasses now store `lastUse` and the selected duration per stack, emit NeoForge cooldown-bar visibility/width methods, and gate activation from stack data. Source-based Comet Cannon snapshots 5,000 ms for `firemode_data == 1` and 500 ms otherwise; its recovery reads the raw declared use method to avoid duplicate helper-expanded setter calls. Compiled mode-dependent branch recovery and in-game visual/expiry/multiplayer verification remain open.
- [~] Source-backed `IModeSelect` items now receive the legacy dedicated Z key path: a client key mapping sends an empty serverbound payload, and the server applies boolean or binary integer state to the main-hand stack. Source recovery follows delegated mode-update helpers and recognizes Comet Cannon `firemode_data` plus boolean modes such as Bane mode. Compiled-only mode-update recovery, custom key rebinding preference, and in-game/multiplayer verification remain open.
- [~] Generic NBT boolean toggles now preserve explicit true/false initialization and default direct inversions from an absent false tag to true. Persistence across reload, relog, save, and stack movement remains open.
- [ ] Ensure state-backed tooltips and visual state update from the same authoritative item data.
- [~] Custom max-health damage dispatches player hit reactions only after validity/reduction gates and passes `hitReactionsAlreadyHandled=true` into the shared true-damage helper; fixed/potion true-damage dispatches only after target/side/policy/miss guards. Melee post-damage handlers are server-only; true-damage recursion uses a persistent-data try/finally guard, and effect-consuming potion rules remove the triggering effect before delegating damage. Regression coverage now asserts dispatch order, both dispatch branches, re-entry cleanup, and consume-before-damage. Event priority interactions, all event cancellation combinations, nested special abilities, and live single-/multiplayer exactly-once behavior remain open.

### 2. Projectile launch, simulation, and visuals

- [~] Preserve source-linked launches when an item also needs the shared held-item/cooldown wrapper. Single-projectile launches (including Astral Bow) and literal integer-mode projectile switches with per-case shot counts (including Elementium Bow's eight-shot Water volley) are recovered. Ordinary item launchers preserve source-backed and compiled integer-threshold branches with distinct projectile classes, including Infinity Trident MK2's full-essence chain projectile versus upgraded base-trident fallback. Compiled/source sequential-homing chains now collect filtered living targets and steer to one target at a time instead of applying the recovered damage to the entire radius immediately. Return timeout guards are emitted only when an explicit legacy age cutoff is recovered, so chain projectiles without one can finish naturally; return/chain movement, visuals, and in-game launch verification remain open.
- [~] Source/compiled projectile profiles now preserve a direct literal gravity return instead of substituting the NeoForge default; The Apex's EntityPiercingShot keeps its source 0.02F gravity. Full orientation, shooter-relative offsets, inherited velocity, and server/client synchronization still need family-wide verification.
- [ ] Bind each projectile to the correct recovered entity type, model, texture, renderer, and animation. Do not substitute a generic or unrelated projectile appearance.
- [~] Source-backed projectile impact recovery now distinguishes block-only piercing from entity-hit impact; The Apex collects nearby living targets and resolves its 60% max-health base plus 30% per additional target only on block impact. Source/compiled homing profiles preserve target acquisition and steering, and didSuccessfulHit() gates projectile-applied potion effects. General return, stack-lock and impact-family runtime coverage remains open.
- [~] Source-backed projectile collision helpers recover radial potion effects and radius, and generated impact code applies registered effects to each selected nearby living target. Compiled bytecode recovery is now fixture-tested with multiple registered effects scoped to their own `PotionEffect` constructors; constructors without a registered `PotionInit` field are ignored. Every weapon's target/radius filters and live-world verification remain open.
- [~] Self-splitting projectiles now preserve a literal delay, child count, launch velocity/inaccuracy, source sound and the item-side setSplitting() activation; the current regression covers a 15-tick, 12-child split. Sky-summoned and other timed-spawn patterns remain open.
- [ ] Verify projectile return, ownership, stack handoff, and state reset for returning weapons.

### 3. Effects, consumables, and ability activation

- [~] Restore Unleashing's escalating Energy Burst runtime and source-matched no-inherited-velocity launch; the projectile retains its source-derived low-health true-damage / otherwise max-health-third impact rules. Generated-world repeat-hit kill verification remains open.
- [~] Generate per-effect 18×18 HUD textures from the legacy two-page potion atlas using the recovered icon coordinates, with a liquid-color fallback when the atlas is missing, misplaced, or out of bounds. Tests cover both atlas pages, pixel UV extraction, fallback icons, effect registration, and idempotent entrypoint wiring; verify every LIS effect's actual in-game HUD icon and multiplayer sync.
- [ ] Restore Calling the Cosmos and all other recovered ability activations, including required item state, target checks, cooldowns, and effects.
- [ ] Verify effect application, duration, amplifier, stacking/refresh behavior, particles, sounds, and client-visible status icons.

### 4. Summons, entities, and defenses

- [ ] Fix Abyssal Crabulon so ordinary ground contact does not immediately kill it; verify spawn placement, ground collision, health, ownership, AI, and survival without flight.
- [~] Recover held-item immunity from explicit tooltip descriptions and apply it only to the matching sonic damage type; the Sonic Shield behavior no longer depends on item/class names. In-game verification against the Warden's sonic shriek / sonically charged attack remains open.
- [ ] Verify summon ownership, lifetime, target selection, pathing, attack behavior, and cleanup for all summon items.

### 5. Selection and multi-form items

- [~] Shared selection runtime now advances exactly once per shift-right-click and no longer schedules held-tick cycling. Verify Sword of Selection and Sniper of Selection in a generated world.
- [~] Legacy fractional item-model thresholds are normalized to ordered discrete CustomModelData states. Audit every real selection model and verify every recovered option's matching model/texture in-game.
- [ ] Verify that selected state is stored once, used consistently by attacks/projectiles/tooltips, synchronized to clients, and preserved after relog or stack movement.

### 6. Block placement and block interaction weapons

- [ ] Restore generic placement of special blocks and block-targeted interactions.
- [ ] Restore block ray traces, range/face/position semantics, placement validity, item consumption, block-entity/state initialization, and post-placement effects.
- [ ] Verify that block-use weapons work both with and without sneaking exactly as the source specifies.

### 7. Cross-cutting verification

- [ ] Add a shared regression fixture for every repaired behavior family and include multiple distinct LIS items in each family where available.
- [ ] Generate the full LIS NeoForge 1.21.1 project and pass Rust tests, formatting/lints, generated Java compilation, resource validation, and registry loading.
- [ ] Run in-game tests for every item in the inventory; test survival/creative, main/offhand, singleplayer/multiplayer, death/relog, and relevant dimensions/targets.
- [ ] Update the affected-item matrix and mark an item verified only when all its recovered behaviors pass.

## Previously documented candidates — all require fresh runtime verification

The older `rust/docs/LIS_WEAPON_PARITY.md` inventory names the following source-backed or partially recovered candidates. They are **not** a list of currently functional items:

| Item / family | Known recovered behavior area | Current status |
|---|---|---|
| Avenger | Max-health melee damage, lifesteal, kill rewards | [ ] Re-test |
| Life Reaver | Max-health melee damage and lifesteal | [ ] Re-test |
| Abyssal Curse | Compiled max-health melee attack | [ ] Re-test |
| Vitalitus | Health-percentage exchange | [ ] Re-test |
| Multiversal Blade | Ghost-strike / true damage | [ ] Re-test |
| Sword of Selection | Selection groups and timed selection | [ ] Re-test |
| Blades of Duality / Convergence | Mode switching, melee damage, launch effects | [ ] Re-test |
| Cane of Venoms / Chain of Venoms | Mode switching, potion-scaled melee, chain targeting | [ ] Re-test |
| Phantom Blade | Teleport, targeting, potion/effect transfer | [ ] Re-test |
| HeadHunter | Right-click damage and held-player tracking | [ ] Re-test |
| Forgefire Pickaxe | Crystal charges, mining, lava interaction | [ ] Re-test |
| Ranged launcher family | Bow/gun launch classification and projectile binding | [ ] Re-test every member |
| Infinity Trident / Infinity Trident MKII | Projectile launch, impact, return, state | [ ] Re-test both |
| Astral Bow and other bows/guns | Charge, ammo, launch, projectile visuals/effects | [ ] Re-test every member |
| Ethereal Grasp | Non-bow ability behavior and projectile/action path | [ ] Re-test |
| Razor of Infinity | True damage and returning projectile | [ ] Re-test |
| Cluster Knives | Multi-knife volley and form selection | [ ] Re-test |
| The Apex | Piercing targets and block-impact damage | [ ] Re-test |
| Solar Spear | Shocked-effect consumption and damage | [ ] Re-test |
| Hyper Knuckle | Melee damage and low-health execute | [ ] Re-test |
| Fury of the Feared / Flurry of the Forbidden | Area damage, Fear Bomb split and child projectiles | [ ] Re-test both |
| Sabre of the Pickle Lord | Death-save, Pickle Man summon/buff | [ ] Re-test |
| World Splitter | Summon and periodic aura | [ ] Re-test |
| Sniper of Selection | Selection cycling and multi-life shot | [ ] Re-test |
| Ray of Selection | Selection-filtered laser projectile | [ ] Re-test |
| Blade of the Forbidden | Two-mode area health/damage behavior | [ ] Re-test |
| Rapier of Revenge | Death-save and timed damage state | [ ] Re-test |
| Abyssal Crabulon summon item | Summon and ground survival | [ ] Re-test |
| Sonic Shield | Defensive effects and sonic-shriek immunity | [ ] Re-test |
| Dusk of Eternity (paired with Dawn of Eternity) | Offhand Hexcorum mode removes one random harmful active effect when a harmful effect is applied; projectile ward `hitReaction` now dispatches for fixed/potion true-damage player hits too | [~] Source-discovered potion adapter and shared fixed/potion hit-reaction dispatch; multiplayer/runtime test pending |

## Verified functional items

**None recorded yet.** Items are added here only after generated-world gameplay verification. A source adapter, fixture, Rust test, or successful compile alone does not qualify.

## Fix log

| Date | Shared fix / behavior family | Affected items | Tests and runtime verification |
|---|---|---|---|
| 2026-12-28 | Recover nearest-entity homing, source-aligned block-position search bounds, lifetime/delay and normalized steering; gate projectile potion effects behind a positive successful-hit result | Astral Bow / EntityAstralShot and other projectiles sharing those patterns | Source fixtures cover target radius, owner UUID exclusion, delay, steering, target-height offset, timeout, Darkborn true damage and Distortion only after a successful hit; generated Java tests assert search bounds, tick calls and effect-gate ordering. Generated-world homing and multiplayer remain open |
| 2026-12-28 | Recover delayed self-splitting projectile behavior and launcher activation | Fury-style projectiles using setSplitting(); shared split-projectile family | Source and emitter fixtures cover 15-tick delay, 12 children, 1.5 velocity, 20 inaccuracy, split sound and item-side activation; game-world child trajectories, duplicate spawning and removal remain unverified |
| 2026-12-28 | Preserve The Apex source-specific piercing collection, block-only damage, gravity and trail behavior | The Apex / EntityPiercingShot | Source and emitter fixtures cover 0.5-expanded living-entity collection without an invented owner exclusion, block-hit-only damage at divisor 10 with 6% + 3% per additional target, 0.02 gravity, and one LASER_FIZZLE particle per client tick; launcher fixture covers 750 ms cooldown, cooldown-bar guard, single shot, speed 3 and zero inaccuracy. Generated-world and multiplayer verification remain open |
| 2026-12-28 | Recover literal source and simple compiled projectile gravity rather than falling back to NeoForge defaults | Projectile classes overriding func_70185_h, getGravityVelocity, or getDefaultGravity; specifically EntityPiercingShot | Recovery is bounded to one literal return and rejects dynamic/multi-return/branching methods; generated-code test asserts the Apex 0.02 override; full-family trajectory verification remains open |

| 2026-12-27 | Inline one compiled same-class `void` helper for continuous-use tick, early-release, and full-duration completion callbacks | Compiled charged/held-use weapons whose tick, release, or finish callback delegates potion effects and/or fixed stack shrink to one helper with direct local arguments | Synthetic bytecode fixture verifies helper local remapping for all three callbacks, registered tick/release/finish effects, exact separate release/finish stack shrink counts, and generated NeoForge overrides; branches, helper chains, and live timing remain open |

| 2026-12-27 | Inline one compiled same-class `void` helper in post-hit melee callbacks while preserving original target/attacker/stack local identities | Compiled melee items whose `hitEntity` callback delegates direct PotionInit effects and fixed `damageItem` to one local helper | Synthetic bytecode fixture verifies helper argument substitution, target/attacker effect routing, exact fixed durability amount, and generated `hurtEnemy`; helper chains, computed arguments, branches, and live combat timing remain open |

| 2026-12-27 | Lock down event-side and exactly-once hit-reaction sequencing across max-health, fixed/potion true damage, and recursive melee post-damage adapters | All weapons and armor abilities using IHitReactive/IHotbarHit, max-health hits, fixed true damage, or effect-consuming melee procs | Regression asserts max-health validity/effect gates precede reaction dispatch, dispatch occurs before charge/death-save, fixed/potion invalid/missed guards precede dispatch, true-damage recursion clears its ACTIVE_KEY in finally, and consumed potion effects are removed before delegated damage; event-priority combinations and live multiplayer behavior remain open |

| 2026-12-27 | Recover compiled `hitEntity` post-hit callbacks with their distinct target/attacker bytecode local order | Compiled melee items applying registered potion effects, fixed stack consumption, and/or fixed `damageItem` durability in `hitEntity` / `func_77644_a` | Synthetic bytecode fixture verifies local 2 target, local 3 attacker, recipient-specific effects, stack local 1, fixed damage amount, and generated `hurtEnemy`; helper delegation, branches, alternate layouts, and live combat timing remain open |

| 2026-12-27 | Recover straight-line source `hitEntity` callbacks into `hurtEnemy` and suppress duplicate post-damage potion rules for callbacks handled by the item override | Melee items with direct target/attacker effects, stack shrink, and fixed durability in `hitEntity` / `func_77644_a` | Source fixture verifies target/attacker effects, true return, stack shrink and hand-aware durability; combat fixture verifies supported callbacks do not also register a `LivingDamageEvent.Post` potion rule while unsupported callbacks retain the event fallback; compiled and runtime verification remain open |

| 2026-12-27 | Prevent supported source `onLeftClickEntity` potion effects from being registered a second time in the global post-damage potion runtime | Melee items with direct PotionInit effects in left-click entity callbacks | Regression verifies a literal-false callback does not also produce a LivingDamageEvent.Post rule; existing `hitEntity` rules remain covered, and the special `dealTrueDamage` consumption path is retained |

| 2026-12-27 | Recover source and straight-line compiled `onLeftClickEntity` while preserving true-means-cancel, direct target/player effects, stack consumption, and exact hand-aware durability | Melee weapons implementing `onLeftClickEntity` / `func_184609_a` | Source fixtures cover true/false, target/player effects, fixed shrink, MAINHAND/OFFHAND identity-based damage, and rejecting conditional callbacks; compiled fixture covers the literal cancel result; helper-delegated compiled bodies and live attack/multiplayer ordering remain open |

| 2026-12-27 | Keep legacy pre-block `onItemUseFirst` separate from post-block `onItemUse` during block-placement emission | Source and compiled weapons whose block placement occurs in the before-block callback | Source and bytecode fixtures verify the emitted `onItemUseFirst(ItemStack, UseOnContext)` override and retained enum result; classes with both callbacks placing blocks are rejected, and live interaction-pipeline priority remains open |

| 2026-12-27 | Recover one unambiguous compiled `EnumActionResult` from the block-use callback/helper body | Compiled `onItemUse` / `onItemUseFirst` block-placement weapons | Synthetic class fixture verifies `EnumActionResult.FAIL` reaches generated `useOn`; mixed enum result sets are rejected, and client/server, offhand, and live block interactions remain open |

| 2026-12-27 | Preserve a single literal legacy `EnumActionResult` after source-backed registered-block placement | Block-use weapons and tools with `onItemUse` / `onItemUseFirst` callbacks that place a registered block and return one fixed enum result | Fixture verifies `EnumActionResult.FAIL` remains `InteractionResult.FAIL`; mixed FAIL branches and live block-use behavior remain open |

| 2026-12-27 | Route direct compiled entity-use potion effects using the actual legacy target/player local slots | Compiled entity-targeted effects in `itemInteractionForEntity` | Bytecode fixture verifies target local 3 vs player local 2, registered effect identity/duration/amplifier, and generated target/player dispatch; conditional callbacks and unfamiliar local layouts remain open |
| 2026-12-27 | Recover fixed compiled entity-use durability damage only when stack/player receiver slots and the constant damage amount are proven | Compiled entity-targeted weapons using `ItemStack#damageItem(int, EntityPlayer)` | Bytecode fixture verifies stack local 1, player local 2, fixed amount, generated `hurtAndBreak`, and SUCCESS result; alternate argument layouts, helper calls, and live offhand/multiplayer behavior remain open |

| 2026-12-27 | Inline simple local void helpers in source entity-targeted item interactions while retaining target/player argument identity | Entity-use items whose `itemInteractionForEntity` callback delegates registered effects or fixed stack shrink to local void helpers | Regression fixture verifies target/player argument substitution, effect routing, exact shrink count and generated interaction; qualified calls, complex arguments, control flow, and live runtime verification remain open |

| 2026-12-27 | Recover straight-line source `itemInteractionForEntity` callbacks into `Item#interactLivingEntity` while preserving the legacy boolean result | Entity-targeted items using direct PotionInit effects, fixed stack shrink, or fixed durability damage | Two regression tests cover target/player effects, shrink and damage, SUCCESS/PASS mapping, and fail-closed conditional callbacks; compiled-only, helper-delegated, and live singleplayer/multiplayer behavior remain open |

| 2026-12-27 | Preserve multiple full-duration completion effects and fixed stack consumption through `finishUsingItem`, including simple source-local void helpers and direct compiled callbacks | Finish-use weapons and consumables with multiple `PotionInit` effects or fixed stack consumption | Source fixtures cover ordered direct effects, helper-delegated effects/consumption, and rejection of conditional callbacks; compiled fixture covers two effects through generated completion; complex branches, compiled helper delegation, and live completion timing remain open |
| 2026-12-27 | Recover direct compiled continuous-use tick and early-release callbacks without flattening bytecode control flow | Compiled charged-use weapons and consumables whose callbacks directly apply registered effects and/or fixed stack consumption | Synthetic class fixtures verify two ordered potion effects in each callback, exact release shrink count, generated finish callback, and rejection of conditional bytecode; helper delegation, countdown branches, and live runtime timing remain open |
| 2026-12-27 | Inline simple source-declared void helpers called by held-use tick and early-release callbacks, substituting simple variable arguments while preserving surrounding guards | Charged/held-use weapons and consumables whose callbacks delegate registered effects or fixed stack consumption to local void helpers | Six regression fixtures cover parameter substitution, nested effect lists, cadence/countdown preservation, helper-delegated stack shrink, and rejection of unsupported helper call/control-flow shapes; overloaded/non-void helpers, helper-local exits, unsupported nested branches, compiled-only helper recovery, and live-world timing remain open |
| 2026-12-27 | Preserve multiple direct potion effects in source-backed held-use tick and early-release callbacks, in source order and behind the recovered literal cadence/countdown gate | Legacy charged/held-use weapons and consumables with multiple `PotionInit` applications in `onUsingTick` or `onPlayerStoppedUsing` | Two regression fixtures verify ordered multi-effect generation, elapsed-tick cadence conversion, literal `timeLeft` gate retention, and exact stack shrink count; compound predicates, helper bodies, compiled-only callbacks, and live-world charging/release verification remain open |
| 2026-12-27 | Generate per-effect NeoForge HUD textures from legacy potion-atlas coordinates, with an icon fallback when the atlas is unavailable or invalid | All registered Lost Infinity potion effects | Tests verify both atlas pages and 18×18 crop pixels, missing/misplaced/out-of-range fallback textures, registry fields, and idempotent event-bus registration; per-effect in-game HUD and multiplayer verification remain open |
| 2026-12-27 | Recover source-backed and compiled projectile area potion effects, binding each compiled effect to its own constructor | Projectile weapons whose impact callbacks apply registered potion effects in a radius | Source fixture verifies helper traversal, radius 6, effect registry ID/duration/amplifier, and generated target application; compiled bytecode fixture verifies two ordered effects and rejects a third constructor without a registered potion field; live-world targeting remains open |
| 2026-12-27 | Recover compiled integer-threshold projectile branches and link compiled Infinity Trident items through registration to emitted launchers | Infinity Trident MK1/MK2 | Actual compiled LIS fixtures verify MK1-to-base-projectile binding, MK1 generated registration and 2.0 launch, plus MK2's essence >=10 chain projectile, low-essence upgraded fallback, and essence reset/handoff; in-game verification remains open |
| 2026-12-27 | Preserve integer-threshold projectile class branches in ordinary item launchers, including branch-local upgrade flags, return metadata, essence transfer and stack reset | Infinity Trident MK2 and source-backed two-variant projectile launchers | Regression verifies full-essence MK2 entity branch and upgraded base-trident fallback with return metadata and essence handoff; compiled-only branch parsing and in-game verification remain open |
| 2026-12-26 | Recover safe `canContinueUsing` predicates from source and straight-line compiled callbacks; emit the modern item override | Legacy items with literal continuation results or simple source same-item checks | Source fixtures cover same-item and literal false; dynamic metadata-sensitive expression is rejected; compiled bytecode fixture covers literal false; generated-world stack replacement/continuation verification remains pending |
| 2026-12-26 | Correct active-use lifecycle method contracts: elapsed `onUsingTick` to remaining-duration `onUseTick`, and early-release `onPlayerStoppedUsing` to `Item#releaseUsing` | Generic legacy charged/held-use item family | Method-dictionary regression assertions verify signatures and countdown distinctions; callback-body discovery/generation, hand switching, and generated-world timing remain open |
| 2026-12-26 | Recover straight-line source early-release effects and fixed stack consumption through `Item#releaseUsing` | Early-release weapon/consumable callbacks with one registered `PotionInit` effect and/or a constant shrink count | Source fixtures verify effect duration/amplifier and exact stack consumption; conditional countdown gates, helper-delegated changes, compiled-only callbacks, and live release timing remain unported/unverified |
| 2026-12-27 | Preserve a single literal remaining-time threshold around the complete early-release action | Held-use weapons/consumables whose `onPlayerStoppedUsing` effect and/or stack consumption is gated by `timeLeft` | Source fixture verifies `timeLeft <= 8` remains guarded in generated `releaseUsing`; compound predicates and mixed/else branches are rejected; runtime release timing remains open |
| 2026-12-27 | Preserve mode-selected projectile launches inside generated held-item wrappers, including each variant's launch parameters and literal volley count | Elementium Bow (Air and Water variants) plus the shared integer-mode projectile-switch family | Source fixture verifies the mode tag, per-case projectile registry/class, velocity/inaccuracy, and eight-shot Water volley; complex branches are rejected and runtime trajectory/mode verification remains open |
| 2026-12-27 | Keep one unique source-linked projectile launch when the item also uses a generated held-item/cooldown wrapper | Single-projectile held weapons, starting with Astral Bow | Source regression recovers Astral Shot's projectile class, launch heading, speed, and inaccuracy; gameplay trajectory and impact verification remain open |
| 2026-12-26 | Recover source `onUsingTick` effects every tick or on a literal elapsed-count modulo cadence; convert elapsed legacy ticks to NeoForge remaining-use duration | Held-use / charge item callbacks with one registered `PotionInit` effect | Source fixtures verify every-tick and five-tick cadence, generated server-side `onUseTick`, and count conversion; other predicates, multiple effects, helper/compiled recovery, hand switching, and runtime charging remain open |
| 2026-12-25 | Start NeoForge active use only when legacy item source/bytecode explicitly calls `setActiveHand` / `func_184598_c` | Charged/held-use item classes with explicit active-hand activation; ordinary right-click items remain immediate | Source and compiled fixtures verify the active-use start call is emitted only for explicit source/bytecode patterns; actual `onUseTick`, early-release, continuation and in-game charge tests remain open |
| 2026-12-25 | Restore static and branch-selected `ItemCooldown` as per-stack timestamp state and a visible cooldown bar | Compiled `ItemSniperOfSelection` and `ItemRayOfSelection`; source-derived `ItemAstralBow`, `ItemRayOfSelection`, and mode-dependent `ItemCometCannon` | Source tests cover static, inherited-default, mode-selected, dynamic and complex cases; existing compiled Sniper/Ray fixtures verify static cooldown paths. Compiled Comet branch pairing and game-world visual, expiry, relog and multiplayer checks remain open |
| 2026-12-25 | Match Unleashing Energy Burst launch to legacy `shootNoVel`: do not inherit the shooter's movement velocity | Unleashing effect and generated `EntityEnergyBurst` projectiles | Source and generated-runtime regression asserts look-direction speed/inaccuracy are retained and shooter delta movement is not added; live-world trajectory and repeated-hit kill verification pending |
| 2026-12-24 | Recover paired-hand IPotionReactive callbacks and run harmful-effect cleanup on NeoForge's effect-added event | Dusk of Eternity (generic source-discovered pattern; Dawn of Eternity partner resolved through source class identity) | Renamed fixture verifies pair/mode/hand guards and rejects an unsupported decoy; generated Java assertions cover server-side harmful-effect selection and removal; live-world verification pending |
| 2026-12-24 | Dispatch IHitReactive held-item and IHotbarHit callbacks for fixed and potion true-damage hits, while suppressing duplicate callbacks in the max-health path | All player-held reaction items; specifically allows Dusk of Eternity's paired projectile ward to run on fixed/potion hits | Generated runtime regression verifies direct/potion dispatch and exactly-once max-health dispatch; CI and gameplay verification pending |
| 2026-12-24 | Replaced continuous held-tick selection with one-step shift-right-click cycling; normalized fractional legacy model thresholds to discrete ordered states | Sword of Selection, Sniper of Selection; generic legacy item-model predicate conversion | Rust generator and resource regression tests added; generated-world visuals and interaction still require runtime verification |
| 2026-12-24 | Corrected generic held-item use result semantics, toggle default initialization, and positive/inverse sneaking gates for source and compiled adapters | All items recovered by the shared legacy held-item scanner; exact registry coverage still requires the LIS item matrix | Source/compiled regression fixtures added; CI and generated-world interaction verification pending |
| 2026-12-24 | Preserve heldTick boolean activation gates and fail closed when source or bytecode boolean reads cannot be mapped to one supported guard | Generic per-stack held-item state updates, including Sniper of Selection's cycling_style-gated counter | Source rejection tests added for ambiguous OR and non-guard reads; compiled Sniper fixture checks its boolean gate; CI and generated-world verification pending |
| 2026-12-24 | Associate a held-tick boolean guard only with a branch that actually performs the recovered integer state mutation | Source and compiled `heldTick` counter updates; unrelated sound/effect boolean branches are excluded | Source and synthetic bytecode fixtures cover unrelated versus state-mutating guards; compiled Sniper fixture remains the real-class regression; CI and generated-world verification pending |
| 2026-12-24 | Extend generic source stack-consumption recovery to prefix decrements and constant subtraction assignments, including delegated callbacks | Legacy right-click, finish-use, and block-use item handlers using stackSize mutation syntax | Source and compiled bytecode fixtures cover `--stack.stackSize` and `stack.stackSize = stack.stackSize - 4` and compiled `putfield` patterns; generated-world verification pending |

| 2026-12-24 | Restrict the compiled inventory-state fallback to straight-line helper bytecode when full interval/guard recovery fails | Compiled legacy item `onUpdate` helpers that mutate stack NBT | Fixtures verify conditional, null-guarded, switch, and empty helper bodies are not accepted by the fallback; CI and generated-world verification pending |

| 2026-12-24 | Preserve both sneaking and non-sneaking requirements in source block use and simple compiled branch layouts | Items whose block-placement interaction is enabled only while sneaking or only while not sneaking | Source fixtures cover positive action branches and early-return guards; synthetic bytecode fixtures cover both branch polarities; generated-world verification pending |

| 2026-12-24 | Preserve explicit empty-stack returns from source and compiled finish-use callbacks | Consumables and finish-use items that return `null`, `ItemStack.EMPTY`, or the legacy empty-stack field | Source and synthetic compiled fixtures verify the generated method returns `ItemStack.EMPTY`; arbitrary replacement-stack expressions remain unsupported; CI and generated-world verification pending |

| 2026-12-24 | Recover constant legacy use animation and maximum-use duration getters for source and compiled item classes | Held-use items using `EnumAction` values and constant charge/use durations | Source and compiled fixtures verify BOW and 72,000-tick duration overrides; charging, `onUsingTick`, and in-game animation behavior remain unverified |

| 2026-12-24 | Fail closed on conditional finish-use callbacks that mix empty-stack and original-stack return paths | Finish-use items with branch-dependent replacement/consumption results | Source and synthetic bytecode fixtures confirm mixed return paths are not normalized to unconditional `ItemStack.EMPTY`; CI and runtime verification pending |

| 2026-12-24 | Require every return path to agree before recovering constant use animation or duration | Source and compiled held-use getter methods with conditional branches | Source and bytecode fixtures reject mixed BOW/BLOCK and 72,000/32 returns; dynamic getters remain unported; CI and gameplay verification pending |


## 8. Dedicated multiplayer weapons — Life Vessel and Puppet Master

These two items require a live two-client server test. Single-player testing is not sufficient.

- [~] **Life Vessel** (lifevessel): the existing runtime supports charge, soul binding, damage redirection, full-health recovery, and charged area discharge. The latest death-event path also sacrifices the bound player to save the vessel owner, restores the owner to full health, and cancels the owner's death. Verify charge gain, binding ownership, damage forwarding, bound-player death cleanup, the sacrifice save, item loss, logout/reconnect, and simultaneous lethal hits with two real clients.
- [~] **Puppet Master** (puppet_master): registry discovery conditionally emits a dedicated runtime. The server selects another player within the source 60-block ray trace, maintains controller/target ownership, routes movement input through registered custom payloads, blocks controlled-player interactions, and releases the pair when the item is no longer held or either player logs out. Verify movement, jump/sneak, view direction, interaction blocking, 60-block/line-of-sight behavior, switching targets, item release, death, dimension change, and multiplayer disconnects with two real clients.
- [ ] Verify clientbound payload registration on both physical sides, controller input validation, server authority, and cleanup under integrated and dedicated-server environments.
- [ ] Add automated/network regression coverage for stale payloads, reassigned targets, invalid controller state, and cleanup after death or dimension change.
