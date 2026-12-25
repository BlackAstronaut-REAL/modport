//! Dimension terrain recovered from compiled chunk providers when no decompiled source exists.
//!
//! * Flat providers (a `cachedBlockIDs` layer table filled in the constructor) become a
//!   `minecraft:flat` generator; the layer table is read by running the constructor.
//! * Octave-noise providers that swap in the mod's own stone/grass blocks reuse the native legacy
//!   noise generator with the original 1.7.10 `ChunkProviderGenerate` constants.
//! Providers that already behave like vanilla terrain keep the vanilla noise settings.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::Result;
use serde_json::json;

use crate::bytecode::decode_instructions;
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::worldgen::biomes::LegacyBiome;
use crate::registries::block_ids::block_id_for_key;
use crate::source::forge::common::dimensions::providers::LegacyDimension;
use crate::source::forge::common::worldgen::noise::{LegacyNoiseBand, LegacyNoisePlan};

fn simple(name: &str) -> &str { name.rsplit('/').next().unwrap_or(name) }

fn provider_class<'a>(index: &'a CompiledRegistryIndex, generator: &str) -> Option<&'a crate::bytecode::ClassFile> {
    index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == generator)).map(|c| &**c)
}

/// (block key per layer from y=0 upward, biome slug) for flat providers.
pub struct FlatDimension {
    pub slug: String,
    pub layers: Vec<String>,
    pub biome_id: String,
}

pub fn scan_flat_dimensions(index: &CompiledRegistryIndex, dims: &[LegacyDimension], mod_id: &str) -> Vec<FlatDimension> {
    let mut out = Vec::new();
    for dim in dims.iter().filter(|d| !d.void_terrain) {
        let Some(generator) = dim.chunk_generator.as_deref() else { continue };
        let Some(class) = provider_class(index, generator) else { continue };
        let Some(field) = class.fields.iter().find(|f| f.name == "cachedBlockIDs").map(|f| f.name.clone()) else { continue };
        let Some(blocks) = crate::source::forge::common::worldgen::fixed_placements::construct_block_array(index, generator, &field) else { continue };
        let Some(top) = blocks.iter().rposition(|b| b.is_some()) else { continue };
        let layers: Vec<String> = blocks[..=top].iter()
            .map(|b| b.as_deref().map(|k| block_id_for_key(index, mod_id, k)).unwrap_or_else(|| "minecraft:air".into()))
            .collect();
        let biome_id = dim.biome_slug.as_deref().map(|s| format!("{mod_id}:{s}")).unwrap_or_else(|| "minecraft:plains".into());
        out.push(FlatDimension { slug: dim.slug.clone(), layers, biome_id });
    }
    out
}

/// Overwrites `dimension/<slug>.json` for flat providers (call after the dimension writer).
pub fn write_flat_dimensions(resources_root: &Path, mod_id: &str, flats: &[FlatDimension]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for flat in flats {
        let path = format!("data/{mod_id}/dimension/{}.json", flat.slug);
        let full = resources_root.join(&path);
        let mut value: serde_json::Value = match fs::read_to_string(&full) {
            Ok(text) => serde_json::from_str(&text)?,
            Err(_) => continue,
        };
        // Run-length encode the layer table.
        let mut layers: Vec<serde_json::Value> = Vec::new();
        let mut run: Option<(&str, u32)> = None;
        for block in flat.layers.iter().map(String::as_str) {
            match run {
                Some((b, n)) if b == block => run = Some((b, n + 1)),
                Some((b, n)) => { layers.push(json!({"block": b, "height": n})); run = Some((block, 1)); }
                None => run = Some((block, 1)),
            }
        }
        if let Some((b, n)) = run { layers.push(json!({"block": b, "height": n})); }
        value["generator"] = json!({
            "type": "minecraft:flat",
            "settings": { "biome": flat.biome_id, "features": true, "lakes": false, "layers": layers }
        });
        fs::write(&full, serde_json::to_string_pretty(&value)?)?;
        written.push(path);
        // Flat layers start at the dimension's minimum y; the original world starts at 0.
        let type_path = resources_root.join(format!("data/{mod_id}/dimension_type/{}.json", flat.slug));
        if let Ok(text) = fs::read_to_string(&type_path) {
            if let Ok(mut ty) = serde_json::from_str::<serde_json::Value>(&text) {
                ty["min_y"] = json!(0);
                ty["height"] = json!(256);
                ty["logical_height"] = json!(256);
                fs::write(&type_path, serde_json::to_string_pretty(&ty)?)?;
            }
        }
    }
    Ok(written)
}

