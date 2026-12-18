# Rust Module Inventory and Ownership Map

**Inspected ref:** `refactor/rust-module-layout`  
**Inspection scope:** `rust/src`, its nested module directories, and the direct Rust crate consumers.  
**Purpose:** Phase 1 deliverable. This is an ownership and dependency map, not a move plan or a claim that every module is already cleanly separated.

## Inventory conclusions

- `rust/src/lib.rs` declares **106 module paths**, counting nested modules, the private `mcreator_projectile_base` implementation, and the public projectile compatibility wrapper.
- The source tree has **104 root-level Rust source files**. The nested `animation`, `bytecode`, and `source` modules contain the lower-level submodules shown below.
- `rust/src/main.rs` is a separate CLI entry point. The desktop app is a separate crate at `rust/desktop` and consumes the library's public API.
- The code is not yet cleanly divided into source recognizers, normalized plans, and target emitters. Several large modules contain two or all three responsibilities; those are explicitly marked **mixed** and are not candidates for blind moves.
- The project currently detects or supports source API families **1.7.10, 1.8.9, 1.12.2, and 1.21.1**. The presence of a version name in a fixture or comment is not proof that a whole file is tied to that version.
- In the map, **shared Forge** means the code uses common Forge-era source patterns or normalized contracts and should not be assigned to one legacy version without stronger evidence. It does not mean every possible legacy API shape is supported.
- **Target dependency** names the current output/runtime coupling. A shared source recognizer may still have a NeoForge or MCreator writer embedded in the same file.

## Refined destination rules

Use these as the Phase 1 routing rules when moving files:

| Destination | Ownership rule |
|---|---|
| `parsing/` | Low-level Java, JVM, archive, scalar-expression, and metadata parsing. No gameplay policy and no generated Java. |
| `source/forge/common/<feature>/` | Forge-era source/bytecode recognition that is not demonstrably tied to one source release. Keep version-independent recognizers shared. |
| `source/forge/v1_7_10/`, `v1_8_9/`, `v1_12_2/` | Only parsers/mappings that rely on APIs, SRG/MCP names, signatures, or data layouts specific to that release. Do not create a version folder just because a fixture comes from that version. |
| `conversion/<feature>/` | Normalized plans, behavior interpretation, and decisions that should not depend on generated Java syntax. |
| `conversion/mappings/` | Source-to-target API knowledge and semantic mapping catalogues. Keep source-version facts distinct from target-version API contracts. |
| `targets/neoforge/v1_21_1/` | NeoForge project creation, target registry/runtime code, Java emitters, and 1.21.1 resource/data-pack layout. |
| `targets/mcreator/` | MCreator workspace and element serialization, MCreator model/element exporters, and workspace validation. |
| `mods/orespan/` | OreSpawn-only generators, item/mob hooks, fixed tables, and the existing Miner's Dream exception. |
| `mods/lost_infinity/` | LIS-only behavior that cannot be represented as a generic recognizer/plan. Prefer generic source discovery plus a narrow LIS adapter. |
| `mods/compat/avaritia/` | Optional runtime integration with the external Avaritia mod. |
| `discovery/`, `models/`, `assets/`, `pipeline/` | Shared mod graph/registration discovery, model IR and viewer/export formats, resource indexing, and orchestration respectively. |

A file's **initial destination** below is its primary owner when moved intact. The mixed-responsibility notes are binding follow-up work: do not silently leave the target emitter or mod exception behind in a generic module during later split phases.

---

## File-to-destination map

### Parsing, metadata, and bytecode

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `archive.rs` | Bounded JAR/ZIP extraction; rejects unsafe paths, symlinks, and expansion. | None; archive format only. | None. | `parsing/archive.rs` | `extract_archive`, size/entry limits; 2 tests. |
| `bytecode/classfile.rs` | JVM class-file structures, constant pool, attributes, members, bootstrap methods. | JVM class-file format, not a Minecraft version. | None. | `parsing/bytecode/classfile.rs` | `ClassFile`, `MemberInfo`, constant-pool/attribute types; 2 tests. |
| `bytecode/descriptor.rs` | JVM field/method descriptor parser and slot-width accounting. | JVM descriptor format. | None. | `parsing/bytecode/descriptor.rs` | `JvmType`, `MethodDescriptor`, descriptor parsers; 2 tests. |
| `bytecode/instructions.rs` | JVM instruction boundary decoder, including switch and WIDE instructions. | JVM bytecode format. | None. | `parsing/bytecode/instructions.rs` | `Instruction`, `decode_instructions`; 3 tests. |
| `bytecode/mod.rs` | Public façade/re-exports for bytecode submodules. | JVM format. | None. | `parsing/bytecode/mod.rs` | Re-exports class-file, descriptor, instruction and model parsers. |
| `bytecode/legacy_model.rs` | Compiled `ModelBase`/`ModelRenderer` geometry recovery. | Forge/Minecraft legacy model APIs; evidence spans 1.7.10–1.12.2. | Model IR only. | `source/forge/common/rendering/compiled_model.rs` | `parse_legacy_class_file`; 3 tests, including LIS armor/model fixture. |
| `bytecode/modern_model.rs` | Compiled modern Mojmap model reconstruction. | Modern model bytecode; currently aligned to the 1.21.1 source/target API family. | Model IR only. | `source/modern/models/compiled_model.rs` | `parse_modern_bytecode_class_file`, `is_modern_model_class`, `parse_any_model_class`; no local tests counted in this file. |
| `java_scalar.rs` | Conservative affine arithmetic parser for legacy Java callback expressions. | Java expression semantics; used by legacy behavior analysis. | None. | `parsing/java/scalar.rs` | `AffineScalar`, affine/return-expression parsers; 6 tests. |
| `metadata.rs` | Reads mod metadata and dependency version ranges from legacy and modern loader descriptors. | Cross-loader metadata; not tied to one source release. | None. | `parsing/metadata.rs` | `ModMetadata`, `infer_mod_metadata`, dependency range parser; 4 tests. |
| `regex_cache.rs` | Process-wide regex cache used by scanners and exporters. | None. | None. | `parsing/regex_cache.rs` | `cached_regex`; no local tests. |
| `source/java.rs` | Java lexical helpers, comment stripping, balanced delimiters, top-level splitting, string and numeric parsing. | Java language, shared. | None. | `parsing/java/lexer.rs` | `JavaParseError` and shared Java helpers; 5 tests. |
| `source/mod.rs` | Source parser façade and re-exports. | Shared Java source. | None. | `parsing/java/mod.rs` | Re-exports Java/model parsing entry points. |
| `source_version.rs` | Evidence-based detection of 1.7.10, 1.8.9, 1.12.2, and 1.21.1 source/API families. Imports `metadata`. | Explicitly multi-version. | Target-aware only through API-release selection. | `source/version/detection.rs` | `VersionEvidence`, `SourceVersionDetection`, `detect_source_version`; 6 tests. |

### Conversion-owned normalized feature plans
| `conversion/items/recovery.rs` | Recovers generic registered item records, legacy stack size/lore, food effects, durability, rarity, fire resistance, container remainder, and no-repair semantics from shared `EquipmentSource` inputs; armor and native-tool exclusions are passed as neutral sets. | Forge-era Item/ItemFood patterns across supported legacy releases. | None; outputs `RecoveredItemRecord`, `FoodRecord`, and `RecoveredItemProperties` data. | `conversion/items/recovery.rs`. | `recover_item_records`, `RecoveredItemRecord`, `ItemRecoveryExclusions`, `FoodEffectRecord`, `FoodRecord`, `RecoveredItemProperties`; integrated regression tests remain in the port test module. |
| `conversion/items/tool_recovery.rs` | Recovers source-driven legacy tool/weapon kinds, material stats, durability, harvest level, attribute baselines, lore, and conversion warnings from shared equipment source records. | Forge-era tool/item source patterns plus a neutral material-stat index. | None; returns `RecoveredToolRecord` and does not create tier Java or generated field names. | `conversion/items/tool_recovery.rs`. | `ToolMaterialProperties`, `RecoveredToolRecord`, `recover_tools`; target-specific tier registration and field naming remain in NeoForge. |

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `conversion/projectiles.rs` | Recovers normalized projectile launch, impact, return, split, gravity, selection and trail behavior; associates projectile registrations with launch-capable items using source/compiled evidence. Imports shared Java parsing, bytecode, regex cache, and sound normalization. | Cross-release Forge-era source and compiled class patterns. | None; contains neutral input records and normalized `ProjectileRecord` plans, not generated Java. | `conversion/projectiles.rs`. | `ProjectileRecord`, projectile profile types, `ProjectileSourceInput`, `ProjectileLauncherInput`, `recover_projectile_records`; existing parity/regression tests remain in the NeoForge port test module. |
| `conversion/sounds.rs` | Normalizes legacy sound identifiers and filters known vanilla sound names for shared recovery consumers. | Legacy sound names plus the versioned vanilla sound map. | None. | `conversion/sounds.rs`. | `normalize_legacy_sound_id`; consumed by projectile recovery and NeoForge entity sound registration. |

