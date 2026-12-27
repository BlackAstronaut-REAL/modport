//! Floating islands ("skylands") for the Islands dimension.
//!
//! In OreSpawn 1.7.10, `OreSpawnWorld.addIslands` (Islands dimension branch only) drops an `IslandBlock` on
//! one chunk in ten, which spawns an `Island` entity; `Island.create_island` then builds the island: a
//! top layer of mycelium with the odd mushroom, and below it shrinking discs (`radius / (layer + 1)`) of
//! end stone with one block in ten diamond. The entity afterwards drifts the island around, which is not
//! reproduced; the island is generated once, statically, as a worldgen feature.

use std::{fs, path::Path};

use anyhow::{Context, Result};
use serde_json::json;

use crate::discovery::compiled_registry::CompiledRegistryIndex;

/// True when the compiled mod carries the island entity and the world generator's island hook.
pub fn has_island_generator(index: &CompiledRegistryIndex) -> bool {
    let has = |n: &str| index.parsed_classes.values().any(|c| c.this_name().is_some_and(|c| c.rsplit('/').next() == Some(n)));
    has("Island") && has("IslandBlock")
}

fn feature_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.levelgen.feature.FeaturePlaceContext;
import net.minecraft.world.level.levelgen.feature.configurations.FeatureConfiguration;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** A floating island: a mycelium cap over shrinking discs of stone, with the odd ore block, as the legacy Island entity built it. */
public class SkylandIslandFeature extends Feature<SkylandIslandFeature.Config> {{
    public record Config(BlockState top, BlockState body, BlockState ore, int oreChance, int bigChance) implements FeatureConfiguration {{
        public static final Codec<Config> CODEC = RecordCodecBuilder.create(i -> i.group(
            BlockState.CODEC.fieldOf("top").forGetter(Config::top),
            BlockState.CODEC.fieldOf("body").forGetter(Config::body),
            BlockState.CODEC.fieldOf("ore").forGetter(Config::ore),
            Codec.INT.fieldOf("ore_chance").forGetter(Config::oreChance),
            Codec.INT.fieldOf("big_chance").forGetter(Config::bigChance)
        ).apply(i, Config::new));
    }}

    private static final DeferredRegister<Feature<?>> FEATURES = DeferredRegister.create(Registries.FEATURE, "{mod_id}");
    public static final DeferredHolder<Feature<?>, SkylandIslandFeature> TYPE =
        FEATURES.register("skyland_island", () -> new SkylandIslandFeature(Config.CODEC));

    public static void register(IEventBus bus) {{
        FEATURES.register(bus);
    }}

    public SkylandIslandFeature(Codec<Config> codec) {{
        super(codec);
    }}

    @Override
    public boolean place(FeaturePlaceContext<Config> context) {{
        Config config = context.config();
        WorldGenLevel level = context.level();
        RandomSource random = context.random();
        BlockPos origin = context.origin();
        boolean big = random.nextInt(config.bigChance()) == 0;
        int radius = big ? 6 + random.nextInt(5) : 3 + random.nextInt(4);
        int depth = big ? 3 + random.nextInt(4) : 2 + random.nextInt(3);
        // Only the chunks around the origin chunk are writable while decorating.
        ChunkPos chunk = new ChunkPos(origin);
        int minX = chunk.getMinBlockX() - 8, maxX = chunk.getMaxBlockX() + 8;
        int minZ = chunk.getMinBlockZ() - 8, maxZ = chunk.getMaxBlockZ() + 8;
        BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
        for (int layer = 0; layer < depth; layer++) {{
            double ring = radius / (double) (layer + 1);
            int y = origin.getY() + 1 - layer;
            int lastX = Integer.MIN_VALUE, lastZ = Integer.MIN_VALUE;
            for (double angle = -Math.PI; angle < Math.PI; angle += Math.PI / 30.0) {{
                for (double d = 0.75; d < ring; d += 0.35) {{
                    int x = (int) (origin.getX() + Math.cos(angle) * d);
                    int z = (int) (origin.getZ() + Math.sin(angle) * d);
                    if (x == lastX && z == lastZ) continue;
                    lastX = x;
                    lastZ = z;
                    if (x < minX || x > maxX || z < minZ || z > maxZ) continue;
                    pos.set(x, y, z);
                    if (layer == 0) {{
                        if (!level.getBlockState(pos).isAir()) continue;
                        level.setBlock(pos, config.top(), 2);
                        if (random.nextInt(20) == 1 && level.getBlockState(pos.above()).isAir()) {{
                            level.setBlock(pos.above(), (random.nextInt(2) == 1
                                ? net.minecraft.world.level.block.Blocks.RED_MUSHROOM
                                : net.minecraft.world.level.block.Blocks.BROWN_MUSHROOM).defaultBlockState(), 2);
                        }}
                    }} else {{
                        level.setBlock(pos, random.nextInt(config.oreChance()) == 1 ? config.ore() : config.body(), 2);
                    }}
                }}
            }}
        }}
        return true;
    }}
}}
"#)
}