/// Noise plans for providers whose terrain method names the mod's own grass and stone blocks.
pub fn scan_noise_plans(
    index: &CompiledRegistryIndex,
    dims: &[LegacyDimension],
    biomes: &[LegacyBiome],
    mod_id: &str,
    existing: &[LegacyNoisePlan],
) -> Vec<LegacyNoisePlan> {
    let mut plans = Vec::new();
    for dim in dims.iter().filter(|d| !d.void_terrain) {
        let Some(generator) = dim.chunk_generator.as_deref() else { continue };
        if existing.iter().any(|p| p.generator_class == generator) { continue; }
        // Providers that pick `BiomeGenBase.plains` natively have no ported biome of their own.
        let ported = dim.biome_slug.as_deref().filter(|s| biomes.iter().any(|b| b.slug == *s));
        let (slug, biome_id) = match ported {
            Some(s) => (s.to_owned(), format!("{mod_id}:{s}")),
            None => (dim.slug.clone(), dimension_biome_id(mod_id, &dim.slug)),
        };
        let Some(class) = provider_class(index, generator) else { continue };
        if class.fields.iter().any(|f| f.name == "cachedBlockIDs") { continue; }
        let mut top = None;
        let mut stone = None;
        let mut dirt = None;
        let mut seen = BTreeSet::new();
        for m in class.methods.iter().filter(|m| m.name.contains("Terrain") || m.name == "replaceBiomeBlocks") {
            let Some(code) = &m.code else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            for i in instructions.iter().filter(|i| i.opcode == 0xb2) {
                let Some((owner, field, _)) = class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) else { continue };
                if !owner.ends_with("OreSpawnMain") || !seen.insert(field.clone()) { continue; }
                let lower = field.to_ascii_lowercase();
                let key = format!("os:{field}");
                if lower.contains("grass") { top = Some(key); }
                else if lower.contains("stone") { stone = Some(key); }
                else if lower.contains("dirt") { dirt = Some(key); }
            }
        }
        let has_noise = class.methods.iter().any(|m| m.name == "func_147424_a" || m.name == "func_147423_a");
        let (terrain_block, top_block, filler_block) = match (top, stone) {
            (Some(top), Some(stone)) => (
                block_id_for_key(index, mod_id, &stone),
                block_id_for_key(index, mod_id, &top),
                dirt.map(|d| block_id_for_key(index, mod_id, &d)).unwrap_or_else(|| block_id_for_key(index, mod_id, &stone)),
            ),
            // Same 1.7.10 octave terrain with vanilla blocks (Utopia, Extreme, VillageMania).
            _ if has_noise => ("minecraft:stone".to_owned(), "minecraft:grass_block".to_owned(), "minecraft:dirt".to_owned()),
            _ => continue,
        };
        let band = LegacyNoiseBand { biome_slug: slug, biome_id, terrain_block, top_block, filler_block };
        let (biome_base_height, biome_height_variation) = provider_height(index, &dim.provider_class);
        // ChunkProviderGenerate defaults from 1.7.10.
        plans.push(LegacyNoisePlan {
            generator_class: generator.to_owned(),
            west: band.clone(), east: band,
            threshold_block_x: i32::MAX,
            base_height: 68, height_amplitude: 12.0, noise_scale: 80,
            sea_level: 63, min_y: 0, world_height: 256,
            coordinate_scale: 684.412, main_noise_scale_y: 160.0, main_noise_scale_z: 80.0,
            depth_noise_scale_x: 200.0, depth_noise_scale_z: 200.0,
            base_size: 8.5, lower_limit_scale: 512.0, upper_limit_scale: 512.0,
            // These providers use the plains biome's terrain shape (root height 0.125, variation 0.05).
            biome_base_height: f64::from(biome_base_height), biome_height_variation: f64::from(biome_height_variation),
        });
    }
    plans
}

