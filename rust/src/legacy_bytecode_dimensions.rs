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
use crate::compiled_registry::CompiledRegistryIndex;
use crate::legacy_biome::LegacyBiome;
use crate::legacy_code_structures::block_id_for_key;
use crate::legacy_dimension::LegacyDimension;
use crate::legacy_noise_worldgen::{LegacyNoiseBand, LegacyNoisePlan};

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
        let Some(blocks) = crate::legacy_fixed_placements::construct_block_array(index, generator, &field) else { continue };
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
            "settings": { "biome": flat.biome_id, "features": false, "lakes": false, "layers": layers, "structure_overrides": [] }
        });
        fs::write(&full, serde_json::to_string_pretty(&value)?)?;
        written.push(path);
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
        let (Some(top), Some(stone)) = (top, stone) else { continue };
        let band = LegacyNoiseBand {
            biome_slug: slug,
            biome_id,
            terrain_block: block_id_for_key(index, mod_id, &stone),
            top_block: block_id_for_key(index, mod_id, &top),
            filler_block: dirt.map(|d| block_id_for_key(index, mod_id, &d)).unwrap_or_else(|| block_id_for_key(index, mod_id, &stone)),
        };
        // ChunkProviderGenerate defaults from 1.7.10.
        plans.push(LegacyNoisePlan {
            generator_class: generator.to_owned(),
            west: band.clone(), east: band,
            threshold_block_x: i32::MAX,
            base_height: 68, height_amplitude: 30.0, noise_scale: 80,
            sea_level: 63, min_y: 0, world_height: 256,
            coordinate_scale: 684.412, main_noise_scale_y: 350.0, main_noise_scale_z: 30.0,
            depth_noise_scale_x: 200.0, depth_noise_scale_z: 200.0,
            base_size: 8.5, lower_limit_scale: 512.0, upper_limit_scale: 512.0,
            biome_base_height: 0.1, biome_height_variation: 0.2,
        });
    }
    plans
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
    trees: &[crate::legacy_code_structures::CodeStructure],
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
        replace_plains(&mut dim_json["generator"], &biome);
        fs::write(&dim_path, serde_json::to_string_pretty(&dim_json)?)?;
        put(format!("data/{mod_id}/worldgen/biome/dim_{}.json", dim.slug), json!({
            "temperature": 0.7, "downfall": 0.5, "has_precipitation": true,
            "effects": { "sky_color": 7907327, "fog_color": 12638463, "water_color": 4159204, "water_fog_color": 329011 },
            "spawners": {}, "spawn_costs": {}, "carvers": {}, "features": []
        }))?;
        let feature_type = format!("{mod_id}:code_structure");
        for tree in trees.iter().filter(|t| t.provider.as_deref() == Some(generator) || t.shared_with.iter().any(|p| p == generator)) {
            let id = format!("{}_{}", dim.slug, tree.name);
            put(format!("data/{mod_id}/worldgen/configured_feature/{id}.json"), json!({
                "type": feature_type, "config": {
                    "template": format!("{mod_id}:code/{}", tree.name), "variants": tree.variants(),
                    "offset_x": tree.origin_offset.0, "offset_y": tree.origin_offset.1, "offset_z": tree.origin_offset.2 }
            }))?;
            put(format!("data/{mod_id}/worldgen/placed_feature/{id}.json"), json!({
                "feature": format!("{mod_id}:{id}"),
                "placement": [
                    { "type": "minecraft:count", "count": 2 },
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
                "placement": [ { "type": "minecraft:count", "count": 2 }, { "type": "minecraft:in_square" },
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
