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
6. **Project-based mod creation.** Let users turn imported mods into editable projects, preserve reusable item/mob/block behaviors as structured capabilities, and create or extend content with the same engine and generators used by the porter.

### Product boundaries

- Keep the **CLI**. It is useful for automation, CI, batch conversion, and debugging even after the desktop app ships.
- Keep the **viewer** separate from the parser and exporters. It consumes the engine's model/animation representation; it must not grow a second model parser.
- Treat the **Mod Editor/Creator** as a major product track built on the same engine and generated-workspace contracts, not as a replacement for porting. The current direct folder-to-port workflow must remain intact. The new Mod-to-Project workflow is an additional path with its own project lifecycle, preview, capability archive, editing, and generation stages. Procedure-graph editing remains a later, separately scoped capability.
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

### Project and capability contracts (planned)

The creator must build on explicit, versioned data contracts instead of treating generated Java as the only editable representation.

- **`ModProjectManifest`:** project identity, imported source references, target loader/version, workspace location, resource roots, imported registry inventory, user edits, generator/schema versions, and build state. Original input folders and archives remain read-only and are not silently moved or rewritten.
- **`CapabilityDefinition`:** a reusable, parameterized description of behavior. It records its trigger (item use, mode toggle, block hit/use, entity hit, mob tick/attack/death, projectile impact, and so on), conditions, effects, tunable values, registry references, required runtime adapters, compatibility constraints, provenance, confidence, and validation fixtures.
- **Capability archive:** versioned, searchable user-owned capability templates with project-local references. Save structured behavior descriptions and adapter requirements as the canonical form; generated Java/procedure output is derived from them. Do not make an unreviewed source-code snippet the portable capability format.
- **`PreviewProvenance`:** stable links from each preview detail to the source evidence and generated implementation. Tooltip/lore lines must be individually addressable and map to their originating field, class/method or bytecode range, recovered behavior node, and generated code location where available. Support one-to-many mappings and mark inferred or incomplete links with confidence rather than pretending every line has an exact source line.
- **Generator input IR:** item, block, equipment, entity, ability, recipe, and asset definitions must be serializable and independent of UI state. Generators consume this IR and emit code/resources through the existing target-workspace pipeline.

A capability is not automatically portable just because it was recovered. Before reuse, resolve its registry dependencies, target-version compatibility, required runtime adapters, and any missing assets; show unsupported or degraded behavior clearly.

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

### Phase E — Project foundation and provenance-aware inspection

**Goal:** establish the project lifecycle and source-to-preview evidence needed by the creator, without destabilizing the existing porter.

- [ ] Introduce a versioned project manifest and explicit project open/save/reopen lifecycle. Keep original imported mod folders and archives intact.
- [ ] Add a **Mod to Project** import path that collects the scan, registry/resource inventory, conversion outputs, warnings, and target settings into a persistent project.
- [ ] Keep the current direct **folder to port** workflow and its output/build behavior unchanged. Project import must be an additional workflow, not a silent rewrite of the existing one.
- [ ] Expand the mod preview into a read-only inspection surface for items, modes, blocks, interactions, mobs, abilities, models, animations, tooltip/lore, assets, and generated workspace elements.
- [ ] Add `PreviewProvenance` links so each tooltip/lore line and previewed behavior can be traced to source evidence, recovered IR, and generated code when evidence exists.
- [ ] Allow users to save a selected recovered behavior as a capability template, review/edit its parameters and metadata, and reuse it in another project after compatibility checks.
- [ ] Preserve origin, confidence, source mod/version, required dependencies, runtime-adapter requirements, and known limitations when a capability is archived.
- [ ] Add the two explicit project actions: **Port directly** follows the current direct-port path; **Add to project** generates/retains the imported workspace without running the build, then opens the advanced project editor.
- [ ] Add project history, safe save/restore, and undoable edits. Keep imported/source-derived values distinguishable from user-authored overrides.

### Phase F — Mod Editor and Creator

