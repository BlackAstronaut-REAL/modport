//! `OreSpawnWorld.addVeggies`: one chunk in 15 tries eight grass spots and drops a crop, a pumpkin or
//! (very rarely) a Duplicator log. Rebuilt as a vanilla placed feature in the dimensions that call it.

use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn simple_block(name: &str) -> Value {
    json!({ "feature": { "type": "minecraft:simple_block", "config": { "to_place": { "type": "minecraft:simple_state_provider", "state": { "Name": name } } } }, "placement": [] })
}

pub fn write(resources_root: &Path, mod_id: &str, biomes: &[String], has_duplicator: bool) -> Result<Vec<String>> {
    if biomes.is_empty() { return Ok(Vec::new()); }
    let mut features = vec![
        json!({ "chance": 1.0 / 6.0, "feature": simple_block("minecraft:carrots") }),
        json!({ "chance": 0.2, "feature": simple_block("minecraft:potatoes") }),
        json!({ "chance": 0.25, "feature": simple_block(&format!("{mod_id}:orespawn_radishplant")) }),
        json!({ "chance": 1.0 / 3.0, "feature": simple_block(&format!("{mod_id}:orespawn_lettuceplant1")) }),
        json!({ "chance": 0.05, "feature": simple_block("minecraft:pumpkin") }),
    ];
    if has_duplicator {
        features.push(json!({ "chance": 0.0105, "feature": simple_block(&format!("{mod_id}:orespawn_duplicatorlog")) }));
    }
    let configured = json!({ "type": "minecraft:random_selector", "config": {
        "features": features,
        "default": { "feature": { "type": "minecraft:no_op", "config": {} }, "placement": [] },
    }});
    let placed = json!({ "feature": format!("{mod_id}:veggies"), "placement": [
        { "type": "minecraft:rarity_filter", "chance": 15 },
        { "type": "minecraft:count", "count": 8 },
        { "type": "minecraft:in_square" },
        { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" },
        { "type": "minecraft:block_predicate_filter", "predicate": { "type": "minecraft:matching_blocks", "blocks": "minecraft:grass_block", "offset": [0, -1, 0] } },
        { "type": "minecraft:biome" },
    ]});
    let modifier = json!({ "type": "neoforge:add_features", "biomes": biomes, "features": format!("{mod_id}:veggies"), "step": "vegetal_decoration" });
    let mut written = Vec::new();
    for (rel, value) in [
        (format!("data/{mod_id}/worldgen/configured_feature/veggies.json"), configured),
        (format!("data/{mod_id}/worldgen/placed_feature/veggies.json"), placed),
        (format!("data/{mod_id}/neoforge/biome_modifier/veggies.json"), modifier),
    ] {
        let path = resources_root.join(&rel);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
        written.push(rel);
    }
    Ok(written)
}