### Shared discovery and registration analysis

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `compiled_registry.rs` | Scans loose classes and archives, resolves registrations, retains parsed classes. Imports `bytecode`. | Multiple compiled Forge/modern registration patterns; shared index. | None directly. | `discovery/compiled_registry.rs` | `CompiledClassInfo`, `CompiledRegistryIndex`, `scan_compiled_registrations`; 6 tests. |
| `compiled_block_properties.rs` | Interprets compiled block property methods using bytecode and the compiled registry. | Legacy/modern class patterns; keep shared until evidence separates them. | Block property results are consumed by MCreator/NeoForge writers. | `source/forge/common/blocks/compiled_properties.rs` | `extract_block_properties`, source-fragment scanners; 2 tests. |
| `discovery.rs` | Finds model, renderer, texture, animation, resource and source roots. | None; filesystem layout. | None. | `discovery/layout.rs` | `ModLayout`, `discover_mod_layout`; 1 test. |
| `scan.rs` | Combines layout, metadata, file counts, model candidates, class/source/resource inventory. Imports `discovery` and `metadata`. | Cross-version inventory. | None. | `discovery/project_scan.rs` | `RootScan`, `ProjectScan`, `scan_project`; integration coverage in `tests/native_baseline.rs`. |
| `mod_graph.rs` | Connects registry classes, entity metadata, AI, sounds, renderers, models and constructor arguments from source and bytecode. Imports `bytecode`, `source/java`, `compiled_registry`. | Mixed legacy and modern registrations. | Produces normalized discovery data; consumed by MCreator and NeoForge. | `discovery/mod_graph.rs` | `RendererRegistration`, `EntityMetadata`, `ModGraph`, `scan_mod_graph`; 23 tests. **Mixed**: large discovery graph should be split by discovery stage only after dependency boundaries are clear. |

### Model, animation, and asset processing

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `model.rs` | Shared serializable geometry/model IR (`Cube`, `Part`, `ParsedModel`). | None; normalized model format. | None. | `models/ir.rs` | Model structs and render-instance expansion; 2 tests. |
| `source/legacy_model.rs` | Java-source `ModelBiped`/`ModelRenderer` model parsing. Imports shared Java parsing and model IR. | Legacy Forge model APIs, 1.7.10–1.12.2. | Model IR only. | `source/forge/common/rendering/java_model.rs` | `parse_legacy_java_model`, biped base-part definitions; 5 tests. |
| `source/model.rs` | Modern Mojmap Java model parsing; imports Java parser and model IR. | Modern Mojmap model API; currently 1.21.1-oriented. | Model IR only. | `source/modern/models/java_model.rs` | `parse_modern_java_model`, `parse_java_model`; 2 tests. |
| `blockbench.rs` | Serializes model IR to Blockbench and preserves Beta 12 UUID/coordinate behavior. Imports `model`. | None; Blockbench format. | Blockbench asset format, not a game target. | `models/blockbench.rs` | `deterministic_uuid`, `calculate_origins`, `model_to_bbmodel`; 2 tests. |
| `block_model_bridge.rs` (compatibility re-export) | Blockstate/model inference, resource texture materialization, MCreator block-model metadata and source block resource copying. | Reads legacy and modern resource/model shapes. | MCreator block-model workspace output. | `targets/mcreator/blocks/model_bridge.rs` | Nine public helpers/types including `mcreator_block_model_info`, `source_block_model_render_info`, and `copy_source_block_model_resources`; 19 tests. **Mixed** source resource interpretation plus MCreator representation. |
| `animation/eval.rs` | Evaluates animation scalar expressions and trigonometric coefficients. | Generic expressions. | None. | `models/animation/eval.rs` | `evaluate`, `trig_coefficients`; 2 tests. |
| `animation/legacy.rs` | Extracts animation formulas from compiled legacy model classes. Imports bytecode and model IR. | Legacy model APIs; broad Forge-era family. | Normalized animation representation. | `source/forge/common/rendering/animation.rs` | `LegacyAnimation`, `extract_legacy_animation`; 3 tests. |
| `animation/source.rs` | Extracts animation formulas and helper calls from Java model source. Imports model IR and Java parsing. | Legacy and modern Java model source shapes. | Normalized animation representation. | `source/models/animation_source.rs` | `SourceAnimation`, `extract_java_animation`; 3 tests. |
| `animation/preview.rs` | Bakes sampled animation into Blockbench preview clips. Imports `blockbench` and model IR. | None; consumes normalized animation. | Blockbench asset format. | `models/animation/blockbench_preview.rs` | `bake_blockbench_animations`; 2 tests. |
| `animation/mod.rs` | Animation façade and re-exports. | Shared plus legacy source extraction. | Blockbench preview format. | `models/animation/mod.rs` | Re-exports evaluators, legacy/source extractors, and preview baker. |
| `legacy_model_motion.rs` | Translates compiled legacy `ModelBase` rotation logic and helper calls into animation/runtime logic. Imports bytecode. | 1.7.10–1.12.2 legacy model API. | Currently emits Java/model animation snippets; target-coupled. | `targets/neoforge/v1_21_1/runtime/model_motion.rs` | `LegacyMotion`, `translate_model_motion`; 1 test (LIS Piglin fixture). **Mixed** source bytecode translation and target-ready Java. |
| `texture.rs` | Indexes source textures and ranks model/body/auxiliary texture candidates. | Filesystem/resource layout only. | None. | `assets/texture_index.rs` | `TextureIndex`, `TextureReference`, resolution types and lookup methods; 5 tests. |
| `viewer.rs` | Renderer-neutral model scene and animation sampling for the desktop viewer. Imports Blockbench UUID/model IR. | None. | Desktop viewer data contract. | `models/viewer_scene.rs` | Scene/node/cube/keyframe types and `sample_pose`; 2 tests. |
| `pipeline.rs` | Loads model previews and converts source models to the Blockbench pipeline. Imports discovery, bytecode, Java source, model IR and texture index. | Multi-format source models. | Blockbench/preview pipeline. | `pipeline/model_pipeline.rs` | `ModelPreviewAsset`, `ModelConversion`, `load_model_preview`, `convert_model_source`; no local tests. |

### Shared Forge-era source handlers

