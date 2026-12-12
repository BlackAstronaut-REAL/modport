# MojModelBridge Roadmap

**Direction:** make the Rust rewrite the primary MojModelBridge engine and ship it as a standalone desktop application, while retaining a command-line interface for batch work and automation.

**Current implementation branch:** `main`  
**Active engine:** native Rust library, CLI, and desktop application. The former Python engine is not part of this repository.

This is the product and engineering roadmap. The lower-level module-by-module port map remains in [rust/docs/ENGINE_MIGRATION.md](rust/docs/ENGINE_MIGRATION.md).

---

## 1. Product goals

1. **One native Rust engine.** The CLI and desktop application must call the same Rust library. No Python conversion engine is included.
2. **Standalone desktop workflow.** Users can open a mod, inspect what was discovered, configure a port, run conversions, inspect warnings, validate/build the result, and reopen recent projects without living in a terminal.
3. **Integrated model and animation viewer.** Users can browse models recovered from a mod, inspect part hierarchies and textures, and preview their animations inside MojModelBridge. This is a read-only viewer first; it does not need to become a full Blockbench replacement.
4. **Parity before replacement.** Rust becomes the main implementation only after the legacy regression corpus and real workspace builds meet the acceptance gates in section 7.
5. **Preserve evidence.** Unsupported behavior, source/bytecode provenance, confidence, warnings, and original assets must remain inspectable. A successful export must not imply that unsupported behavior was faithfully ported.

### Product boundaries

- Keep the **CLI**. It is useful for automation, CI, batch conversion, and debugging even after the desktop app ships.
- Keep the **viewer** separate from the parser and exporters. It consumes the engine's model/animation representation; it must not grow a second model parser.
- Treat the **Mod Editor** as a later, separate feature. First make generated workspace content inspectable and buildable; then add focused native element editing. Procedure-graph editing is a much larger follow-on.
- Preserve legacy compatibility evidence as committed Rust fixtures, expected-output snapshots, and documented source/target API mappings.

---

## 2. Target architecture

The intended data flow is:

```text
                  ┌──────────────────────────┐
                  │     Desktop application  │
                  │ projects · porter ·      │
                  │ viewer · build · reports  │
                  └────────────┬─────────────┘
                               │
┌───────────────────┐          │          ┌────────────────────┐
│ CLI / automation  │──────────┼──────────│ Future integrations│
└───────────────────┘          │          └────────────────────┘
                               ▼
                  ┌──────────────────────────┐
                  │     Rust engine library  │
                  │ scan · parse · IR ·      │
                  │ convert · export · build │
                  └────────────┬─────────────┘
                               │
                 ┌─────────────┴──────────────┐
                 ▼                            ▼
       ┌──────────────────┐         ┌─────────────────────┐
       │ Model/animation  │         │ MCreator workspace  │
       │ viewer scene IR  │         │ elements/resources  │
       └────────┬─────────┘         └─────────────────────┘
                ▼
       ┌──────────────────┐
       │ GPU viewport     │
       │ meshes · UVs ·   │
       │ hierarchy · pose │
       └──────────────────┘
```

### Rust workspace layout (target)

Keep the existing `mojmodelbridge` library and CLI as the core. Add the desktop app as a separate binary/package in the Rust workspace rather than mixing GUI dependencies into the conversion engine.

- `rust/src/`: engine library and CLI; no GUI or GPU types in core conversion modules.
- `rust/src/viewer/`: engine-side scene construction, mesh/UV generation, hierarchy transforms, and animation sampling adapters. This stays CPU-testable and independent of the graphics API.
- `rust/desktop/`: native desktop shell, project/session management, background jobs, and panels.
- `rust/desktop/viewer/` (or a small renderer crate): GPU viewport implementation and graphics resources.
- `rust/docs/`: detailed port map, design decisions, and test strategy.

**Initial UI/rendering candidate:** egui/eframe for the application shell and panels, with a wgpu-backed 3D viewport. Validate this with a small prototype before committing to the dependency stack. The viewer's scene builder must remain renderer-agnostic so the UI or GPU backend can change without touching parsing/export logic.

### Shared data contracts

