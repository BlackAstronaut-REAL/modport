//! Chaos dimension: the original provider is the 1.7.10 Nether noise generator producing stone with grass on top.
//! The fallback (`minecraft:noise` overworld) is hilly and has no cavern roof, so this writes a port of the
//! original generator as `ChaosChunkGenerator` and points the dimension at it.

use anyhow::Result;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let Some(path) = java_files.get("ChunkProviderOreSpawn6") else { return Ok(0) };
    let Ok(source) = fs::read_to_string(path) else { return Ok(0) };
    if !source.contains("netherNoiseGen1") { return Ok(0); }
    let data = output_root.join("src/main/resources/data").join(mod_id);
    let dim_path = data.join("dimension/chaos.json");
    let Ok(text) = fs::read_to_string(&dim_path) else { return Ok(0) };
    let Ok(mut dim) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(0) };
    let hook = output_root.join("src/main/java").join(package.replace('.', "/")).join("worldgen/CodeStructureFeature.java");
    let Ok(hook_text) = fs::read_to_string(&hook) else { return Ok(0) };

    let java = include_str!("../templates/chaos_generator.java.txt")
        .replace("__PACKAGE__", package).replace("__MOD__", mod_id)
        .replace("__OCTAVES__", include_str!("../templates/legacy_octaves.java.txt"));
    fs::write(hook.with_file_name("ChaosChunkGenerator.java"), java)?;
    if !hook_text.contains("ChaosChunkGenerator.register") {
        fs::write(&hook, hook_text.replacen("FEATURES.register(bus);", "FEATURES.register(bus);\n        ChaosChunkGenerator.register(bus);", 1))?;
    }
    dim["generator"] = json!({"type": format!("{mod_id}:chaos_noise"), "biome": format!("{mod_id}:dim_chaos")});
    fs::write(&dim_path, serde_json::to_string_pretty(&dim)?)?;
    let type_path = data.join("dimension_type/chaos.json");
    if let Ok(text) = fs::read_to_string(&type_path) {
        if let Ok(mut ty) = serde_json::from_str::<serde_json::Value>(&text) {
            ty["min_y"] = json!(0);
            ty["height"] = json!(256);
            ty["logical_height"] = json!(256);
            fs::write(&type_path, serde_json::to_string_pretty(&ty)?)?;
        }
    }
    Ok(1)
}