**Goal:** turn an imported or empty project into a place where users can create, edit, preview, and generate complete mod content, not merely inspect or port it.

#### F1. Creator workspace and edit model

- [ ] Add an advanced mod preview/editor page that retains the existing registry browser and model viewer while exposing editable properties, behavior attachments, assets, and generation status.
- [ ] Define a serializable element schema for new and imported items, blocks, tools, weapons, armor, mobs, projectiles, enchantments, and related resources. Keep UI forms as editors of this schema rather than direct Java text manipulation.
- [ ] Support adding, duplicating, renaming, removing, and organizing elements with stable registry IDs, validation, undo/redo, and safe reference updates.
- [ ] Allow an element to attach one or more archived capabilities (for example, an item mode toggle, right-click action, special block-hit drop, mob ability, projectile effect, or on-obtain enchantment) with editable parameters.
- [ ] Provide a compatibility/dependency panel that reports missing registries, assets, adapters, target APIs, or incompatible capability versions before generation.

#### F2. Generator coverage

- [ ] Build reusable generators for ordinary items, food, tools, weapons, bows, armor, blocks/blockstates, entities/mobs, projectiles, enchantments, recipes, loot, tags, creative tabs, and supporting data/resources.
- [ ] Separate content registration, properties/stats, behavior wiring, model/texture resources, and data generation so adding a new element does not require a bespoke end-to-end generator.
- [ ] Add generation/update semantics that are deterministic and idempotent: regenerating a project must preserve user-authored configuration and must not duplicate registrations or overwrite unrelated workspace files.
- [ ] Reuse the existing NeoForge 1.21.1 export/build path first; keep target-version-specific generation behind the established compatibility layer.

#### F3. Texture, model, and in-hand preview workflow

- [ ] Provide a texture authoring canvas with explicit 16×16, 32×32, and 64×64 starting sizes, plus import of existing PNG assets. Include core pixel-art operations, palette/color selection, transparency, undo/redo, and export to the project's resource path.
- [ ] Connect texture selection to the item/block/armor/model definition and validate dimensions, transparency, missing references, and resource naming.
- [ ] Once a texture/model exists, show it on a player preview with configurable first-/third-person hand placement and equipment slots. Make held-item transform/scale/rotation editable without changing the underlying model source.
- [ ] Preview armor on the player model, including armor layer/slot assignment and relevant animation/pose behavior; preview blocks and entities in their matching scene types.
- [ ] Support imported textures/models as well as newly authored assets. A texture prompt should offer create-at-16/32/64 or import, rather than silently inventing an asset.

#### F4. Stats, enchantments, and behavior authoring

- [ ] Expose relevant item stats and properties in structured editors: durability, mining tier/speed, attack damage/speed, draw/use behavior, armor values/toughness/knockback resistance, stack size, food values, effects, and other supported target properties.
- [ ] Support enchantment configuration, including enchantments applied when an item is obtained/picked up, with level, eligibility, and compatibility settings validated against the target runtime.
- [ ] Let users compose behavior from archived capabilities and built-in behavior primitives, with clear triggers, conditions, cooldowns, effects, damage, sounds, particles, and target rules.
- [ ] Add visual editing for supported animation/model properties after the viewer's scene and animation contracts are stable; preserve source-derived clips separately from user edits.

#### F5. Natural-language authoring (after structured editing exists)

- [ ] Add a prompt box that translates user descriptions into a proposed set of structured element/property/capability changes. It must not write arbitrary code directly or silently apply ambiguous interpretations.
- [ ] Show a reviewable change summary before applying anything, including inferred values, unresolved details, unsupported requests, required capabilities/adapters, and the exact project elements that will change.
- [ ] Example target: for "a bow with diamond durability that gets enchanted with Power VII and Flame when picked up, deals 20 damage per arrow by default, and instantly fires", propose a bow element with the selected durability/tier interpretation, on-obtain enchantment rules, projectile damage, and instant-use behavior. Surface ambiguous meanings (such as what 'diamond durability' means for a bow) for confirmation in the edit summary instead of guessing.
- [ ] After the element is defined, offer the texture path (create a 16×16, 32×32, or 64×64 texture, or import one), then show it in the player/held-item preview when the asset is ready.
- [ ] Keep text authoring as an input method for the same structured editor and generators; every resulting value must remain manually inspectable and editable.

