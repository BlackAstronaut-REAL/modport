# Lost Infinity mob parity

Last audited: 2026-12-22

This file tracks recovered mob behavior separately from weapon parity. A generic
AI-goal mapping means the source/bytecode scanner can preserve that task when it
appears in an imported mod; it does **not** imply that every LIS mob uses the
goal, nor does a unit test establish live-world parity.

## Newly supported generic AI goals

The NeoForge 1.21.1 entity emitter now translates these ten additional legacy
AI task names into supported target goals. Constructor values are preserved
where the source recovery supplies them.

| Legacy task name(s) | Generated 1.21.1 goal | Recovered values |
|---|---|---|
| `EntityAIBreakDoor` / `BreakDoorGoal` | `BreakDoorGoal` | Optional break-time constant; Hard-difficulty gate |
| `EntityAIFollowMob` / `FollowMobGoal` | `FollowMobGoal` | Speed, stop distance, follow radius |
| `EntityAIFollowBoat` / `FollowBoatGoal` | `FollowBoatGoal` | Pathfinder mob |
| `EntityAIRestrictSun` / `RestrictSunGoal` | `RestrictSunGoal` | Pathfinder mob |
| `EntityAITryFindWater`, `EntityAIFindWater` / `TryFindWaterGoal` | `TryFindWaterGoal` | Pathfinder mob |
| `EntityAIBreathAir` / `BreathAirGoal` | `BreathAirGoal` | Pathfinder mob |
| `EntityAIStrollThroughVillage` / `StrollThroughVillageGoal` | `StrollThroughVillageGoal` | Search interval |
| `EntityAIMoveBackToVillage` / `MoveBackToVillageGoal` | `MoveBackToVillageGoal` | Speed and recovered no-action-time flag |
| `EntityAIOcelotAttack` / `OcelotAttackGoal` | `OcelotAttackGoal` | Mob |
| `EntityAIClimbOnTopOfPowderSnow` / `ClimbOnTopOfPowderSnowGoal` | `ClimbOnTopOfPowderSnowGoal` | Mob and current level |

These are generic `Mob` / `PathfinderMob`-compatible goals, so they can be
attached to generated custom entities without lying about their vanilla entity
subtype. Typed goals such as Creeper, Wolf, Horse, Dolphin, Raider, and Iron
Golem goals remain unsupported unless the generated class implements the
required subtype or interface.

### Regression coverage

`maps_ten_additional_generic_legacy_mob_goals` checks all ten mappings,
including optional door-break timing, village intervals, follow distances,
and the `MoveBackToVillageGoal` boolean. The generated source still needs
NeoForge compilation and in-game comparison.

## Entity-target resolution

The generic AI target mapper now resolves 20 more vanilla target classes:
Cave Spider, Silverfish, Endermite, Phantom, Drowned, Husk, Stray, Wither
Skeleton, Vex, Evoker, Vindicator, Pillager, Ravager, Shulker, Piglin,
Piglin Brute, Hoglin, Zoglin, Strider, and Llama.

For imported modded entities, target selectors now resolve the discovered class
to its generated `Converted...` entity class. This matters for tasks such as
`EntityAINearestAttackableTarget`, `EntityAIWatchClosest`, and
`EntityAIAvoidEntity`: a target of `EntityDeviantPiglin` no longer becomes
every living entity. A custom target that is not registered in the input graph
continues to use the conservative `LivingEntity` fallback.

Regression coverage asserts all 20 vanilla mappings, a registered LIS-style
custom entity target, and the unregistered-custom fallback.

## Existing LIS mob work