/// Terrain shape the provider's biome has: an explicit `new BiomeGenBase.Height(a, b)` in the world provider,
/// a vanilla biome field (extreme hills), or the 1.7.10 default (0.1, 0.2).
fn provider_height(index: &CompiledRegistryIndex, provider: &str) -> (f32, f32) {
    use crate::bytecode::ConstantValue;
    let Some(class) = provider_class(index, provider) else { return (0.1, 0.2) };
    for method in &class.methods {
        let Some(code) = &method.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut floats: Vec<f32> = Vec::new();
        for i in &instructions {
            match i.opcode {
                0x0b => floats.push(0.0), 0x0c => floats.push(1.0), 0x0d => floats.push(2.0),
                0x12 | 0x13 => {
                    let index = if i.opcode == 0x12 { i.operands.first().map(|b| *b as u16) } else { i.operands.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) };
                    if let Some(ConstantValue::Float(f)) = index.and_then(|idx| class.constant(idx)) { floats.push(f); }
                }
                0xb7 => {
                    if let Some((owner, name, _)) = class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) {
                        if name == "<init>" && owner.ends_with("BiomeGenBase$Height") && floats.len() >= 2 {
                            return (floats[floats.len() - 2], floats[floats.len() - 1]);
                        }
                    }
                }
                0xb2 => {
                    if let Some((owner, field, _)) = class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) {
                        if owner.ends_with("BiomeGenBase") && field == "field_76770_e" { return (1.0, 0.5); }
                    }
                }
                _ => {}
            }
        }
    }
    (0.1, 0.2)
}

/// Original per-chunk odds for each provider's tree routine (1.7.10 `addCrystalTrees`, `addScragglyTrees`).
fn tree_rarity(dim: &str, tree: &str) -> serde_json::Value {
    let chance = match (dim, tree.contains("tall")) {
        ("crystal", true) => 25, // 1/5 chunks, 1/5 of those pick the tall tree
        ("crystal", false) => 6, // 1/5 chunks, 4/5 pick the scraggly tree
        ("chaos", _) => 4,       // 1/4 chunks
        _ => 1,
    };
    json!({ "type": "minecraft:rarity_filter", "chance": chance })
}

fn tree_count(dim: &str, tree: &str) -> serde_json::Value {
    let (lo, hi) = match (dim, tree.contains("tall")) {
        ("crystal", true) => (1, 7),
        ("crystal", false) => (1, 14), // doubled for the scraggly kind
        ("chaos", _) => (1, 5),
        ("islands", _) => (1, 10),
        _ => (1, 2),
    };
    json!({ "type": "minecraft:count", "count": { "type": "minecraft:uniform", "min_inclusive": lo, "max_inclusive": hi } })
}

pub fn dimension_biome_id(mod_id: &str, slug: &str) -> String { format!("{mod_id}:dim_{slug}") }

fn replace_plains(value: &mut serde_json::Value, biome: &str) {
    match value {
        serde_json::Value::String(s) if s == "minecraft:plains" => *s = biome.to_owned(),
        serde_json::Value::Array(a) => a.iter_mut().for_each(|v| replace_plains(v, biome)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|v| replace_plains(v, biome)),
        _ => {}
    }
}

