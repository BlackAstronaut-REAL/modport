# Rust Source Layout Migration

**Branch:** refactor/rust-module-layout  
**Scope:** rust/src (active Rust engine)  
**Status:** Phases 0–9 complete; structural migration is closed.

## Goal

Organize the engine by source platform/version, feature area, and target platform/version. Keep shared parsing, discovery, conversion models, and orchestration separate. Do not duplicate a shared implementation into every source-version folder.

This is a structural migration, not a behavior rewrite. Existing LIS and OreSpawn support, generated output, registry recovery, tooltips, models, and parity behavior must remain intact.

## Migration rules

- Do all work on this branch, not directly on main.
- Move code in small, reviewable batches, preferably one feature family per commit.
- Keep file moves separate from behavior changes. A move commit should change paths and module declarations/imports only.
- Keep commits small and reviewable, but run the full Rust and generated-project CI gate at the end of each migration phase rather than after every individual move. Continue structural moves within a phase unless a concrete blocker or failure is found; record the final phase validation before advancing.
- Preserve old crate module paths temporarily with re-exports or compatibility modules. Remove them only after all callers and tests use the new paths.
- Keep tests and fixtures; do not weaken or delete regression coverage to make a move pass.
- Do not classify modules from their filenames alone. A legacy_ module is not automatically tied to one Minecraft version; a native_ module is not automatically pure target-emission code.
- Put code in a version-specific folder only when its API, bytecode, mapping, or data-layout dependency is proven to be version-specific. Shared recognizers stay shared.
- Keep known-mod exceptions out of generic scanners.
- Preserve the currently detected source API families (1.7.10, 1.8.9, 1.12.2, and 1.21.1) and current NeoForge 1.21.1 / MCreator output paths. Do not imply all source versions have equal conversion coverage.

## Proposed destination layout

This is the target shape, not a requirement to create every empty directory immediately. Refine names during the inventory phase.

~~~text
rust/src/
├── parsing/
│   ├── java/
│   ├── bytecode/
│   ├── archive/
│   └── metadata/
├── source/
│   ├── models/
│   └── forge/
│       ├── common/
│       │   ├── items/
│       │   ├── blocks/
│       │   ├── entities/
│       │   ├── dimensions/
│       │   ├── worldgen/
│       │   ├── recipes/
│       │   ├── rendering/
│       │   └── audio/
│       ├── v1_7_10/
│       ├── v1_8_9/
│       └── v1_12_2/
├── conversion/
│   ├── items/
│   ├── blocks/
│   ├── entities/
│   ├── combat/
│   ├── dimensions/
│   ├── worldgen/
│   ├── recipes/
│   ├── localization/
│   ├── rendering/
│   └── resources/
├── targets/
│   ├── neoforge/
│   │   └── v1_21_1/
│   │       ├── project/
│   │       ├── registry/
│   │       ├── items/
│   │       ├── blocks/
│   │       ├── entities/
│   │       ├── combat/
│   │       ├── worldgen/
│   │       ├── localization/
│   │       └── resources/
│   └── mcreator/
│       └── workspace/
├── mods/
│   ├── orespawn/
│   └── lost_infinity/
├── registries/
├── discovery/
├── models/
├── assets/
└── pipeline/
~~~

### Ownership boundaries

| Area | Owns | Does not own |
|---|---|---|
| parsing | Java parsing, bytecode/class-file decoding, archive reading, low-level metadata | Gameplay assumptions or generated Java |
| source/forge/common | Legacy Forge source/bytecode recognizers shared across versions | NeoForge output |
| source/forge/vX | Logic proven to depend on one source API version | General behavior that can be shared |
| conversion | Normalized feature plans and version-independent conversion decisions | Target-specific Java syntax and registration boilerplate |
| targets/neoforge/v1_21_1 | NeoForge 1.21.1 project, registries, runtime support, and resource emission | Legacy source parsing |
| targets/mcreator | MCreator workspace and element generation | NeoForge registration code |
| mods/<id> | Narrow exceptions for one known mod | Generic conversion rules |
| pipeline | Orchestration and stage sequencing | Feature-specific parsers or emitters |

Some modules currently mix these responsibilities. Initially move each intact module to its primary owner and record the mixed responsibilities. Split those files only in a later phase.

## Initial ownership map

This map is a starting point based on current module names and inspected file contents. Phase 1 must confirm every assignment before files move.