These are the files whose primary responsibility is recognizing Forge-era source behavior. Their initial destination is a shared feature folder unless the notes identify a proven version or mod boundary. Any embedded generated-Java/resource writer is a target-coupling to extract in Phase 5.

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `source/forge/common/recipes.rs` | Defines the `ItemExpressionResolver` contract used by versioned recipe and drop converters; re-exports recipe-family entry points. | Shared resolver contract only. | None. | `source/forge/common/recipes.rs`. | `ItemExpressionResolver::resolve_item_expression`; no tests. |
| `legacy_item_actions.rs` | Item/block/fluid teleport and dimension action discovery; imports MCreator source types and Java parser. | Forge-era source patterns; do not assume one release. | Emits action plans consumed by NeoForge. | `source/forge/common/items/actions.rs` | Route/action plan types and `scan_legacy_item_actions` / block scanner; 8 tests. **Mixed** source recovery and generated event integration downstream. |
| `legacy_held_items.rs` | Held-item sounds, cooldowns, effect refresh, toggles and runtime event helper generation. Imports bytecode and equipment discovery. | Legacy source/bytecode methods; shared where method contract is shared. | Contains NeoForge Java generators. | `source/forge/common/items/held_items.rs` | `LegacyHeldItemPlan`, effect tick plan, scanners and Java generators; 6 tests. **Mixed**. |
| `legacy_enchant_on_create.rs` | Recovers legacy item-crafted enchantment calls. Imports bytecode. | SRG enchantment fields are specifically 1.7.10-era evidence. | Writes NeoForge event runtime. | `source/forge/v1_7_10/items/enchant_on_create.rs` | `scan`, `write_enchant_on_create`; no local tests. **Mixed** parser plus NeoForge writer. |
| `legacy_item_models.rs` | Reads legacy custom held-item renderers and their transforms from compiled classes. | Legacy Forge item renderer API, primarily 1.7.10-era. | Writes NeoForge item renderer/model support. | `source/forge/common/rendering/item_renderer.rs` | `GlOp`, `ItemRender`, `scan`, `write_item_models`; no local tests. **Mixed**. |
| `legacy_block_drops.rs` | Reads legacy block drop/quantity overrides. | Explicit 1.7.10 block method names and shapes. | Writes modern loot resources. | `source/forge/v1_7_10/blocks/drops.rs` | `write_block_drops`; no local tests. **Mixed** parser/resource writer. |
| `legacy_block_render.rs` | Reads opacity/render-layer overrides and source block render-layer calls. Imports bytecode and Java parser. | Includes 1.12 `BlockRenderLayer` semantics plus older SRG aliases. | Maps to NeoForge render types. | `source/forge/common/blocks/render_layer.rs` | `source_render_type`, `render_type`; 1 test. **Mixed** source contract and target render mapping. |
| `legacy_block_transparency.rs` | Counts transparent/semi-transparent pixels and patches generated block model render types. | None; resource alpha inspection. | NeoForge resource/model mutation. | `conversion/blocks/texture_render_policy.rs` | `write`; no local tests. Target-coupled writer. |
| `legacy_flying.rs` | Detects flyers from superclass and movement/fall behavior in compiled entities. Imports bytecode/registry. | Legacy entity superclass/method patterns; not one source release proven. | Feeds entity AI/runtime output. | `source/forge/common/entities/flying.rs` | `flying_entity_classes`, `water_entity_classes`; 1 test. |
| `legacy_mob_drops.rs` | Compatibility façade for shared compiled death-drop recognition and versioned decompiled drop conversion. | Compiled JVM method shapes stay shared; decompiled `func_70628_a` / `dropFewItems` source is Forge 1.7.10. | NeoForge entity drop helpers. | `source/forge/common/entities/drops.rs` (`write_compiled`, `write_with_resolver`) plus `source/forge/v1_7_10/entities/drops.rs` (`write`). | 4 existing compiled-drop tests; root façade retains both historical writer names. |
| `legacy_mob_interactions.rs` (compatibility façade) | Re-exports source recovery from `conversion/entities/legacy_interactions.rs`; no target Java generation remains here. | Mixed Forge-era source/bytecode patterns. | No direct target dependency. | `conversion/entities/legacy_interactions/{special_mobs,block_interactions}.rs` for scanner families; the parent retains shared indexing, plan types, report assembly, and cross-family tests. | Preserves the historical public path; scanner families are separated without changing public recovery signatures. |
| `legacy_spawn.rs` | Recovers entity spawn weights, categories and biome restrictions from compiled registrations. Imports bytecode/registry. | Forge-era registration patterns, shared. | Emits NeoForge biome modifiers. | `source/forge/common/entities/spawn.rs` | `SpawnRule`, `scan_spawn_rules`, `write_spawn_rules`; 2 tests. **Mixed**. |
| `source/forge/v1_12_2/audio/sound_events.rs` (`legacy_sounds.rs` compatibility façade) | Maps legacy sound names and 1.12.2 SoundEvents SRG fields to normalized sound constants. | Explicit 1.12.2 mapping table plus legacy string aliases. | Runtime sound resolution helper. | `source/forge/v1_12_2/audio/sound_events.rs`. | `vanilla_sound_constant`, `legacy_sounds_java`; 1 test. Historical root and nested audio module paths remain compatibility exports. |
| `legacy_translucent_mobs.rs` | Detects alpha in entity textures and patches generated renderer render type. | Texture alpha only. | NeoForge renderer output. | `targets/neoforge/v1_21_1/runtime/translucent_mobs.rs` | `write`; no local tests. Target-coupled writer. |
| `legacy_dimension.rs` | Recovers legacy WorldProvider flags and emits dimension/dimension-type definitions. Imports bytecode/registry/grid plans. | Forge-era dimension provider APIs; several legacy releases. | Writes 1.21.1 dimension JSON. | `source/forge/common/dimensions/providers.rs` | `LegacyDimension`, scanner, JSON builders/writers; 7 tests. **Mixed**. |
| `legacy_dimension_mirror.rs` | Detects chunk-watch handlers that mirror another dimension (Infinite Murk is a fixture/use case). Imports bytecode/registry/dimension plan. | Forge event/source pattern, not inherently LIS-only. | Emits NeoForge chunk-watch handler. | `source/forge/common/dimensions/mirror.rs` | `LegacyDimensionMirrorPlan`, scanner and Java writers; 4 tests. **Mixed**, with LIS fixture coverage but no reason to make the generic detector LIS-only. |
| `legacy_dimension_travel.rs` | Finds entity dimension-transfer actions and village structure sets. Imports `LegacyDimension`. | Legacy Forge APIs. | Writes NeoForge travel and structure-set Java/resources. | `source/forge/common/dimensions/travel.rs` | `write_entity_travel`, `write_village_sets`; no local tests. **Mixed**. |
| `legacy_biome.rs` | Recovers legacy biome climate and relocates pre-1.13 structure NBT assets. Imports bytecode/registry. | Legacy biome APIs; pre-1.13 resource layout. | Writes modern biome/structure resources. | `source/forge/common/worldgen/biomes.rs` | `LegacyBiome`, scanner, JSON writer, structure relocation helpers; 3 tests. **Mixed**. |
| `legacy_biome_decoration.rs` | Recovers source biome decoration and paired biome bands; imports biome/noise plans and bytecode/registry. | Legacy biome.decorate source patterns; shared with data-driven fixtures. | Writes NeoForge feature/modifier output. | `source/forge/common/worldgen/biome_decoration.rs` | `LegacyBiomeDecorationPlan`, scan/write APIs; 3 tests. **Mixed**; LIS Shadow/Molten Sea fixtures are coverage, not by themselves a version boundary. |
| `legacy_bytecode_dimensions.rs` | Recovers flat/noise dimensions from compiled chunk providers and joins biome/structure information. Imports bytecode, registry, biome, structure, dimension and noise modules. | Legacy compiled chunk-provider patterns. | Writes dimension content. | `source/forge/common/dimensions/compiled_generators.rs` | Flat-dimension scan/write and noise/dimension spawn APIs; no local tests. **Mixed**. |
| `legacy_fixed_placements.rs` | Small bounded bytecode interpreter for fixed structure placements and builder calls. Imports bytecode and registry. | JVM interpreter is shared; legacy generator call contracts vary. | Feeds modern structure placement output. | `source/forge/common/worldgen/fixed_placements.rs` | `FixedPlacement`, recorded placement types, recovery/builder helpers; 4 tests. |
| `legacy_grid_bytecode.rs` | Interprets compiled CSV-grid generator resolver methods and produces the common grid plan. Imports bytecode, registry and grid plan types. | Legacy compiled generator bytecode; shared interpreter. | Grid plan consumed by NeoForge generator writers. | `source/forge/common/worldgen/grid_bytecode.rs` | `generates_no_terrain`, `plan_from_bytecode`; 3 tests. |
| `legacy_grid_worldgen.rs` | Source parser and normalized plans for CSV grids, Cartographer rooms, outpost random templates and placements. Imports registry. | Legacy Java source patterns; no fixed mod IDs/CSV names in core recognizers. | Contains NeoForge generator/template writers. | `source/forge/common/worldgen/grid_source.rs` | Grid/Cartographer/random-template plan types and scan/write APIs; 13 tests. **Mixed**. |
| `legacy_noise_worldgen.rs` | Source-backed classic octave terrain, biome bands, cave and block registry recovery. Imports bytecode, registry, biome and dimension plans. | Legacy noise/chunk provider APIs; source patterns span legacy Forge. | Emits custom NeoForge generator Java. | `source/forge/common/worldgen/noise.rs` | Noise/cave plan types, scanners and generator writer; 5 tests. **Mixed**; LIS Shadow Sea coverage is not a reason for a LIS-only home. |
| `legacy_model_motion.rs` | See model/animation table. | Legacy compiled model APIs. | Java animation snippets. | `targets/neoforge/v1_21_1/runtime/model_motion.rs` | Listed above. |
| `mods/orespan/projectiles/hits.rs` (`legacy_projectile_hits.rs` compatibility facade) | Recognizes OreSpawn projectile impact behavior and emits target hit code. | Current implementation is OreSpawn-specific. | NeoForge projectile runtime. | `mods/orespan/projectiles/hits.rs` | `write`; 2 tests. |

### Shared Forge combat namespace

| `source/forge/common/combat.rs` | Namespace reserved for genuinely shared projectile/hit-hook recognizers; it no longer re-exports the OreSpawn-only projectile impact writer. | Shared Forge contract only; no generic handler has been isolated yet. | None. | Add source recognizers here only after proving they are not mod-specific. | No current implementation. |

