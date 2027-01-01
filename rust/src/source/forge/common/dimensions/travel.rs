//! Generic dimension features recovered from the original source, not tied to any one mod:
//! * entities whose right-click handler (`func_70085_c`) calls `transferPlayerToDimension` become
//!   empty-hand "travel" entities (toggle between the overworld and the dimension);
//! * `MapGenVillage` subclasses become a datapack structure set with the original spacing, limited
//!   to the dimension whose chunk generator constructs them.

use crate::source::forge::common::dimensions::providers::LegacyDimension;
use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn simple(name: &str) -> &str {
    name.rsplit(|c| c == '/' || c == '.').next().unwrap_or(name)
}

fn read_all(java_files: &BTreeMap<String, PathBuf>) -> BTreeMap<String, String> {
    java_files.iter().filter_map(|(k, p)| fs::read_to_string(p).ok().map(|t| (k.clone(), t))).collect()
}

/// provider id field (e.g. `DimensionID2`) -> dimension slug, from `registerProviderType(ID, Provider.class, ..)`.
fn id_to_slug(sources: &BTreeMap<String, String>, dims: &[LegacyDimension]) -> BTreeMap<String, String> {
    let re = crate::parsing::regex_cache::cached_regex(r"registerProviderType\(\s*(?:\w+\.)?(\w+)\s*,\s*(\w+)\.class").unwrap();
    let mut out = BTreeMap::new();
    for text in sources.values() {
        for c in re.captures_iter(text) {
            if let Some(d) = dims.iter().find(|d| simple(&d.provider_class) == &c[2]) {
                out.insert(c[1].to_owned(), d.slug.clone());
            }
        }
    }
    out
}

pub fn write_entity_travel(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>, dims: &[LegacyDimension]) -> Result<usize> {
    let package_path = package.replace('.', "/");
    let entities = output_root.join("src/main/java").join(&package_path).join("registry/ModEntities.java");
    let Ok(entities_text) = fs::read_to_string(&entities) else { return Ok(0) };
    let sources = read_all(java_files);
    let ids = id_to_slug(&sources, dims);
    let travel = crate::parsing::regex_cache::cached_regex(r"transferPlayerToDimension\(\(EntityPlayerMP\)\s*\w+,\s*(?:\w+\.)?(\w+)\s*,").unwrap();
    let registry = crate::parsing::regex_cache::cached_regex(r#"EntityType<Converted(\w+)>>\s+\w+\s*=\s*ENTITY_TYPES\.register\("([a-z0-9_]+)""#).unwrap();
    let mut by_class: BTreeMap<String, String> = BTreeMap::new();
    for c in registry.captures_iter(&entities_text) {
        by_class.insert(c[1].to_owned(), c[2].to_owned());
    }
    let mut entries = Vec::new();
    for (class, text) in &sources {
        if !text.contains("func_70085_c") { continue; }
        let Some(registry_name) = by_class.get(simple(class)) else { continue };
        let Some(start) = text.find("func_70085_c") else { continue };
        let body = &text[start..];
        let Some(slug) = travel.captures_iter(body).filter_map(|c| ids.get(&c[1]).cloned()).next() else { continue };
        entries.push((registry_name.clone(), slug));
    }
    if entries.is_empty() { return Ok(0); }
    let puts: String = entries.iter().map(|(e, d)| format!("        TARGETS.put(\"{e}\", \"{d}\");\n")).collect();
    let java = TRAVEL.replace("{package}", package).replace("{mod_id}", mod_id).replace("{puts}", &puts);
    let dir = output_root.join("src/main/java").join(&package_path).join("combat");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("LegacyDimensionTravel.java"), java)?;
    Ok(entries.len())
}