/// Gives each biome-less provider dimension its own biome (so per-dimension features can target it),
/// then adds that dimension's pre-baked trees and the Crystal flower patches.
pub fn write_dimension_content(
    resources_root: &Path,
    mod_id: &str,
    index: &CompiledRegistryIndex,
    dims: &[LegacyDimension],
    trees: &[crate::mods::orespawn::worldgen::code_structures::CodeStructure],
    explicit_spawns: &BTreeSet<String>,
) -> Result<Vec<String>> {
    let mut written = Vec::new();
    let mut put = |relative: String, value: serde_json::Value| -> Result<()> {
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        written.push(relative);
        Ok(())
    };
    for dim in dims.iter().filter(|d| !d.void_terrain && d.biome_slug.is_none()) {
        let Some(generator) = dim.chunk_generator.as_deref() else { continue };
        let biome = dimension_biome_id(mod_id, &dim.slug);
        let dim_path = resources_root.join(format!("data/{mod_id}/dimension/{}.json", dim.slug));
        let Ok(text) = fs::read_to_string(&dim_path) else { continue };
        let mut dim_json: serde_json::Value = serde_json::from_str(&text)?;
        // A provider whose terrain is the extreme-hills shape (root height 1.0, variation 0.5) was a vanilla
        // overworld-style dimension: caves, ravines, ores and (now) deepslate. Port it onto the overworld noise
        // settings with a Windswept Hills-style biome instead of the bare octave-noise copy.
        let profile = &dim_json["generator"]["profile"];
        let extreme_hills = dim_json["generator"]["type"].as_str().is_some_and(|t| t.ends_with(":legacy_noise"))
            && profile["biome_base_height"].as_f64() == Some(1.0) && profile["biome_height_variation"].as_f64() == Some(0.5);
        if extreme_hills {
            dim_json["generator"] = json!({
                "type": "minecraft:noise", "settings": "minecraft:overworld",
                "biome_source": { "type": "minecraft:fixed", "biome": biome }
            });
            let type_path = resources_root.join(format!("data/{mod_id}/dimension_type/{}.json", dim.slug));
            if let Some(mut ty) = fs::read_to_string(&type_path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
                ty["min_y"] = json!(-64); ty["height"] = json!(384); ty["logical_height"] = json!(384);
                fs::write(&type_path, serde_json::to_string_pretty(&ty)?)?;
            }
        }
        replace_plains(&mut dim_json["generator"], &biome);
        fs::write(&dim_path, serde_json::to_string_pretty(&dim_json)?)?;
        if extreme_hills {
            let step = |names: &[&str]| json!(names.iter().map(|n| format!("minecraft:{n}")).collect::<Vec<_>>());
            put(format!("data/{mod_id}/worldgen/biome/dim_{}.json", dim.slug), json!({
                "temperature": 0.2, "downfall": 0.3, "has_precipitation": true,
                "effects": { "sky_color": 8103167, "fog_color": 12638463, "water_color": 4159204, "water_fog_color": 329011 },
                "spawners": plains_spawners(explicit_spawns.contains(&dim.slug)), "spawn_costs": {},
                "carvers": extreme_biome_carvers(),
                "features": [
                    step(&[]),
                    step(&["lake_lava_underground", "lake_lava_surface"]),
                    step(&["amethyst_geode"]),
                    step(&["monster_room", "monster_room_deep"]),
                    step(&[]), step(&[]),
                    step(&["ore_dirt", "ore_gravel", "ore_granite_upper", "ore_granite_lower", "ore_diorite_upper", "ore_diorite_lower",
                           "ore_andesite_upper", "ore_andesite_lower", "ore_tuff", "ore_coal_upper", "ore_coal_lower", "ore_iron_upper",
                           "ore_iron_middle", "ore_iron_small", "ore_gold", "ore_gold_lower", "ore_redstone", "ore_redstone_lower",
                           "ore_diamond", "ore_diamond_large", "ore_diamond_buried", "ore_lapis", "ore_lapis_buried", "ore_copper",
                           "ore_emerald", "ore_infested", "ore_clay", "disk_sand", "disk_clay", "disk_gravel"]),
                    step(&[]),
                    step(&["spring_lava"]),
                    step(&["trees_windswept_hills", "flower_default", "patch_grass_plain", "brown_mushroom_normal", "red_mushroom_normal", "patch_sugar_cane", "patch_pumpkin"]),
                    step(&["freeze_top_layer"]),
                ]
            }))?;
            put(format!("data/{mod_id}/legacy_dry_dimensions/{}.json", dim.slug), json!({ "dimension": format!("{mod_id}:{}", dim.slug) }))?;
            // Other mods' ore and decoration rules target the overworld biome tags, so the dimension joins them.
            for tag in ["minecraft:is_overworld", "c:is_overworld"] {
                let (namespace, name) = tag.split_once(':').unwrap_or(("minecraft", tag));
                let relative = format!("data/{namespace}/tags/worldgen/biome/{name}.json");
                let mut values: Vec<serde_json::Value> = fs::read_to_string(resources_root.join(&relative)).ok()
                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                    .and_then(|v| v["values"].as_array().cloned()).unwrap_or_default();
                if !values.iter().any(|v| v == &json!(biome)) { values.push(json!(biome)); }
                put(relative, json!({ "replace": false, "values": values }))?;
            }
        } else {
        put(format!("data/{mod_id}/worldgen/biome/dim_{}.json", dim.slug), json!({
            "temperature": 0.7, "downfall": 0.5, "has_precipitation": true,
            "effects": { "sky_color": 7907327, "fog_color": 12638463, "water_color": 4159204, "water_fog_color": 329011 },
            "spawners": plains_spawners(explicit_spawns.contains(&dim.slug)), "spawn_costs": {}, "carvers": {}, "features": []
        }))?;
        }
        let feature_type = format!("{mod_id}:code_structure");
        let flat_generator = dim_json["generator"]["type"] == "minecraft:flat";
        for tree in trees.iter().filter(|t| t.provider.as_deref() == Some(generator) || t.shared_with.iter().any(|p| p == generator)) {
            let id = format!("{}_{}", dim.slug, tree.name);
            if flat_generator {
                // Flat generators get their trees from LegacyFlatTrees, placed per new chunk (see flat_trees.rs).
                let count = tree_count(&dim.slug, &tree.name);
                put(format!("data/{mod_id}/legacy_flat_trees/{id}.json"), json!({
                    "dimension": format!("{mod_id}:{}", dim.slug),
                    "template": format!("{mod_id}:code/{}", tree.name), "variants": tree.variants(),
                    "offset_x": tree.origin_offset.0, "offset_y": tree.origin_offset.1, "offset_z": tree.origin_offset.2,
                    "min": count["count"]["min_inclusive"], "max": count["count"]["max_inclusive"],
                    "chance": tree_rarity(&dim.slug, &tree.name)["chance"],
                }))?;
                continue;
            }
            put(format!("data/{mod_id}/worldgen/configured_feature/{id}.json"), json!({
                "type": feature_type, "config": {
                    "template": format!("{mod_id}:code/{}", tree.name), "variants": tree.variants(),
                    "offset_x": tree.origin_offset.0, "offset_y": tree.origin_offset.1, "offset_z": tree.origin_offset.2 }
            }))?;
            put(format!("data/{mod_id}/worldgen/placed_feature/{id}.json"), json!({
                "feature": format!("{mod_id}:{id}"),
                "placement": [
                    tree_rarity(&dim.slug, &tree.name),
                    tree_count(&dim.slug, &tree.name),
                    { "type": "minecraft:in_square" },
                    { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" },
                    { "type": "minecraft:block_predicate_filter", "predicate": { "type": "minecraft:all_of", "predicates": [
                        { "type": "minecraft:matching_blocks", "blocks": "minecraft:air" },
                        { "type": "minecraft:solid", "offset": [0, -1, 0] } ] } },
                    { "type": "minecraft:biome" }
                ]
            }))?;
            put(format!("data/{mod_id}/neoforge/biome_modifier/{id}.json"), json!({
                "type": "neoforge:add_features", "biomes": [biome.clone()],
                "features": format!("{mod_id}:{id}"), "step": "vegetal_decoration"
            }))?;
        }
        // addCrystalFlowers scatters the four crystal flower blocks over the crystal grass.
        let flowers: Vec<String> = provider_class(index, generator).into_iter()
            .flat_map(|c| c.methods.iter().filter(|m| m.name == "addCrystalFlowers").filter_map(move |m| {
                let ins = decode_instructions(&m.code.as_ref()?.code).ok()?;
                Some(ins.iter().filter(|i| i.opcode == 0xb2).filter_map(|i| {
                    let (_, field, _) = c.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]))?;
                    field.contains("Flower").then_some(field)
                }).collect::<Vec<_>>())
            }).flatten())
            .collect::<BTreeSet<_>>().into_iter()
            .filter_map(|field| index.field_registry.iter().find(|(k, _)| k.ends_with(&format!("#{field}"))).map(|(_, v)| format!("{mod_id}:{v}")))
            .collect();
        if !flowers.is_empty() {
            let entries: Vec<_> = flowers.iter().map(|f| json!({ "weight": 1, "data": { "Name": f } })).collect();
            put(format!("data/{mod_id}/worldgen/configured_feature/{}_flowers.json", dim.slug), json!({
                "type": "minecraft:random_patch", "config": { "tries": 12, "xz_spread": 7, "y_spread": 3,
                    "feature": { "feature": { "type": "minecraft:simple_block", "config": {
                        "to_place": { "type": "minecraft:weighted_state_provider", "entries": entries } } },
                        "placement": [ { "type": "minecraft:block_predicate_filter", "predicate": { "type": "minecraft:all_of", "predicates": [
                            { "type": "minecraft:matching_blocks", "blocks": "minecraft:air" },
                            { "type": "minecraft:solid", "offset": [0, -1, 0] } ] } } ] } }
            }))?;
            put(format!("data/{mod_id}/worldgen/placed_feature/{}_flowers.json", dim.slug), json!({
                "feature": format!("{mod_id}:{}_flowers", dim.slug),
                // addCrystalFlowers: one chunk in three, 1 + nextInt(13) flowers.
                "placement": [ { "type": "minecraft:rarity_filter", "chance": 3 },
                    { "type": "minecraft:count", "count": { "type": "minecraft:uniform", "min_inclusive": 1, "max_inclusive": 13 } },
                    { "type": "minecraft:in_square" },
                    { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" }, { "type": "minecraft:biome" } ]
            }))?;
            put(format!("data/{mod_id}/neoforge/biome_modifier/{}_flowers.json", dim.slug), json!({
                "type": "neoforge:add_features", "biomes": [biome.clone()],
                "features": format!("{mod_id}:{}_flowers", dim.slug), "step": "vegetal_decoration"
            }))?;
        }
    }
    Ok(written)
}