- `ParsedModel` remains the canonical parsed-model input: hierarchy, parts, cubes, pivots/offsets, rotations, texture dimensions, source metadata, and attached animation data.
- Introduce a small renderer-neutral `ViewerScene` representation derived from `ParsedModel`. It should contain named nodes/bones, cube meshes or mesh inputs, material/texture references, bind transforms, and animation clips.
- Reuse the animation data already produced by the Rust animation pipeline. The viewer should sample/interpolate those clips at runtime; it should not re-parse Java or bytecode.
- Keep Blockbench serialization as an export format, not the viewer's internal runtime format.
- Keep GPU objects, window handles, and UI state out of serialized engine IR.

---

## 3. Roadmap phases

### Phase A — Engine parity and production foundation

**Goal:** make the Rust library the trustworthy replacement for the legacy engine.

- [x] Native Rust CLI and shared library exist.
- [x] Java and supported compiled-model parsing paths exist.
- [x] Blockbench model serialization and initial animation export/preview paths exist.
- [x] Core MCreator exporters and dependency-aware `export-all` orchestration exist.
- [x] Native workspace validation and an initial Gradle compile bridge exist.
- [x] Shared compiled registration scanning works on loose class files and JAR/ZIP class entries.
- [ ] Complete source/compiled discovery parity, including unusual registry patterns, indirect factory references, and registration control flow.
- [ ] Complete compiled-only property/behavior recovery: item/tool stats and repair materials, armor properties/models, block states/drops, plant growth/placement, projectile impact behavior, and entity attributes/AI.
- [ ] Complete resource parity for raw archives: textures, animation metadata, sounds, models, blockstates, recipes, and data resources should be discoverable without requiring a manually extracted copy.
- [ ] Finish advanced world-generation conversion (configured/placed features, ores, biome generation rules, and associated MCreator procedures).
- [ ] Continue animation/texture differential testing for source and compiled inputs; preserve timing, interpolation, loop endpoints, helper calls, repeated render instances, variants, and auxiliary textures.
- [ ] Finish batch/resume, deterministic caching, durable reports, cancellation, and useful diagnostics for large mods.
- [ ] Make the Gradle bridge report actionable compiler errors and support the actual MCreator regeneration/build sequence for each supported generator.

**Rule:** do not replace missing source logic with guessed behavior. Preserve evidence and emit an explicit unsupported/partial-conversion diagnostic.

### Phase B — Viewer scene and rendering prototype

**Goal:** display an already-converted model correctly before building the full desktop shell around it.

This phase is intentionally scoped as a renderer, not a new parser.

- [x] Add `ParsedModel -> ViewerScene` conversion in a renderer-independent Rust module.
- [x] Generate initial cube faces from Minecraft/Blockbench pivot coordinates, parent transforms, inflate, mirror, and per-face UV metadata; reference-model UV verification remains open.
- [x] Resolve primary textures and texture variants using the existing texture index. Missing-texture placeholders and alpha-cutout verification remain open.
- [x] Render a textured hierarchical cube model in the initial desktop viewport (CPU rasterization prototype).
- [x] Add orbit, pan, zoom, reset-camera/initial fit-to-model, and basic face lighting. Grid, axes, and a final GPU mesh renderer remain open.
- [ ] Add a model tree with part selection, visibility toggles, and pivot display.
- [x] Add clip selection, play/pause, looping and timeline scrubbing. Playback speed and a dedicated bind-pose reset remain open.
- [x] Sample the selected clip and apply animated node transforms to the scene hierarchy each frame; static GPU mesh caching remains open.
- [x] Add animated PNG .mcmeta preview (frame dimensions/order/durations and sheet cropping) to the desktop asset preview.
- [x] Close recovered periodic source clips with an eased return to the initial pose; correct legacy 1.7.10 float-first animation parameter mapping and ModelRenderer X/Y/Z pivot fields.
- [ ] Verify the same model's proportions, UVs, hierarchy, and animation poses against its Blockbench export and reference screenshots.

**Viewer MVP acceptance:** load a model from the existing Rust conversion pipeline, render it with its correct texture, select/hide parts, and play/scrub at least one parsed animation clip. This must work without launching Blockbench or requiring a separate model conversion step.

### Phase C — Native desktop application shell