### Version-specific Forge handlers

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `source/forge/v1_7_10/recipes.rs` (`legacy_recipes.rs` compatibility façade) | Parses Forge 1.7.10 `GameRegistry.addRecipe` / `addShapelessRecipe` / `addSmelting` calls and resolves legacy item fields/registration strings; generic across 1.7.10 mods. | Explicit 1.7.10 `GameRegistry`, MCP/SRG names and `ItemStack` expressions. | Emits NeoForge 1.21.1 recipe JSON. | `source/forge/v1_7_10/recipes.rs`. | `Resolver`, `build_resolver`, `registration_texts`, `write_recipes`, `clean_recipes`; shared `ItemExpressionResolver` contract implemented here; no local tests. **Mixed source parser and target resource writer**. |
| `source/forge/v1_7_10/mappings.rs` | Owns SRG-to-MCP field lookup, 1.7.10 item/block aliases, and the embedded item/block field CSV. | Explicit Forge 1.7.10. | Compile-time mapping functions returning 1.21 item identifiers. | Keep under `source/forge/v1_7_10/mappings.rs`. | `mcp_name`, `vanilla_id`, `vanilla_item_for_field`; no tests. The former `legacy_recipes::vanilla_item_for_field` path remains a compatibility re-export. |
| `source/forge/v1_7_10/entities/drops.rs` | Builds the versioned 1.7.10 item resolver for decompiled `dropFewItems` bodies, then delegates conversion to the shared drop writer. | Explicit Forge 1.7.10 `func_70628_a`, `GameRegistry` registration and `ItemStack` expressions. | Shared NeoForge mob-drop emitter. | `source/forge/v1_7_10/entities/drops.rs`. | `write`; no tests. Root `legacy_mob_drops::write` remains a compatibility re-export. |
| `source/forge/v1_7_10/worldgen/chest_loot.rs` (`legacy_chest_loot.rs` compatibility façade) | Parses `ChestGenHooks` / `WeightedRandomChestContent`, follows in-mod builder calls, resolves chest entries and emits vanilla chest hook handlers. | Explicit Forge 1.7.10 chest hook and weighted loot APIs. | NeoForge loot-table JSON and `LootTableLoadEvent` handler. | `source/forge/v1_7_10/worldgen/chest_loot.rs`. | `LootEntry`, `LootTable`, `LootIndex`, `table_json`, `write_hooks`; no local tests. Call graph now follows classes present in the scanned source registry instead of hardcoding OreSpawn package names. |

### Explicit OreSpawn implementation

These files contain OreSpawn class names, item IDs, entity names, templates, or `OreSpawnMain` assumptions. Their current implementations must not be moved into generic source/Forge handlers intact.

| Current file/module | Confirmed responsibility | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `mods/orespan/entities/beaver_chop.rs` (`legacy_beaver_chop.rs` compatibility facade) | OreSpawn Beaver tree-felling AI and generated goal. | OreSpawn entity source plus Forge-era mob AI. | NeoForge Java goal. | `mods/orespan/entities/beaver_chop.rs` | `write`; no tests. |
| `mods/orespan/entities/cages.rs` (`legacy_cages.rs` compatibility facade) | OreSpawn CritterCage/EntityCage capture and release tables. | OreSpawn classes and 1.7.10-era registrations. | NeoForge cage runtime. | `mods/orespan/entities/cages.rs` | `CageTables`, `scan`, `write_cages`; no tests. |
| `mods/orespan/worldgen/chaos_dimension.rs` (`legacy_chaos_dimension.rs` compatibility facade) | OreSpawn Chaos dimension generator/template patch. | OreSpawn `ChunkProviderOreSpawn6`. | NeoForge dimension and generator Java. | `mods/orespan/worldgen/chaos_dimension.rs` | `write`; no tests. |

| `mods/orespan/worldgen/code_structures.rs` (`legacy_code_structures.rs` compatibility facade) | Owns the OreSpawn builder catalogue, structure-specific recovery/orchestration, provider suffix conventions, and Duplicator-log feature lookup. Calls the shared fixed-placement bytecode interpreter. | OreSpawn-specific `GenericDungeon` / provider builders and source registration conventions. | NBT templates and NeoForge feature/placement registrations. | `mods/orespan/worldgen/code_structures.rs`; generic block-state and fixed-placement interpretation remain shared. | `CodeStructure`, structure recovery, tree/variant and writer helpers; 3 tests (2 require the compiled OreSpawn tree and are baseline-ignored). **Adapter-specific orchestration over shared interpretation**. |
| `mods/orespan/worldgen/crystal_dungeon.rs` (`legacy_crystal_dungeon.rs` compatibility facade) | OreSpawn Crystal Maze and Crystal chest/spawner runtime. | OreSpawn CrystalMaze/loot conventions. | NeoForge feature Java. | `mods/orespan/worldgen/crystal_dungeon.rs` | `write`; no tests. |
| `mods/orespan/items/food_effects.rs` (`legacy_food_effects.rs` compatibility facade) | OreSpawn fish food potion-effect recovery. | OreSpawn fish classes and legacy potion fields. | NeoForge food properties. | `mods/orespan/items/food_effects.rs` | `write`; no tests. |
| `mods/orespan/items/uses.rs` (`legacy_item_uses.rs` compatibility facade) | Thunder Staff, Squid Zooka, Step Up/Down/Across, Instant Shelter and Miner's Dream. | Explicit OreSpawn item classes. | NeoForge item behavior Java. | `mods/orespan/items/uses.rs` | `write`; no tests. |
| `mods/orespan/entities/stats.rs` (`legacy_mob_stats.rs` compatibility facade) | Patches OreSpawn configured health/attack/defense values into generated entity attributes. | `OreSpawnMain.get_mobstats`. | NeoForge entity attributes. | `mods/orespan/entities/stats.rs` | `write`; no tests. |
| `mods/orespan/worldgen/ore_generation.rs` (`legacy_ore_gen.rs` compatibility facade) | OreSpawn world/chunk ore generation. | OreSpawn registration/source conventions. | NeoForge configured/placed features and biome modifiers. | `mods/orespan/worldgen/ore_generation.rs` | `write`; no tests. |
| `mods/orespan/worldgen/skylands.rs` (`legacy_skylands.rs` compatibility facade) | OreSpawn Islands floating island feature. | OreSpawn Island/IslandBlock classes. | NeoForge worldgen feature. | `mods/orespan/worldgen/skylands.rs` | `has_island_generator`, `write_skylands`; no tests. |
| `mods/orespan/entities/spawn_eggs.rs` (`legacy_spawn_eggs.rs` compatibility facade) | Parses OreSpawn ItemSpawnEgg mapping and emits matching spawn egg behavior. | OreSpawn ItemSpawnEgg class. | NeoForge item/entity spawning runtime. | `mods/orespan/entities/spawn_eggs.rs` | `write`; no tests. |
| `mods/orespan/entities/spawn_rules.rs` (`legacy_spawn_rules.rs` compatibility facade) | OreSpawnMain natural spawn rules and mappings. | OreSpawnMain registration table. | NeoForge biome modifiers and placements. | `mods/orespan/entities/spawn_rules.rs` | `write`; no tests. |
| `mods/orespan/items/sword_hits.rs` (`legacy_sword_hits.rs` compatibility facade) | Poison/Fairy/Rat/Experience sword special hit behavior. | OreSpawn sword classes and registrations. | NeoForge combat event runtime. | `mods/orespan/items/sword_hits.rs` | `write`; no tests. |
| `mods/orespan/items/ultimate_bow.rs` (`legacy_ultimate_bow.rs` compatibility facade) | OreSpawn Ultimate Bow instant-fire and enchantment behavior. | Explicit UltimateBow/UtlimateArrow classes and 1.7.10 fields. | NeoForge item/projectile runtime. | `mods/orespan/items/ultimate_bow.rs` | `write`; no tests. |
| `mods/orespan/blocks/vanilla_machines.rs` (`legacy_vanilla_machines.rs` compatibility facade) | OreSpawn workbench/crystal furnace rebuilt on vanilla machine behavior. | OreSpawn machine registrations plus Forge-era machine APIs. | NeoForge block/menu/furnace runtime. | `mods/orespan/blocks/vanilla_machines.rs` | `write_vanilla_machines`; no tests. |
| `mods/orespan/worldgen/veggies.rs` (`legacy_veggies.rs` compatibility facade) | OreSpawn addVeggies worldgen feature and placement probabilities. | OreSpawn worldgen calls and registered crop IDs. | NeoForge feature/modifier JSON. | `mods/orespan/worldgen/veggies.rs` | `write`; no tests. |
| `mods/orespan/blocks/tints.rs` (`legacy_block_tints.rs` compatibility facade) | Recovers OreSpawnMain registration and OreSpawn leaf/AntBlock tint rules. | Explicit OreSpawn classes and 1.7.10 rendering calls. | NeoForge block color handlers. | `mods/orespan/blocks/tints.rs` | `write`; no tests. |
| `mods/orespan/miners_dream.rs` (`mod_specific.rs` compatibility facade) | Current OreSpawn Miner's Dream command/config exception. | OreSpawn ID/package conventions. | NeoForge command and saved-data Java. | `mods/orespan/miners_dream.rs` | `write`; no tests. |