#### F6. Validation and creator MVP

- [ ] Validate element schemas, identifiers, references, capabilities, assets, and target compatibility before generation.
- [ ] Generate the project workspace without requiring a build on every edit; let users explicitly build/test when ready, with actionable compiler and data-validation errors linked back to the editor element where possible.
- [ ] Add preview/test fixtures for generated items, blocks, armor, and weapons, then verify representative content in a clean NeoForge world.
- [ ] MVP vertical slice: import a mod to a project, inspect and archive one real reusable behavior, add a new item using that capability, create/import its texture, preview it in-hand, generate the workspace, and build it successfully.
- [ ] Expand beyond the MVP to mobs, advanced projectiles, machine/GUI behaviors, complex animations, and compatibility/add-on workflows only after the vertical slice is reliable.

**Scope rule:** the creator is a major product track and can proceed alongside port-parity work, but it must reuse the same parser, IR, capability adapters, generators, and workspace validation. Do not fork a second conversion engine or make the existing direct-port path depend on editor completion.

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
| **R6 — Project editor foundation** | Mod-to-Project workflow, provenance-aware preview, and reusable capability archive | Existing direct port remains unchanged; a behavior can be inspected, archived, reopened, and compatibility-checked |
| **R7 — Mod Creator MVP** | Create/edit core items, blocks, tools, weapons, and armor; author/import textures; preview and generate projects | The end-to-end creator MVP vertical slice generates and builds a clean NeoForge workspace |
| **R8 — Advanced creator** | Mob/projectile systems, advanced animations, add-on/compat workflows, and natural-language authoring | Advanced generators and prompt-to-structured-edit flow pass validation and generated-world tests |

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

The creator track should start with project/data foundations and one complete vertical slice, not by attempting every editor and generator at once. It can advance while port-parity work continues.

1. Keep the current direct porter, regression suite, and green-build work stable. Project mode must not change the existing folder-to-port behavior.
2. Define and implement the versioned project manifest and project open/save lifecycle; establish **Mod to Project** as a separate import route.
3. Design `PreviewProvenance` and `CapabilityDefinition` together. First prove the full loop with one real recovered LIS behavior (for example, an item mode or block interaction): inspect it, map its preview details to evidence/code, archive it, reopen it, and attach it to a different project element.
4. Add the mod-preview actions **Port directly** and **Add to project**. Verify that the first preserves the current behavior and the second generates/retains the workspace without building, then opens the editor.
5. Build the first end-to-end creator slice around a simple item or weapon: structured properties, capability attachment, texture import/authoring, player/in-hand preview, generation, and a clean build.
6. Expand generators and authoring controls by content family; add natural-language prompt interpretation only after the same operations are reliable through structured editing.

The key constraint remains: **one engine, multiple workflows.** The porter, preview, capability archive, editor, and generators should expose and extend the Rust core rather than fork or duplicate it.

---

## 9. Lost Infinity port follow-ups

