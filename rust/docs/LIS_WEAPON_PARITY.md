# Lost Infinity weapon parity inventory

Last audited: 2026-12-30

This is a source-recovery inventory, not an in-game certification. A weapon is only marked **implemented (source-backed)** when the Rust discovery/generation path and a focused regression test or committed fixture exist. All recovered abilities still require comparison in a generated NeoForge world.

**Universal source reference for every weapon:** [Complete decompiled `item/weapon` package](https://github.com/BlackAstronaut-REAL/modport-examples/tree/main/1.12.2/Lost%20Infinity/Decompiled/lostinfinity-1.16.4.jar_Decompiler.com/xol/lostinfinity/item/weapon) (`modport-examples`, reference-only). This applies to every LIS weapon class, including classes not yet listed in this inventory. The package contains 156 top-level Java files plus 7 nested `data/` and `droid/` files; map support classes separately from registered items.


## Gravitator — launcher covered; projectile field outstanding

- **Gravitator** (`gravitator`) uses the shared source held-item launcher: it fires one `EntityGravityWarper`, retains the per-stack cooldown-bar gate and 500 ms cooldown, and launches with velocity 0.3 and inaccuracy 1.0. A generator regression checks the cooldown wrapper, registered projectile constructor, launch parameters and server-side spawn.
- **EntityGravityWarper** is a zero-gravity projectile whose hit callback discards it. The source-backed tick adapter now scans living entities in a 15×15×15 expanded box, excludes the thrower, adds the source 0.5/0.6/0.5 signed pull vector, and applies divisor-6 max-health damage to targets within 3 blocks every five projectile ticks. The client branch emits three GRAVITY_RING particles per tick at independently randomized ±0.5-block offsets. A dedicated particle type/provider and particle JSON descriptor are emitted with the projectile. CI, resource texture loading, impact behavior, and generated-world gameplay remain to be verified; the weapon stays partial.

## Elementium Bow family — partial source-backed recovery

- **Elementium Bow MK1/MK2/MK3** share `ItemElementiumBow` but carry distinct constructor-defined element limits: four, five, and seven states. The shared Z-key mode handler now advances `elements_data` modulo the stack's `elements_stored` value, initializing that value from the matching `ItemInit` registration when the stack has no limit tag. The launcher preserves the source projectile selection for Air, Water, Earth, Fire, Shadow, Blight, and Plague; Water remains an eight-shot spread volley.
- **Elementium Prime** uses the generic held-item launcher for its eight-shot Prime projectile spread. Its source cooldown is one second.
- These changes have source-level regression coverage only. Projectile impact effects, model-state rendering, cooldown visuals, and generated-world single-/multiplayer behavior remain open; none of these items is marked gameplay-verified.

## Arc Blaster / Arc of the Forbidden — partial source-backed recovery

- **Arc Blaster** (`arc_blaster`) now uses the generic held-item launcher for one `EntityArcBlast` shot (speed 4, zero inaccuracy), with the legacy main-hand-only guard. Its non-simple `ItemCooldown` writes a per-stack 100 ms `ComplexCooldown` while either Arc item is in the offhand, otherwise 500 ms; the shared adapter resolves both offhand classes to registered item paths.
- **Arc Blast** (`arc_blast`) retains its Shocked-dependent direct-hit rules: an already-Shocked target takes 125% max-health damage (divisor 4, multiplier 5) and loses Shocked only after a successful hit; an uncharged target takes 75% (divisor 4, multiplier 3) and receives Shocked for 100 ticks only after a successful hit. The projectile has zero gravity.
- **Arc of the Forbidden** (`arc_of_the_forbidden`) matches the generic `IMaxNullable` radial projectile adapter: its shield reaction emits the radius-five ArcBlast ring. Its `IMaxReducible` hook is also recovered generically: max-health damage mitigation is reduced by 0.25 only while `Item#isBarVisible(stack)` is true (the cooldown window); otherwise this hook adds no reduction. Generated-world timing, reaction cadence, and single-/multiplayer behavior remain unverified.
- These are source and generator regression targets, not in-game certification. Model/renderer, actual collision, effect timing, cooldown display, and reaction cadence still require generated-world testing.

## Ethereal Grasp — source audit; channeling runtime still open

- **Ethereal Grasp** (`ethereal_grasp`) extends `ItemChanneling`, which in turn extends `ItemCooldown` and implements `IHeldTick`. The inherited item starts a BOW-style active-use session with a 72,000-tick maximum; on stop it forwards elapsed charge time to `chargeStop`. Its inherited held callback invokes `chargeTick` only while the exact stack is actively held.
- The weapon's `chargeTick` traces `Entity.class` out to 75 blocks with a 1.5-block ray size and processes every returned entity. It applies divisor-6 max-health damage with the `Aquatic` damage classification to every living entity returned by the ray every 10 charge ticks; pulls targets toward the player's eye at 0.5 strength until they are within the source width-squared × 2.25 hold distance; emits GRASP at each target's midpoint every five ticks; and plays `GENERIC_WEAPON_12` every 30 ticks (PLAYERS, volume 0.7, pitch 0.5).
- The source computes `denom = max(1, 8 - floor(chargeTime / 60))` but never uses it in the subsequent damage call. The tooltip claims a 12.5%-to-100% ramp, but the visible source call is divisor 6 with an Aquatic filter and no multiplier. Preserve the call rather than guessing an intended ramp. The inherited active-use lifecycle and the custom multi-entity pull/damage/particle runtime are not yet emitted; source audit only, not implemented.

## Arc Zapper — partial source-backed recovery

- **Arc Zapper** (`arc_zapper`) is covered by the shared right-click max-health ray adapter: it traces entities out to 45 blocks, deals max-health damage with divisor 10 and a multiplier of one plus the target's existing Shocked amplifier (base one when absent), and applies Shocked for 80 ticks at the matching level only after a successful hit.
- The recovered item cooldown is 100 ms (two 50 ms game ticks). This is source/generator coverage, not generated-world certification; entity-ray targeting, effect stacking, multiplayer attribution, and cooldown timing still need live verification.

## Implemented (source-backed)

| Weapon / family | Recovered behavior | Status |
|---|---|---|
| Elementium Bow MK1 / MK2 / MK3 | Four, five, and seven per-stack selectable modes; Air, Water, Earth, Fire, Shadow, Blight, and Plague launch branches; Water retains its eight-shot volley | Shared N-state IModeSelect and source launch regressions added; impact behavior and generated-world checks remain open |
| Elementium Prime | Eight Elementium Prime projectiles with the recovered speed and inaccuracy profile | Shared held-item launcher regression added; impact behavior and generated-world checks remain open |
| Arc Blaster / Arc Blast | Main-hand-only ArcBlast shot, 100/500 ms offhand-selected cooldown, Shocked-gated 75%/125% max-health damage and success-only effect update | Shared held-item, impact-discovery, and generation regressions added; generated-world checks remain open |
| Arc Zapper | 45-block entity ray, Shocked-amplifier-scaled max-health damage, success-only 80-tick Shocked application, 100 ms cooldown | Shared right-click max-health runtime and source/generator regression already cover the recovered behavior; generated-world checks remain open |
| Avenger | Max-health-scaled melee true damage, lifesteal, kill rewards/cleansing | Implemented; in-game verification pending |
| Life Reaver | Percentage/max-health melee true damage and lifesteal | Implemented; in-game verification pending |
| Abyssal Curse | Compiled-class max-health melee attack discovery | Implemented; compiled fixture test |
| Vitalitus | Player/target health-percentage exchange on hit | Implemented; regression test |
| Multiversal Blade | Ghost-strike true damage against living entities | Implemented; regression test |
| Sword of Selection | Name/group cycling, timed selection and damage behavior | Implemented; regression test |
| Blades of Duality / Convergence | Per-hit mode toggle; Y=100 max-health execution; Y=4 launch; Convergence 15-block area variants | Source-backed discovery/generation tests; server-synchronized launch and model state; generated-world verification pending |
| Cane of Venoms | Bane-mode switching, potion-scaled melee damage and right-click mode behavior | Implemented; regression tests |
| Chain of Venoms | Right-click chain targeting and recovered damage profile | Implemented; regression test |
| Phantom Blade | Teleport/targeting behavior and potion/effect transfer | Implemented; regression test |
| HeadHunter | 200%-max-health player ray, 500-block range, 20-tick cooldown, held-player tracking HUD | Source-backed adapter hits every online server player intersecting the ray; tracker/HUD and multi-target regression coverage; generated-world/multiplayer verification pending |
| Forgefire Pickaxe | Twelve independent Reactive Crystal charge keys, 25-per-crystal / 250-per-material cap, charging-table output, material-specific Starforge ore consumption/drops, and lava-contact transfer | Source and runtime generator regressions now cover the full registered crystal set; in-game verification pending |
| Ranged launcher family | Source-driven bow charge vs click-fire gun classification, launcher/projectile binding and projectile visual separation | Generic support implemented; per-weapon verification pending |
| Melee potion-effect family | Source-driven potion effects applied by melee hits | Generic support implemented; per-weapon verification pending |
| Razor of Infinity | Full-target-max-health true damage and a returning disc with item lock/reset | Implemented; focused regression test; in-game verification pending |
| Cluster Knives | Six-knife volley, randomized four-form selection, and double-damage state | Implemented; source discovery/generation regression tests |
| The Apex | Accumulates pierced targets and applies target-count-scaled max-health damage on block impact | Implemented; focused regression test; in-game verification pending |
| Solar Spear | Consumes the target's Shocked effect and scales true damage by effect level and target max health | Implemented; focused regression test; in-game verification pending |
| Hyper Knuckle | Max-health melee hit and lifesteal; offhand-gated low-health execute, teleport/heal/true damage, EXECUTE_EFFECT sound, and CLAW_MARKS particle | Source-backed adapters and compiled fixture assertions; in-game verification pending |
| Fury of the Feared | Radius-four area damage, target-count scaling, and Particle Trojan exclusion | Core impact path implemented; the available Fury launcher source does not enable the split state (tracked separately under Flurry) |
| Flurry of the Forbidden | Explicitly arms Fear Bomb splitting; after 15 ticks, creates 12 non-recursive child bombs with inherited thrower/trajectory and `GENERIC_POP` | 1.12.2 source-confirmed; source/compiled recovery and generated-runtime regression coverage added; in-game verification pending |

## Partial / needs in-game verification

- **Blades of Duality / Convergence:** the base blade alternates a direct Y=4 launch of attacker/target with a Y>100 max-health execution; Convergence keeps the same mode semantics but applies the launch or execution to the 15-block area. Stack mode and model state are updated together, player launches are synchronized, and cancelled attack events no longer toggle or trigger the ability. Source-backed generator tests cover both real registry IDs; live combat, model transitions, and multiplayer behavior are not yet certified.
- **HeadHunter:** right-click now checks every online server player, applying 200%-max-health true damage to every player AABB intersecting the 500-block ray with 0.3 tolerance, including online players outside the viewer's current dimension. The 20-tick cooldown and held-player position feed/HUD remain shared generated adapters. Single-/multiplayer targeting, HUD alignment, and actual combat still need an in-game pass.

- **Hyper Knuckle:** the compiled secondary right-click hook requires a Hyper Knuckle or Hypercron offhand, traces living targets within 10 blocks, requires the target below one-third health, applies a 10-tick cooldown, teleports to the target, heals to full, and deals twice the target's current health as true damage. Its `EXECUTE_EFFECT` sound (PLAYERS, volume 1.0, pitch 0.8–1.2) and eight `CLAW_MARKS` particles (4 × 1 × 4 spread, ignore-range) are now discovered and emitted with a registered NeoForge particle provider. Generated compilation and in-game behavior still need verification.
- **Fury of the Feared:** its available launcher implementation creates and throws `EntityFearBomb` without calling `setSplitting()`. Keep its ordinary shot non-splitting; the split mode is a separate launch path, not a missing Fury trigger.
- **Flurry of the Forbidden:** the 1.12.2 decompile now confirms `ItemFlurryOfTheForbidden` is the `setSplitting()` caller; its generated launcher arms the source-derived Fear Bomb split profile. The projectile tick waits 15 ticks, spawns 12 children with the original thrower and re-launched motion (1.5 velocity, 20 inaccuracy), plays `GENERIC_POP`, and removes the parent. Children are intentionally not armed. Focused source-pattern and generated-code regressions cover the adapter; generated-world runtime verification remains pending. Fury of the Feared shares the projectile but does not call `setSplitting()`, so its ordinary shot remains non-splitting.
- **Infinity Trident / Infinity Trident MKII:** both compiled projectile impact and return profiles are emitted. MK1 deals 90% max-health true damage and returns the original trident; MK2 deals 100% max-health Aquatic true damage, collects nearby valid targets within 15 blocks, and chains sequentially. MK2's 10-essence attack uses the MK2 chain projectile and consumes the stored essence; below 10, it uses the upgraded base projectile and returns the remaining essence to MK2. Both use the shared empty_data lock, 3.5-block return distance, 0.1-to-1.5 acceleration, and zero gravity. The generic return adapter now binds a unique ID to the exact thrown stack, avoiding unlocking a duplicate copy, and exits the tick after a return is completed so it cannot issue the item twice. Generated-world hit/chain/return, visuals, death/relog, and multiplayer checks remain open.
- **Astral Bow and other recovered bows/guns:** launcher classification and projectile binding have regression coverage, but individual charge timing, ammo, projectile models, impact effects, and sounds still need in-game checks.
- **All entries above:** regression tests establish discovery/generation behavior, not complete gameplay parity. Check activation gates, cooldowns, target selection, damage, potion effects, animations, and multiplayer behavior.

## Remaining candidates and partial adapters

The seven candidates below remain on the audit list. New adapters are deliberately marked partial until their full source behavior and generated NeoForge runtime are covered:

- **Sabre of the Pickle Lord** (`ItemPickleSabre`): the `IHotbarDeath` save is discovered and emitted (20-second gate, full heal, capped `PickleStacks` gain, and `MAGIC_WEAPON_14` death-save sound). The 200% max-health melee hit uses the existing damage path. A compiled-only adapter recovers the 45-block `EntityPickleMan` trace and 20-second right-click cooldown, then applies +2.5% max-health true damage per stack, +0.2 scale per stack, and one extra life per stack. The successful buff plays `GENERIC_WEAPON_1` (PLAYERS, 0.7 volume, 0.7–1.3 pitch). Pickle Man's melee follow-up now applies the recovered half-max-health damage after the natural hit when the target survives, with `GENERIC_WHACK` and `SWEEP_ATTACK` effects. Compiled fixtures and discovery/generation regressions cover these paths; runtime/multiplayer verification remains pending.
- **World Splitter** (`ItemWorldSplitter`): a compiled-only summon/aura adapter now recovers the 40-block block trace, 22-second cooldown, and owned `EntityTotemSplitter` spawn. Its source-backed aura uses a 20-block radius every 7 ticks, refreshes 10-tick Phased, Intangible, and Ultraheavy III effects, excludes the owner and creative players, and expires after 400 ticks. The compiled tick adapter now also recovers the `INFUSER` sound at 40-tick intervals, its `BLOCKS` category, 1.5 volume, and 0.5–1.5 randomized pitch; aura and sound intervals execute independently. Compiled fixture and generation assertions cover both. No explicit particle call appears in the recovered entity tick method; generated-world runtime verification remains pending.
- **Sword of Selection** (`ItemSwordOfSelection`): the four recovered name-prefix groups gate its melee hit; qualifying hits deal the source-derived max-health damage. Ordinary right-click toggles the recovered `cycling_style` flag; while enabled, the held stack advances one group every five player ticks. The shared runtime normalizes the saved index to the four discovered groups and repairs CustomModelData while cycling is paused, with the recovered cycle sound. In-game model/interaction verification remains open.
- **Sniper of Selection** (`ItemSniperOfSelection`): the compiled shot adapter covers the 100-block trace, 150% max-health damage, 50-tick cooldown, and four prefix groups. The recovered `takeawayNumLives(4)` call feeds the generated selection-hit path, replaying four deaths through the shared MultiLife event handler after a qualifying hit. Its `IModeSelect` toggle remains on the shared mode-toggle path; while enabled, the held stack advances one group every five player ticks and updates CustomModelData from the same four-group selection, including while paused, with its `GENERIC_WEAPON_3` cycle sound (MASTER, volume 1.5, pitch 0.9–1.1). Generated-world model overrides and in-game parity remain unverified.
- **Ray of Selection** (`ItemRayOfSelection` / `EntitySelectionLaser`): the projectile path carries the selected `characters_data` group from the item into the shot, applies the four original name-prefix patterns on impact, retains the 150% max-health hit, and disables projectile gravity. The firing cue (`LASER_WEAPON_4`, PLAYERS, volume 1.0, pitch 1.0) is recovered by the generic held-item sound scanner, including the legacy player-sound overload without an explicit category. The client trail emits four `LASER_FIZZLE` particles per tick from the source projectile bounds, using the imported texture and a registered particle provider. Source/compiled discovery and generator regression tests cover recovery; generated-world runtime verification remains pending.
- **Blade of the Forbidden** (`ItemBladeOfTheForbidden`): a source-backed two-mode area adapter and regression test cover the 25 × 15 × 25 area. Purple sets nearby living entities to the lowest nearby health (including the wielder in the minimum); Red applies the source's missing-health-derived max-health multiplier. The tooltip's stated 200% ceiling does not line up with recovered arithmetic, so the code expression is preserved. Purple now emits `QUANTUM_MARK` (2 × 1 × 2 spread, 10 particles, ignore-range) and `GENERIC_POP`; Red emits `GENERIC_WEAPON_7`. Both sounds use PLAYERS, 0.7 volume, and 0.7–1.3 pitch. Mode input is routed through the shared IModeSelect Z-key payload; the dedicated area ability no longer adds a competing shift-right-click toggle. Generated compilation and in-game verification remain outstanding.
- **Incarnation of the Knife**: the language entry describes a Nonexistence boss-room unlock / knife icon, and no matching weapon class exists in the weapon package. Treat this as progression content, not an unimplemented combat weapon, unless a separate source class proves otherwise.
- **Rapier of Revenge** (`ItemRapierOfRevenge`): the `IHotbarDeath` save remains source-backed (33-second reset, full heal, 400-tick Racing Heart, and `MAGIC_WEAPON_14` death-save sound). The melee adapter switches to 80% max-health true damage when the saved `lastUse` timestamp is within one-third of the 33-second cooldown (11 seconds); ordinary hits retain the 80% max-health damage branch. In-game verification remains outstanding.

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
- `0e5f634`, `32c1e60`, `b196152`, `af2116c`, `b793710`, `78e34e1`, `c5c5c2a`, `81fd4c1`, `d6e9bef`, `dffdb43`, `5bf5490`, `6dcc19c` — restored compiled Pickle, Hyper Knuckle, and shared legacy particle effects, with source-backed sound profiles
- `220a074`, `9f729f5`, `3860404`, `cf706c9`, `c922f68`, `53b8906`, `8ab2261`, `0c6fda4` — restored Blade of the Forbidden mode-specific sounds and Quantum Mark particles
- `417c8b4`, `96c52fe`, `e63aa5e` — recovered source/compiled Sniper selection-cycle sound and added generator assertions
- `f898a75` — fixed the generated death-save sound import


## Compiled projectile impact and reaction follow-up (2026-12-13)

- Compiled-only projectile classes now have two conservative block-impact paths. Straight-line handlers retain the single-distinct-target fallback. Branch-aware recovery also supports independent forward `IF_ACMPNE` fall-through checks and `IF_ACMPEQ` taken blocks that rejoin through a forward `GOTO`. Each matching region is scanned separately, preserving its own registered `BlockInit` or vanilla `Blocks` target, one or more `ItemStack` rewards, per-stack literal counts, `EntityItem` spawn, and block-removal behavior. It supports the one-, two-, and three-argument legacy `ItemStack` constructor forms where the count is a recoverable constant. It does not yet infer arbitrary branch shapes, dynamic counts, or multi-target relationships from unstructured control flow; those cases remain partial rather than receiving a guessed block/drop cross-product.
- Compiled supermutation AI recovery now also captures the original `EntityAIFloatAttack` default delay from the common constructor overloads (four-argument and extended sound overloads), or uses the legacy 20-tick default for the short constructor. Dynamic/unresolved delays are left unset; the recovered value is the pre-mutation baseline, separate from the mutation-scaled delay expression.
- Compiled registry field mappings are merged into the same unambiguous registry map used by behavior scanners, so fields that exist only in bytecode can resolve to registered block/item IDs. Duplicate field names remain unresolved when they map to multiple registry IDs.
- `IConditionalDamage.canBeDamaged` source predicates now recognize both `attacker == owner` and `owner == attacker` operand order. `IEntityReactive.hitEffect` source recovery likewise recognizes scalar multiplication with the incoming damage on either side of the multiplier. The compiled `hitEffect` evaluator also recognizes a constant placed before the incoming-damage load in bytecode (`constant * damage`), not only the constant-last form.
- The compiled impact fallback recognizes world-spawn calls owned by both `World` and `WorldServer`, and refuses to invent block/drop cross-products when multiple distinct block references are present.

These paths have focused source/bytecode regression coverage. They are not gameplay-certified; generated NeoForge compilation and comparison in a live world are still required.

## Completion rule

Move a candidate into **Implemented (source-backed)** only after the behavior is recovered from the compiled/decompiled/source class, emitted by the generic Rust porting path, and covered by a focused regression test. Move it to **Verified in-game** only after testing the generated NeoForge port against the original mod. Avoid item-name-specific hardcoding when the behavior can be recovered generically.


## Projectile block-impact follow-up

The source-backed projectile impact adapter now retains multiple block targets and reward stacks per impact branch, supports vanilla `Blocks.*` and mod-registered `BlockInit.*` targets, carries constant `ItemStack` counts, and preserves whether the original impact removes the block. Right-click block interactions also retain constant reward-stack counts. Compiled-only recovery and generated-world verification remain separate follow-ups.


## Block-use and special-harvest follow-up

The generic 1.12.x block-use adapter now retains multiple independent item rewards and their stack sizes, emitting each reward before the original block replacement/removal. The `ISpecialHarvest` adapter also preserves offhand-only tool checks, damages the matching equipment slot, recognizes constant and randomized inclusive harvest counts (including both common `nextInt` expression orders), and retains weighted replacement chances from integer comparisons and floating-point thresholds. Hotbar-reactive minion targeting now recognizes fireball shooter-owner paths as well as throwable and arrow owners.

These behaviors have focused Rust scanner/generator regression tests. Generated NeoForge compilation and in-game parity verification are still required before marking the behavior gameplay-verified.


## Block-use and special-harvest follow-up

The generic 1.12.x block-use adapter now retains multiple independent item rewards and their stack sizes, emitting every reward before the original block replacement or removal. The `ISpecialHarvest` adapter preserves offhand-only tool checks, damages the matching equipment slot, recognizes constant and randomized inclusive harvest counts in both `base + nextInt(n)` and `nextInt(n) + base` forms, and retains weighted replacement chances from `nextInt(n) == 0`, `nextInt(n) < k`, and floating-point random checks. Harvest blocks with a custom quantity method whose return expression is not understood remain partial rather than defaulting to a guessed stack size. Hotbar-reactive minion targeting also recognizes fireball shooter-owner paths alongside throwable and arrow owners.

Focused scanner and generator regression tests cover the recovered patterns. Generated NeoForge compilation and in-game parity verification are still required.


## Compiled scalar combat-expression follow-up

Compiled combat recovery now evaluates affine return expressions from `IEntityReactive.hitEffect`, preserving both the incoming-damage multiplier and additive offset, as well as constant arithmetic used by `IKnockbackImmunity.getKnockbackResistance`. The evaluator covers integer, float, and double add/subtract/multiply/divide/remainder, unary negation, primitive numeric conversions, and inherited callback implementations resolved through compiled superclass chains. Damage multipliers can be recovered when the constant expression appears before or after the incoming-damage load; damage divided by a computed constant is supported, while the nonlinear reciprocal form (constant divided by damage) remains unsupported. Focused fixtures cover both operand orders, computed divisors, negative scalar returns, wide constants, JVM integer division/remainder, exact incoming-damage local-slot matching (unrelated float locals are rejected), and conservative rejection of callbacks with multiple return paths.


## Source scalar-expression follow-up

The generic source scanner now also evaluates constant-only arithmetic and affine expressions in scalar combat callbacks, including when the interface and callback are inherited from a source superclass. `IEntityReactive.hitEffect` accepts and emits a full affine transform of incoming damage (multiplier plus additive offset), including parenthesized constants, addition/subtraction, constant multiplication, and division by a nonzero constant. `IKnockbackImmunity.getKnockbackResistance` accepts constant arithmetic with Java numeric suffixes and exponent notation. Primitive numeric casts are handled with Java precedence, including the distinction between casting an integer expression after division and casting before division. Calls, unknown fields/symbols, variable denominators, and nonlinear products remain unsupported rather than guessed. Focused source fixtures cover both multiplier operand orders, computed constants, cast precedence, and rejection of reciprocal damage.


Compiled `canBeDamaged`, `hitEffect`, `getKnockbackResistance`, and `IOwnerReactive` callbacks now resolve through superclass chains. Compiled owner-callback support checks are scoped to each callback method, so a miss-handling invocation in an unrelated helper cannot suppress an unsupported-callback warning.

Owner-linked minion callbacks and summon replacement no longer depend on the player being within 128 blocks of a minion. Damage interception and duplicate/despawn checks search all entities currently loaded in the player's `ServerLevel`; per-player-tick follow/position updates retain their bounded local query to avoid turning every tick into a full-world scan. Unloaded entities are not included by this lookup, so this remains loaded-world parity rather than a persisted global minion index.

Tracked-item minions also now retain the base `EntityMinion.isStillHoldingItem` behavior: on the server owner tick, a minion with a tracked summon item is discarded once that item is no longer present in the owner's main inventory or offhand. This applies to non-command follower minions as well as the command-minion path.

Minion target validation now mirrors LIS `EntityMinion.validateTarget`: it rejects generated `EntityImmaterial` descendants, the owner itself, dead/removed entities, creative/spectator players, same-owner `OwnableEntity` pets, and other owner-tagged minions. The modern owner check uses `OwnableEntity.getOwnerUUID()`.


## Item lifecycle stack-consumption follow-up

Source and compiled item callbacks now preserve constant stack-consumption amounts across right-click use, finish-use, and block-use handlers, including calls delegated through private helper methods. Generated NeoForge adapters emit the recovered count instead of unconditionally shrinking one item. Conflicting literal counts or runtime-computed amounts remain conservative and use the existing single-item fallback; they are not treated as exact recovery. Regression fixtures cover delegated right-click consumption of five items, compiled right-click consumption of three, finish-use consumption of two, and block-use consumption of four.



## Block-use activation guard follow-up

Source and compiled `Item#useOn` recovery now retains the legacy requirement that the player be sneaking before a block-placement action is accepted. The generated NeoForge handler checks the player before setting the block, while preserving the recovered block identity, air guard, and literal stack-consumption count. Focused source and compiled fixtures cover the negative-sneak guard; unsupported inverse conditions remain unported rather than guessed.


## Held-item state tick follow-up (2026-12-24)

The shared source and compiled held-item scanners now recover per-stack integer/boolean state changes from heldTick, including interval scheduling and a read-only boolean activation gate. For the compiled Sniper of Selection fixture, the characters_data increment remains gated by cycling_style and runs on its recovered five-tick interval. A guard that uses an unsupported, ambiguous, or non-literal boolean read is rejected instead of emitting the state mutation unconditionally. Source regression fixtures cover ambiguous OR conditions and boolean reads that are not actually guards. These checks establish conservative discovery behavior; they do not certify the generated item's in-game behavior.


## Legacy stack-size mutation follow-up (2026-12-24)

The source-backed stack consumption scanner now recognizes three stack mutation families: `stackSize--`, prefix `--stack.stackSize`, and constant subtraction assignments such as `stack.stackSize = stack.stackSize - 4`, in addition to `shrink`/`func_190918_g`. Prefix decrements and constant subtraction counts are preserved across the existing right-click, finish-use, and block-use adapters, including helper-delegated calls. Dynamic subtraction, conflicting branch-specific counts, and unsupported expressions remain conservative rather than guessed. The compiled scanner now also recognizes `getfield stackSize; constant; isub; putfield stackSize` bytecode when the same integer field is read and written, while rejecting unsupported field writes. Focused source and synthetic bytecode fixtures cover the new forms; generated-world behavior remains unverified.


## Held-tick boolean guard correlation follow-up (2026-12-24)

Source recovery now associates a read-only boolean condition with an integer state update only when that condition's branch contains the matching integer-tag write, or is an early-return guard that protects a later write. A boolean condition used for an unrelated sound/effect is ignored instead of becoming the counter's activation condition. Compiled bytecode recovery applies the same rule by following the conditional branch target and checking the branch's action path for the matching integer-tag write. Fixtures cover unrelated sound gates and actual state-mutating branches; compiled Sniper source-class coverage remains the real bytecode regression. Generated-world behavior remains unverified.


## Compiled inventory fallback safety (2026-12-24)

When the full compiled inventory/held-state parser cannot reconstruct an `onUpdate` callback's conditions, the secondary state-discovery fallback now accepts only straight-line bytecode. Conditional branches, null checks, switches, jumps, and empty call graphs are rejected rather than emitting an unconditional every-tick NBT mutation. This fallback remains available for simple unconditional updates; guarded/interval-driven compiled callbacks must use the full instruction parser or remain unported. Regression fixtures cover direct conditional and null-guard branch opcodes. Gameplay behavior remains unverified.


## Block-use sneaking polarity follow-up (2026-12-24)

The shared `useOn` recovery now preserves both `requires_sneaking` and `requires_not_sneaking`. Source recovery distinguishes a sneaking check whose branch performs the placement from an early-return guard that blocks placement, so `if (player.isSneaking()) return false; placeBlock()` becomes a non-sneaking-only interaction. Compiled recovery handles the straightforward branch-fallthrough layout for both `IFEQ` and `IFNE`; more complicated branch layouts remain unported rather than guessed. Generated NeoForge useOn now emits the corresponding guard. Source and synthetic bytecode fixtures cover both polarities; actual item gameplay remains unverified.


## Finish-use empty-stack return follow-up (2026-12-24)

The shared source and compiled finish-use adapters now distinguish an explicit empty-stack return from returning the input stack. Source recognizes `return null`, `return ItemStack.EMPTY`, the legacy empty-stack field, and `ItemStack.empty()`. Compiled recovery recognizes `aconst_null; areturn`, the empty-stack static field followed by `areturn`, and the static empty factory result. Generated `finishUsingItem` now returns `ItemStack.EMPTY` for these cases, including callbacks whose only recovered behavior is returning an empty stack. Other replacement-stack transformations remain unported. Regression fixtures cover source and compiled null-return paths; generated-world behavior remains unverified.


## Held-use animation and duration follow-up (2026-12-24)

The shared item adapter now recovers constant `getItemUseAction` / `func_77661_b` / `getUseAnimation` enum returns and constant `getMaxItemUseDuration` / `func_77626_a` / `getUseDuration` return values from source and compiled classes. Supported legacy enum values map to NeoForge `UseAnim` values (`NONE`, `EAT`, `DRINK`, `BLOCK`, `BOW`, plus compatible `SPEAR`/`CROSSBOW` values). Generated items emit `getUseAnimation(ItemStack)` and `getUseDuration(ItemStack, LivingEntity)` overrides only when a constant is recovered. Dynamic/stack-sensitive getters and `onUsingTick` firing behavior remain unresolved. Source and compiled fixtures cover a bow animation and 72,000-tick duration; generated-world charging and animation remain unverified.


## Finish-use return-path safety follow-up (2026-12-24)

Explicit empty-stack return recovery now requires every return value in the source callback, or every compiled ARETURN value in its bytecode, to be an understood empty-stack expression. A method that returns empty only on one branch and returns its input/replacement stack on another is rejected rather than emitting an unconditional ItemStack.EMPTY. This is intentionally conservative; path-sensitive replacement-stack result recovery remains future work. Source and synthetic bytecode fixtures cover mixed returns.


## Held-use getter return-path safety follow-up (2026-12-24)

Constant use-animation and duration recovery now validates every return path rather than taking the first return expression. Source methods must return the same supported enum constant on every return and the same integer duration on every return. Compiled methods must have matching constant values immediately before every `ARETURN` or `IRETURN`; mixed values, local/stack-dependent returns, and computed expressions are rejected. Regression fixtures cover conditional BOW/BLOCK and 72,000/32 branches in source and compiled forms. This prevents a dynamic/conditional getter from being flattened into an unconditional constant; generated-world use animation and charging remain unverified.


## ISummon cooldown cleanup follow-up

- **Andromeda** (`andromeda`): generic summon recovery now captures the source's cooldown-visible `else if (!world.isRemote) despawnPrevious(player)` branch. A use during cooldown releases the existing owner-bound summon instead of silently leaving it active. The successful path uses the shared summon runtime with the recovered 5,000 ms inherited cooldown and tracked item/hand/slot binding. The Andromeda Controller's 60 segments, CHARGE/TRACER attack cycles, targeting/chaser behavior, Aquatic true-damage attacks, and multipart rendering remain unported.
- **Abyssal Lantern** (`abyssal_lantern`): its regular summon/despawn path remains distinct. The new cooldown branch is not enabled because its source has no cooldown `else` branch. Crabulon's trap AI, owner-orbit movement, ground-contact survival, and visuals still need dedicated work.

Generated source/generator regression coverage exists for the cooldown cleanup branch. Live summon, cooldown timing, owner tracking, and entity behavior still require generated-world verification.

## Vampyreon armor life-drain aura — normal and Prime

The full-set aura adapter keeps the two source implementations separate.

- **Vampyreon (normal):** every 10 ticks, drains only other players inside a 4×4×4 box for 1/20 of their maximum health. The wearer heals 2% of max health per eligible player, capped at 10% per cycle. The inherited armor-active gate disables this bonus while Nullified is active; the helmet's `setBonus` boolean also disables it when present and false (an absent tag remains enabled).
- **Vampyreon Prime:** every 10 ticks, drains living entities in a 25×15×25 box except the wearer and EntityImmaterial. Above 50% wearer health it uses divisor 8, heals 2% per target and caps at 25%; at or below 50% it uses divisor 4, heals 5% per target and caps at 50%. Each eligible target independently has a 50% chance to emit both two-count CLAW_MARKS and BLOOD_DROP particle bundles (2×1×2 spread, half-height origin, ignore-range). The two generated hit-particle render sizes are reduced to 20%; emission counts, chance, spread, and armor damage remain unchanged.
- Source recovery, generated filters, Nullified suppression, the inherited helmet `setBonus` gate, and Prime particle registrations have regression coverage. Generated-world damage balance, cadence, and particle visuals still need in-game verification.

## Dryad's Grip

- **Dryad's Grip** (`dryads_grip`) now retains its source mode gate in the shared projectile launcher even though only one branch creates a projectile. In mode 0, `EntityDryadsGripAttack` now stops on block impact, applies Tethered for 400 ticks to non-owner living entities in the source 30×30×30 bounds, and grows the source Nitro tree (five trunk blocks followed by the 37 leaf positions, placing up to two leaves per tick). The tree projectile stores its position and growth cursors so a world save/reload does not restart or duplicate the tree. Mode 1 remains the existing alternate detonation path and is deliberately not handled by the projectile launcher. Generated-code tests cover the branch gate and tree/tether/persistence contract; live-world tree placement and alternate-fire regression remain unverified.

## Dedicated multiplayer items — Life Vessel and Puppet Master

Two items in the universal source package are explicitly multiplayer features and now have dedicated NeoForge runtime paths.

- **Life Vessel** (ItemLifeVessel, registry lifevessel): charge and bound-player UUID/name are stored on the stack. The generated item subclass routes the original left-click callback to the binding handler; right-click heals to full and shift-right-click applies the 70%-max-health area attack. The custom max-health pipeline charges by 50% per max-health fraction while unbound and forwards custom max-health hits while bound, without replaying the target's held/hotbar hit hooks. A temporarily offline target no longer clears the binding; the owner takes that hit normally and forwarding resumes after reconnect. Failed forwarding also falls back to damaging the owner; the binding clears only after a successfully applied lethal redirect. Ordinary damage and owner death are not intercepted. Generated tests cover stack/tooltip/registration/damage hooks; live reconnect/two-client gameplay remains unverified.
- **Puppet Master** (ItemPuppetMaster, registry puppet_master): server selection uses the source 60-block view trace with block occlusion and exclusive controller/target maps. Each pairing receives a unique session ID carried by state and movement payloads; the server validates current session and reciprocal ownership before forwarding input, while clients reject stale state/input and reset input caches on reassignment. Controlled-player use is blocked; item release, death, dimension change, and disconnect clean up both sides. Regression tests cover session validation and stale-packet handling; two-client movement/latency and dedicated-server gameplay remain unverified.

Generated-code tests and smoke compilation do not certify actual multiplayer gameplay. Keep two-client acceptance status partial until a real NeoForge 1.21.1 session exercises the full lifecycle.

## 2D and 3D item-model / blockstate resource follow-up — 2027-01-01

- Legacy blockstate migration now changes the no-property `normal` variant to the modern empty key and repairs model IDs that omit `block/` only when a matching file exists under `models/block`. This covers source crop/plant stages and simple cube blocks without guessing model paths.
- Element-based item models retain their geometry and named texture slots (for example UV atlas key `0`); the flat item-sprite fallback is skipped for models with actual `elements`.
- Flat mode overrides can now provide the root sprite's fallback `layer0` texture without making the root model inherit from its own child variant. This avoids circular parent chains in the 2D Dawn/Dusk mode models.
- The LIS reference archive includes stage textures/models for Emberleaf, Gloglobes, Moon Flower, Space Pickle, Killer Vine, plus the powered/unpowered Crystallized Soil and Empty Hivenite textures. Killer Vine's particle texture is also present; reproducing its bespoke tile-entity vine renderer remains separate.
- The Starforge Teleporter source model points at `lostinfinity:blocks/starforge_teleporter`, but the available reference asset tree contains no matching PNG and the decompiled `BlockInit` has no corresponding teleporter block registration. This asset remains unresolved rather than receiving a guessed substitute.
- Regression tests cover blockstate migration, preservation of 3D geometry/UV maps, and flat override fallback. Generated NeoForge compilation and in-game asset/model verification are still required.