### Combat, health, entity abilities, and optional compatibility

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `native_combat.rs` | Compatibility facade re-exporting generic combat recovery, normalized plans, and historical runtime generator paths. | Legacy source/bytecode conventions; not one source release. LIS regression fixtures remain shared where the recognizer is generic. | Re-exports NeoForge 1.21.1 runtime emitters owned under `targets/neoforge/v1_21_1/runtime/`. | `conversion/combat/recovery.rs` for source/compiled discovery; `conversion/combat/plan.rs` for normalized data; target runtime modules for Java/resource output. | Compatibility API retained; recovery tests remain in the conversion module and target-emission tests live beside their writers. **Former critical mixed module, Phase 5 split complete; Phase 8 re-verified**. |
| `native_multilife.rs` | Detects entities with multiple lives, dynamic caps, true-death follow-up spawns and writes death runtime. Imports bytecode, Java parsing and `mod_graph`. | Legacy entity behavior, shared recognizer with LIS deviants fixture. | NeoForge death-event Java. | `conversion/entities/multi_life.rs` initially; runtime moves to NeoForge target in Phase 5/8. | Multi-life plan/death effect types, discovery and runtime writers; 10 tests. **Mixed**. |
| `conversion/combat/health_overlay.rs` (`native_health.rs` compatibility façade) | Recovers source/compiled custom current/max-health HUD behavior, atlas glyph mapping, animation, compact threshold and offsets. Imports Java parsing, bytecode and source asset inspection. | Legacy client HUD pattern. | NeoForge 1.21.1 GUI-layer Java and texture-resource copying. | Discovery and `NativeHealthOverlayPlan` in `conversion/combat/health_overlay.rs`; GUI writer and texture copier in `targets/neoforge/v1_21_1/runtime/health_overlay.rs`. | Five tests retained across conversion/target modules; root and historical runtime API facades remain. |
| `mods/lost_infinity/player_life.rs` (`native_life.rs` and `conversion/entities/player_life.rs` compatibility façades) | Recovers Life Vessel, Blightcyst and Bionic Veggitron item/armor/entity bindings. | Lost Infinity-specific behavior; selected by the adapter registry. | NeoForge player/death event Java remains in `targets/neoforge/v1_21_1/runtime/player_life.rs`. | `mods/lost_infinity/player_life.rs` | `NativePlayerLifePlan`, discovery and 1 registry-derived plan test; target runtime tests remain with target. |
| `mods/lost_infinity/pickle_buff.rs` (`native_pickle_buff.rs` and `conversion/entities/pickle_man_buff.rs` compatibility façades) | Recovers Pickle Man per-stack combat buff semantics from compiled legacy item/entity bytecode. | Lost Infinity-specific Pickle Man/Sabre behavior; selected by the adapter registry. | NeoForge Java remains in `targets/neoforge/v1_21_1/runtime/pickle_man_buff.rs`. | `mods/lost_infinity/pickle_buff.rs` | `NativePickleManBuffRule`, compiled fixture discovery tests; target runtime tests remain with target. |
| `conversion/items/tool_charges.rs` (`native_tool_charges.rs` compatibility façade) | Recovers charging stations, matching pickaxe, Reactive Crystal materials, ore/chunk pairs and depletion relationships. | Generic registry/source pattern; LIS fixture remains regression coverage, not a fixed mod-specific lookup. | NeoForge 1.21.1 item/block event Java and file writing. | Discovery and normalized plan/input records in `conversion/items/tool_charges.rs`; event writer in `targets/neoforge/v1_21_1/runtime/tool_charges.rs`. | Three tests retained across conversion/target modules; root and historical runtime APIs remain. |
| `native_world_splitter.rs` | Detects stationary area-effect entities summoned by items and emits aura/lifetime runtime. Imports bytecode and combat input types. | Source behavior pattern; LIS fixture currently exercises it. | NeoForge entity/item runtime. | `conversion/combat/world_splitter.rs` initially; runtime to NeoForge target. | `NativeWorldSplitterRule`, discovery and writer; 1 test. **Mixed**. |
| `conversion/combat/nullable_projectiles.rs` (`native_nullable.rs` compatibility façade) | Recovers IMaxNullable-style radial projectile reactions and merges normalized rules into the combat plan. Imports shared combat plan types. | Legacy interface/source pattern; no mod-specific identifier requirement. | No direct writer; the parent combat emitter consumes its normalized rules. | `conversion/combat/nullable_projectiles.rs`. | `discover_nullable_projectile_reactions`, `merge_nullable_projectile_reactions`; 1 test. |
| `native_avaritia.rs` | Optional Avaritia Sword of the Cosmos/tool compatibility mixins; routes external damage through the LIS combat policy. | External Avaritia integration, not a legacy source parser. | NeoForge mixin config and Java runtime. | `mods/compat/avaritia/neoforge.rs` | Mixin generators and writer; 2 tests. |
| `mods/orespan/items/sword_hits.rs` (`legacy_sword_hits.rs` compatibility facade) | OreSpawn-only sword effects; see OreSpawn table. | OreSpawn-specific. | NeoForge. | `mods/orespan/items/sword_hits.rs` | Listed above. |
| `legacy_mob_interactions.rs` | Contains LIS-oriented deviator, mutation, true-death, special harvest and projectile reward behavior mixed with generic source interaction scanners. | Mixed Forge-era. | NeoForge event runtime. | See shared source table; split generic scan and `mods/lost_infinity` behavior before final ownership. | 36 tests. |

### Native feature discovery and NeoForge runtime adapters

These files have the `native_` prefix but are not one ownership family. The target coupling column is important: discovery plans should not be stranded under the target merely because the current module also emits Java.

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `native_block_entity.rs` (compatibility façade) | Links BlockEntityType registrations to actual generated blocks. | Modern NeoForge source registration shapes plus legacy tile-entity patterns. | Generated NeoForge registration is assembled by the target port. | Discovery lives in `conversion/blocks/block_entity.rs`; target registration is emitted by `targets/neoforge/v1_21_1/port.rs`. | `BlockEntitySourceRecord`, `discover_block_entities`; 2 tests. |
| `native_fluid.rs` (compatibility façade) | Discovers fluids, still/flow textures and associated block/bucket registrations. Imports MCreator block types. | Legacy and modern Java registrations. | NeoForge fluid/block/bucket resources and texture atlas normalization. | Discovery/normalized source record in `conversion/blocks/fluid.rs`; texture/resource writer in `targets/neoforge/v1_21_1/resources/fluid_textures.rs`. | `NativeFluidSource`, `discover_native_fluids`, `normalize_fluid_textures`; 2 discovery tests. |
| `native_gui.rs` | Reconstructs legacy block openGui → IGuiHandler → screen/menu chain, slots, buttons and packets. Imports Java parser, bytecode and compiled registry. | Legacy Forge GUI/container APIs. | NeoForge menu/screen/event runtime. | `conversion/blocks/gui.rs` initially; target runtime split later. | GUI slot/button/plan types and source/compiled discovery; 6 tests. **Mixed**. |
| `native_machine_recipes.rs` | Discovers recipes tied to custom machine classes/menus and generates runtime support. Imports bytecode, registry, GUI and recipe bridge. | Legacy machine/menu source and compiled patterns. | NeoForge machine menu/recipe runtime. | `conversion/recipes/machine_recipes.rs` initially; runtime target split later. | Ingredient/recipe plan types, source/compiled discovery and Java writer; 25 tests. **Mixed**. |
| `native_recipe_bridge.rs` (compatibility façade) | Materializes Java helper and JSON recipes into 1.21.1 datapack recipe files. Imports `recipe_bridge`. | Legacy source recipes and modern JSON. | NeoForge 1.21.1 recipe schema and unlock advancement. | Target writer in `targets/neoforge/v1_21_1/resources/recipes.rs`; legacy recipe recovery is currently shared through `recipe_bridge` and remains a Phase 8 split candidate. | `NativeRecipeReport`, brewing payload and `export_native_recipes`; 4 tests. **Target writer moved; shared recipe recovery remains mixed**. |
| `native_lore.rs` | Extracts formatted tooltip/lore from legacy source, bytecode, constructor variants and language entries. Imports bytecode. | Legacy tooltip/localization APIs; multiple releases. | Produces native component style expressions and language data. | `conversion/localization/lore.rs` | Lore/language index types and source/compiled extraction functions; 12 tests. **Mixed** parsing plus target component styling. |
| `localization.rs` | Reads legacy .lang and en_us.json, language registry calls, tooltip descriptions and creative-tab catalogs/migrations. | Multiple legacy and modern localization formats. | Has both MCreator and NeoForge-facing consumers. | `conversion/localization/catalog.rs` | `LocalizationCatalog`, `CustomCreativeTab`, `CreativeTabCatalog`, name/description/language migration APIs; 6 tests. **Mixed** source discovery and target migration. |
| `sound_aliases.rs` (compatibility re-export) | Repairs missing sound event keys by matching registered sounds to sound resources. | No version-specific source API. | Rewrites NeoForge 1.21.1 `sounds.json`/sound registrations. | `targets/neoforge/v1_21_1/resources/sound_aliases.rs` | `alias_missing_events`; no local tests. |
| `mods/orespan/entities/spawn_eggs.rs` (`legacy_spawn_eggs.rs` compatibility facade) | OreSpawn ItemSpawnEgg behavior. | OreSpawn-specific. | NeoForge spawn behavior. | `mods/orespan/entities/spawn_eggs.rs` | See OreSpawn table. |
| `mods/orespan/entities/spawn_rules.rs` (`legacy_spawn_rules.rs` compatibility facade) | OreSpawn natural spawn table. | OreSpawn-specific. | NeoForge biome modifiers. | `mods/orespan/entities/spawn_rules.rs` | See OreSpawn table. |