/// Writes the island feature and registers it for the Islands dimension biome.
pub fn write_skylands(output_root: &Path, resources_root: &Path, package: &str, mod_id: &str, biome: &str) -> Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let worldgen_dir = java_root.join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    fs::write(worldgen_dir.join("SkylandIslandFeature.java"), feature_java(package, mod_id)).context("writing SkylandIslandFeature.java")?;

    let entrypoint = java_root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entrypoint).with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.SkylandIslandFeature;\n");
    if !entry.contains(&import) {
        let marker = format!("package {package};\n");
        entry = entry.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("SkylandIslandFeature.register(modEventBus);") {
        if !entry.contains(constructor) { anyhow::bail!("NeoForgeMod constructor marker was not found"); }
        entry = entry.replacen(constructor, &format!("{constructor}\n        SkylandIslandFeature.register(modEventBus);"), 1);
    }
    fs::write(&entrypoint, entry)?;

    let pkg = package.replace('.', "/");
    let mut written = vec![format!("src/main/java/{pkg}/worldgen/SkylandIslandFeature.java"), format!("src/main/java/{pkg}/NeoForgeMod.java")];
    let configured = json!({ "type": format!("{mod_id}:skyland_island"), "config": {
        "top": { "Name": "minecraft:mycelium", "Properties": { "snowy": "false" } },
        "body": { "Name": "minecraft:end_stone" },
        "ore": { "Name": "minecraft:diamond_block" },
        "ore_chance": 10, "big_chance": 40,
    }});
    // One island per ten chunks, hovering above the surface.
    let placed = json!({ "feature": format!("{mod_id}:skyland_island"), "placement": [
        { "type": "minecraft:rarity_filter", "chance": 10 },
        { "type": "minecraft:in_square" },
        { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" },
        // random_offset caps each spread at 16, so three offsets stack to a 21-45 block rise.
        { "type": "minecraft:random_offset", "xz_spread": 0, "y_spread": { "type": "minecraft:uniform", "min_inclusive": 7, "max_inclusive": 15 } },
        { "type": "minecraft:random_offset", "xz_spread": 0, "y_spread": { "type": "minecraft:uniform", "min_inclusive": 7, "max_inclusive": 15 } },
        { "type": "minecraft:random_offset", "xz_spread": 0, "y_spread": { "type": "minecraft:uniform", "min_inclusive": 7, "max_inclusive": 15 } },
        { "type": "minecraft:biome" },
    ]});
    let modifier = json!({ "type": "neoforge:add_features", "biomes": biome,
        "features": format!("{mod_id}:skyland_island"), "step": "surface_structures" });
    for (path, value) in [
        (format!("data/{mod_id}/worldgen/configured_feature/skyland_island.json"), configured),
        (format!("data/{mod_id}/worldgen/placed_feature/skyland_island.json"), placed),
        (format!("data/{mod_id}/neoforge/biome_modifier/skyland_island.json"), modifier),
    ] {
        let target = resources_root.join(&path);
        if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
        fs::write(&target, serde_json::to_vec_pretty(&value)?)?;
        written.push(path);
    }
    Ok(written)
}