/// `SpawnListEntry(Class, weight, min, max)` lists built in each provider's `getPossibleCreatures`,
/// grouped by the `EnumCreatureType` branch they sit in. Enable switches read as on.
pub fn scan_dimension_spawns(index: &CompiledRegistryIndex, dims: &[LegacyDimension]) -> Vec<crate::source::forge::common::entities::spawn::SpawnRule> {
    let mut rules = Vec::new();
    for dim in dims.iter().filter(|d| !d.void_terrain && d.biome_slug.is_none()) {
        let Some(generator) = dim.chunk_generator.as_deref() else { continue };
        let Some(class) = provider_class(index, generator) else { continue };
        let mut seen = BTreeSet::new();
        for m in class.methods.iter().filter(|m| m.name == "func_73155_a" || m.name == "getPossibleCreatures") {
            let Some(code) = &m.code else { continue };
            let Ok(ins) = decode_instructions(&code.code) else { continue };
            let mut creature_type = "monster".to_owned();
            for (n, i) in ins.iter().enumerate() {
                let reference = (0xb2..=0xb8).contains(&i.opcode)
                    .then(|| class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]))).flatten();
                let Some((owner, name, _)) = reference else { continue };
                if i.opcode == 0xb2 && owner.ends_with("EnumCreatureType") { creature_type = name; continue; }
                if i.opcode != 0xb7 || name != "<init>" || !owner.ends_with("SpawnListEntry") || n < 4 { continue; }
                let int = |j: &crate::bytecode::Instruction| match j.opcode {
                    0x02..=0x08 => Some(j.opcode as i32 - 3),
                    0x10 => j.operands.first().map(|b| *b as i8 as i32),
                    0x11 => Some(i16::from_be_bytes([j.operands[0], j.operands[1]]) as i32),
                    _ => None,
                };
                let class_const = &ins[n - 4];
                let idx = match class_const.opcode {
                    0x12 => class_const.operands.first().map(|b| *b as u16),
                    0x13 => Some(u16::from_be_bytes([class_const.operands[0], class_const.operands[1]])),
                    _ => None,
                };
                let Some(crate::bytecode::ConstantValue::Class(entity)) = idx.and_then(|i| class.constant(i)) else { continue };
                let (Some(w), Some(lo), Some(hi)) = (int(&ins[n - 3]), int(&ins[n - 2]), int(&ins[n - 1])) else { continue };
                let entity = simple(&entity).to_owned();
                if !seen.insert((entity.clone(), creature_type.clone())) { continue; }
                rules.push(crate::source::forge::common::entities::spawn::SpawnRule {
                    entity_class: entity, weight: w, min_count: lo, max_count: hi, creature_type: creature_type.clone(),
                    biome_types: Vec::new(), biome_fields: vec![format!("DIM.{}", dim.slug)],
                });
            }
        }
    }
    rules
}