### MCreator target

The MCreator-owned exporter/workspace implementations now live under `targets/mcreator/`. The former crate-root `mcreator_*` names below are compatibility aliases or public wrappers retained for callers. Reusable source discovery, parsing, and normalized data stay in shared/source/conversion modules; mixed model and recipe responsibilities are explicitly reserved for Phase 8.

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `mcreator_armor.rs` (compatibility alias `crate::mcreator_armor`) | Discovers armor sets/stats/textures and serializes MCreator armor elements. Imports source/bytecode/registry. | Source and compiled legacy/modern armor registration. | MCreator element schema. | `targets/mcreator/armor.rs` | Armor source/record/report, discovery/build/export APIs; 12 tests. |
| `mcreator_block.rs` (compatibility alias `crate::mcreator_block`) | Discovers block classes/properties and serializes block elements. Imports source parser. | Legacy and modern block classes. | MCreator element schema. | `targets/mcreator/block.rs` | Block source/record/report, discovery/property/build/export APIs; 16 tests. |
| `mcreator_entity.rs` (compatibility alias `crate::mcreator_entity`) | Builds/writes living entity elements from entity metadata and animation/model records. Imports `mod_graph` and `mcreator_model`. | Consumes normalized source metadata. | MCreator element schema/template. | `targets/mcreator/entity.rs` | Template/build/write helpers; 4 tests. |
| `mcreator_equipment.rs` (compatibility alias `crate::mcreator_equipment`) | Discovers items/tools, classifies tool types and material stats, builds item elements. Imports bytecode/source. | Legacy and modern item registration. | MCreator item schema. | `targets/mcreator/equipment.rs` | Equipment/material/source/record/report types, discovery/classification/build/export APIs; 35 tests. |
| `mcreator_model.rs` (compatibility re-export) | Parses model source and emits MCreator/NeoForge model Java and animations. Imports bytecode, model IR and Java model parsing. | Both legacy and modern model source. | MCreator model format and NeoForge Java model output coexist. | `targets/mcreator/models.rs`; common parser/IR dependencies remain shared. | Model/animation records, Java generators and model export APIs; 16 tests. **Mixed across targets; implementation moved intact in Phase 7 and decomposition remains Phase 8 work**. |
| `mcreator_plant.rs` (compatibility alias `crate::mcreator_plant`) | Builds plant element schema and discovers registered flower/plant classes. | Legacy/modern source registration. | MCreator plant element schema. | `targets/mcreator/plant.rs` | Plant record/report/build/export APIs; 2 tests. |
| `mcreator_worldgen.rs` (compatibility alias `crate::mcreator_worldgen`) | Converts resource biome/dimension definitions to MCreator workspace elements. | Resource layout normalized from source. | MCreator worldgen schema. | `targets/mcreator/worldgen.rs` | Worldgen record/report/export APIs; 2 tests. |
| `mcreator_projectile` (public compatibility wrapper) | Discovers and exports projectiles, models, launchers and projectile metadata. | Legacy and modern source/bytecode. | MCreator projectile elements; shares implementation with the visual pass. | `targets/mcreator/projectile.rs` | Projectile source/record/report, discovery/export APIs; 9 tests. |
| `mcreator_projectile_visuals.rs` (compatibility alias) | Applies renderer/model/texture visual metadata to exported projectile elements. Imports `mod_graph` and model IR. | Shared source renderer metadata. | MCreator projectile/model schema. | `targets/mcreator/projectile_visuals.rs` | `ProjectileVisualReport`, `apply_projectile_visuals`; 2 tests. |
| `mcreator_workspace.rs` (compatibility alias) | Coordinates entity model exports, renderer links and workspace entity serialization. Imports MCreator entity/model, graph, source bridge and texture index. | Source model/renderer discovery. | MCreator workspace. | `targets/mcreator/workspace_export.rs` | Workspace report and scan/export APIs; 1 test. |
| `mcreator_pipeline.rs` (compatibility alias) | Sequences MCreator export stages and aggregates reports/validation. | None beyond stage inputs. | MCreator workspace. | `targets/mcreator/pipeline.rs` | Stage/export report types and `export_all_to_workspace`; 6 tests. |
| `workspace_validation.rs` (compatibility alias) | Validates MCreator workspace descriptors, elements, IDs and resource references. | None; validates target artifact. | MCreator schema. | `targets/mcreator/validation.rs` | Validation report/issue types and `validate_workspace`; 4 tests. |
| `source_bridge.rs` (compatibility re-export) | Copies generated model/animation sources and updates MCreator element metadata/manifests. | Model source inputs from multiple formats; shared model discovery remains in shared modules. | MCreator workspace output. | `targets/mcreator/workspace/source_bridge.rs` | Model/animation copy, package-header synthesis, texture-animation metadata, workspace metadata helpers; 3 tests. |
| `gradle_bridge.rs` (compatibility alias) | Compiles a generated workspace, validates it, records Gradle diagnostics and reports. | None; host build integration. | Currently used by MCreator workspace/CLI build flow; Gradle is also used by generated NeoForge smoke builds. | `targets/mcreator/compile.rs`. | Compile diagnostic/report types and `compile_workspace`; 5 tests. **Mixed build orchestration**. |
| `recipe_bridge.rs` (compatibility alias) | Parses legacy Java and JSON recipes, resolves vanilla/mod IDs, creates MCreator recipe tokens and reports. Imports Java parser. | Has source-side legacy Java recipe recovery. | MCreator output plus reusable normalized recipe data. | `targets/mcreator/recipes.rs` (mixed legacy recipe recovery and MCreator token serialization; Phase 8 can split the reusable source/conversion portion). | Recipe mapping/export/report and Java recipe payload types/functions; 19 tests. **Mixed source parser, conversion map and MCreator serializer**. |

### NeoForge 1.21.1 target, resource layout, and orchestration

