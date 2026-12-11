# World Generation Porting Reference

This guide documents the target model used by ModPort for legacy world generation. The API catalogue in `target_api_dictionary.rs` is the machine-readable cross-reference; this page records the stage boundaries and semantic rules that a method-name mapping alone cannot express.

## Translate the pipeline, not just the method names

NeoForge 1.21.1 generates a chunk in ordered stages:

1. `STRUCTURE_STARTS`: the chunk generator chooses structure starts. No neighboring chunk terrain is available.
2. `STRUCTURE_REFERENCES`: structure starts in the surrounding region are referenced by intersecting chunks.
3. `BIOMES`: the biome source fills the chunk's quart-resolution biome grid.
4. `NOISE`: `ChunkGenerator.fillFromNoise` writes base terrain and fluids.
5. `SURFACE`: `ChunkGenerator.buildSurface` applies top/filler and surface rules.
6. `CARVERS`: `ChunkGenerator.applyCarvers` runs the biome's configured carvers.
7. `FEATURES`: `ChunkGenerator.applyBiomeDecoration` places structure pieces and then placed features in decoration-step order.
8. `SPAWN`: `ChunkGenerator.spawnOriginalMobs` performs initial mob spawning.

Do not translate an entire legacy `populate` method into one arbitrary callback. Split its work across the matching stage or biome data. The stage's chunk visibility and write radius matter: features can affect a 3x3 chunk area, while noise, surface and carvers are confined to the current chunk.

## Legacy-to-target mapping

| Legacy API / behavior | NeoForge 1.21.1 target |
| --- | --- |
| `IChunkGenerator.generateChunk` | `ChunkGenerator.fillFromNoise`, with biome assignment in `createBiomes` and surface replacement in `buildSurface` |
| `IChunkGenerator.populate`, `IWorldGenerator.generate`, `BiomeGenBase.decorate` | Ordered `BiomeGenerationSettings.features()`, `PlacedFeature`, custom `Feature`, and biome modifiers |
| `MapGenBase`, cave/ravine generation | `ChunkGenerator.applyCarvers`, `ConfiguredWorldCarver`, and `WorldCarver` |
| `IChunkGenerator.recreateStructures`, `MapGenStructure`, `StructureComponent` | `ChunkGenerator.createStructures/createReferences`, `StructureStart`, and `StructurePiece.postProcess` |
| `BiomeGenBase.getSpawnableList`, `IChunkGenerator.getPossibleCreatures`, `EntityRegistry.addSpawn` | `MobSpawnSettings`, `ChunkGenerator.getMobsAt`, and `BiomeModifier` |
| `WorldProvider.registerWorldChunkManager` | A dimension-specific `BiomeSource.getNoiseBiome` and its `possibleBiomes` set |
| 1.7.10/1.8.9 `WorldChunkManager` | A custom `BiomeSource`, using the legacy manager's cached block-coordinate queries and spawn-biome pool |
| 1.7.10/1.8.9 `GenLayer` | A deterministic `BiomeSource` preserving every layer's parent chain, world-seed recurrence, chunk seed and generation scale |
| 1.12.2 `BiomeProvider` | A `BiomeSource` with equivalent position/area queries, fixed-biome behavior and spawn-biome set |
| `NoiseGeneratorOctaves`, `NoiseGeneratorPerlin` | `RandomState`, `NormalNoise`, and, where the source is density-router based, `NoiseRouter` |
| `NoiseGeneratorImproved.populateNoiseArray` | `NormalNoise` / density functions, preserving the full seeded 3D interpolation and array layout |
| `GenLayer`, `BiomeProvider` | A custom `BiomeSource`; preserve layer chains, seed recurrence, quart sampling and allowed-biome queries |
| `MapGenCaves`, `MapGenRavine` | `ConfiguredWorldCarver` / `WorldCarver` in the CARVERS stage, never a placed feature |
| `WorldGenLiquids`, `WorldGenDungeons` | A configured/placed feature or custom feature; dungeons may need structure-piece treatment for block entities and loot |

The legacy dictionary now includes the 1.12.2 octave and improved-noise internals, Perlin region sampling, GenLayer seed/sample methods, BiomeProvider queries, cave/ravine tunnel carving hooks, and liquid/dungeon generator entry points. These are all marked as adapters or manual reconstructions where their old array, ID, random-stream or carving-mask contracts do not match a direct modern method rename.

The alias catalogue is intentionally explicit: a source method may contribute to more than one target stage. A legacy block-array/primer algorithm cannot be considered ported merely because the class name maps to `ChunkGenerator`.


## Version-specific biome generation

Forge 1.7.10 and 1.8.9 use `WorldChunkManager` plus `GenLayer`. The manager exposes both coarse generation-grid and block-resolution biome queries, caches rainfall/temperature arrays, answers biome-viability and random-biome searches, and owns a distinct spawn-biome allow-list. Forge 1.8.9 also exposes a hook to replace the original layer chain. Port the returned layer chain in order; `BiomeModifier` changes to a completed biome do not reproduce a spatial biome-ID transform.

Forge 1.12.2 replaces the manager entry point with `BiomeProvider`, while retaining `GenLayer` as the underlying legacy biome pipeline. Keep the provider's cached/uncached area-query overloads and fixed-biome state distinct. In all three versions, layer sampling is deterministic: preserve the world seed, each layer's base-seed recurrence, chunk X/Z seed and random-call order. A biome source should sample block coordinates through explicit block-to-quart conversion and declare every biome it may return.