**Goal:** complete the Rust desktop app so its Porter, Projects, Build & Test, and Viewer workflows call the shared Rust library directly.

- [x] Add a separate Cargo package for the desktop application while keeping the engine/CLI headless.
- [x] Build the initial application shell with persistent/collapsible navigation, content browser, viewer, and editor surfaces. Project management, settings, logs, and task progress remain open.
- [ ] Port the useful existing pages: Dashboard, Porter, Projects, Compatibility, Build & Test, and Code/Output inspection.
- [ ] Make the Porter workflow support raw JAR/ZIP, compiled class roots, decompiled source roots, and combined inputs.
- [ ] Run long conversions and Gradle builds as background jobs; expose progress, cancellation, logs, and per-stage results without freezing the UI.
- [ ] Create a versioned project/session manifest containing source roots, output workspace, selected target, recent artifacts, and project settings. Keep large original mod files in place rather than copying them into the project by default.
- [ ] Integrate the Phase B model/animation viewer as a first-class page/panel.
- [ ] Package a standalone Windows x64 app with no Python runtime or JDK requirement for parsing/conversion. A JDK may still be required by a user's selected Gradle build or generator.
- [ ] Add clean-machine install/launch tests and crash-safe project/report writes.

**Compatibility approach:** the current `app.py` / Tkinter shell remains a temporary working frontend until the Rust desktop app covers its daily workflows. Do not remove the existing shell or its packaging path before the replacement passes the acceptance gate.

### Phase D — Mod browser and integrated inspection

**Goal:** make the viewer useful on whole mods, not only on a manually selected model file.

- [x] Add an initial extracted-project browser for registered mobs, equipment, armor sets, blocks, fallback textures, and standalone model sources.
- [x] Follow recovered entity → renderer → model links for mobs and legacy held-item/armor renderers where source evidence is available.
- [ ] Expand to all loader/registry patterns, raw JAR/ZIP inputs, animation assets, and complete item/block registry coverage.
- [ ] Show model and animation provenance: source class/file, compiled class/JAR, texture candidates, selected texture, warnings, and parser confidence.
- [x] Provide a searchable categorized asset list with texture/spawn-egg icons and an integrated preview panel.
- [ ] Provide quick generated preview thumbnails and a dedicated model/animation outliner.
- [ ] Compare bind pose and animation clips; support side-by-side or overlay comparison when useful.
- [ ] Allow opening the original source, generated Blockbench file, generated Java, and relevant MCreator element from the selected asset.
- [ ] Keep inspection read-only initially; previewing must never modify source files or generated workspace elements.

### Phase E — Native editing and advanced workflows

**Goal:** grow the desktop app beyond a front end without delaying the Rust engine replacement.

- [ ] Add focused editing for imported element metadata and supported MCreator fields, with schema validation and undoable changes.
- [ ] Add a source/target compatibility editor for mappings, overrides, and unsupported behavior decisions.
- [ ] Add controlled model/animation adjustments only after the viewer's scene and animation contracts are stable; preserve a clear distinction between source-derived and user-authored changes.
- [ ] Add procedure editing only as a separate milestone with its own graph model, validation, serialization, and parity strategy. Do not treat it as a small extension of the model viewer.
- [ ] Add optional launch/test automation for generated Minecraft workspaces where a reliable test environment is available.

---

## 4. Model and animation viewer — design notes

The first viewer should be a **previewer**, not a model editor.

### Main layout

The current desktop prototype follows this arrangement:

- **Far-left app rail:** retain the global Dashboard, Porter, Mod Editor, Code Studio, Compatibility, Build & Test, and Projects navigation. It remains fixed at the far left and can collapse to an icon rail.
- **Content browser:** immediately to its right, show category choices (mobs, blocks, weapons, tools, armor, items, food, models, and later discovered content). Selecting a category fills the adjacent item list.
- **Asset rows:** show a compact item/block texture thumbnail or mob spawn-egg icon, with the content name beside it and a search filter above.
- **Right detail column:** keep the model/animation viewer above the basic editor. The viewer can expand to occupy the detail column; animation selection and play/pause stay at the top of the viewport.
- **Basic editor:** below the viewer, expose texture choice, display name, lore, and Minecraft component JSON. Preview the tooltip using Minecraft formatting colors/styles before adding actual workspace write-back.
- **Later viewer panels:** hierarchical model parts/bones with visibility toggles, selected-part highlight, pivot inspector, axes/grid, source provenance and related assets.