| Current file/module | Responsibility and important imports | Source API dependency | Target dependency | Initial destination | Public surface / tests |
|---|---|---|---|---|---|
| `data_layout_121.rs` | Normalizes data-pack folder names and recipe result shape for Minecraft 1.21. | None; target data format. | NeoForge/Minecraft 1.21.1 resources. | `targets/neoforge/v1_21_1/registry/data_layout.rs` | `normalize`; no local tests. |
| `neoforge_docs.rs` | Offline, version-pinned NeoForge docs index/search/knowledge extraction. | None. | Strictly NeoForge 1.21.1 docs. | `targets/neoforge/v1_21_1/docs.rs` | Docs manifest/page/knowledge/index types, search/guide/status APIs; 7 tests. |
| `neoforge_project.rs` | Creates NeoForge 1.21.1 project/Gradle scaffold. | None. | Strictly NeoForge 1.21.1. | `targets/neoforge/v1_21_1/project.rs` | Project report, create/launcher/version constants; 5 tests. |
| `neoforge_port.rs` | Main conversion orchestrator: source scan, content discovery, resource copy, feature plans, registry/resource emission and analysis report. Imports a very large cross-section of source, conversion and target modules. | Multiple source formats/releases. | NeoForge 1.21.1 output. | `targets/neoforge/v1_21_1/port.rs`; projectile recovery/association now belongs to `conversion/projectiles.rs` with a thin MCreator input adapter; target Java/registry/resource emitters are extracted to `targets/neoforge/v1_21_1/port/{projectile_emit,gui_emit,entity_emit,block_emit,item_emit,mod_emit,creative_emit,legacy_behavior_emit,registry_emit,resource_emit}.rs`; remaining runtime writers and stage orchestration remain Phase 8 work. | Port plan/report types and `port_to_neoforge`; 110 tests. **Largest mixed module**; decomposition underway. |
| `resource_bridge.rs` | Copies/remaps source assets/data, canonicalizes resources and migrates selected Forge resource schemas. | Multiple source resource/data layouts. | NeoForge and MCreator resource assumptions are both present. | `targets/neoforge/v1_21_1/resources/bridge.rs`; shared source-resource normalization and MCreator coupling remain mixed and are candidates for a later split. | Resource normalization/copy APIs; 13 tests. **Mixed**. |
| `worldgen_bridge.rs` | Reads resource biome/dimension/type definitions and computes normalized updates/registry keys. | Resource-based source definitions. | Current consumers include target worldgen writers. | `targets/mcreator/worldgen_resources.rs` | `ResourceWorldgenDefinitions`, definition/update/namespace helpers; 3 tests. |
| `legacy_sounds.rs` | Compatibility façade for the versioned sound mapper. | None; re-export only. | None. | `source/forge/v1_12_2/audio/sound_events.rs`. | Preserves the historical `crate::legacy_sounds` API. |
| `sound_aliases.rs` (compatibility re-export) | See native feature table. | No source-version dependency. | NeoForge 1.21.1 sound resource writer. | `targets/neoforge/v1_21_1/resources/sound_aliases.rs` | Listed above. |
| `native_avaritia.rs` | See compatibility table. | External mod compatibility. | NeoForge mixin runtime. | `mods/compat/avaritia/neoforge.rs` | Listed above. |

### Dictionaries and reference data

These must be separated by what the facts describe, not by filename prefix. Source-version aliases do not belong in the NeoForge target dictionary, and exact target signatures do not belong in a legacy-source folder.

| Current file/module or asset | Responsibility / evidence | Version boundary | Initial destination |
|---|---|---|---|
| `legacy_api_dictionary.rs` | Large Forge-era method/owner catalogue; entries carry source-version applicability, normalized behavior, target API, conversion status, notes and documentation links. Imports `target_api_dictionary`. | Explicit 1.7.10, 1.8.9, 1.12.2 version sets. | `conversion/mappings/forge_api.rs`, with data subdivided by source release only where entries differ. |
| `item_method_dictionary.rs` | Legacy item method declarations mapped to NeoForge 1.21.1 hooks and required adapters. | Legacy source aliases plus fixed NeoForge 1.21.1 destination. | `conversion/mappings/item_methods.rs`; keep source aliases and target contracts separately typed. |
| `target_api_dictionary.rs` | Structured target method signatures/contracts with NeoForge JavaDoc paths and legacy aliases. | Explicit target NeoForge 1.21.1. | `targets/neoforge/v1_21_1/api.rs`. |
| `mcp_1710_item_block_fields.csv` | Embedded SRG-to-MCP item/block field mapping consumed by `source/forge/v1_7_10/mappings.rs` and `conversion/entities/legacy_interactions.rs`. | Explicit Forge 1.7.10. | Compile-time mapping data. | `source/forge/v1_7_10/mappings/item_block_fields.csv`. |
| `legacy_octaves.java.txt` | Java template fragment embedded by the OreSpawn Chaos generator. | OreSpawn's legacy noise implementation. | `mods/orespan/templates/legacy_octaves.java.txt`. |
| `chaos_generator.java.txt` | OreSpawn ChaosChunkGenerator Java template. | OreSpawn's legacy generator. | `mods/orespan/templates/chaos_generator.java.txt`. |
| `rust/docs/neoforge/1.21.1/**` | Vendored, version-pinned NeoForge documentation corpus and manifest used by `neoforge_docs.rs`. | NeoForge 1.21.1. | `targets/neoforge/v1_21_1/docs/`. |
| `rust/tests/fixtures/**` | Parser, model, compiled registry, LIS 1.12.2, Shadow Sea and fixed-worldgen fixtures. | Mixed; fixture metadata identifies exact source versions where known. | Remain under `rust/tests/fixtures`; organize by parser/feature/source family only as a separate test-fixture task. |

### Crate facades and desktop consumer

| Current file/module | Responsibility | Initial destination | Notes |
|---|---|---|---|
| `lib.rs` | Public library façade; declares 106 module paths, exports `VERSION` and `LEGACY_REFERENCE_VERSION`, and wraps projectile export to apply visuals. | Keep as thin crate root with compatibility re-exports. | The inline `mcreator_projectile` wrapper and private `mcreator_projectile_base` path are a real public-API compatibility constraint. Do not simply rename the implementation. |
| `main.rs` | CLI commands for inspect/convert/export/docs/project/compile and command parser tests. Imports public library entry points. | Keep as `rust/src/main.rs` binary façade; move command implementations only if needed. | Two CLI command tests. |
| `rust/desktop/src/main.rs` | Desktop application entry point; declares app/project/browser/renderer/resource-model/tooltip modules. | Keep in desktop crate. | Uses `mojmodelbridge` as a library dependency. |
| `rust/desktop/src/app.rs` | Main egui application state/UI. | Desktop crate. | Large UI module; not part of `rust/src` source-handler migration. |
| `rust/desktop/src/browser.rs` | Source/project browsing. | Desktop crate. | Uses the library's scan/discovery APIs. |
| `rust/desktop/src/project.rs` | Desktop project state and paths. | Desktop crate. | Keep separate from conversion engine. |
| `rust/desktop/src/renderer.rs` | Model viewer rendering. | Desktop crate. | Consumes viewer/model output. |
| `rust/desktop/src/resource_model.rs` | Desktop resource/model inspection. | Desktop crate. | Consumes model/resource APIs. |
| `rust/desktop/src/tooltip.rs` | Desktop tooltip rendering. | Desktop crate. | Consumes extracted lore/tooltip data. |

### Modules with no safe single-owner move yet

The following are intentionally not assigned to a version folder solely from their names:

- `legacy_mob_interactions.rs`: the root module is a compatibility façade. Its conversion implementation now separates special-mob/mutation recovery (`special_mobs.rs`) from generic block/harvest/projectile-drop recovery (`block_interactions.rs`); shared index/report assembly remains in the parent.
- `native_combat.rs`: now a compatibility facade; shared recovery is in `conversion/combat/recovery.rs`, normalized rules are in `conversion/combat/plan.rs`, and NeoForge writers are in the target runtime.
- `neoforge_port.rs`: orchestration, source analysis, normalized plans, target registrations, resource writing and compatibility behavior are intertwined. Phase 8 has moved full projectile profile recovery and projectile-to-launcher association into `conversion/projectiles.rs`; the port keeps only an adapter from MCreator records. Projectile, GUI/menu, entity, entity-renderer, block, block-entity, item, tool, armor, creative-tab, legacy action, mob-interaction, and item-event Java emitters are in `targets/neoforge/v1_21_1/port/`; remaining runtime writers and stage sequencing are still mixed; legacy item record and property recovery now live in `conversion/items/recovery.rs`; the port keeps only an ArmorSet-to-neutral-exclusion adapter and target record mapping.
- `mod_graph.rs`: compiled/source discovery and normalized entity/render graph; keep shared until its internal stages can be split without changing graph semantics.
- `mods/orespan/worldgen/code_structures.rs` owns the OreSpawn builder class list and its structure-specific orchestration; generic fixed-placement interpretation and block-ID mapping remain shared.
- `legacy_recipes.rs` / `recipe_bridge.rs`: source parsing, resolver semantics and MCreator/NeoForge serialization are mixed.
- `mcreator_model.rs`: common model parsing, MCreator model output and NeoForge model Java generation share the same implementation.
- `resource_bridge.rs`: common file copy/namespace rewrite and target-specific resource migrations share the same module.
- `localization.rs` / `native_lore.rs`: source language/lore extraction and target formatting/migration are mixed.
- `native_machine_recipes.rs` and `native_gui.rs` still combine source discovery with NeoForge runtime writers and remain Phase 8 split candidates.
- `native_fluid.rs` is now a compatibility façade over conversion-owned fluid discovery and the NeoForge target fluid-texture writer; `native_block_entity.rs` exposes conversion-owned discovery while block-entity registry emission is handled by the NeoForge port.

These are Phase 5/8 extraction candidates, not reasons to block the initial module moves. Keep each intact during the first ownership move and preserve compatibility paths.

---

## Move-order dependency constraints

Resolve these before moving the named owners intact:

1. Resolved in Phase 4: `legacy_bytecode_dimensions.rs` now imports the shared `registries::block_ids` mapping directly; `legacy_code_structures` retains a re-export for compatibility.
2. Resolved in Phase 4: `ItemExpressionResolver` is now a shared contract; the common drop-body converter accepts it, while `source/forge/v1_7_10/entities/drops.rs` owns construction of the concrete 1.7.10 resolver and delegates to the shared writer.
3. `legacy_item_actions.rs` and `legacy_held_items.rs` import source records from MCreator exporters. Replace those type dependencies with shared source item/block records before moving them out of the MCreator area.
4. `native_machine_recipes.rs` imports `recipe_bridge` and `native_gui`; normalized machine recipe data should depend on shared recipe/GUI plans, not MCreator token serialization or target screen writers.
5. Preserve the public `mcreator_projectile` wrapper in `lib.rs` while relocating its implementation and visual pass. This is an API compatibility shim, not an independent implementation.

These are dependency-order notes, not additional Phase 1 scope or permission to change behavior during the file-move commits.

## Import and dependency map

The following are the important internal dependency edges observed during inspection. They are the edges to preserve or invert when splitting modules.

| Consumer | Important current imports | Ownership implication |
|---|---|---|
| `compiled_registry`, `compiled_block_properties`, legacy bytecode handlers | `bytecode` | Bytecode parser belongs in shared `parsing`; source recognizers consume it. |
| `mod_graph` | `bytecode`, `source/java`, `compiled_registry` | Discovery depends on parsing, not on target output. |
| `source/model`, `source/legacy_model`, animation source parsers | `model`, `source/java` | Shared IR and Java parsing must not be nested under either MCreator or NeoForge. |
| Legacy worldgen handlers | `bytecode`, `compiled_registry`, other biome/dimension/noise/placement plans | Keep shared source recovery dependencies acyclic; move writers only after plans are independent. |
| `legacy_item_actions` | `mcreator_block`, `mcreator_equipment`, `source/java` | Replace target-specific source types with shared source records in a later split. |
| `legacy_held_items` | `mcreator_equipment`, `bytecode` | Equipment-source extraction needs a shared interface rather than a dependency on MCreator serialization. |
| `legacy_mob_interactions` | `bytecode`, `mcreator_block`, `mcreator_equipment`, `mod_graph` | Strong coupling between discovery, MCreator source records, and behavior plans. |
| `legacy_mob_drops` | `legacy_recipes`, `bytecode` | Item resolution should eventually consume a shared registry/recipe resolver, not the OreSpawn-specific recipe module. |
| `legacy_dimension` / mirror / compiled dimension code | `bytecode`, `compiled_registry`, grid/noise/biome plans | Keep normalized dimension and generator plans in conversion; target dimension writers depend on them. |
| `legacy_noise_worldgen` | `bytecode`, `compiled_registry`, `legacy_biome`, `legacy_dimension` | Source generator recovery consumes other source plans; separate write methods in a later pass. |
| `native_machine_recipes` | `bytecode`, `compiled_registry`, `native_gui`, `recipe_bridge`, `source/java` | A normalized machine recipe plan should not depend on GUI target generation. |
| Remaining mixed feature modules | `native_combat`, `native_multilife` | Separate normalized source recovery from NeoForge target runtime; keep LIS-only policy in `mods/lost_infinity`. |
| `native_recipe_bridge` | `recipe_bridge` | Source recipe payloads/resolution should be reusable independently of MCreator output. |
| `mcreator_entity`, `mcreator_workspace` | `mod_graph`, `mcreator_model`, `source_bridge`, `texture` | Target exporter consumes shared graph/model/asset services; source parsing must not migrate into the workspace package. |
| `mcreator_projectile_visuals` | `mod_graph`, `model` | Renderer/geometry inputs are shared, while element mutation is MCreator-specific. |
| `neoforge_port` | archive/metadata/graph, MCreator source discovery, Forge feature handlers, native plans, localization, resource bridge, docs/project helpers | The top-level orchestration file currently couples all layers. It is a Phase 8 decomposition target, not a destination for those modules. |
| `pipeline` | blockbench, bytecode, discovery, source, model, texture | Model conversion pipeline is shared/editor-facing and should remain separate from target-specific game code. |
| `viewer` | blockbench, model | Desktop viewer contract depends on shared model data, not on an output target. |
| `gradle_bridge` | `workspace_validation` | Build integration currently assumes MCreator workspace validation; introduce target-aware validation before using it for both target types. |

## Explicit mod-specific boundaries

### OreSpawn

Confirmed OreSpawn-only files are listed in the OreSpawn table. The additional shared-looking modules with OreSpawn test/fixture references are not automatically OreSpawn-owned:

- `legacy_fixed_placements.rs` is a bounded generic bytecode interpreter and includes LIS fixed-placement fixtures.
- `legacy_grid_worldgen.rs` explicitly avoids hardcoded mod IDs, grid names, offsets and piece names.
- `legacy_noise_worldgen.rs` recovers source-derived noise behavior; LIS is a regression fixture.
- `legacy_biome_decoration.rs` recovers source-derived biome decoration patterns; LIS biomes are regression fixtures.
- `legacy_dimension_mirror.rs` recognizes chunk mirroring; Infinite Murk motivates a generic source pattern.
- `legacy_spawn.rs` recovers registration-shaped spawn rules rather than a fixed OreSpawn class table.

### Lost Infinity

- `native_life.rs` and `native_pickle_buff.rs` contain clear LIS item/armor/entity conventions and belong under the LIS adapter.
- `legacy_mob_interactions.rs`, `native_combat.rs`, and `native_multilife.rs` include LIS-specific behavior alongside reusable source discovery or runtime contracts; split them instead of moving the entire file to `mods/lost_infinity`.
- LIS references in a test name, fixture path, comment, or assertion do not alone make a generic parser LIS-specific. Preserve generic recognizers in shared feature modules.

### Avaritia compatibility

- `native_avaritia.rs` is an optional external compatibility shim that deliberately forwards external sword damage into the LIS combat policy. Keep it isolated under `mods/compat/avaritia`; do not add Avaritia class names to generic combat discovery.

---

## Validation and inventory limitations

- This phase inspected the declared module tree, public module declarations, representative exported types/functions, internal `crate::` imports, source/target API markers, test declarations and fixture layout.
- Test counts in the tables are the current per-file `#[test]` declarations observed in source, not a new local test execution. They are ownership/coverage pointers; the Phase 0 CI record remains the executable baseline.
- Some helpers are private and intentionally omitted from the public-surface column. For unusually large modules, the column names the key public plans/entry points rather than reproducing every field and every public rule type (notably `native_combat.rs`, `neoforge_port.rs`, and `legacy_mob_interactions.rs`).
- No code, module declaration, test, fixture, generated template, or resource was moved or edited in Phase 1.
- File counts and module paths refer to the inspected branch ref. If files change before Phase 2, refresh this inventory before moving them.

## Phase 1 conclusion

The initial map in `migration.md` is refined by this file. The most important corrections are:

1. A number of `legacy_*` files are OreSpawn-only and must move to `mods/orespan`, not generic Forge handlers.
2. Some apparently generic `native_*` files are actually LIS-specific (`native_life`, `native_pickle_buff`) or optional compatibility code (`native_avaritia`).
3. `legacy_mob_interactions`, `native_combat`, `neoforge_port`, `mod_graph`, `legacy_code_structures`, recipe bridges, and model/resource bridges must be marked mixed and split only after safe ownership boundaries are clear.
4. The three source-version dictionaries/reference sets have different owners: versioned Forge source API catalogue, legacy-to-NeoForge item semantic map, and target NeoForge 1.21.1 API dictionary.
5. The model IR, JVM parser, Java lexer, texture index, discovery graph and desktop viewer are shared foundations; they must not be buried under either output target.

**Phase 1 exit gate:** satisfied. This reviewed file-to-destination map records feature ownership, source-version dependency, target dependency, representative public API/test coverage, important imports and known-mod boundaries. No behavior changes.


## Phase 4 migration notes

The shared entity and dimension/worldgen source handlers have moved into their planned namespaces; the original root modules are compatibility façades. For worldgen, this includes biome recovery, biome decoration, fixed placements, source/compiled grid recovery, and noise/cave recovery under `source/forge/common/worldgen/`. OreSpawn-specific worldgen remains owned by `mods/orespan` for Phase 6. Several moved handlers still combine recovery with NeoForge writing; preserve that behavior now and split target output in the appropriate later phase.

**Phase 6 ownership audit — 2026-12-17:** OreSpawn-specific handlers, embedded Chaos templates, and provider/feature lookup constants now belong under `mods/orespan/`; their old root names are facades. Lost Infinity player-life and Pickle Man recovery belong under `mods/lost_infinity/`, with root and prior conversion paths preserved. Only the adapter registry owns project-identity matching; generic recovery modules continue to infer behavior from source/bytecode rather than checking mod IDs.