| Current modules | Initial destination |
|---|---|
| bytecode.rs, bytecode/*, java_scalar.rs, source/java.rs | parsing and shared Java parsing |
| archive.rs, metadata.rs, regex_cache.rs | parsing/shared infrastructure |
| source/model.rs, source/legacy_model.rs, animation/*, model.rs, blockbench.rs, texture.rs, viewer.rs | models/assets and model parsing |
| legacy_item_actions.rs, legacy_held_items.rs, legacy_item_uses.rs, legacy_ultimate_bow.rs, legacy_enchant_on_create.rs | source/forge/common/items unless version-specific evidence says otherwise |
| legacy_block_drops.rs, legacy_block_render.rs, legacy_block_tints.rs, legacy_block_transparency.rs, legacy_vanilla_machines.rs | source/forge/common/blocks |
| legacy_mob_interactions.rs, legacy_mob_drops.rs, legacy_mob_stats.rs, legacy_spawn.rs, legacy_spawn_eggs.rs, legacy_spawn_rules.rs, legacy_flying.rs, legacy_translucent_mobs.rs | source/forge/common/entities |
| legacy_dimension.rs, legacy_dimension_mirror.rs, legacy_dimension_travel.rs, legacy_bytecode_dimensions.rs, legacy_skylands.rs | source/forge/common/dimensions |
| legacy_biome.rs, legacy_biome_decoration.rs, legacy_grid_bytecode.rs, legacy_grid_worldgen.rs, legacy_noise_worldgen.rs, legacy_ore_gen.rs, legacy_fixed_placements.rs | source/forge/common/worldgen |
| legacy_recipes.rs, recipe_bridge.rs, native_recipe_bridge.rs, native_machine_recipes.rs | split between source recovery, conversion plans, and target emission after inspection |
| legacy_projectile_hits.rs, legacy_sword_hits.rs, native_combat.rs, native_multilife.rs, native_health.rs, native_life.rs, native_avaritia.rs, native_pickle_buff.rs, native_tool_charges.rs, native_world_splitter.rs | combat/behavior family; separate source analysis from NeoForge runtime emission where mixed |
| legacy_sounds.rs, sound_aliases.rs | source audio recovery and shared sound mapping |
| native_lore.rs, localization.rs | conversion localization/lore, with target formatting kept in target layer |
| neoforge_port.rs, neoforge_project.rs, neoforge_docs.rs, data_layout_121.rs | targets/neoforge/v1_21_1 |
| mcreator_*.rs, gradle_bridge.rs, workspace_validation.rs, mcreator_pipeline.rs | targets/mcreator and target build/workspace support |
| mod_specific.rs | replace with narrow per-mod adapters; current OreSpawn-only behavior belongs under mods/orespawn |
| mod_graph.rs, compiled_registry.rs, compiled_block_properties.rs, discovery.rs, scan.rs | discovery and registry recovery; keep shared until their responsibilities are clear |
| pipeline.rs, source_bridge.rs, resource_bridge.rs, worldgen_bridge.rs | pipeline or bridge modules, assigned by whether they orchestrate or implement a feature |

The large dictionaries (legacy_api_dictionary.rs, item_method_dictionary.rs, and target_api_dictionary.rs) need a separate inventory. Group them by source API, target API, or shared semantic mapping, then by version only where entries are actually version-bound. Do not blindly split generated/reference-heavy data.

## Step-by-step migration

### Phase 0 — Establish a reliable baseline

- [x] Record the branch base commit and current CI state.
- [x] Run the existing Rust formatting and test commands against the unchanged Rust tree at the branch base commit.
- [x] Record which parity fixtures and generated NeoForge smoke checks are green.
- [x] Record existing skipped checks so they are not mistaken for regressions.

**Exit gate:** baseline results are recorded and the branch is based on current main.

#### Baseline record — 2026-12-16

**Branch and source snapshot**

- Branch: `refactor/rust-module-layout`
- Branch HEAD before this baseline-record commit: `20d2b99e452555e29ff3974f8cf72229b1450f92`
- Base/current `main`: `12c7394f8252b54761b49072e0b0e1ab0bfb4ecb`
- Comparison: 1 commit ahead, 0 behind. The only branch difference from `main` was this `migration.md` file; the complete `rust/` tree was identical to the base commit.

**CI trigger note**

No workflow run was created for the refactor branch commit. The current Rust workflow's push filter names only `main` and `rust-rewrite`; the standalone NeoForge smoke workflow's push filter names only `main`. Both still support pull-request runs and manual dispatch. Therefore, the baseline below uses the current main/base commit, whose Rust source tree is byte-for-byte the same as the branch's Rust source tree at this phase.

**Rust engine checks**

- [Rust engine checks #2375](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49969342150) — **success** on base commit `12c7394`.
- Formatting commands completed successfully:
  - `cargo fmt --manifest-path rust/Cargo.toml --all`
  - `cargo fmt --manifest-path rust/desktop/Cargo.toml --all`
  - Note: CI currently runs formatting rather than `cargo fmt --check`.
- Engine tests: **805 passed, 0 failed, 3 ignored** across the engine test targets.
- Desktop tests: **73 passed, 0 failed**.
- Release CLI build: **success**.
- Release desktop executable build: **success**.
- The Rust workflow's generated NeoForge project conversion and Gradle build: **success**.

**Generated NeoForge smoke checks**

- [Generated NeoForge mod smoke test #1569](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49969342123) — **success**.
- Generated sample legacy mod and compiled the resulting NeoForge project successfully.
- The smoke fixture set included the Lost Infinity Shadow Sea compiled/decompiled sources and the LIS fixed-worldgen fixture (including its structure resources).
- The smoke script completed its generated-project assertions and Gradle build successfully.

**Representative parity coverage confirmed green by the engine test log**

- Lost Infinity 1.12.2 compiled scan/conversion smoke fixture.
- Lost Infinity Shadow Sea compiled chunk-generator recovery.
- All three Cartographer worldgen layers from LIS source/class fixtures.
- Compiled Lost Infinity armor/model recovery, mob max-health attack recovery, combat item recovery, formatted lore recovery, projectile impact/launcher recovery, and native styled-lore emission.

**Existing skips / baseline limitations**

- `compiled_block_properties::debug_probe::probe_real_mod` is ignored.
- `legacy_code_structures::tests::orespawn_builders_bake` and `legacy_code_structures::tree_debug::tall_crystal_tree_runs` are ignored because the compiled OreSpawn JAR tree is not present in the fixture environment.
- No failing checks were reported by either successful workflow run. The OreSpawn-specific skips remain explicit baseline gaps; they are not regressions from this migration.

These results establish the path-only migration baseline. They do not replace manual in-game parity verification.

### Phase 1 — Complete the module inventory

- [x] Enumerate the 106 module paths declared by `lib.rs`, the CLI entry point, nested modules, and direct desktop crate consumers.
- [x] Record each module's primary responsibility, source-version/API dependency, target dependency, feature area, initial destination, representative public API and per-file test coverage.
- [x] Record important internal imports and mark mixed modules for later extraction.
- [x] Separate generated/reference data from hand-maintained implementation logic.
- [x] Confirm OreSpawn-only and LIS-specific implementation boundaries; distinguish fixture coverage from actual hardcoded mod dependencies.

**Deliverable:** [`rust/MODULE_INVENTORY.md`](rust/MODULE_INVENTORY.md), a reviewed file-to-destination map. No behavior changes.

**Exit gate:** Phase 1 is complete. No Rust source files, module declarations, tests, or fixtures were moved or behavior-modified.

### Phase 2 — Create the module skeleton and compatibility layer

- [x] Add parent modules and module declarations without moving implementations.
- [x] Wire the new tree into lib.rs.
- [x] Preserve old crate::legacy_*, crate::native_*, and other public paths with re-exports or thin compatibility modules.
- [x] Verify binary entrypoints, tests, and desktop consumers still compile.

**Implementation note:** The new `parsing`, `source`, `conversion`, `targets`, `mods`, `registries`, `models`, `assets`, `discovery`, and `pipeline` paths are re-export facades over the existing implementation modules. The original root paths remain public. No parser, converter, writer, test, or fixture was moved or rewritten.

**Validation completed:** Rust formatting, `cargo test --manifest-path rust/Cargo.toml --all-targets`, and `cargo test --manifest-path rust/desktop/Cargo.toml` all passed on the Phase 2 commit. These cover module resolution, the CLI target, engine tests, and desktop compilation/tests.

**CI note:** Push triggers for Rust engine checks and the generated NeoForge smoke test now include `refactor/rust-module-layout`, so each migration batch can be validated directly on this branch.

**Final validation:** [Rust engine checks #2376](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49978920255) and [Generated NeoForge mod smoke test #1570](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49978920346) both completed successfully on the Phase 2 code commit. Formatting, engine/desktop tests, release builds, generated port assertions, and Gradle smoke compilation passed.

**Exit gate:** satisfied. Phase 2 is complete.

### Phase 3 — Move shared parsing and discovery infrastructure

- [x] Move archive reading, Java lexical/scalar parsing, low-level JVM class-file/descriptor/instruction parsing, metadata, and regex caching under `parsing/`.
- [x] Group filesystem layout scanning, project scans, compiled registration indexing, and the cross-source mod graph under `discovery/`.
- [x] Keep generic parsers and discovery version-neutral; retain legacy/modern model interpreters on their existing compatibility module paths because they are feature-specific rather than low-level JVM decoding.
- [x] Preserve old `crate::archive`, `crate::bytecode`, `crate::metadata`, `crate::regex_cache`, `crate::java_scalar`, `crate::source::java`, `crate::discovery`, `crate::scan`, `crate::compiled_registry`, and `crate::mod_graph` paths through compatibility façades.
- [x] Move evidence-based source API family detection to `source/version/detection.rs`, retaining `crate::source_version` as a compatibility façade.

**Implementation note:** the original implementations now live in `parsing/{archive,metadata,regex_cache}.rs`, `parsing/java/`, `parsing/bytecode/`, and `discovery/`. The legacy root modules are thin shims. Relative fixture paths in the relocated compiled registry and mod graph tests were adjusted to point to the same checked-in fixtures. No scanner rules, parsed data models, or generated output logic were intentionally changed.

**Validation history:** The first CI run identified a missing legacy re-export of `parse_any_model_class` from `crate::bytecode`; the same compile error blocked engine tests and the NeoForge CLI build. The compatibility facade now explicitly re-exports the legacy and modern model parser functions in commit `8fdcbe6005b5ac9aed8bd38da8c28588527ccf83`.

**Final validation:** [Rust engine checks #2378](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49987480811) and [Generated NeoForge mod smoke test #1572](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49987480792) both completed successfully on the corrected code commit. Formatting, engine tests, desktop tests, release CLI/desktop builds, generated port assertions, and Gradle smoke compilation passed.

**Final Phase 3 closure batch:** source-version detection now lives in `source/version/detection.rs`. Its public API remains exposed by both `crate::source::version` and the original `crate::source_version` path. Detection logic and all six existing tests were preserved without behavior changes.

**Final validation:** [Rust engine checks #2380](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49998491120) and [Generated NeoForge mod smoke test #1575](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49998490909) both completed successfully. Formatting, engine and desktop tests, release CLI/desktop builds, generated port assertions, and Gradle smoke compilation passed.

**Exit gate:** satisfied. Phase 3 is complete.

### Phase 4 — Move legacy source handlers by feature

Move one feature family at a time, in this order:

1. [x] Items and held-item actions.
2. [x] Blocks, block interactions, drops, and rendering properties.
3. [x] Generic entity handlers, mob interactions, drops, and compiled spawn recognition (OreSpawn-specific stats/spawn tables remain in Phase 6; target renderer patching remains in Phase 7).
4. [x] Dimensions and travel.
5. [x] Shared world generation, biomes, structures, grids, and noise recovery (OreSpawn-specific ore/skylands/builders remain for Phase 6; target emitters are split in Phase 5/7).
6. [x] Recipe, decompiled mob-drop, enchantment hook, and chest loot source handlers now have versioned 1.7.10 ownership; the old root crate paths remain compatibility façades.
7. [x] Sound mapping ownership is now versioned; projectile/combat handler ownership has been audited and assigned to the correct later phases.

For each handler, decide whether it belongs in shared Forge code or a specific source-version directory. Add a version-specific implementation only when fixtures or API evidence demonstrate a real difference. Keep normalized result types in conversion where practical.

**Projectile/combat ownership note:** `legacy_sounds.rs` now lives under `source/forge/v1_12_2/audio/sound_events.rs`, with the old crate and nested audio paths preserved. The current standalone projectile impact and sword-hit handlers are explicitly OreSpawn-specific and remain assigned to Phase 6 rather than being exposed as generic Forge handlers. `native_combat` and `native_multilife` still combine normalized discovery with NeoForge runtime emission and remain Phase 5 conversion/target split candidates. `native_health`, `native_world_splitter`, and `native_tool_charges` are now split between conversion recovery and their NeoForge 1.21.1 target writers. `source/forge/common/combat.rs` is kept as the reserved shared namespace without re-exporting the OreSpawn handler.

**Recipe/loot ownership note:** the SRG-to-MCP item/block mapper lives in `source/forge/v1_7_10/mappings.rs` with its CSV at `source/forge/v1_7_10/mappings/item_block_fields.csv`. Compiled mob drops remain shared; decompiled 1.7.10 death-drop adaptation and the `GameRegistry` recipe resolver now live under `source/forge/v1_7_10/`, with the former root module paths retained as compatibility façades. The common drop-body converter depends on `ItemExpressionResolver`, not on the concrete 1.7.10 resolver. Chest loot recovery now lives in `source/forge/v1_7_10/worldgen/chest_loot.rs`; its helper-call graph follows classes present in the scanned source registry, so it no longer has an OreSpawn package dependency. The OreSpawn structure builder remains a consumer through the historical `legacy_chest_loot` compatibility façade.

**First batch:** the shared `BlockSource` and `EquipmentSource` records now have source-layer ownership, with old MCreator module paths retained as re-exports. Generic item action and held-item scanners live under `source/forge/common/items/`, and the 1.7.10 enchant-on-create handler lives under `source/forge/v1_7_10/items/`. Historical crate paths remain compatibility façades. [Rust checks #2379](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49995410681) and [NeoForge smoke #1573](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49995410847) completed successfully.

**Second batch:** compiled block-property recovery and render-layer recognition now live under `source/forge/common/blocks/`; the 1.7.10 custom block-drop handler lives under `source/forge/v1_7_10/blocks/`. The old root modules remain re-export shims. Existing tests moved with their implementations; no scanner rules or generated output were intentionally changed. OreSpawn-only item/block behavior remains assigned to the Phase 6 adapter move. [Rust checks #2379](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49997588989) and [NeoForge smoke #1574](https://github.com/BlackAstronaut-REAL/modport/actions/runs/49997589010) completed successfully.

**Third batch (initial entity placement):** the first entity commit moved compiled drop, spawn, and flying/water classification handlers into the 1.7.10 namespace and moved spawn eggs there as well. Review against the Phase 1 inventory found that the compiled spawn/flying/drop handlers are shared Forge logic, while spawn eggs are OreSpawn-specific. The fourth batch below corrects those ownership assignments without changing scanner behavior.

**Fourth batch (entity handlers):** shared compiled death-drop recovery, natural-spawn recognition, and flying/water-mob classification now live in `source/forge/common/entities/`. The mixed source/plan/runtime interaction module moved intact to `conversion/entities/legacy_interactions.rs`; its 36 existing tests were retained, and its two CSV fixture include paths were updated for the new location. The public paths `crate::legacy_mob_drops`, `crate::legacy_spawn`, `crate::legacy_flying`, and `crate::legacy_mob_interactions` remain compatibility façades. The earlier 1.7.10 placements for shared spawn/flying/drop recognition were removed. `legacy_spawn_eggs` remains untouched for Phase 6 because it recognizes OreSpawn's `ItemSpawnEgg`; OreSpawn-only mob stats and spawn tables also remain for Phase 6. `legacy_translucent_mobs` stays target-coupled for Phase 7.

**Validation:** [Rust checks #2381](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50004622203) and [Generated NeoForge smoke test #1576](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50004622259) validate the preceding entity commit. The ownership-correction commit will trigger both workflows again.

**Dimension/travel batch:** provider recovery, dimension mirroring, travel/village-set recovery, and compiled flat/noise terrain now live under `source/forge/common/dimensions/`; their original `crate::legacy_dimension*` paths remain compatibility façades. The shared 1.7.10 block-field/meta mapping was extracted to `registries/block_ids.rs`; the old `legacy_code_structures::block_id_for_key` entry point remains a re-export. [Generated NeoForge smoke test #1580](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50006381796) passed; Rust engine checks #1580 are still running. Dimension modules currently retain some target writers for the later target split.

**Worldgen batch:** generic legacy biome recovery, biome-decoration recognition, fixed-placement interpretation, source and compiled grid recovery, and octave-noise/cave analysis now live under `source/forge/common/worldgen/`. Their original root crate paths remain compatibility façades; all 31 existing unit tests move with their implementation. LIS references remain regression coverage rather than mod-specific ownership. OreSpawn-only ore generation, floating islands, veggies, and code-structure builder tables remain in the OreSpawn adapter phase. These files still contain some NeoForge emitters; the source-plan/target-output split belongs to the later conversion/target phase.

**Exit gate:** all tests for a feature family pass before the next family starts.

### Phase 5 — Separate conversion plans from target implementation

**First conversion-plan move:** `native_nullable` is now classified for `conversion/combat/nullable_projectiles.rs`; the recognizer produces normalized projectile-reaction rules and merges them into the combat plan, while target Java generation remains in the combat emitter. The old root module path remains a compatibility façade. Its dependency on the large `native_combat` plan types is intentionally retained until those plan structs are extracted.

**Second conversion-plan move:** compiled world-splitter recovery and `NativeWorldSplitterRule` now live in `conversion/combat/world_splitter.rs`; NeoForge 1.21.1 Java generation and file writing live in `targets/neoforge/v1_21_1/runtime/world_splitter.rs`. The original `crate::native_world_splitter` API and the historical target-runtime namespace remain compatibility facades. The scanner continues to consume `NativeHeldItemReductionInput` until the large combat plan inputs are extracted.

**Third conversion/target move:** source and compiled health-overlay detection plus `NativeHealthOverlayPlan` now live in `conversion/combat/health_overlay.rs`; NeoForge 1.21.1 GUI-layer generation and atlas resource copying live in `targets/neoforge/v1_21_1/runtime/health_overlay.rs`. Both `crate::native_health` and the prior target-runtime namespace remain compatibility facades. Discovery tests stay with conversion, while generated Java and resource-copy tests stay with the target.

**Fourth conversion/target move:** tool-charge inputs, `NativeToolChargePlan`, and generic charging-station/crystal/ore relationship recovery now live in `conversion/items/tool_charges.rs`; the NeoForge 1.21.1 event writer lives in `targets/neoforge/v1_21_1/runtime/tool_charges.rs`. Root and historical runtime paths remain compatibility facades. Discovery tests stay with conversion and generated-event tests stay with the target.

**Fifth conversion/target move:** generic multi-life entity recovery now lives in `conversion/entities/multilife.rs`, including normalized life-count/final-death plans and source/compiled discovery. NeoForge 1.21.1 `MultiLifeEvents` Java generation and file writing now live in `targets/neoforge/v1_21_1/runtime/multilife.rs`. The old `crate::native_multilife`, `conversion::entities::native_multilife`, and target-runtime compatibility paths remain available. All existing multi-life discovery and generated-event regression tests were retained; fixture include paths were adjusted for the relocated conversion tests.

**Sixth conversion/target move:** legacy machine-recipe source/compiled discovery and normalized `NativeMachineRecipePlan` data now live in `conversion/recipes/machine_recipes.rs`. NeoForge 1.21.1 recipe JSON resource serialization and the `ModMachineRecipes` runtime Java writer now live in `targets/neoforge/v1_21_1/runtime/machine_recipes.rs`. Root, conversion, and target-runtime compatibility paths remain available. Discovery tests remain with conversion; generated-runtime tests moved alongside the target writer, with an added JSON resource emission test.

**Seventh conversion move:** legacy block-backed GUI discovery and normalized `NativeGuiPlan` data now live in `conversion/blocks/gui.rs`. This module is source/bytecode analysis only and has no NeoForge writer, so it remains wholly in conversion. Existing root and `conversion::blocks::native_gui` APIs remain compatible; machine-recipe discovery now imports the normalized GUI plan from its new conversion path.

**Eighth conversion move:** modern NeoForge block-entity registration discovery and its normalized `BlockEntitySourceRecord` now live in `conversion/blocks/block_entity.rs`. This module only analyzes source registrations and ties block-entity types to recovered blocks; it emits no target code. The original root and `conversion::blocks::native_block_entity` paths remain compatible.

**Ninth conversion/target move:** legacy fluid block/registry analysis and normalized `NativeFluidSource` plans now live in `conversion/blocks/fluid.rs`. Minecraft 1.21.1 singular block-atlas texture relocation and `.mcmeta` sidecar copying now live in `targets/neoforge/v1_21_1/resources/fluid_textures.rs`. The root `crate::native_fluid` and nested `conversion::blocks::native_fluid` compatibility paths still expose both the discovery and resource APIs; active engine and desktop call sites use the new ownership paths. Discovery and resource tests were separated and expanded for overlays and missing assets.

**Tenth conversion/target move:** player-life item/entity discovery and normalized `NativePlayerLifePlan` recovery now live in `conversion/entities/player_life.rs`. NeoForge 1.21.1 `PlayerLifeEvents` Java generation and file writing now live in `targets/neoforge/v1_21_1/runtime/player_life.rs`. Root and historical nested namespaces remain compatible; the port orchestrator now imports both sides from their owning modules. Discovery and event-generation tests were separated and retained.

**Eleventh target move:** NeoForge 1.21.1 datapack recipe JSON migration, brewing recipe reporting, and recipe-book unlock advancement emission now live in `targets/neoforge/v1_21_1/resources/recipes.rs`. The source-side recipe helper scanners remain in `recipe_bridge` and `legacy_recipes`; the materializer owns target-specific schema conversion and resource writing. The root and conversion recipe-bridge paths remain compatibility re-exports, while the port orchestrator calls the target resource module directly. All four materialization tests move with the target implementation.

**Twelfth conversion/target move:** compiled pickle-man item-to-entity buff recognition and normalized `NativePickleManBuffRule` data now live in `conversion/entities/pickle_man_buff.rs`. NeoForge 1.21.1 `PickleManBuffAbility` Java generation and file writing now live in `targets/neoforge/v1_21_1/runtime/pickle_man_buff.rs`. The root and nested legacy namespaces remain compatible; the port orchestrator now imports the scanner and emitter from their owners. The fixture-driven discovery test and runtime-output tests were separated; a writer test now covers empty and populated rule sets.

**Thirteenth target move:** Avaritia compatibility Mixin Java generation, per-mod Mixin config generation, and target resource/file writing now live in `targets/neoforge/v1_21_1/runtime/avaritia_mixins.rs`. The original `crate::native_avaritia` and historical target-runtime namespace remain compatibility facades; `native_combat` now calls the target writer directly. This is an ownership move only; mod-specific activation gating remains assigned to Phase 6.

**Fourteenth conversion move:** legacy source/compiled item tooltip extraction, vanilla formatting-code interpretation, constructor-derived lore, and language-description indexing now live in `conversion/items/lore.rs`. The module contains no NeoForge or MCreator writer; the root `crate::native_lore` and nested `conversion::items::native_lore` paths remain compatibility facades. The port orchestrator now imports the lore plan and scanner API from the conversion owner. All 12 existing lore extraction/style tests were retained.

**Fifteenth conversion-plan move:** the shared `NativeCombatPlan` aggregate and its normalized damage, equipment-reduction, weapon-reaction, minion, projectile, and item-behavior rule/input structs now live in `conversion/combat/plan.rs`. This is data-only ownership: source discovery and NeoForge runtime generation remain in `native_combat` for now. `crate::native_combat` re-exports the complete plan surface for compatibility, while the new `conversion::combat::plan` path is the direct owner. The serde default helper used by the plan models moved with them.

**Sixteenth conversion/target move:** source and compiled biome damage-class allowlist recovery, custom `DamageSource` identifier recovery, and normalized biome/damage-type plan production now live in `conversion/combat/biome_damage.rs`. The shared compiled-method string reader now lives in `conversion/combat/bytecode.rs`. NeoForge 1.21.1 `DamagePolicyBootstrap` Java generation now lives in `targets/neoforge/v1_21_1/runtime/damage_policy.rs`. Existing `crate::native_combat` discovery and generator paths remain available as re-exports; source-discovery and target-generation tests now live with their owners.

**Seventeenth conversion/target move:** source and compiled legacy potion-effect definition recovery, including constructor stack interpretation and static-field registry mapping, now live in `conversion/combat/potion_effects.rs`. NeoForge 1.21.1 legacy `MobEffect` class generation, `ModEffects` registry emission, entrypoint registration, PNG atlas decoding, and effect-icon resource writing now live in `targets/neoforge/v1_21_1/runtime/potion_effects.rs`. The old `crate::native_combat` discovery and writer APIs remain re-exported; the idempotent entrypoint/icon test moved with the target writer, while compiled discovery regression coverage remains at the compatibility boundary.

**Eighteenth target move:** the NeoForge `DamagePolicyRegistry` Java emitter is now owned by `targets/neoforge/v1_21_1/runtime/damage_policy.rs`, alongside the biome policy bootstrap writer. Its normalized `NativePotionDamageRule` inputs remain in conversion. The common Java float literal formatter now lives in `runtime/java.rs` and is shared by remaining combat runtime emitters. `crate::native_combat::generate_damage_policy_registry_java` remains available as a compatibility re-export.

**Nineteenth conversion move:** the reusable Java source method-body extractor now lives in `conversion/combat/java_source.rs`, shared by combat source recognizers. Source recovery of potion-based damage modifiers, damage-channel classification, lethal guards, effect consumption, and random policy rules now lives in `conversion/combat/potion_damage.rs` and produces normalized `NativePotionDamageRule` data. The original `crate::native_combat::discover_potion_damage_rules` path remains a compatibility re-export; existing integration tests still exercise it.

**Twentieth conversion/target move:** source-backed hotbar damage-charge recognition now lives in `conversion/combat/hotbar_charge.rs` and produces normalized `NativeHotbarDamageChargeRule` data. Its shared `dealMaxHealth` argument reader now lives in `conversion/combat/legacy_patterns.rs`, and the common Java method-body extractor is reused from `conversion/combat/java_source.rs`. NeoForge 1.21.1 `HotbarDamageCharge.java` event/runtime emission now lives in `targets/neoforge/v1_21_1/runtime/hotbar_charge.rs`. The original `crate::native_combat::discover_hotbar_damage_charge_items` and `generate_hotbar_damage_charge_java` paths remain compatibility re-exports; existing end-to-end scanner tests remain in place.

**Twenty-first conversion/target move:** hotbar death-save source recognition now lives in `conversion/combat/hotbar_death_save.rs`, producing the existing normalized `NativeHotbarDeathSaveRule` from source-backed held-item inputs. NeoForge 1.21.1 `HotbarDeathSave.java` generation now lives in `targets/neoforge/v1_21_1/runtime/hotbar_death_save.rs`; its Java string/float literal helpers are owned by the shared target runtime helper module. The port orchestrator calls conversion and target owners directly. The original `crate::native_combat::discover_hotbar_death_save_items` and `generate_hotbar_death_save_java` APIs remain compatibility re-exports. The existing Sabre/Rapier discovery-and-emission regression test remains intact at the compatibility boundary.

**Twenty-second target move:** NeoForge 1.21.1 `CombatDamage.java` and `DamageResult.java` generation now lives in `targets/neoforge/v1_21_1/runtime/combat_damage.rs`. The native combat writer calls the target module directly; the original `crate::native_combat::generate_combat_damage_java` and `generate_damage_result_java` paths remain compatibility re-exports. Existing combat-runtime regression coverage remains in place and exercises those compatibility paths.

**Twenty-third target move:** the NeoForge 1.21.1 legacy particle registry, claw-mark/quantum-mark/laser-fizzle providers, and recovered projectile trail emitter now live in `targets/neoforge/v1_21_1/runtime/particles.rs`. The combat writer calls the target implementations directly, while all six former `crate::native_combat` generator paths remain compatibility re-exports. Their existing use in the generated combat pipeline is unchanged.

**Twenty-fourth target move:** the NeoForge 1.21.1 `EquipmentDamageReduction.java` emitter now lives in `targets/neoforge/v1_21_1/runtime/equipment_reduction.rs`, consuming only the normalized `NativeEquipmentReductionPlan` and shared Java literal helpers. The combat writer calls the target module directly, and the prior `crate::native_combat::generate_equipment_damage_reduction_java` path remains a compatibility re-export.

**Twenty-fifth target move:** the NeoForge 1.21.1 name-selection item ability emitter now lives in `targets/neoforge/v1_21_1/runtime/name_selection.rs`, consuming the normalized `NativeNameSelectionRule` and shared Java literal helpers. The native combat writer calls the target module directly; `crate::native_combat::generate_name_selection_ability_java` remains available as a compatibility re-export.

**Twenty-sixth target move:** the NeoForge 1.21.1 forbidden-blade area attack Java emitter now lives in `targets/neoforge/v1_21_1/runtime/forbidden_blade.rs`, consuming `NativeForbiddenBladeAreaRule` and shared Java literal helpers. The combat writer calls the target module directly, and the former `crate::native_combat::generate_forbidden_blade_area_java` path remains a compatibility re-export.

**Twenty-seventh target move:** the NeoForge 1.21.1 melee mode-switch ability emitter now lives in `targets/neoforge/v1_21_1/runtime/mode_switch_melee.rs`, consuming `NativeModeSwitchMeleeRule` data. The combat writer uses the target module directly and the former `crate::native_combat::generate_mode_switch_melee_java` path remains as a compatibility re-export.

**Twenty-eighth target move:** the NeoForge 1.21.1 registry-driven item-mode toggle emitter now lives in `targets/neoforge/v1_21_1/runtime/item_mode_toggle.rs`, consuming `NativeMaxHealthAttackItemRule`. The combat writer invokes the target module directly; the prior `crate::native_combat::generate_item_mode_toggle_java` API remains a compatibility re-export.

**Twenty-ninth target move:** NeoForge 1.21.1 melee max-health and health-exchange ability Java generation now lives in `targets/neoforge/v1_21_1/runtime/max_health_melee.rs`, consuming the existing normalized `NativeMaxHealthAttackItemRule` and shared Java literal helpers. The combat writer calls the target module directly; the original `crate::native_combat::generate_melee_max_health_ability_java` API remains a compatibility re-export. Existing emitter regression tests remain at the compatibility boundary.

**Thirtieth target move:** NeoForge 1.21.1 Phantom Blade ability Java generation now lives in `targets/neoforge/v1_21_1/runtime/phantom_blade.rs`, consuming normalized `NativePhantomBladeRule` data and the shared Java float literal helper. The combat writer calls the target module directly; the original `crate::native_combat::generate_phantom_blade_ability_java` API remains a compatibility re-export.

**Thirty-first target move:** NeoForge 1.21.1 ranged right-click true-damage Java generation now lives in `targets/neoforge/v1_21_1/runtime/right_click_true_damage.rs`, consuming normalized `NativeRightClickTrueDamageRule` data and the shared Java string literal helper. The combat writer calls the target module directly; the original `crate::native_combat::generate_right_click_true_damage_java` API remains a compatibility re-export.

**Thirty-second target move:** NeoForge 1.21.1 Hyper Knuckle secondary execute Java generation now lives in `targets/neoforge/v1_21_1/runtime/hyper_knuckle_execute.rs`, consuming normalized `NativeHyperKnuckleExecuteRule` data and shared Java float/string literal helpers. The combat writer calls the target module directly; the original `crate::native_combat::generate_hyper_knuckle_execute_java` API remains a compatibility re-export.

**Thirty-third target move:** NeoForge 1.21.1 melee true-damage, lifesteal, and kill-reward Java generation now lives in `targets/neoforge/v1_21_1/runtime/melee_true_damage.rs`, consuming normalized `NativeMeleeTrueDamageRule` data and shared Java float/string literal helpers. The combat writer calls the target module directly; the original `crate::native_combat::generate_melee_true_damage_ability_java` API remains a compatibility re-export.

**Thirty-fourth target move:** NeoForge 1.21.1 ray-based max-health attacks (including chained targets, health predicates, potion scaling, name-group selection, and multi-life removal) now live in `targets/neoforge/v1_21_1/runtime/right_click_max_health.rs`, consuming `NativeRightClickMaxHealthRule` data and shared Java literal helpers. The combat writer calls the target module directly; `crate::native_combat::generate_right_click_max_health_java` remains a compatibility re-export. Hyper Knuckle's existing function documentation was also moved onto its owning target module.

**Thirty-fifth target move:** the server-side Head Hunter location feed, NeoForge payload registration, and client directional HUD generators now live together in `targets/neoforge/v1_21_1/runtime/headhunter_tracker.rs`, consuming normalized `NativeRightClickTrueDamageRule` items. The writer calls the target module directly; both original `crate::native_combat` generator paths remain compatibility re-exports.

**Thirty-sixth target move:** the `LegacyMaxAttackCallbacks` NeoForge runtime for paired-item projectile wards and hotbar cooldown acceleration now lives in `targets/neoforge/v1_21_1/runtime/hit_reactions.rs`, consuming normalized `NativeProjectileWardHitReactionRule` and `NativeCooldownAccelerationHitReactionRule` data. The writer calls the target implementation directly and the old generator path remains a compatibility re-export.

The `LegacyMaxAttackCallbacks` generator documentation is attached to its owning hit-reaction function; it is no longer stranded at the end of the Head Hunter module.

**Thirty-seventh target move:** NeoForge 1.21.1 relay-entity and mount damage-routing Java generation now lives in `targets/neoforge/v1_21_1/runtime/damage_routing.rs`, consuming normalized `NativeDamageRedirectRule` data. The combat writer calls the target module directly while the original `crate::native_combat::generate_legacy_damage_routing_java` API remains a compatibility re-export.

**Thirty-eighth target move:** the NeoForge `LegacyMinionHooks` runtime for owner-reactive minions, minion summoning, and hotbar target reactions now lives in `targets/neoforge/v1_21_1/runtime/owner_reactive_minions.rs`. It consumes `NativeOwnerReactiveMinionRule`, `NativeMinionSummonRule`, and `NativeHotbarMinionTargetRule`; the combat writer calls the target module directly and the original generator path remains a compatibility re-export.

**Thirty-ninth target move:** melee weapon potion-effect Java generation now lives in `targets/neoforge/v1_21_1/runtime/melee_potion_effects.rs`, consuming normalized `NativeMeleePotionEffectRule` values and the shared Java literal helpers. The combat writer calls the target directly; `crate::native_combat::generate_melee_potion_effects_java` remains a compatibility re-export.

**Fortieth target move:** NeoForge 1.21.1 mining bonus-drop event generation now lives in `targets/neoforge/v1_21_1/runtime/mining_bonus_drops.rs`, consuming normalized `NativeMiningBonusDropRule` values. Its ModItems field-name helper moved with the emitter from the melee-potion module, and the original generator path remains a compatibility re-export.

**Forty-first target move:** the `write_native_combat` NeoForge Java/resource orchestrator now lives in `targets/neoforge/v1_21_1/runtime/combat.rs`. It consumes only the normalized `NativeCombatPlan`, delegates each Java emitter to its owning runtime module, writes target-specific particle/damage resources, and returns generated-file manifests. The main port orchestration calls the target writer directly while `crate::native_combat::write_native_combat` remains a compatibility re-export.

**Forty-second conversion move:** the remaining generic source/compiled combat and held-item recovery functions now live in `conversion/combat/recovery.rs`. Their inputs and normalized outputs come from the conversion plan layer; no NeoForge writer or registry emission remains in the module. The root `crate::native_combat` path is now a compatibility facade that re-exports the public recovery API and historical target generator names. Six private scanner helpers used by the retained regression suite are exposed only at crate visibility for compatibility; the scanner family is scheduled for feature-by-feature decomposition in Phase 8.

- [x] Identify structs that represent recovered behavior independently of NeoForge.
- [x] Move normalized plans and conversion decisions into conversion/<feature>/.
- [x] Keep NeoForge Java writers, registry calls, event wiring, and runtime support classes in the NeoForge target.
- [x] Keep MCreator workspace serialization and element generation in the MCreator target.
- [x] Classify each native_* function by what it reads and emits; do not move the whole family blindly.

**Exit gate:** conversion tests pass and generated output remains byte-for-byte or semantically equivalent where exact bytes are unstable.

**Phase 5 completion record — 2026-12-17:** normalized combat/behavior plans now have conversion ownership in `conversion/combat/plan.rs` and `conversion/combat/recovery.rs`; the NeoForge 1.21.1 combat writer and its generated Java/resource emitters live under `targets/neoforge/v1_21_1/runtime/`. Mixed `native_*` responsibilities were classified by ownership and split where a normalized plan/runtime boundary was clear; deliberately mixed remaining files are listed as Phase 7/8 work in `rust/MODULE_INVENTORY.md`. MCreator serializers remain explicitly target-owned through the `targets/mcreator` namespace; their physical implementation relocations remain Phase 7 rather than being mixed into this conversion pass.

**Final validation:** [Rust engine checks #50173062044](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50173062044) and [Generated NeoForge mod smoke test #50173062179](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50173062179) both completed successfully on commit `fa65733317d46dce17e058169bf4033d9284ed0e`. The engine workflow passed formatting, engine and desktop tests, CLI/desktop builds, and its generated NeoForge verification; the standalone workflow passed native CLI build, sample conversion, and generated NeoForge compilation.

**Exit gate:** satisfied. Phase 5 is complete.

### Phase 6 — Isolate mod-specific adapters

- [x] Replace the single `mod_specific.rs` entrypoint with a registry of narrowly scoped adapters.
- [x] Move the existing OreSpawn Miner's Dream special case under `mods/orespawn/miners_dream.rs`.
- [x] Add a Lost Infinity adapter only for behavior that genuinely cannot be represented by generic recovery.
- [x] Keep mod-ID checks out of generic item, mob, combat, and worldgen scanners.
- [x] Test LIS, OreSpawn, and a mod that should activate neither adapter.

**First adapter move:** the former `mod_specific.rs` Miner's Dream generator now belongs to `mods/orespawn/miners_dream.rs`. The new `mods::registry` dispatches adapter descriptors by project identity, while each adapter still verifies its own recovered feature IDs before writing. `crate::mod_specific` remains a compatibility re-export; `neoforge_port` now calls the registry rather than a single hardcoded adapter entrypoint. Registry tests cover OreSpawn ID/package matching and prove that Lost Infinity and unrelated IDs do not select the OreSpawn adapter.



**OreSpawn adapter consolidation:** all confirmed OreSpawn-only block, entity, item, projectile, and worldgen implementations now physically live under `mods/orespawn/{blocks,entities,items,projectiles,worldgen}/`. The embedded Chaos dimension templates live under `mods/orespawn/templates/`; their `include_str!` paths now follow the moved generator. The old root `legacy_*` names remain re-export shims, and active port orchestration uses the adapter-owned module paths.

**Lost Infinity adapter isolation:** `NativePlayerLifePlan` / discovery and Pickle Man per-stack buff discovery now live under `mods/lost_infinity/{player_life,pickle_buff}.rs`. The port gates both paths through `mods::registry::is_adapter_active("lost_infinity", ...)`; their NeoForge emitters remain in the target runtime. Generic combat, armor, and entity recognizers remain shared when their rules are behavior-derived rather than LIS-name-derived. The legacy `native_life`, `native_pickle_buff`, and conversion module paths remain compatibility facades. Generic `CombatDamage.java` now includes the five `PlayerLifeEvents` calls only when the registry-selected Lost Infinity adapter is active; its historical writer API keeps the legacy default for downstream callers. The two remaining OreSpawn-specific orchestration details (provider-class suffix recovery and Duplicator-log feature detection) are also adapter-owned helpers in `mods/orespawn/worldgen/code_structures.rs`; `neoforge_port.rs` no longer contains those mod identifiers in active conversion code. All OreSpawn-only writer groups in the port orchestrator are now guarded by the registry-selected `orespawn_adapter_active` flag; unrelated projects do not enter the OreSpawn feature pipeline. OreSpawn provider-tree recovery returns an empty plan when the adapter is inactive, preserving the shared dimension writer's input contract.

**Adapter integration coverage:** registry tests now assert that OreSpawn with a recovered Miner's Dream item emits its config, Lost Infinity selects only the LIS adapter, and an unrelated project with the same OreSpawn feature token receives no output. Existing LIS life-plan and compiled Pickle Man fixture tests remain alongside those moved adapter modules. The larger mixed deviant/mutation scanner remains scheduled for feature-level splitting in Phase 8; it contains no mod-ID dispatch.

**Exit gate:** adapter dispatch is identity-scoped, OreSpawn and Lost Infinity behavior remains isolated, and unrelated projects receive no mod-specific output. Final Avaritia integration gating is implemented in this batch; CI validation is pending.



### Phase 7 — Move target implementations

- [x] Move NeoForge project setup, 1.21.1 registry generation, resource emission, and runtime helpers under targets/neoforge/v1_21_1.
- [x] Move MCreator exporters and workspace-specific code under targets/mcreator.
- [x] Keep target version in the path when generated APIs differ; do not create version directories without a real implementation boundary.
- [x] Keep current CLI and desktop-facing entrypoints stable.

**Exit gate:** satisfied. Generated NeoForge 1.21.1 projects compile, MCreator export tests pass, and the CLI/desktop-facing public entrypoints remain available.

**Phase 7 first NeoForge target batch — 2026-12-18:** the 1.21.1 Gradle/project scaffold implementation now lives in `targets/neoforge/v1_21_1/project.rs`; the vendored documentation search/index lives in `targets/neoforge/v1_21_1/docs.rs`; and the Minecraft 1.21 data-pack path/recipe-shape normalizer now lives in `targets/neoforge/v1_21_1/registry/data_layout.rs`, exposed through the target registry namespace. The previous root `neoforge_project`, `neoforge_docs`, and `data_layout_121` module paths remain compatibility re-exports. No conversion logic, generated templates, documentation corpus, or behavior was changed.

**Validation:** structural move only. The Phase 6 head was green on Rust engine checks #2476 and Generated NeoForge mod smoke test #1670. Phase 7's final validation remains pending until the NeoForge and MCreator target moves are complete.

**Phase 7 MCreator element-exporter batch — 2026-12-18:** armor, block, living-entity, equipment/item/tool, plant, and biome/dimension exporters now live under `targets/mcreator/` and are grouped by element kind in `targets/mcreator/elements.rs`. The historical `crate::mcreator_*` entrypoints remain root-level module re-exports from `lib.rs`. Embedded MCreator schema paths were updated for the new source location; schema contents and exporter behavior are unchanged. The mixed model parser/export implementation remains for a later ownership split.


**Phase 7 MCreator workspace/build batch — 2026-12-18:** workspace entity export, the export-all pipeline, Gradle build integration, workspace validation, projectile export, and projectile visual passes now live under `targets/mcreator/`. The crate-root `mcreator_workspace`, `mcreator_pipeline`, `gradle_bridge`, `workspace_validation`, and `mcreator_projectile_visuals` APIs remain module re-exports; the public projectile wrapper keeps its historical API while its private implementation now resides in the target. The target's `workspace` and `build` modules preserve their previous nested compatibility aliases.


**Phase 7 target resources and render helpers — 2026-12-18:** NeoForge resource copying/namespace migration now lives in `targets/neoforge/v1_21_1/resources/bridge.rs`; the legacy translucent-mob render-layer pass and compiled legacy model-motion translator now live in the NeoForge 1.21.1 runtime. MCreator recipe-element conversion and resource-derived biome/dimension workspace conversion now live under `targets/mcreator/`. Historical root module names remain re-export aliases, and the target resource/runtime namespaces expose the relocated implementations.


**Phase 7 NeoForge orchestration/API batch — 2026-12-18:** the NeoForge 1.21.1 port entrypoint now lives under `targets/neoforge/v1_21_1/port.rs`, and the pinned NeoForge target API catalogue now lives in `targets/neoforge/v1_21_1/api.rs`. The crate-root `neoforge_port` and `target_api_dictionary` names remain public compatibility module aliases. The port remains a large mixed orchestration/recovery file by design for Phase 8 decomposition; this move establishes its target ownership without changing its internals.


**Phase 7 MCreator source bridge move — 2026-12-18:** model/animation source copying, Java package synthesis, texture-animation metadata copying, and workspace file-manifest updates now live in `targets/mcreator/workspace/source_bridge.rs`. The historical `crate::source_bridge` path remains a direct module re-export, and MCreator workspace code uses the target-owned implementation. The bridge has no source-file-relative asset paths; shared parsing/model discovery remains outside the target.


**Phase 7 MCreator block-model bridge move — 2026-12-18:** blockstate/model selection, multipart/variant resolution, texture materialization, and MCreator block-model metadata now live in `targets/mcreator/blocks/model_bridge.rs`. The historical `crate::block_model_bridge` module remains a direct compatibility alias. Source resource interpretation is still mixed into the bridge and is recorded for a later conversion/target split.


**Phase 7 MCreator model exporter move — 2026-12-18:** the combined MCreator model/animation exporter now physically lives in `targets/mcreator/models.rs`. Common model IR, Java model parsing, and bytecode dependencies remain shared; NeoForge-specific Java emitters still coexist in the moved implementation and are explicitly reserved for the later Phase 8 split. The historical `crate::mcreator_model` path is preserved as a direct module alias, and block-model workspace helpers remain accessible from the MCreator models namespace.


**Phase 7 NeoForge sound-resource writer move — 2026-12-18:** the missing sound-event alias resolver/writer now lives in `targets/neoforge/v1_21_1/resources/sound_aliases.rs`. The historical `crate::sound_aliases` entrypoint remains a direct module alias; output naming and sound-resolution behavior are unchanged.


**Phase 7 completion record — 2026-12-18:** target implementation ownership is now established for NeoForge 1.21.1 and MCreator.

- NeoForge project scaffold, pinned docs index, target API catalogue, registry/data-layout helpers, resource writers, sound aliases, resource bridge, runtime helpers, and the main 1.21.1 port entrypoint are under `targets/neoforge/v1_21_1/`.
- MCreator element exporters, model/projectile exporters, block-model bridge, workspace source bridge, workspace export pipeline, validation, recipe/resource adapters, and compile integration are under `targets/mcreator/`.
- Target-specific code remains versioned where its generated API/data layout is version-dependent. Shared parsing, conversion discovery, and normalized plans remain in their existing shared/conversion owners.
- Historical crate-root entrypoints are preserved as compatibility re-exports. The few root `native_*` facades that remain expose shared conversion discovery or delegate to target-owned implementations; they are not duplicate implementations. Phase 9 owns removal of transition aliases.
- Mixed responsibilities intentionally left intact for Phase 8 include the NeoForge port orchestrator, MCreator model exporter, MCreator recipe bridge, and resource normalization paths. These are recorded as mixed rather than incorrectly classified as pure target code.

**Final validation:** the Phase 7 branch head passed the engine and desktop test stages, formatting, and CLI build; the standalone generated NeoForge smoke workflow completed successfully, including Gradle compilation of the generated project. The final gate is recorded green. See [Rust engine checks #50382550800](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50382550800) and [Generated NeoForge mod smoke test #50382550707](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50382550707). The follow-up compatibility aliases preserve the existing CLI/library entrypoints; no feature behavior or generated schema was intentionally changed in this phase.


### Phase 8 — Split the large mixed modules

Do this only after the inventory and initial moves make ownership clear.

- [x] Split neoforge_port.rs into orchestration, source recovery, target emitters, and feature-specific generation modules.
  - [x] Extract projectile class naming, launcher Java, and projectile entity Java emitters into `targets/neoforge/v1_21_1/port/projectile_emit.rs`.
  - [x] Extract source/compiled projectile recovery and normalized projectile plans from the orchestrator into `conversion/projectiles.rs`; a thin NeoForge adapter converts MCreator scan records into target-neutral projectile and launcher inputs.
  - [x] Extract GUI, menu, brewing-recipe, recovery-command, and screen Java emitters into `targets/neoforge/v1_21_1/port/gui_emit.rs`.
  - [x] Extract entity registration, class, AI mapping, raw-cube, attribute, and spawn-placement Java emitters into `targets/neoforge/v1_21_1/port/entity_emit.rs`.
  - [x] Extract block registration, specialized block implementation, and block-entity Java emitters into `targets/neoforge/v1_21_1/port/block_emit.rs`.
  - [x] Extract item, tool, lore, max-health wrapper, custom-armor, armor-material, and item registration Java emitters into `targets/neoforge/v1_21_1/port/item_emit.rs`.
  - [x] Extract mod entrypoint and fluid registration/client Java emitters into `targets/neoforge/v1_21_1/port/mod_emit.rs`.
  - [x] Extract creative-tab registration Java generation into `targets/neoforge/v1_21_1/port/creative_emit.rs`.
  - [x] Extract legacy/custom creative-tab membership recovery and target-tab mapping into `targets/neoforge/v1_21_1/port/creative_stage.rs`; retain the existing parent-level call surface for orchestration and regression tests.
  - [x] Move creative-tab catalog loading, membership assignment, and recovered-tab diagnostics behind the `creative_stage.rs` stage entrypoint.
  - [x] Move entity renderer registration Java generation alongside the entity target emitters in `targets/neoforge/v1_21_1/port/entity_emit.rs`.
  - [x] Extract legacy item-action, teleport-route, mob-interaction, and item-event Java emitters into `targets/neoforge/v1_21_1/port/legacy_behavior_emit.rs`.
  - [x] Extract the central NeoForge 1.21.1 registry/registration writer into `targets/neoforge/v1_21_1/port/registry_emit.rs`.
  - [x] Extract NeoForge resource-tree writers, item model overrides, armor display-name updates, block loot tables, and block datapack data into `targets/neoforge/v1_21_1/port/resource_emit.rs`.
  - [x] Move generic legacy food, potion-effect, durability, rarity, fire-resistance, container-remainder recovery into `conversion/items/recovery.rs`; keep generated `FoodProperties` and `Item.Properties` Java expressions in `port/item_emit.rs`.
  - [x] Move generic registered-item filtering, stack-size/lore/property recovery, and neutral item records into `conversion/items/recovery.rs`; NeoForge retains only the armor/tool exclusion adapter and maps recovered records into target `ItemRecord` values.
  - [x] Move legacy tool/weapon stat recovery into `conversion/items/tool_recovery.rs`; the target port only adapts the material stats record and attaches generated tier-field names.
  - [x] Extract the target resource-ingestion stage (asset copy/normalization, blockstate fallback, fluid and legacy recipe discovery/export) into `targets/neoforge/v1_21_1/port/resource_stage.rs`.
  - [x] Extract registered item/tool/block/armor recovery and related GUI/block-entity/machine-recipe/health-overlay discovery into `targets/neoforge/v1_21_1/port/content_stage.rs`.
  - [x] Extract item, armor, tool, and block source-recovery helpers into `targets/neoforge/v1_21_1/port/content_recovery.rs`; retain the existing orchestration and test call sites through the parent module's compatibility imports.
  - [x] Move recovered item/block record deduplication into `port/content_recovery.rs` alongside the recovery helpers that produce those records.
  - [x] Extract armor model selection, entity/projectile recovery, and source model/texture association into `targets/neoforge/v1_21_1/port/model_recovery.rs`; preserve parent-level helper access for orchestration and regression tests.
  - [x] Extract source texture indexing, compiled/source texture reference recovery, blockstate texture resolution, and item/armor icon lookup into `targets/neoforge/v1_21_1/port/asset_recovery.rs`.
  - [x] Separate remaining feature-specific runtime emitters from orchestration; registry, multi-life, combat, localization/resource, final postprocess, and report output now enter through target-owned stages.
  - [x] Extract compiled biome/dimension recovery and its ordered legacy worldgen/compatibility post-passes into `targets/neoforge/v1_21_1/port/compiled_worldgen_stage.rs`, using an explicit stage context while preserving existing guards and write order.
  - [x] Extract NeoForge combat, multi-life, Lost Infinity player-life, tool-charge, and custom potion-effect runtime output into `targets/neoforge/v1_21_1/port/runtime_behavior_emit_stage.rs`; the stage consumes already-recovered plans and returns generated files through the existing accumulators.
  - [x] Move the registry-adjacent multi-life runtime writer behind `runtime_behavior_emit_stage.rs` while preserving its existing position before resource generation.
  - [x] Extract source/compiled combat ability discovery, armor reductions/auras, tool-charge systems, Lost Infinity buffs, and world-splitter plan enrichment into `targets/neoforge/v1_21_1/port/combat_recovery_stage.rs`; preserve normalized plans, adapter flags, and diagnostic accumulation.
  - [x] Extract entity/projectile registration preparation, multi-life recovery, raw-cube pickup discovery, source model/texture linking, launcher association, and projectile trail recovery into `targets/neoforge/v1_21_1/port/entity_projectile_link_stage.rs`.
  - [x] Extract post-content localization migration, recovered tab/GUI/effect language keys, mode-specific item model variants, and entity fallback texture completion into `targets/neoforge/v1_21_1/port/content_localization_stage.rs`.
  - [x] Move `port-analysis.json` and `port-status.json` serialization into `targets/neoforge/v1_21_1/port/report_emit.rs`; the parent retains report assembly and delegates final file emission.
  - [x] Extract report-facing item, block, entity, armor, and projectile plans, projectile warning summaries, and API-recognition mappings into `targets/neoforge/v1_21_1/port/plan_assembly_stage.rs`.
  - [x] Extract armor display-name updates, machine-recipe resource writing, legacy structure template relocation, generated model texture normalization, block-drop loot generation, sound alias resolution, and 1.21 data-layout normalization into `targets/neoforge/v1_21_1/port/resource_postprocess_stage.rs`.
  - [x] Decompose `targets/neoforge/v1_21_1/resources/bridge.rs` into language migration, model-texture normalization, and legacy JSON rewrite modules while retaining the public resource-copy and model-normalization entrypoints.
  - [x] Move parallel resource-copy job types/workers and legacy structure-template migration into `resources/bridge/copy_jobs.rs`; leave `copy_source_resources` as the ordering/reporting entrypoint.
  - [x] Extract source preparation, project/entity scans, source-version detection, source registrations, NeoForge docs guidance, and version-aware legacy API method recognition into `targets/neoforge/v1_21_1/port/discovery_stage.rs`. The same module owns archive/loose-file staging and original-source path remapping.
  - [x] Reduce `port_to_neoforge` to stage sequencing and report assembly; content recovery, behavior discovery, plan conversion, target emission, resource completion, and report writing are delegated to named stages.
  - [x] Move public NeoForge report DTOs and target-facing plan types into `targets/neoforge/v1_21_1/port/report_types.rs`; preserve the previous `port::Native*` and `port::NeoForgePortReport` public paths through explicit re-exports.
  - [x] Move internal item, tool, block, armor-piece, and armor-set working records into `targets/neoforge/v1_21_1/port/records.rs`; keep their visibility parent-scoped for existing recovery, emitter, and test consumers.
  - [x] Move the existing NeoForge port regression-test modules into `targets/neoforge/v1_21_1/port/tests.rs` without removing or changing test bodies or fixture assertions.
  - [x] Separate NeoForge armor/entity/Mojmap Java model generation into `targets/neoforge/v1_21_1/models.rs`; retain historical MCreator model entrypoints as compatibility re-exports while model parsing and Java identifier/literal helpers live in the shared `models` namespace.
  - [x] Split NeoForge target model implementations into `models/animation.rs`, `models/armor.rs`, and `models/entity.rs`; keep `models.rs` as the stable public target facade.
  - [x] Separate legacy Java recipe and registration recovery plus its regression tests into `conversion/recipes/java_recovery.rs`; move shared assets/data recipe JSON discovery into `conversion/recipes/source_files.rs`, retain the MCreator recipe bridge API through re-exports, and point NeoForge datapack generation directly at conversion-owned scanners.
- [x] Split native_combat.rs by recovered behavior/plan types versus NeoForge runtime emission (already completed in Phase 5; this phase verified the crate-root module is a compatibility façade).
- [x] Split legacy_mob_interactions.rs by scanner family: mutation/deviant/analyzer recovery is in `conversion/entities/legacy_interactions/special_mobs.rs`; generic block interactions, special harvest, and projectile block rewards are in `conversion/entities/legacy_interactions/block_interactions.rs`.
- [x] Review `mod_graph.rs` stage boundaries; retain the cohesive source/compiled entity-registration graph because stages share indexes, inherited metadata, renderer/model links, and cross-stage regression fixtures.
- [x] Keep this extraction structural: preserve existing projectile regression tests in the port test module, now exercising the extracted emitter module through its unchanged parent-level names.

**Exit gate:** no behavior regression, duplicate implementation, or unclear module ownership is introduced.

### Phase 9 — Remove transition shims and finish documentation

- [x] Update internal imports to the new paths; target emitters now import conversion-owned records directly and cross-target implementation dependencies were removed.
- [x] Review compatibility re-exports after repository-wide code search. Retain the `mcreator_model` and `recipe_bridge` aliases because active call sites remain (5 and 11 source files respectively) and the historical API remains supported; do not remove these facades as part of this structural migration.
- [x] Update rust/README.md architecture references and contributor guidance with source/target ownership, module boundaries, and the new feature-placement flow.
- [x] Add a short ownership rule: source recovery belongs in `conversion/`, target generation belongs in `targets/<target>/<version>/`, shared model utilities belong in `models/`, and crate-root aliases remain compatibility-only.
- [x] Review the final tree against this plan and record deliberate deviations: `mod_graph` remains cohesive because its shared indexes and cross-stage fixtures make extraction artificial; legacy crate-root and target facades remain as compatibility aliases where active consumers still exist.

**Exit gate:** no stale root-level feature modules remain, all supported commands/tests pass, and the layout is documented.

## Validation checklist

Use the exact commands already configured by repository CI after each migration batch:

- [x] Rust formatting check (`cargo fmt` for engine and desktop); passed in Rust engine checks run 50441221268.
- [x] Rust unit and integration tests (`cargo test --all-targets`); passed in Rust engine checks run 50441221268.
- [x] Existing engine/parity fixture suites; the full engine all-target test suite passed in run 50441221268.
- [x] NeoForge 1.21.1 generated-project smoke build; sample conversion and Gradle build passed in run 50441221237.
- [x] MCreator export/workspace validation tests; included in the passing Rust all-target suite in run 50441221268.
- [x] Desktop/CLI compilation where affected; desktop tests, release CLI build, and desktop executable build passed in run 50441221268.
- [x] Review generated-output invariants through the committed NeoForge smoke fixture: registry output, native block families/properties, loot drops, food effects/tags, and entity/renderer output are asserted. This is a focused smoke review; whole-tree LIS/OreSpawn golden-output comparisons remain a separate known-mod parity follow-up.

A green Rust test suite alone is not sufficient when a move touches generated Java or target resources.

**Phase 8 validation complete — 2026-12-18:** all checklist gates above passed on `refactor/rust-module-layout` at `3dbd9d90a48ff06d568e1a57ed9de083d64ad06e`. Rust engine checks: [run 50441221268](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50441221268). Generated NeoForge 1.21.1 smoke test: [run 50441221237](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50441221237). Both workflows completed successfully, including formatting, engine and desktop tests, CLI/desktop builds, sample conversion, and generated-mod compilation.

**Phase 9 verification and closure — 2026-12-18:** the Phase 9 checklist was checked against the branch history and final source layout. The architecture/ownership contributor guidance was added in commit `c28580d314`; the final structural review and deliberate compatibility-facade decisions were recorded in `3542d95360`. The reviewed tree keeps the historical root paths as thin re-export façades where required (for example, `legacy_item_actions.rs`, `legacy_biome.rs`, `archive.rs`, and `mod_graph.rs`); `native_combat.rs` preserves its public compatibility surface while implementation ownership is in conversion and NeoForge target modules. The remaining `pipeline.rs` is orchestration/model-pipeline code, not an unrelocated source- or target-feature handler. The `mcreator_model` and `recipe_bridge` aliases remain intentionally because active callers still use them.

Final Rust engine checks passed in [run 50441221268](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50441221268), and the generated NeoForge 1.21.1 smoke build passed in [run 50441221237](https://github.com/BlackAstronaut-REAL/modport/actions/runs/50441221237), both on validated code commit `3dbd9d90a48ff06d568e1a57ed9de083d64ad06e`. The later branch HEAD before this closure update, `c6430b58d3afe40bfea0939b24b93847b5b1120c`, changed only `migration.md`, so the tested Rust tree is unchanged. No separate commit titled Phase 9 was necessary: its documentation and structural-review work is present in the commits above, and all Phase 9 checklist items are satisfied.

## Completion criteria

- Source handlers are separated by source platform/version and feature area.
- Shared logic is not duplicated across version folders.
- Conversion plans are distinct from target-specific emission.
- NeoForge 1.21.1 and MCreator implementations have clear ownership.
- Known-mod adapters are isolated from generic conversion logic.
- Large orchestration files have been decomposed into understandable modules.
- LIS/OreSpawn parity, fixtures, generated projects, and builds remain green.
- Compatibility shims are removed or deliberately retained as supported public API.

## Notes added during OreSpawn work (2026-12-16)

These come from features added on `main` while this branch was open. They are suggestions for the phases above, not behavior changes.

### Ownership corrections

- `legacy_item_uses.rs` only contains OreSpawn item ids (Thunder Staff, Squid Zooka, Step items, Instant Shelter/Garden, Miner's Dream, Elevator, Ray Gun). It belongs under `mods/orespawn` in Phase 6, not `source/forge/common/items`.
- `legacy_veggies.rs` is new and missing from the ownership map. `recover_huge_trees` and `veggie_dimension_suffixes` in `legacy_code_structures.rs` hardcode `OreSpawnWorld`, `ItemMagicApple` and `orespawn_duplicatorlog`. Either move them to `mods/orespawn` or generalize them before Phase 4 step 5 (worldgen).
- `legacy_dimension_travel.rs` is generic: it reads each entity's interact code and the `registerProviderType` calls. It stays under `source/forge/common/dimensions`.
- `legacy_bytecode_dimensions.rs` and `legacy_fixed_placements.rs` hold the bytecode interpreter used by tree/structure recording. Its opcode coverage grows as new builders are recorded (recently `wide`, `Boolean.valueOf`). Treat it as `parsing/bytecode` infrastructure, not a feature handler.

### Validation gaps

- The OreSpawn builder tests are ignored in CI because the compiled jar is absent, so OreSpawn output has no automated coverage. Before Phase 4, add a golden-output check: run the port on OreSpawn and LIS locally and diff or hash the output tree before and after each batch. The port is deterministic.
- A trimmed fixture with a few OreSpawn classes would let some of those ignored tests run in CI.

### Branch hygiene

- `main` keeps moving (OreSpawn fixes, engine work). Merge `main` into this branch after every batch, and move first the families nobody is editing.
- Once Phase 4 starts, put new files straight into the new layout and add a CI check that rejects new flat feature modules under `rust/src/`.

### Phase 8 suggestions

- `neoforge_port.rs` has a long run of near-identical `match write(...)` post-pass blocks. Replace them with a registry of post-pass entries (name, gate, function) that the orchestrator runs in order, so a new feature is one entry instead of an edit to the giant file.
- Several generators embed hundreds of lines of Java as raw strings. Moving them to `.java` template files loaded with `include_str!` would make them easier to edit and review.

### Resolved: Mixin config name collision

Every generated project used `modport.mixins.json` and `modport.refmap.json`. Two ported mods in one pack (OreSpawn and Lost Infinity) therefore shipped the same config name. On `main` these are now `<modId>.mixins.json` and `<modId>.refmap.json` (`neoforge_project.rs`, `native_avaritia.rs`, `native_combat.rs`, and the smoke workflow). Carry this into Phase 7 when `neoforge_project.rs` moves.

### Resolved Phase 6 mod-specific leakage

- Avaritia compatibility mixins were previously emitted by the generic combat runtime for every generated mod. The final adapter-isolation batch now passes the Lost Infinity adapter state into the combat writer and emits those mixins/config entries only for Lost Infinity. Unrelated projects retain the empty mixin config created by the project template. A regression test covers both paths.


#### Phase 8 progress record — projectile target emitters

The first decomposition slice extracts the NeoForge projectile class-name helpers, launcher Java generators, and projectile entity Java generators into `targets/neoforge/v1_21_1/port/projectile_emit.rs`. The parent `port` module imports the same helper names, so orchestrator call sites and existing regression tests retain their interfaces. This is a structural extraction only; source/compiled projectile recovery remains in `port.rs` for a separate conversion-ownership pass. Phase 8 is still in progress and no phase-level CI exit gate is claimed by this slice alone.


The second Phase 8 slice moves the target-side GUI/menu/screen Java generators into `targets/neoforge/v1_21_1/port/gui_emit.rs`. GUI plan recovery remains in its existing conversion/discovery module; the extraction does not change the plan or output contract.


The third Phase 8 slice moves NeoForge entity type/behavior Java generation, entity sound mapping, raw-cube adapters, attributes, and spawn-placement emitters into `targets/neoforge/v1_21_1/port/entity_emit.rs`. Shared entity discovery and normalized metadata remain outside the target emitter.


The fourth Phase 8 slice moves NeoForge block and block-entity Java generation into `targets/neoforge/v1_21_1/port/block_emit.rs`, including specialized facing/integer-property block helpers and block-entity class generation. Block source discovery and normalized records remain in the parent conversion pipeline.


The fifth Phase 8 slice moves target item/tool/armor generation into `targets/neoforge/v1_21_1/port/item_emit.rs`, including item registration, tool tiers, max-health wrappers, styled lore item classes, custom armor items/materials, and armor model registration. Source item/armor recovery remains outside the target emitter.


The sixth Phase 8 slice moves the generated NeoForge mod entrypoint and fluid registration/client Java emitters into `targets/neoforge/v1_21_1/port/mod_emit.rs`. Fluid discovery and normalization stay in the conversion layer; this is target-only generation.


The seventh Phase 8 slice gives creative-tab Java registration its own target emitter module and completes the entity target family by moving entity renderer registration into `entity_emit.rs`. Catalog recovery, entity model discovery, and normalized metadata remain in their existing shared/conversion ownership areas.


The eighth Phase 8 slice isolates NeoForge runtime Java generation for recovered legacy item actions, dimension routes, mob interactions, and item/block-use events in `legacy_behavior_emit.rs`. The scanners and normalized behavior plans remain in their conversion/source ownership modules.


The ninth Phase 8 slice decomposes the legacy interaction recovery module by scanner family. Special mob/mutation behavior and generic block/harvest/projectile-drop recovery now live in separate child modules. The parent retains shared Java/registry indexing, report assembly, public compatibility entrypoints, and cross-family regression tests; no test coverage was removed or relaxed.

The same review confirmed `native_combat.rs` already has the intended ownership split from Phase 5: production code is a compatibility façade over conversion-owned recovery/plans and NeoForge target runtime writers. `discovery/mod_graph.rs` remains a single discovery stage because its source and compiled indexes are jointly consumed by entity registration, renderer/model linking, and inherited behavior resolution; no materially independent stage boundary was found.


The tenth Phase 8 slice moves the central NeoForge registry/registration writer into `port/registry_emit.rs`. It consumes the recovered item, block, entity, fluid, armor, GUI, projectile, and behavior plans and delegates Java generation to the feature-specific emitter modules.


The eleventh Phase 8 slice moves target resource writing into `port/resource_emit.rs`: item and armor model resources, generated fallback textures, resource copies/updates, block loot tables, block tags, and block datapack state are now separated from source discovery and orchestration.


The twelfth Phase 8 slice moves reusable source/compiled projectile contract recovery and the normalized projectile record into `conversion/projectiles.rs`. Legacy sound identifier normalization is shared through `conversion/sounds.rs`, rather than making conversion depend on the NeoForge entity emitter. Item association and input-record traversal remain in the orchestration layer for a follow-up ownership pass because the current scanner inputs are still MCreator-owned record types.


The thirteenth Phase 8 slice completes the projectile recovery ownership move. `conversion/projectiles.rs` now owns normalized projectile profiles, source/compiled parsers, bytecode class indexing, projectile-to-launcher association, and the final `ProjectileRecord` construction. It consumes target-neutral `ProjectileSourceInput` and `ProjectileLauncherInput` records. The NeoForge port retains only a small adapter from existing MCreator discovery records, so the conversion module has no MCreator or NeoForge dependency. Existing integrated projectile regression tests remain in the port test module and exercise the conversion-owned API.


The fourteenth Phase 8 slice separates reusable legacy item property and food-effect interpretation into `conversion/items/recovery.rs`. The matching NeoForge `FoodProperties` and `Item.Properties` expression builders now live in the item target emitter. The original end-to-end item, potion, and durability regression tests remain in the port test module.


The fifteenth Phase 8 slice moves the generic registered-item recovery loop and neutral item record into `conversion/items/recovery.rs`. It now owns armor/tool filtering from neutral exclusion sets, stack-size and lore recovery, static food/property interpretation, and empty-ID diagnostics. The NeoForge port supplies a small adapter for the ArmorSet scanner's source-class/group aliases and maps the recovered record to the target item plan (including the target-only projectile association slot).


The sixteenth Phase 8 slice moves generic legacy tool/weapon recognition, durability/stat recovery, vanilla mining-tag selection, attribute baselines, lore recovery, and source warnings into `conversion/items/tool_recovery.rs`. It accepts target-neutral `ToolMaterialProperties`; the NeoForge port maps the existing material scan result into that record and adds its generated tier-field identifier afterwards.


The seventeenth Phase 8 slice extracts the pre-output source-discovery stage into `port/discovery_stage.rs`. It owns preparation, parallel scans, source release and mod-ID/package recovery, source/compiled registry-field indexing, and offline docs guidance. It returns a value object consumed by the remaining output stages; the parent orchestrator still controls project creation and all later conversion/emission order.


The discovery-stage boundary now also owns `PreparedSources`, JAR/ZIP extraction, loose Java/class staging, namespace inference, mod-ID normalization, and the original-path remapping used in diagnostics. The parent retains only the prepared roots handle and the path-display method needed during report assembly.


The discovery stage now also owns feature-domain detection. Its results feed the same docs-guide lookup and report field as before; the detector's shared file/index inputs remain read-only and no target files are written during discovery.


The eighteenth Phase 8 slice moves the pre-generation target resource stage into `port/resource_stage.rs`. This stage preserves asset-copy order, source namespaces, model texture normalization, fallback block collection, fluid texture normalization/path mapping, and native recipe materialization. Its result bundle supplies the resource root, fallback records, fluid plans, recipe report, and copied-resource count to the remaining orchestrator stages.


The nineteenth Phase 8 slice extracts the first major content-discovery stage into `port/content_stage.rs`. It returns the recovered target-facing content records and associated GUI, block-entity, machine-recipe, armor-model, health-overlay, fluid-bucket, and resource-count updates. The remaining combat and behavior plans are still sequenced separately by the orchestrator.


The twentieth Phase 8 slice moves item, armor, tool, and block recovery helpers out of the large NeoForge port module into `port/content_recovery.rs`. The functions remain available to the orchestration layer, discovery stages, and existing regression tests through parent-level imports. The move preserves existing normalized records and recovery logic; it does not change target emission or source recognition behavior.


The twenty-first Phase 8 slice separates creative-tab membership recovery from Java registration. `port/creative_stage.rs` now owns translation from legacy/custom tab metadata and recovered item records into NeoForge tab assignments, while `port/creative_emit.rs` remains responsible for generated Java. The existing parent-level function access used by orchestration and regression tests is preserved.


The content-recovery extraction now also owns item and block record deduplication. The port and content-stage call sites retain the same helper names through the existing parent-level imports; this is an ownership-only move.


The twenty-second Phase 8 slice moves the NeoForge target-side armor model, entity/projectile record, and visual resource recovery helpers into `port/model_recovery.rs`. Source model/texture association remains separate from Java emission, while the existing parent-level helper names remain available to the orchestrator and regression tests.


The twenty-third Phase 8 slice moves source texture indexing and lookup into `port/asset_recovery.rs`. The target retains a single indexed asset view for item/block/armor icon matching; the existing helper names and `TextureIndex::build` entrypoint remain available to the parent pipeline and regression tests.


The twenty-fourth Phase 8 slice extracts the compiled-registry biome/dimension scan and its existing ordered legacy post-passes into `port/compiled_worldgen_stage.rs`. An explicit context carries the source roots, graph, entity/combat state, target paths, generated-file accumulators, and warnings. The parent now sequences this stage without changing the compiled-registry scan guard or the order of the existing generation passes.


The twenty-fifth Phase 8 slice moves combat and multi-life runtime Java/resource output into `port/runtime_behavior_emit_stage.rs`. The stage consumes recovered combat, multi-life, item, armor, entity, tool-charge, Lost Infinity buff, and potion-effect plans. It preserves the prior emission order, fallback combat-plan creation, generated-file accumulation, and warning text.


The twenty-seventh Phase 8 slice moves generic combat and item-ability plan discovery into `port/combat_recovery_stage.rs`. The stage returns the enriched combat plan, tool-charge plans, adapter activation flags, Lost Infinity buff rules, world-splitter rules, and normalized potion-effect registry names. Source evidence and warning accumulation remain unchanged; runtime output remains in the separate target emitter stage.


The twenty-eighth Phase 8 slice moves entity/projectile plan linking into `port/entity_projectile_link_stage.rs`. It retains the original compiled/source model recovery, multi-life discovery, raw-cube pickup linking, generic launcher association, and projectile trail enrichment order. The stage returns its normalized records to the parent for registration, rendering, and report assembly.


The twenty-ninth Phase 8 slice moves post-content language/resource completion into `port/content_localization_stage.rs`. It preserves the localization merge rules for custom tabs, GUIs, and potion effects, writes the same mode-specific item model overrides and missing entity texture fallbacks, and returns the model-variant map to the report pipeline.


The thirtieth Phase 8 slice moves the final analysis/status artifact writers into `port/report_emit.rs`. `port_to_neoforge` still assembles the public `NeoForgePortReport`, then delegates serialization of `modport/port-analysis.json` and `modport/port-status.json` to the target-owned report emitter. The JSON schema and summary fields are preserved.


The thirty-first Phase 8 slice moves normalized-to-report plan assembly into `port/plan_assembly_stage.rs`. It builds the report-facing item/tool, block, entity, armor, projectile, and API-recognition summaries, preserving the existing source-derived fields, generated-as descriptions, and pending-feature diagnostics.


The thirty-second Phase 8 slice moves the remaining final resource passes into `port/resource_postprocess_stage.rs`: machine recipe assets, structure template relocation, generated model texture normalization, legacy loot-table rewriting, missing sound aliases, and 1.21 data-layout normalization. The parent calls each pass in its original sequence and retains warning/resource-file accumulation.


The thirty-third Phase 8 slice moves the pre-resource multi-life event writer behind `runtime_behavior_emit_stage.rs`. Its invocation remains before resource generation, preserving the prior orchestration order.


The thirty-fourth Phase 8 slice centralizes creative-tab catalog loading, item membership mapping, and assignment diagnostics in `creative_stage.rs`. The parent now receives the catalog and final tab assignments as a stage result.


The resource postprocess stage now also owns the armor display-name update pass, keeping all post-registration resource mutation behind the same target-owned stage surface.


The plan assembly stage now also constructs the public native-projectile report plans and their per-projectile pending-behavior warnings; the parent no longer maps those records inline.


The thirty-fifth Phase 8 slice completes the planned decomposition of `port_to_neoforge`: remaining direct runtime/resource/report writers now use target-owned stage entrypoints, report-facing normalized plan construction is isolated, and the orchestrator sequences the discovery, conversion, emission, postprocess, and report stages. Phase 8's full CI exit gate is still pending; this checklist records the structural work, not a green validation claim.


The thirty-seventh Phase 8 slice moves the Java-source legacy API method/usage scanner into `discovery_stage.rs`. The report-facing mapping vector is unchanged and is still consumed by `plan_assembly_stage.rs`.


The thirty-eighth Phase 8 slice moves report DTOs and report-facing plan types to `port/report_types.rs`. Public plan/report symbols are explicitly re-exported from the existing `port` module, while private intermediate model-source structs remain visible to the sibling target stages through parent-scoped imports.


The thirty-ninth Phase 8 slice moves the internal mutable working records into `port/records.rs`. The records retain parent-scoped visibility so existing stages and regression tests can use the same fields without widening the public API.


The fortieth Phase 8 slice relocates the existing NeoForge port regression-test modules to `port/tests.rs`. The parent source retains a single `#[cfg(test)] mod tests;` declaration; test bodies and fixture assertions were copied intact, and the fixture paths remain rooted at `CARGO_MANIFEST_DIR`.


The forty-first Phase 8 slice separates MCreator and NeoForge model responsibilities. Shared parsed-model IR and Java identifier/literal helpers remain target-neutral; NeoForge armor/entity/Mojmap Java generation is owned by the NeoForge 1.21.1 namespace; and the historical MCreator model module re-exports prior entrypoints for compatibility. The forty-second slice moves legacy Java recipe/registration scanning and its regression tests into `conversion/recipes/java_recovery.rs`, leaving MCreator workspace recipe-element writing in its target module. The old MCreator recipe bridge still re-exports the recovered Java recipe API.


The recipe bridge split now also removes the NeoForge recipe writer's dependency on the MCreator compatibility module: Java payload recovery and JSON recipe-file discovery are imported directly from `conversion::recipes`, while historical crate-root/Mcreator API names remain re-exported.


The resource bridge's language-key migration, model texture normalization, and sound/recipe/biome JSON rewrites now live in focused child modules under `resources/bridge/`. The parent bridge retains filesystem traversal, copy scheduling, and the existing public `copy_source_resources` function; `normalize_model_texture_references` remains re-exported at the original path.


The resource bridge now has focused language, model-texture, JSON-rewrite, and copy-worker child modules. `copy_source_resources` remains the public resource-copy entrypoint and sequences the extracted workers; no resources or transform rules were dropped.


The forty-third Phase 8 slice separates the NeoForge model implementation by generated output family while preserving the public model facade used by the porter and MCreator compatibility exports.

**Phase 8 review:** the final tree now separates the main NeoForge port into stage orchestration, conversion/recovery, target emitters, versioned model generators, resource bridge families, report DTOs, and colocated tests. Existing crate-root compatibility aliases are intentionally retained because repository-wide search still finds 5 `mcreator_model` and 11 `recipe_bridge` references. The cohesive `mod_graph` remains a deliberate exception for shared indexes, inherited metadata, renderer/model links, and cross-stage fixtures. See `rust/README.md` for the ownership rule for future work.