### Runtime behavior

1. Parse/convert using the existing engine path.
2. Build a `ViewerScene` once from the canonical model representation.
3. The current prototype rasterizes the scene on the CPU and displays the resulting image in the native eframe viewport. The target renderer will cache static GPU geometry and textures.
4. On each frame, sample the selected animation at the current playback time, apply its transforms to the node hierarchy, and draw.
5. Keep animation evaluation and hierarchy math testable on the CPU. The final GPU backend should receive final transforms and draw data only.

Start with the most common cube-based entity models and their parsed animation clips. Add special cases (translucent layers, emissive/eye overlays, multiple texture variants, unusual pivots, and non-cube geometry if encountered) as explicit renderer capabilities rather than hiding them in ad hoc UI code.

### Viewer correctness checks

- Cube dimensions, face winding, normals, UV orientation, and texture resolution.
- Parent/child transform order and pivot conventions.
- Rotation units and coordinate handedness.
- Inflate/mirror behavior and repeated-render part instances.
- Alpha cutout/transparency and texture variant selection.
- Animation time units, keyframe interpolation, loop boundaries, and bind-pose restoration.
- Large model performance and GPU resource disposal when switching projects.

---

## 5. Regression and test strategy

Use the legacy implementation as an oracle, but make tests deterministic and fixture-based.

- **Model corpus:** legacy ModelBase models, modern Mojmap models, and compiled class fixtures.
- **Animation corpus:** idle/walk/head/attack and other recovered channels, including loop endpoints, helper methods, repeated renders, and compiled animation classes.
- **Texture corpus:** body variants, eye/glow overlays, shared basenames, animated PNG metadata, and missing/ambiguous references.
- **Whole-mod corpus:** OreSpawn, Lost Infinity, Twilight Forest, and Chaos Persists.
- **Workspace corpus:** representative Forge and NeoForge MCreator projects, including at least one clean Gradle build per supported generator.

Add tests at three levels:
1. Unit tests for parser/IR/transform/mesh/animation logic.
2. Integration tests for mod discovery, export-all, workspace validation, and Gradle diagnostics.
3. Differential tests against committed legacy fixtures and recorded expected outputs, classifying each mismatch as a parity bug, intentional difference, or unsupported behavior.

For the viewer, add CPU tests for mesh vertices/UVs, transform composition, and sampled animation poses; add a small set of deterministic screenshot/golden tests only after the rendering backend is stable.

---

## 6. Release milestones

| Milestone | Deliverable | Exit condition |
|---|---|---|
| **R1 — Rust core parity** | Rust CLI and exporters | Regression corpus passes; known unsupported cases are explicit; workspaces validate and build |
| **R2 — Viewer prototype** | Textured model viewport and animation playback | Viewer MVP acceptance in Phase B passes |
| **R3 — Desktop alpha** | Standalone Rust shell with Porter, Projects, Build & Test, and Viewer | Common workflows run through the Rust library without Python |
| **R4 — Desktop beta** | Mod browser, provenance inspector, robust background jobs, packaging | Clean-machine tests and whole-mod inspection pass |
| **R5 — Rust becomes main** | Rust app/CLI are the maintained product | All gates in section 7 pass; legacy engine remains only as a reference/test oracle |
| **R6 — Native editor** | Focused element/model editing, then procedure tooling | Separate editing milestones meet data-integrity and undo/redo requirements |

These are capability gates, not calendar promises. Viewer work can proceed alongside parity work once the shared model/animation contracts are stable.

---

## 7. Gate for making Rust the main implementation

Do not switch the default product path simply because the Rust executable builds. All of the following must be true:

- [ ] The Rust engine handles the supported input formats and target generators without invoking Python.
- [ ] The agreed whole-mod regression corpus passes the documented structural and behavior checks.
- [ ] Model geometry, animation timing/poses, texture selection, and MCreator element/resource outputs meet the agreed parity thresholds.
- [ ] Unsupported or partially converted logic is surfaced with provenance and actionable warnings.
- [ ] Exported workspaces pass native validation and clean Gradle builds for the supported generator matrix.
- [ ] Batch conversion, resume/cache, logs, and reports are reliable on large mods.
- [ ] The Rust desktop app can perform the normal Porter workflow and open the integrated viewer on a clean machine.
- [ ] Windows packaging is self-contained for parsing/conversion; any external requirement such as a JDK for Gradle is clearly surfaced.
- [ ] The CLI remains available and uses the same core library as the desktop app.
- [ ] The legacy engine is retained as a read-only oracle until the first stable Rust release has been validated.

**Promotion rule:** the Rust implementation is already the main/default path on `main`. Continue closing the remaining parity gates using committed fixtures and explicit validation of generated NeoForge projects.

---

## 8. Immediate next work

1. Keep closing the current compiled-registration/JAR and Gradle integration gaps; ensure the latest Windows CI run is green on the final branch head.
2. Add the renderer-neutral `ViewerScene` module and CPU tests for hierarchical transforms, cube-face UV generation, and animation sampling.
3. Prototype one textured model viewport using the selected Rust GUI/GPU stack. Prove static rendering first, then animation playback.
4. Create the desktop Cargo package around the existing CLI/library without moving conversion logic out of the core.

The key constraint is simple: **one engine, multiple front ends.** The viewer and desktop app should expose the capabilities of the Rust core, not fork or duplicate them.

---

## 9. Lost Infinity port follow-ups