Legacy climate arrays should be migrated from the modern `Biome.ClimateSettings` data (`temperature`, `downfall`, precipitation flag and temperature modifier). Do not treat rainfall/downfall as a boolean weather flag, and do not substitute base temperature where the original calls height-adjusted temperature.


## Feature and biome data

A legacy `WorldGenerator` should be classified by what it actually does. Static placement rules become a configured feature plus ordered placement modifiers and a placed feature. Algorithms that mutate a chunk or use custom predicates become a custom `Feature` with a typed configuration. Register the placed feature into the biome at the original decoration step using a `BiomeModifier` or biome data. Preserve the exact step, counts, rarity, height range, replacement rules, biome filters and random consumption.

Biome modifiers are data-driven and apply during datapack loading. Keep feature additions, feature removals, spawn additions/removals, and climate/effect changes separate. Feature ordering is significant; duplicate or inconsistent feature ordering can create a feature-cycle failure. Prefer one modifier per custom placed feature and do not add the same vanilla feature through both biome JSON and a modifier.

## Structures and carvers

A structure is not just a template file. Port its placement policy (spacing, separation, salt, biome predicate and generation step), its start creation, its pieces, bounding boxes, chunk clipping, child-piece rules, block placement and any post-placement loot/metadata. Structure starts are referenced across chunks before their pieces are placed.

A carver is distinct from a feature. Preserve the carver's start-chunk chance, range, configured parameters, random stream, biome lookup, aquifer/fluid behavior, carving mask and per-stage ordering. Do not replace cave/ravine carving with a surface feature.

## Determinism and noise

Use the supplied `RandomState` and its positional random factories / noise registry keys. Replacing a seeded stream with a new `Random`, using a different seed salt, changing the order of random calls, or changing octave scales changes terrain and placement across the entire dimension. Keep block and biome coordinates explicit: biome APIs use quart coordinates, while features and block placement use block coordinates.

A custom noise generator should preserve the original density interpolation, octave parameters, biome blending, sea-level/fluid fill, surface replacement and heightmap queries. `getBaseColumn` and `getBaseHeight` must agree with generated chunks; otherwise structure placement, feature heights and spawn logic can diverge from the visible terrain.

## Shadow Sea parity checklist

The recovered Shadow Sea source identifies two terrain bands and a biome boundary at block X = 1600: Shadow Sea west of the boundary and Molten Sea east of it. The two bands use distinct terrain/top/filler palettes recovered from their biome classes. The dimension also has a custom octave-noise generator and a separate biome-provider implementation.

The native generator now carries both biome bands into a spatial `BiomeSource` and emits the recovered legacy 5x33x5 density pipeline: 16/16/8 octave samplers, the separate 4-octave simplex surface sampler, source scale constants, density interpolation, per-column top/filler replacement and matching base-column/heightmap queries. The X=1600 boundary is converted explicitly from block coordinates to quart biome coordinates. This replaces the earlier simplified 2D-noise approximation.

The native generator now emits a source-backed cave replacement pass in the AIR carver stage when a companion `MapGenCaves` subclass is recovered. It restricts carving to the current chunk while deriving candidate tunnel starts from the surrounding 17x17 legacy source-chunk region. The recovered `digBlock` semantics are preserved: only the configured seastone, Shadow Sea top, and Shadow Sea filler blocks are replaceable; blocks below the recovered floor Y become murkcore; other carved blocks become air; and exposed filler is restored to the fixed provider's top block. The Shadow Sea `BiomeProviderSingle` is recovered independently from the chunk generator's X split, so cave top/filler replacement remains Shadow Sea on both sides of X=1600. The tunnel path implementation is a bounded port of the legacy MapGenCaves tunnel/branch shape and is not yet bit-for-bit random-stream parity with vanilla's full `addTunnel` implementation.

The biome `decorate` hooks are emitted as one custom placed feature in `VEGETAL_DECORATION`, attached to the two recovered biome ids by a biome modifier. It reproduces the source call order and attempt counts for Shadow Sea plants, kelp/wiggleweed, coral attempts, clay spires, and the 1-in-280 radion tower; Molten Sea plants, emberkelp/smokeweed/heatweed, volcanic coral attempts, the 1-in-120 pearl-house spire/template placement, and 25 igneous pearl-ore attempts. The pearl-house NBT is migrated by the existing structure-template relocation pass and loaded through the target structure-template manager. The coral family's broad silhouette and block palette are currently a procedural compatibility fallback, not an exact port of every `CoralGenerator` subroutine or its random consumption. The standard custom biome decorator's no-op hooks are not reintroduced as vanilla ores/trees/features.

The paired generator's formal structure hooks are empty: `func_185933_a` returns false, `func_180513_a` returns null, and `func_180514_a`/`func_193414_a` do not add or report structure starts. The source therefore does not define normal `MapGenStructure`/structure-set placements in this dimension. Its structure-like worldgen is decorator-driven instead: the Radion Tower and pearl-house spire are rare feature attempts, and the pearl house itself is a relocated structure template. Do not synthesize empty structure sets or treat a lack of map-structure markers as a failed recovery.

The decoration block map follows bytecode calls transitively from each biome's `decorate` method into source-mod helper classes. This captures blocks read by any reachable plant, coral, spire, or template helper without depending on helper class names such as `CoralGenerator`; calls outside the imported mod's parsed class set are not traversed.