| Area | Current source-backed coverage | Remaining verification |
|---|---|---|
| Entity AI | Recovered goal registrations, inherited selectors, target tasks, mutation-scaled ranged cadence, ten additional generic goals, 20 additional vanilla/custom target mappings, inherited tameable/breedable categories, fixed compiled max-health mob attacks (including Droid Boss's 1/20 hit), and inherited hostile-player fallback alongside specialized prey targets | Compare target selection, priority conflicts, navigation, and custom goals in-world |
| Multi-life | Dynamic life limits, persistent mutation state, owner-reactive life removal, final-life transitions, final-death spawn/effects and fixed item drops; compiled Ozor 150-life + arena-card drop and Vycellia 100-life caps are regression-tested | Exercise full life reset/consumption and multiplayer behavior |
| Ozor boss | 150-life lifecycle and arena bounds are recovered; bytecode confirms three laser modes, a timed illusion phase, 12 arena decoys, and decoy fade cleanup | Implement and verify laser cadence/projectiles, phase transition, decoy spawn/fade, and protection timing |
| Droid Boss | Compiled 1/20 max-health melee hit; form-0 death creates twelve form-1 copies at recovered arena positions; final form-1 death spawns registered Urogo | In-game lifecycle and multiplayer checks; Urogo's internal form setter remains a separate recovery item |
| Vycellia | Easy-mode default, 350-tick no-gravity hover stage, 500/250-tick deviant-spider waves, 30-tick Spider Blast and 4-tick Gloom Spell cadence; hard-mode 400/150-tick minion waves, 150-tick stage swaps, 15-tick/3-tick attacks, 15-spider cap and initial spider cleanup | Hard-mode visual size growth and live attack/projectile impact checks |
| Deviants | Synced/persisted mutation stage 0–3; explicit Supermutation Rod stage-0 to stage-1 action; no health-threshold auto-promotion; source-backed stage-3 loot-table selection; mutation attack scaling and supermutation movement/ranged behavior | Verify each stage's actual source transitions, model, attributes, attacks, sounds and particles in-world |
| Drops | Generic entity loot-table field recovery; separate deviant/supermutant table IDs; 1.12 asset loot tables migrated into 1.21.1 datapack paths and JSON functions/number providers translated | Audit every LIS entity table and compare random counts, looting, conditional drops and live death drops |
| Special interactions | Deviation/analyzer items, entity inputs, Pickle Man buff, World Splitter summon/aura, special harvesting and block interactions | Live cooldown, range, ownership, and multiplayer checks |
| Spawn rules | Explicit dimension, peaceful-mode, and one-in-N predicates | Biome placement and spawn-rate comparison |


## Supermutation stages and mob loot tables (2026-12-30)

Deviant mutation state is a synchronized integer in the range 0–3 and is persisted
with the entity. The source Supermutation Rod promotes an eligible stage-0 deviant
to stage 1; prime deviants reject that operation. The source `EntityMultipleLives` base has an empty
`updateLifeAction()`, so losing a life does **not** advance mutation. Stage 2/3
must come from another source action or persisted entity state; no automatic
stage-1-to-stage-2/3 transition is present in the generic multi-life lifecycle.
The entity renderer selects the matching stage texture, and the entity's default
loot table selects the separate supermutant table only when mutation is 3.

The entity's source-backed default loot table is recovered from its loot-table
registry field. Deviants use the normal table for stages 0–2 and select their
separate supermutant table only at stage 3. Other mobs retain their recovered
fixed default table when an explicit registry-backed override is found.

Legacy Forge resources under `assets/<namespace>/loot_tables/` are moved to
`data/<namespace>/loot_table/`. Migration rewrites item and function IDs,
adds the entity loot-table type, converts min/max number providers to
`minecraft:uniform`, and translates `looting_enchant` to
`enchanted_count_increase` with the Looting enchantment. Source recovery,
generated-code tests and resource migration have regression coverage; in-game
stage-by-stage and drop/looting comparison remains outstanding.

## Arena-backed boss protection

Compiled-only recovery now recognizes the source pattern used by an arena boss:
a count helper queries living entities inside an entity-defined AABB and
counts the registered `EntityDeviantSpider` and `EntityDeviantCaveSpider`
types. An immunity helper applies the legacy `PROTECTED` effect for 11 ticks
while that count is nonzero.

For `EntityVycellia`, the recovered arena corners are `(-3, 60, -149)` and
`(52, 85, -36)`. The generated NeoForge guard queries living entities in those
exact block bounds (max corner expanded by one block) and cancels the shared
`true_damage` path only while either registered LIS deviant spider remains in
the arena. Ordinary vanilla damage is intentionally not blocked by this adapter.

A fixture-backed regression test checks the recovered entity, arena coordinates,
both minion classes and registry IDs, generated event handler, and true-damage-only filter. In-game
boss timing and arena occupancy still need verification.

## Next recovery targets

- Continue the remaining LIS boss audit on `EntityOzor` for custom laser impact behavior,
  phase transitions, attack scheduling, protection timing, and death hooks. Vycellia's
  tick-stage and attack scheduler is now emitted from the compiled fixture.
- Audit `EntityMultiLivesTameable` and its descendants for owner, sit, follow,
  and tame-state edge cases.
- Expand compiled-only AI recovery only when constructor arguments and target
  selectors can be resolved unambiguously.
- Recover remaining custom movement, flight, aquatic navigation, and timed
  attack behaviors from source or bytecode.
- Keep unsupported subtype-specific goals visible as warnings instead of
  substituting a superficially similar vanilla mob goal.

## Ozor encounter behavior recovery

Compiled Ozor bytecode now feeds a NeoForge 1.21.1 encounter adapter.

| Recovered behavior | Source-backed values |
|---|---|
| Arena bounds | Min `(-3, 60, -149)`, max `(52, 85, -36)` |
| Flight movement | 10-block vertical range, 70-tick retarget, 6-block total edge margin, 0.03 horizontal and 0.02 vertical acceleration |
| Laser schedules | Forms 0/1/2 fire every 30/50/2 ticks; initial timer 200 ticks; transition timers 300/120/200 |
| Mode callouts | 20-tick warning lead; High Powdered Lasers, Rapid Fire, Standard Fire |
| Illusion sequence | 100-tick initial cooldown, 100-tick protected fade, 12 decoys, 16-block total placement margin |
| Life-loss recovery | 500-tick illusion reset, decoy fade, AI restoration and remaining-health callout |
| Protection | Reapplies recovered `PROTECTED` effect for 10 ticks during the illusion phase |

The adapter separates movement, target-position selection, firing-mode scheduling, projectile spawning, announcements, illusion sequencing, decoy spawning/cleanup, effect handling, arena messages, and sounds. Projectile, decoy, and effect IDs are resolved from the imported registry graph; missing registrations produce warnings rather than guessed identifiers.

Custom `EntityLaserBlast` form/damage behavior still needs its own impact class recovered. In-game timing, visual alpha parity, and arena movement remain verification items.

## NeoForge 1.21.1 API references

- [AI goal package](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/package-summary.html)
- [BreakDoorGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/BreakDoorGoal.html)
- [BreathAirGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/BreathAirGoal.html)
- [ClimbOnTopOfPowderSnowGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/ClimbOnTopOfPowderSnowGoal.html)
- [FollowBoatGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/FollowBoatGoal.html)
- [FollowMobGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/FollowMobGoal.html)
- [MoveBackToVillageGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/MoveBackToVillageGoal.html)
- [OcelotAttackGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/OcelotAttackGoal.html)
- [RestrictSunGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/RestrictSunGoal.html)
- [StrollThroughVillageGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/StrollThroughVillageGoal.html)
- [TryFindWaterGoal](https://lexxie.dev/neoforge/1.21.1/net/minecraft/world/entity/ai/goal/TryFindWaterGoal.html)


## Inherited tameable and breedable category correction (2026-12-22)

Entity registration now consumes the inherited `tameable` and `breedable` traits recovered by the shared entity graph when choosing `MobCategory`. A registered child whose custom superclass is `EntityMultiLivesTameable` (or another custom tameable/breedable base) is emitted as `CREATURE` even when neither its own class name nor immediate superclass contains the word `animal`.

This also prevents the generic hostile fallback from adding a melee goal and automatic Player target selector to a tameable/breedable entity with no recovered combat goals. Regression coverage checks both `TamableAnimal` and `Animal` generated bases and verifies that neither receives the hostile fallback solely because its inherited base has a custom name. These are generation-level checks; original-world behavior still needs in-game comparison.


## Droid Boss form-chain recovery (2026-12-22)

The compiled `EntityDroidBoss` death hook now drives the original arena transition: a form-0 death creates twelve form-1 replacements at the recovered coordinates and sends the red Familiar Voice message to players inside the source arena. When a form-1 Droid Boss is the last remaining Droid Boss loaded in the current dimension (matching the source's world-wide class count), the runtime creates the registered Urogo entity at the recovered final position and sends Urogo's gold message. The Urogo spawn is omitted with an explicit warning when its registry mapping cannot be resolved; Droid Boss clone behavior remains available. The adapter validates the fixture's `BossForm` key and form methods, one clone allocation inside the source loop, twelve owner-qualified Droid Boss position calls, one Urogo allocation and position call, both form-setter calls, message constants, and coordinate constants.

## Fixed compiled boss attack recovery (2026-12-22)

Compiled max-health attacks are now scanned for every registered entity, not only deviants detected through a Supermutation Rod. A fixed `dealMaxHealth` divisor is emitted without introducing a synthetic mutation field; mutation-scaled profiles still require recovered mutation state. The LIS `EntityDroidBoss` fixture confirms its ordinary mob attack applies the target's maximum-health divisor of 20 (5% per hit).

Droid Boss's form/death transitions are now emitted by `DroidBossEvents`: form 0 creates twelve form-1 copies at the recovered positions, and the final form conditionally creates Urogo. Remaining verification is in-game lifecycle and multiplayer behavior, including confirming that the persistent `BossForm` tag reproduces Urogo's original internal `setForm(1)` behavior.


## Hostile player targeting with specialized prey goals (2026-12-22)

Hostile entities that inherit their player hostility from `EntityMob` or a custom hostile base no longer lose player targeting merely because the concrete class also declares a nearest-target goal for another species. The generated entity retains the recovered prey selector and adds the inherited Player selector unless an explicit Player target is already present. Tameable/breedable creatures are excluded from this fallback. A regression test covers a deviant with a Zombie prey selector and verifies that both Zombie and Player targets, plus its inherited melee fallback, are emitted.


## Vycellia timed encounter recovery (2026-12-22)

The compiled `EntityVycellia` tick method now drives a dedicated NeoForge event runtime. The fixture confirms Easy mode is the default and recovers the arena `(-3, 60, -149)` to `(52, 85, -36)`.

Easy mode spawns a 2–4 member deviant-spider wave at tick interval 500 with offset 250, toggles no-gravity hovering every 350 ticks, fires Spider Blast every 30 ticks in the gravity-enabled stage, and fires Gloom Spell every 4 ticks in the no-gravity stage. The source calls `setNoGravity`; it does not make Vycellia invisible. Hard mode preserves the initial 15-spider setup and 5-tick cleanup, then alternates the two attack stages every 150 ticks; it schedules mixed spider waves every 400 ticks at offset 150, Spider Blast every 15 ticks, and Gloom Spell every 3 ticks. Wave spawning retains the source 15-minion arena cap and 2–4 random count.

The generated runtime exposes `setEasyMode(Mob, boolean)` for recovered controls that need to switch difficulty. Projectile/minion registrations are looked up by their recovered registry IDs; missing IDs create explicit warnings and the affected behavior is skipped. The hard-mode scale counter is persisted each tick so the encounter can leave its initial setup phase at the recovered cap. Visual model/bounding-box growth and original custom sound playback remain outstanding. In-game timing and projectile impact parity still need verification.


## LIS maps, elemental progression, trials, and arena bosses (2027-01-01)

The NeoForge 1.21.1 runtime now discovers these systems from recovered item,
block, armor, and entity registrations and emits one shared
`LostInfinityProgressionEvents` adapter. It does not depend on generated
`ModItems`/ `ModEntities` Java field names.

- **Ancient maps:** all ten standard maps preserve their biome-type requirement,
  required encounter item, and boss-token reward. The Duality and Aspiration
  maps use the original Elara encounter path instead of awarding a token. The
  token maps retain the Celestial Headguard / complete-armor-set entry check
  and the Celestial Void destination.
- **Complex maps:** all five maps persist the creature-count and biome stages
  in the stack's 1.21.1 custom-data component. A registered creature is selected
  for the creature stage, preventing unavailable optional entity classes from
  becoming impossible map rolls. The alignment dial builds rings from the
  actual registered alignment tiles; tile interaction steps the active marker,
  and the map's selected cardinal direction is checked before awarding the
  Maze Token and transferring to the maze.
- **Unpowered Element Stone:** generates five weighted biome-type requirements,
  persists the completion flags on the stack, checks them on use, converts the
  item into the powered Element Stone when all five have been visited, and
  shows the live requirements in its tooltip.
- **Arena bosses:** the `arena_summoner` block recognizes the thirteen original
  arena tokens and resolves the corresponding registered boss entity at
  runtime. It preserves the arena occupancy guard, token consumption, boss
  spawn position, and exit/card interactions. Existing Droid Boss, Ozor, and
  Vycellia encounter adapters remain independent and continue to handle their
  recovered boss-specific phases.
- **Trials:** all twelve trial-item IDs retain the source event-type ordering.
  The `trialgate` interaction creates the registered Trial Observer and
  starts the seven original wave tiers, including the final titan spawn. The
  observer enforces the no-flying rule, checks for remaining non-player mobs
  (explicitly excluding modern Player entities from the LivingEntity query),
  and ends the encounter when the final wave is cleared.

Biome checks first use the modern common / Forge / NeoForge biome tags, then
apply registry-path aliases for legacy BiomeDictionary types. The alignment
runtime uses click-to-step marker movement rather than the legacy tile entity's
two-tick animated rotation loop. These are generation-level implementations;
custom biome-tag coverage, the source world layout, entity AI, multiplayer
encounters, and the full trial / alignment flow still require in-game
verification in the generated 1.21.1 workspace.