**Current status:** the latest user gameplay report confirms that Nonexistence, Grandmaster Outpost, all three Cartographer realms, Celestial Void (the user's "Empty Void"), Shadow Sea, and Infinite Murk terrain generation work. Infinite Murk is not a known generation-correctness failure; its remaining issue is very poor client/server performance during generation. The mirror handler now rejects unrelated dimensions before scanning, avoids duplicate chunk work within a server session, caches source-block classification, target-block resolution, and deterministic source-state conversions per chunk, and skips redundant air writes. Height-based bedrock/ore rolls remain per block so the original distribution is preserved. Live profiling and generated-world verification are still required to measure the improvement and identify remaining chunk-copy costs. Several block/model/texture and lore issues previously listed are also fixed.

Status key: `[x]` reported working/fixed; `[ ]` unresolved; `[?]` needs identification or confirmation. Items marked for in-game testing are implemented or believed to be partially implemented, but are not yet considered verified.

### Registered dimensions

The original `xol.lostinfinity.init.DimensionInit` registers these eight dimensions:

| Dimension | Registry ID | Current reported status |
|---|---|---|
| Nonexistence | `lostinfinity:nonexistence` | [x] Working; skipped-tile placement fixed |
| Grandmaster Outpost | `lostinfinity:grandmasteroutpost` | [x] Working |
| Cartographer Realm — Top | `lostinfinity:cartographerrealmtop` | [x] Working |
| Cartographer Realm — Mid | `lostinfinity:cartographerrealmmid` | [x] Working |
| Cartographer Realm — Bot | `lostinfinity:cartographerrealmbot` | [x] Working |
| Celestial Void (user calls it Empty Void) | `lostinfinity:celestialvoid` | [x] Working |
| Shadow Sea | `lostinfinity:shadowsea` | [x] Appears to work; verify in gameplay pass |
| Infinite Murk | `lostinfinity:infinitemurk` | [x] Terrain generation works; mirror-path optimizations are committed, but live client/server performance still needs profiling. |

Note: `BiomeMoltenSea` is also registered as a biome, but it is not a separate dimension.

- [?] **`holodeckpiece` template:** the earlier note that this template is missing and relates to 49 Grandmaster placements is unconfirmed. Identify what the template represents and whether it is still needed before treating it as an active defect.

### Special machine recipes and processing

- [x] Native machine recipe extraction is connected to the NeoForge export path for source and compiled inputs; recovered recipes are linked to machine GUIs and emitted to the generated server-side inventory processor when their slot/processing rules are supported.
- [x] Standard ordered/unordered recipes, hybrid layouts, catalyst slots, fuel-driven processing, and GUI-selected sequence recipes have dedicated runtime paths.
- [x] Compiled-only nine-step sequence recognition now identifies the nine-input/last-entry bytecode pattern, requires the matching three-input selection GUI, consumes all nine selections, and permits compatible output stacking.
- [ ] Audit every recovered LIS machine recipe in port-analysis.json; add dedicated adapters for declarations still marked runtime_supported: false rather than silently treating them as ordinary crafting recipes.
- [ ] Verify each machine in a generated NeoForge world: recipe matching, ingredient consumption, fuel/progress, output stacking, GUI buttons, save/reload, and multiplayer synchronization.
- Audit inventory and source evidence: [LIS machine recipe parity](rust/docs/LIS_MACHINE_RECIPE_PARITY.md) (31 recipes across six machine types; generated-world verification remains pending).

### Blocks, fluids, and rendering

- [x] Block textures render correctly when blocks are placed in the world.
- [x] Stair, slab, and log model issues are fixed.
- [x] Active-state block textures (mushweed, champion heat trap) are working.
- [x] Block properties (light, hardness, sounds) are recovered from bytecode.
- [ ] Three block/fluid outliers remain. **Empty Hivenite** is one confirmed example; identify the other two and track each separately.
- [ ] Transparent full blocks: source/compiled `BlockRenderLayer` overrides now preserve `CUTOUT_MIPPED`, `CUTOUT`, and `TRANSLUCENT` as the matching NeoForge chunk render types. In-game face visibility/culling still needs comparison against the original mod.
- [x] Concentrated acid fluid works; removed from the outstanding fluid issues.

### Items, lore, and equipment

- [x] Item lore colors and formatting are fixed.
- [x] Mob sounds, laser-field transparency, and armor head rotation are working.
- [ ] Run an in-game equipment pass to verify armor appearance and held-item rendering across representative LIS items.

### Combat, interactions, and gameplay verification

- [ ] **Weapon-specific abilities — in-game testing required.** Several abilities have been recovered and generated, and are believed to be partially ported, but they should not be marked complete until tested in-game. Check activation conditions, damage, cooldowns, effects, targets, and edge cases against the original behavior.
- [x] **Supermutation movement scaling:** the recovered mutation-based movement speed now returns to its source baseline when mutation is cleared; the previous runtime left the accelerated speed in place at mutation level zero.
- [x] **Supermutation ranged attack cadence:** generated entities now use a mutable `LegacyMutableRangedAttackGoal` that evaluates the recovered delay from current mutation each tick and preserves the legacy range/line-of-sight gate and post-shot `-2 × delay` cooldown. Source `createShootAI` constructor delays are retained for the pre-supermutation state.
- [x] **Supermutation projectile factory recovery:** source `createShootAI()` factories now identify fireball subclasses, emit them as registered NeoForge `LargeFireball` descendants, and instantiate that generated entity from the mutation-scaled ranged goal using the recovered launch power.
- [x] **Supermutation fireball impact baseline:** source-backed fireball entities now persist the recovered explosion power and max-health divisor; when a divisor is recovered, entity hits apply the legacy 0.5 direct hit plus Modport max-health damage, followed by a no-block-damage explosion. Inputs with no recovered divisor keep the vanilla fireball impact fallback.
- [ ] **Supermutation fireball full parity:** port `IMaxAttack` protections/reactions, source-specific special block drops, and pre-shot/on-shot audio; verify impact damage and explosion behavior in-game. The current max-health call uses Modport's shared combat runtime and is not a complete reproduction of every LIS `IMaxAttack` side effect.
- [ ] **Full gameplay validation — pending.** Exercise dimension travel, gates, mob/block item interactions, deviation/supermutation rods and charging, weapon abilities, projectiles, mob spawning/AI/movement/scale, crafting, loot, and machines in a generated NeoForge world.
- [ ] Record each test as pass, partial, or fail, with the relevant log and a concrete reproduction path for failures.

**Next LIS milestone:** audit and verify special machine recipes, profile and optimize Infinite Murk generation without changing its working terrain/structure output, identify the remaining block/fluid outliers, resolve transparent-block face visibility, then complete the in-game gameplay regression pass. Do not treat uncertain items such as `holodeckpiece` as confirmed defects until their purpose and current state are established.

---


## 10. Future target: Advent of Ascension (AoA 1.12.2) — after LIS

**Status: queued, not active.** Do not begin the dedicated AoA port until the LIS follow-up milestone is complete: known LIS gameplay gaps have been verified or explicitly documented, Infinite Murk performance has been profiled, the remaining block/rendering outliers have been addressed, and the LIS gameplay regression pass has been recorded.

**Approach:** use the official Advent of Ascension 1.12.2 source branch as a read-only analysis/reference target. Treat AoA as a large-mod stress test for Modport's generic 1.12.2 support. Prefer reusable source/bytecode recognizers and runtime adapters over AoA-name-specific exceptions. Preserve provenance and mark behavior partial whenever the original behavior cannot be established.

### AoA port stages

1. **Static content and resource baseline**
   - [ ] Inventory the source version, registries, content counts, dependencies, and resource layout; save a baseline port-analysis report.
   - [ ] Import ordinary items, blocks, armor, tools, food, materials, localization, sounds, textures, models, and animation metadata.
   - [ ] Import standard recipes, loot tables, tags, and other data resources.
   - [ ] Verify raw JAR/archive and source-folder input paths produce equivalent resource discovery.

2. **Entity and mob recovery**
   - [ ] Discover entity registrations and map each entity to its renderer, model, textures, and animation clips.
   - [ ] Recover attributes, dimensions, spawn eggs, biome/dimension spawn rules, drops, and ordinary AI goals.
   - [ ] Identify custom movement, flight/swimming, targeting, attacks, minions, boss phases, and death behavior; implement generic adapters where practical.
   - [ ] Keep model/registration success separate from behavior parity in the report.

3. **Weapons, projectiles, skills, and equipment behavior**
   - [ ] Recover weapon families (including bows, archerguns, blasters, cannons, greatblades, and other specialized equipment) through generic item-use and launcher patterns.
   - [ ] Port ammunition/energy requirements, charge/cooldown rules, projectile bindings, collision/impact behavior, damage, effects, sounds, and particles.
   - [ ] Recover armor set bonuses, tool-specific harvesting, skill interactions, and other equipment effects.
   - [ ] Verify projectile models, held-item rendering, and multiplayer behavior in-game.

4. **Functional blocks, machines, and GUIs**
   - [ ] Recover block states, placement, activation, neighbor behavior, harvesting, custom drops, and tile/block-entity persistence.
   - [ ] Inventory functional blocks, altars, crafting stations, processing machines, and their recipe/input/output rules.
   - [ ] Recreate supported inventories, fuel/progress processing, catalysts, GUI controls, and synchronization.
   - [ ] Report unsupported custom menu logic rather than substituting ordinary crafting behavior.

5. **Dimensions, biomes, terrain, and structures**
   - [ ] Inventory every registered dimension, provider, biome, chunk generator, decorator, cave generator, and structure system.
   - [ ] Recover dimension settings, biome effects/spawns, noise settings, terrain blocks, caves, ores, vegetation, and dimension-specific generation rules.
   - [ ] Port structure placement, custom structure builders, and dimension-specific features with deterministic fixtures where possible.
   - [ ] Validate each dimension's terrain and features across multiple seeds and chunk boundaries.

6. **Realmstones, portals, travel, and progression**
   - [ ] Recover Realmstone-to-destination mappings and any item, quest, environment, or progression requirements.
   - [ ] Reconstruct portal-frame validation, activation/deactivation, portal block behavior, and destination-specific portal variants.
   - [ ] Port teleporter destination search, safe landing/portal placement, coordinate scaling, return-location storage, and return travel.
   - [ ] Test every dimension entrance and return path, including invalid frames, unavailable destinations, and multiplayer transfers.

7. **Full generated-world validation and parity audit**
   - [ ] Build the generated NeoForge workspace and resolve compile, registration, resource, and data-validation failures.
   - [ ] Test representative content from every stage in a clean world; test all dimensions, portals, machines, bosses, weapons, and progression-critical interactions.
   - [ ] Record pass/partial/fail results with reproduction steps and logs; do not equate successful export or compilation with gameplay parity.
   - [ ] Add representative AoA fixtures and regression tests for newly generalized patterns so later mods benefit from the work.
   - [ ] Publish a final coverage report separating imported content, recovered behavior, unsupported behavior, and in-game verified behavior.

### AoA licensing and distribution gate

The official 1.12.2 source repository states that its source is provided for viewing and private-use modification, and warns that redistributing the source code violates its terms. Before distributing any AoA-derived port, review the current license and asset terms and obtain any required permission. Do not assume generated source, converted assets, or a packaged mod are automatically redistributable.

**Completion rule:** AoA is considered ported only when its content inventory is accounted for, unsupported behavior is explicit, generated workspaces build cleanly, and the critical gameplay systems—including dimensions and Realmstone portal travel—pass recorded in-game tests.


## 11. OreSpawn (1.7.10) port follow-ups
- [ ] Many broken textures.
- [ ] No animation logic; premade head/part logic is also broken.
- [ ] Armor issues.
- [ ] Block issues.
- [ ] Mob issues.

- OreSpawn code-built structures: `legacy_code_structures.rs` runs each GenericDungeon/Nightmare/RubyBird `make*` builder in the mini-JVM, bakes the recorded setBlock writes to NBT (`data/<mod>/structure/code/`), and places them with `CodeStructureFeature` using chance/biomes from `OreSpawnWorld.add*`. Gaps: chest loot, OreSpawn-mob spawner ids unverified, non-overworld dimensions (Ruby, Nightmare) wait for the dimension work.
- OreSpawn dimensions (compiled-only): `legacy_bytecode_dimensions.rs`. Flat providers (`cachedBlockIDs`, Islands) become `minecraft:flat` with the layer table read by running the provider constructor; Crystal reuses the native noise generator with its own stone/grass blocks (1.7.10 `ChunkProviderGenerate` constants). Chaos/Extreme/Utopia/Village Mania still use vanilla overworld noise (their providers are vanilla-like clones). Gaps: apple/crystal trees and crystal flowers, per-dimension structure placement (Ruby/Nightmare dungeons, MoreVillages), dimension biomes (providers use vanilla plains), sky/fog effects. `CompiledRegistryIndex.field_registry` now maps static field -> registry name.
- OreSpawn dimension trees/flowers: provider tree builders (`ScragglyTreeWithBranches`, `TallCrystalTree`, `ScragglyCrystalTreeWithBranches`) are recorded under 6 seeds each and placed as pre-baked variant templates by `CodeStructureFeature` (flag 2, clipped to the surrounding chunks, air dropped for surface templates) to keep generation cheap; Crystal flowers become a `random_patch`. Each biome-less dimension now has its own `dim_<slug>` biome so features target only that dimension. Note: per the compiled `WorldProviderOreSpawn4`, "Islands" is a flat `cachedBlockIDs` world (Chaos is the Nether-style stone generator); a skylands/aether-style generator is not implemented.
- OreSpawn per-dimension content: `OreSpawnWorld.generate` branches on `DimensionID`..`DimensionID6`; structures (add* methods) now generate only in the dimensions whose branch calls them (biome targets `<mod>:dim_<slug>`; mixed targets use a generated biome tag). Mobs: Extreme's `getPossibleCreatures` list (13 mobs, enable switches read as on) becomes `add_spawns` modifiers on its biome; the other dimensions defer to their biome's list, so their dim biomes carry vanilla plains spawns. Not done: the Islands dimension's floating islands are `MyIslandBlock`-spawned Island entities (`addIslands`), not terrain; King/Queen altar (Utopia) and Damsel/Spider/RedAnt (Village Mania) builders still abort in the recorder; OreSpawn mobs added to plains-like dims through `EntityRegistry.addSpawn` biome arrays are not routed to the dims.

- OreSpawn mob routing: shared `BiomeGenUtopianPlains` spawn list (17 mobs) is read from its constructor, split into creature/water/ambient lists, and routed to the five biome-backed dimensions; Extreme uses its provider list.
- OreSpawn skylands: `addIslands`/`Island.create_island` are read to confirm the Islands-dimension island generator; floating mycelium/end-stone/diamond islands are generated statically (1 per 10 chunks, 20-45 blocks above surface). The original drift of the Island entity is not ported.