pub fn write_village_sets(output_root: &Path, mod_id: &str, java_files: &BTreeMap<String, PathBuf>, dims: &[LegacyDimension]) -> Result<usize> {
    let sources = read_all(java_files);
    let ints = crate::parsing::regex_cache::cached_regex(r"private int field_\w+ = (\d+);").unwrap();
    let salt = crate::parsing::regex_cache::cached_regex(r"func_72843_D\(\s*\w+,\s*\w+,\s*(\d+)\s*\)").unwrap();
    let mut written = 0;
    for (class, text) in &sources {
        if !text.contains("extends MapGenVillage") { continue; }
        let name = simple(class);
        let values: Vec<i64> = ints.captures_iter(text).filter_map(|c| c[1].parse().ok()).collect();
        let (spacing, separation) = match values.as_slice() { [a, b, ..] if a > b => (*a, *b), _ => (32, 8) };
        let salt = salt.captures(text).and_then(|c| c[1].parse::<i64>().ok()).unwrap_or(10387312);
        let ctor = format!("new {name}(");
        for (provider, provider_text) in &sources {
            if !provider_text.contains(&ctor) { continue; }
            let Some(dim) = dims.iter().find(|d| d.chunk_generator.as_deref().is_some_and(|g| simple(g) == simple(provider))) else { continue };
            let biome = dim.biome_slug.as_deref().map(|s| format!("{mod_id}:{s}"))
                .unwrap_or_else(|| crate::source::forge::common::dimensions::compiled::dimension_biome_id(mod_id, &dim.slug));
            let worldgen = output_root.join("src/main/resources/data").join(mod_id).join("worldgen");
            fs::create_dir_all(worldgen.join("structure"))?;
            fs::create_dir_all(worldgen.join("structure_set"))?;
            let id = format!("more_villages_{}", dim.slug);
            fs::write(worldgen.join(format!("structure/{id}.json")), format!(r#"{{
  "type": "minecraft:jigsaw",
  "biomes": "{biome}",
  "step": "surface_structures",
  "spawn_overrides": {{}},
  "terrain_adaptation": "beard_thin",
  "start_pool": "minecraft:village/plains/town_centers",
  "size": 6,
  "start_height": {{ "absolute": 0 }},
  "project_start_to_heightmap": "WORLD_SURFACE_WG",
  "max_distance_from_center": 80,
  "use_expansion_hack": true
}}
"#))?;
            // Stay clear of the dimension's merged code-structure set when the mod has one.
            let sibling = format!("code_dim_dim_{}", dim.slug);
            let exclusion = if worldgen.join(format!("structure_set/{sibling}.json")).is_file() {
                format!(r#", "exclusion_zone": {{ "other_set": "{mod_id}:{sibling}", "chunk_count": 5 }}"#)
            } else { String::new() };
            fs::write(worldgen.join(format!("structure_set/{id}.json")), format!(r#"{{
  "structures": [ {{ "structure": "{mod_id}:{id}", "weight": 1 }} ],
  "placement": {{ "type": "minecraft:random_spread", "spacing": {spacing}, "separation": {separation}, "salt": {salt}{exclusion} }}
}}
"#))?;
            written += 1;
        }
    }
    Ok(written)
}

const TRAVEL: &str = r#"package {package}.combat;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

import java.util.HashMap;
import java.util.Map;

/** Right-clicking these entities with an empty hand sends you to their dimension, or back to the overworld. */
@EventBusSubscriber(modid = "{mod_id}")
public final class LegacyDimensionTravel {
    private static final Map<String, String> TARGETS = new HashMap<>();
    static {
{puts}    }

    private LegacyDimensionTravel() {}

    private static boolean ground(BlockState state) {
        return !state.isAir() && state.getFluidState().isEmpty() && state.blocksMotion();
    }

    @SubscribeEvent
    public static void onInteract(PlayerInteractEvent.EntityInteract event) {
        if (event.getHand() != InteractionHand.MAIN_HAND || !event.getItemStack().isEmpty()) return;
        ResourceLocation key = BuiltInRegistries.ENTITY_TYPE.getKey(event.getTarget().getType());
        if (!key.getNamespace().equals("{mod_id}")) return;
        String dim = TARGETS.get(key.getPath());
        if (dim == null) return;
        event.setCancellationResult(InteractionResult.SUCCESS);
        event.setCanceled(true);
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ResourceKey<Level> wanted = ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath("{mod_id}", dim));
        ResourceKey<Level> target = player.level().dimension().equals(wanted) ? Level.OVERWORLD : wanted;
        ServerLevel level = player.server.getLevel(target);
        if (level == null) return;
        BlockPos spot = findSpot(level, player.getBlockX(), player.getBlockZ());
        player.teleportTo(level, spot.getX() + 0.5D, spot.getY(), spot.getZ() + 0.5D, player.getYRot(), player.getXRot());
    }

    /** Same column first; if there is no standing room, wander outwards like the original teleporter. */
    private static BlockPos findSpot(ServerLevel level, int x0, int z0) {
        var random = level.random;
        int x = x0, z = z0;
        int top = Math.min(level.getMaxBuildHeight() - 2, 180);
        for (int attempt = 0; attempt < 400; attempt++) {
            for (int y = top; y > level.getMinBuildHeight() + 1; y--) {
                BlockPos below = new BlockPos(x, y - 1, z);
                if (ground(level.getBlockState(below)) && level.getBlockState(below.above()).isAir() && level.getBlockState(below.above(2)).isAir()) {
                    return below.above();
                }
            }
            x = x0 + random.nextInt(65) - 32;
            z = z0 + random.nextInt(65) - 32;
        }
        BlockPos pad = new BlockPos(x0, 100, z0);
        for (int dx = -1; dx <= 1; dx++) for (int dz = -1; dz <= 1; dz++) level.setBlockAndUpdate(pad.offset(dx, -1, dz), net.minecraft.world.level.block.Blocks.COBBLESTONE.defaultBlockState());
        return pad;
    }
}
"#;
