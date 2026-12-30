//! `OreSpawnWorld.addVeggies`: one chunk in 15 tries eight grass spots and drops a crop, a pumpkin or
//! (very rarely) a Duplicator log. Rebuilt as a vanilla placed feature in the dimensions that call it.

use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn simple_block(name: &str) -> Value {
    json!({ "feature": { "type": "minecraft:simple_block", "config": { "to_place": { "type": "minecraft:simple_state_provider", "state": { "Name": name } } } }, "placement": [] })
}

pub fn write(resources_root: &Path, mod_id: &str, biomes: &[String], has_duplicator: bool, blocks_text: &str) -> Result<Vec<String>> {
    let mut written = write_crop_columns(resources_root, mod_id, biomes, blocks_text)?;
    if biomes.is_empty() { return Ok(written); }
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

fn state(name: &str) -> Value {
    json!({ "type": "minecraft:simple_state_provider", "state": { "Name": name } })
}

/// `addCorn`, `addTomatoes` and `addButterfliesAndMoths`: stalk columns and flower crops dropped on grass.
fn write_crop_columns(resources_root: &Path, mod_id: &str, dimension_biomes: &[String], blocks_text: &str) -> Result<Vec<String>> {
    let has = |name: &str| blocks_text.contains(&format!("\"{name}\""));
    let column = |bottom: &str, middle: &str, top: &str, middle_max: u32| json!({
        "type": "minecraft:block_column",
        "config": {
            "direction": "up",
            "allowed_placement": { "type": "minecraft:matching_blocks", "blocks": "minecraft:air" },
            "prioritize_tip": false,
            "layers": [
                { "height": 1, "provider": state(&format!("{mod_id}:{bottom}")) },
                { "height": { "type": "minecraft:uniform", "min_inclusive": 0, "max_inclusive": middle_max }, "provider": state(&format!("{mod_id}:{middle}")) },
                { "height": 1, "provider": state(&format!("{mod_id}:{top}")) },
            ],
        }
    });
    let with_dimensions = |base: &[&str]| -> Vec<String> {
        base.iter().map(|b| (*b).to_owned()).chain(dimension_biomes.iter().cloned()).collect()
    };
    let mut entries: Vec<(&str, Value, u32, u32, Vec<String>)> = Vec::new();
    if has("orespawn_cornplant1") && has("orespawn_cornplant2") && has("orespawn_cornplant4") {
        entries.push(("corn", column("orespawn_cornplant2", "orespawn_cornplant4", "orespawn_cornplant1", 3), 35, 6,
            with_dimensions(&["minecraft:plains", "minecraft:sunflower_plains"])));
    }
    if has("orespawn_tomatoplant1") && has("orespawn_tomatoplant3") && has("orespawn_tomatoplant4") {
        entries.push(("tomato", column("orespawn_tomatoplant3", "orespawn_tomatoplant4", "orespawn_tomatoplant1", 1), 70, 5,
            with_dimensions(&["minecraft:plains", "minecraft:sunflower_plains"])));
    }
    if has("orespawn_butterflyplant") && has("orespawn_mothplant") && has("orespawn_fireflyplant") {
        let pick = json!({ "type": "minecraft:random_selector", "config": {
            "features": [
                { "chance": 1.0 / 3.0, "feature": simple_block(&format!("{mod_id}:orespawn_butterflyplant")) },
                { "chance": 0.5, "feature": simple_block(&format!("{mod_id}:orespawn_mothplant")) },
            ],
            "default": simple_block(&format!("{mod_id}:orespawn_fireflyplant")),
        }});
        entries.push(("butterfly_plants", pick, 10, 4, with_dimensions(&[
            "minecraft:forest", "minecraft:river", "minecraft:jungle", "minecraft:sparse_jungle", "minecraft:swamp",
            "minecraft:birch_forest", "minecraft:old_growth_birch_forest", "minecraft:dark_forest", "minecraft:flower_forest",
        ])));
    }
    let mut written = Vec::new();
    for (name, configured, rarity, count, biomes) in entries {
        let placed = json!({ "feature": format!("{mod_id}:{name}"), "placement": [
            { "type": "minecraft:rarity_filter", "chance": rarity },
            { "type": "minecraft:count", "count": count },
            { "type": "minecraft:in_square" },
            { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" },
            { "type": "minecraft:block_predicate_filter", "predicate": { "type": "minecraft:matching_blocks", "blocks": "minecraft:grass_block", "offset": [0, -1, 0] } },
            { "type": "minecraft:biome" },
        ]});
        let modifier = json!({ "type": "neoforge:add_features", "biomes": biomes, "features": format!("{mod_id}:{name}"), "step": "vegetal_decoration" });
        for (rel, value) in [
            (format!("data/{mod_id}/worldgen/configured_feature/{name}.json"), configured),
            (format!("data/{mod_id}/worldgen/placed_feature/{name}.json"), placed),
            (format!("data/{mod_id}/neoforge/biome_modifier/{name}.json"), modifier),
        ] {
            let path = resources_root.join(&rel);
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
            written.push(rel);
        }
    }
    Ok(written)
}