**Current status:** Nonexistence, Grandmaster Outpost, all three Cartographer realms, Celestial Void (the user's "Empty Void"), and Shadow Sea were previously reported working. Infinite Murk has a new gameplay regression report: the user saw no terrain and the game hung during generation. The previous mirror handler ran from `ChunkEvent.Load`, which NeoForge 1.21.1 fires before a chunk reaches `FULL`; requesting other chunks from that callback can deadlock promotion. The generated handler now mirrors from `ChunkWatchEvent.Watch`, after full promotion and before the chunk is sent to the client, and reuses the watched `LevelChunk` instead of requesting it again. This removes the known pre-FULL deadlock path, but terrain output and performance still require in-game verification.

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
| Infinite Murk | `lostinfinity:infinitemurk` | [ ] Reported empty terrain and generation hang; mirror handler moved to the fully loaded chunk-watch event. Verify terrain output and server performance in-game. |

Note: `BiomeMoltenSea` is also registered as a biome, but it is not a separate dimension.

- [?] **`holodeckpiece` template:** the earlier note that this template is missing and relates to 49 Grandmaster placements is unconfirmed. Identify what the template represents and whether it is still needed before treating it as an active defect.

### Special machine recipes and processing

- [x] Native machine recipe extraction is connected to the NeoForge export path for source and compiled inputs; recovered recipes are linked to machine GUIs and emitted to the generated server-side inventory processor when their slot/processing rules are supported.
- [x] Standard ordered/unordered recipes, hybrid layouts, catalyst slots, fuel-driven processing, and GUI-selected sequence recipes have dedicated runtime paths.
- [x] Source and compiled machine recipe recovery preserve literal ingredient counts per slot and result stack counts, including repeated references to one item with different amounts. Compiled constants include ICONST/BIPUSH/SIPUSH and LDC/LDC_W; dynamic or invalid amounts remain partial.
- [ ] Generated-world verification of non-unit machine stack counts remains pending; the audited 31 LIS machine recipes currently use unit ingredient counts.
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

### Mob behavior and lifecycle

- [x] Mixed source + compiled inputs now merge source-ordered AI task registrations, explicit spawn predicates, pathfinding malus, and aquatic/flying traits instead of discarding source behavior whenever a .class file is also present.
- [x] Recover vanilla animal breeding foods from legacy isBreedingItem / func_70877_b, modern isFood, and compiled GETSTATIC references; inherit the food list through modded mob base classes and emit it in the generated NeoForge isFood override.
- [x] Preserve Items.* / Blocks.* constructor arguments for AI goals so temptation goals resolve their real vanilla ingredient; unresolved foods stay reported as unsupported instead of being replaced with an unrelated item.
- [x] Expand generic AI goal generation for follow-parent, sit-when-ordered, and move-towards-target behavior while retaining recovered selectors and priorities. Follow-parent and sit goals are emitted only for compatible breedable/tameable entity bases.
- [x] Use inherited tameable/breedable traits when assigning NeoForge entity categories, so custom multi-life animal bases remain `CREATURE` entities and do not receive the hostile monster/player-target fallback. Focused regressions cover tameable and breedable generated classes.
- [x] Recover fixed compiled `dealMaxHealth` attacks for all registered mobs, not only supermutation entities. The LIS `EntityDroidBoss` fixture now retains its target max-health divisor of 20, and generated attack code does not require mutation state for fixed profiles. The form/death-spawn encounter chain remains separate work.
- [x] Recover straight-line compiled-only dropFewItems rewards when they use literal vanilla Items/Blocks or registered mod item fields and fixed counts; use this as a fallback when source drop conversion misses. Branchy, random, dynamic-count, and inherited drop tables remain partial rather than guessed.
- [x] Recover the compiled EntityDeviantMob final-life transition: on the true last life, its Azross spawn is recreated with the original Overworld gate and exact `nextInt(20) == 10` roll; emit its 10-particle Dragon Breath burst and the dark-aqua warning to players within 25 blocks. Generated-world timing and multiplayer presentation still need verification.
- [x] Expand the shared NeoForge 1.21.1 mob-AI mapper with ten generic-safe legacy goals: break door, follow mob, follow boat, restrict sun, find water, breathe air, stroll through a village, return to a village, ocelot-style attack, and climb powder snow. Preserve recovered constructor parameters and leave specialized vanilla-subtype goals unsupported; focused mapper regression tests cover each generated expression. In-game behavior checks remain pending.
- [x] Preserve exact AI target types for 20 additional vanilla mobs and for registered modded entities. Nearest-target, look-at, and avoid-entity goals now resolve imported entity classes to their generated NeoForge entity classes instead of broadening them to all LivingEntity instances. Unregistered custom targets still conservatively fall back to LivingEntity.
- [x] Recover the compiled Vycellia arena minion shield: detect the deviant-spider-count/AABB/`PROTECTED`-effect pattern, preserve the exact arena bounds, and block Modport `true_damage` while an EntityDeviantSpider or EntityDeviantCaveSpider remains in the arena. Ordinary damage remains unaffected; live-world parity is still pending.
- [x] Preserve Ozor's compiled 150-life override and guaranteed final-death arena-card drop through the shared multi-life runtime; fixture coverage verifies the life cap and item drop is gated to the true final life. The same bytecode audit recovered Ozor's three laser modes, timed illusion phase, 12 arena decoys, and decoy fade cleanup; their full tick/attack runtime remains queued.
- [ ] Continue auditing LIS mob classes for custom movement, attacks, owner/follower rules, tame/breed behavior, boss phases, special death logic, and entity-specific interactions. Add generic adapters only when bytecode/source evidence is sufficient.
- [ ] Run generated-world parity checks for ground, aquatic, flying, tameable, breedable, and custom-ability mobs; confirm target selection, pathfinding, foods, attack cadence, drops, sound cues, spawn conditions, and death behavior.

### Combat, interactions, and gameplay verification

- [ ] **Weapon-specific abilities — in-game testing required.** Several abilities have been recovered and generated, and are believed to be partially ported, but they should not be marked complete until tested in-game. Check activation conditions, damage, cooldowns, effects, targets, and edge cases against the original behavior.
- [x] **Supermutation movement scaling:** the recovered mutation-based movement speed now returns to its source baseline when mutation is cleared; the previous runtime left the accelerated speed in place at mutation level zero.
- [x] **Supermutation ranged attack cadence:** generated entities now use a mutable `LegacyMutableRangedAttackGoal` that evaluates the recovered delay from current mutation each tick and preserves the legacy range/line-of-sight gate and post-shot `-2 × delay` cooldown. Source `createShootAI` constructor delays and compiled `EntityAIFloatAttack` constructor constants are retained for the pre-supermutation state; unresolved dynamic defaults remain unset rather than guessed.
- [x] **Supermutation projectile factory recovery:** source `createShootAI()` factories now identify fireball subclasses, emit them as registered NeoForge `LargeFireball` descendants, and instantiate that generated entity from the mutation-scaled ranged goal using the recovered launch power.
- [x] **Supermutation fireball impact baseline:** source-backed fireball entities now persist the recovered explosion power and max-health divisor; when a divisor is recovered, entity hits apply the legacy 0.5 direct hit plus Modport max-health damage, followed by a no-block-damage explosion. Inputs with no recovered divisor keep the vanilla fireball impact fallback.
- [ ] **Supermutation fireball full parity:** port remaining `IMaxAttack` protections/reactions and complete pre-shot/on-shot audio; verify impact damage and explosion behavior in-game. Source-backed and common compiled projectile block-impact branches now preserve multiple vanilla or modded block targets, reward stacks, constant counts, and branch-local block removal. Arbitrary compiled control flow and in-game comparison remain pending. Compiled ranged-goal recovery also preserves the `EntityAIFloatAttack` pre-mutation delay when its constructor value is a recoverable constant. The current max-health call uses Modport's shared combat runtime and is not a complete reproduction of every LIS `IMaxAttack` side effect.
- [x] **Block interaction and special-harvest extension:** preserve multi-item right-click rewards and their counts; recover offhand-only harvest tools, correct offhand durability, constant/randomized harvest quantities, and weighted replacement probabilities. Generated-world comparison remains pending. Hotbar-reactive minion targeting also unwraps fireball shooters before retargeting. Unsupported custom harvest-quantity methods remain explicitly partial instead of receiving a guessed default yield.
- [x] **Compiled projectile block-impact fallback:** recover constant stack rewards and a single unambiguous registered/vanilla block target from straight-line compiled impact methods. Branch-aware recovery now also preserves independent forward `IF_ACMPNE` fall-through checks and `IF_ACMPEQ` taken blocks that rejoin through a forward `GOTO`, including multiple reward stacks per branch, per-stack literal counts, EntityItem spawning, and branch-local block removal. Arbitrary branch shapes and dynamic counts remain partial. Live gameplay verification remains pending.
- [x] **Compiled registry field bridge:** merge class/field-to-registry mappings recovered from bytecode into the native interaction registry map; repeated field names that resolve to multiple registry IDs remain ambiguous instead of being guessed.
- [x] **IMaxAttack comparison-order and affine scalar parity:** recognize reversed source comparisons for owner-gated IConditionalDamage, affine IEntityReactive.hitEffect multipliers plus additive offsets from source and compiled bytecode (including inherited source and compiled callbacks), and constant arithmetic in IKnockbackImmunity.getKnockbackResistance. Compiled fixtures cover wide constants, JVM integer division semantics, exact incoming-damage local binding, arithmetic folding, affine output, superclass lookup, and nonlinear reciprocal rejection; full in-game reaction behavior remains unverified.
- [x] **Owner-minion distance parity:** true-damage/max-health interception and summon duplicate/despawn checks now find owner-linked entities anywhere in the same loaded ServerLevel, instead of silently missing minions outside the old 128-block bounding box. Tick-based positioning remains spatially bounded to keep the per-tick path inexpensive; unloaded minions still need a persisted owner index.
- [x] **Minion held-item lifetime parity:** server owner ticks now discard tracked-item minions when the required summon item is no longer in the owner's main inventory or offhand, including non-command follower variants.
- [x] **Minion target validation parity:** generated minions now reject `EntityImmaterial` targets, the owner, invalid/dead entities, creative/spectator players, and same-owner `OwnableEntity` pets rather than attacking allied tameables.
- [ ] **Full gameplay validation — pending.** Exercise dimension travel, gates, mob/block item interactions, deviation/supermutation rods and charging, weapon abilities, projectiles, mob spawning/AI/movement/scale, crafting, loot, and machines in a generated NeoForge world.
- [ ] Record each test as pass, partial, or fail, with the relevant log and a concrete reproduction path for failures.

**Next LIS milestone:** verify Infinite Murk terrain generation and profile its chunk-mirroring path, audit and verify special machine recipes, identify the remaining block/fluid outliers, resolve transparent-block face visibility, then complete the in-game gameplay regression pass. Do not treat uncertain items such as `holodeckpiece` as confirmed defects until their purpose and current state are established.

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
   - [x] Compiled entity inheritance now walks beyond the immediate superclass when classifying aquatic mobs, so inherited water-mob flags reach native entity metadata; a focused fixture test covers multi-level inheritance.
   - [ ] Verify aquatic breathing/navigation and flying movement in a generated NeoForge world; metadata classification alone does not certify movement AI parity.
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

- [x] Recover Droid Boss's twelve-copy death transition and conditional final Urogo spawn from its compiled `func_70645_a` hook. The generated NeoForge event runtime preserves clone coordinates, BossForm state, arena messages, and the final Urogo spawn location; it warns when Urogo's registry entry cannot be resolved.

- [x] Preserve inherited hostile-player targeting when a hostile child defines an additional nearest-target selector for another species. Generated entities keep both the recovered prey selector and Player targeting; tameable/breedable entities remain excluded. Regression coverage uses a LIS-style deviant targeting Zombies.


- [x] Recover Vycellia's compiled Easy/Hard stage schedules, deviant-spider wave cadence/cap, no-gravity hover toggle (not invisibility), and Spider Blast/Gloom Spell firing cadences. Persist hard-mode scale progression so its setup phase advances; use the exclusive arena maximum and registry-gated projectile/minion spawns. Hard-mode visual growth and custom sound playback remain explicit follow-up items.