/// Vanilla air carvers used by the legacy Extreme biome. Biome carvers are keyed by carving step.
fn extreme_biome_carvers() -> serde_json::Value {
    json!({ "air": ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"] })
}

/// Vanilla plains spawns, for dimensions whose provider defers to the biome's own list.
/// Dimensions with an explicit provider list (Extreme) get theirs from `add_spawns` modifiers instead.
fn plains_spawners(explicit: bool) -> serde_json::Value {
    if explicit { return json!({}); }
    let entry = |id: &str, weight: u32, min: u32, max: u32| json!({ "type": id, "weight": weight, "minCount": min, "maxCount": max });
    json!({
        "creature": [entry("minecraft:sheep", 12, 4, 4), entry("minecraft:pig", 10, 4, 4), entry("minecraft:chicken", 10, 4, 4),
                     entry("minecraft:cow", 8, 4, 4), entry("minecraft:horse", 5, 2, 6), entry("minecraft:donkey", 1, 1, 3)],
        "ambient": [entry("minecraft:bat", 10, 8, 8)],
        "monster": [entry("minecraft:spider", 100, 4, 4), entry("minecraft:zombie", 95, 4, 4), entry("minecraft:skeleton", 100, 4, 4),
                    entry("minecraft:creeper", 100, 4, 4), entry("minecraft:slime", 100, 4, 4), entry("minecraft:enderman", 10, 1, 4),
                    entry("minecraft:witch", 5, 1, 1)]
    })
}

/// Spawn entries the shared custom biome class (`BiomeGenUtopianPlains`) registers in its constructor.
/// Every OreSpawn biome-backed dimension is an instance of it, so they all share this list; the mod's
/// `*Enable` config switches read as on.
pub fn scan_biome_class_spawns(index: &CompiledRegistryIndex, dims: &[LegacyDimension], explicit: &BTreeSet<String>) -> Vec<crate::source::forge::common::entities::spawn::SpawnRule> {
    let targets: Vec<String> = dims.iter()
        .filter(|d| !d.void_terrain && d.biome_slug.is_none() && !explicit.contains(&d.slug))
        .map(|d| format!("DIM.{}", d.slug)).collect();
    let Some(class) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == "BiomeGenUtopianPlains")) else {
        return Vec::new();
    };
    if targets.is_empty() { return Vec::new(); }
    let mut rules = Vec::new();
    let mut seen = BTreeSet::new();
    for m in class.methods.iter().filter(|m| m.name == "<init>") {
        let Some(code) = &m.code else { continue };
        let Ok(ins) = decode_instructions(&code.code) else { continue };
        for (n, i) in ins.iter().enumerate() {
            if i.opcode != 0xb7 || n < 4 { continue; }
            let Some((owner, name, _)) = class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) else { continue };
            if name != "<init>" || !owner.ends_with("SpawnListEntry") { continue; }
            let int = |j: &crate::bytecode::Instruction| match j.opcode {
                0x02..=0x08 => Some(j.opcode as i32 - 3),
                0x10 => j.operands.first().map(|b| *b as i8 as i32),
                0x11 => Some(i16::from_be_bytes([j.operands[0], j.operands[1]]) as i32),
                _ => None,
            };
            let c = &ins[n - 4];
            let idx = match c.opcode {
                0x12 => c.operands.first().map(|b| *b as u16),
                0x13 => Some(u16::from_be_bytes([c.operands[0], c.operands[1]])),
                _ => None,
            };
            let Some(crate::bytecode::ConstantValue::Class(entity)) = idx.and_then(|i| class.constant(i)) else {
                if std::env::var_os("MODPORT_SPAWN_DEBUG").is_some() { eprintln!("biome-class skip: constant op=0x{:02x} idx={idx:?}", c.opcode); }
                continue;
            };
            let (Some(w), Some(lo), Some(hi)) = (int(&ins[n - 3]), int(&ins[n - 2]), int(&ins[n - 1])) else {
                if std::env::var_os("MODPORT_SPAWN_DEBUG").is_some() { eprintln!("biome-class skip: ints for {entity}: {:02x} {:02x} {:02x}", ins[n-3].opcode, ins[n-2].opcode, ins[n-1].opcode); }
                continue;
            };
            let entity = simple(&entity).to_owned();
            // The list is the field read just before `new SpawnListEntry`: aload_0 getfield new dup <args>.
            let list = (n >= 7 && ins[n - 6].opcode == 0xbb && ins[n - 7].opcode == 0xb4)
                .then(|| class.member_reference(u16::from_be_bytes([ins[n - 7].operands[0], ins[n - 7].operands[1]])))
                .flatten().map(|(_, f, _)| f.to_owned()).unwrap_or_default();
            let creature_type = match list.as_str() {
                "field_76761_J" => "monster",
                "field_76762_K" => "creature",
                "field_76755_L" => "water_creature",
                "field_82914_M" => "ambient",
                _ => "creature",
            };
            if !seen.insert((entity.clone(), creature_type)) { continue; }
            if std::env::var_os("MODPORT_SPAWN_DEBUG").is_some() { eprintln!("biome-class spawn {entity} {w} {lo} {hi} list={list}"); }
            rules.push(crate::source::forge::common::entities::spawn::SpawnRule {
                entity_class: entity, weight: w, min_count: lo, max_count: hi, creature_type: creature_type.into(),
                biome_types: Vec::new(), biome_fields: targets.clone(),
            });
        }
    }
    rules
}


#[cfg(test)]
mod tests {
    use super::extreme_biome_carvers;
    use serde_json::json;

    #[test]
    fn extreme_biome_carvers_are_grouped_under_air_step() {
        assert_eq!(
            extreme_biome_carvers(),
            json!({ "air": ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"] })
        );
    }
}
