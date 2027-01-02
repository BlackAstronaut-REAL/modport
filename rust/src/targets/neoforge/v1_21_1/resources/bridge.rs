use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

#[path = "bridge/copy_jobs.rs"]
mod copy_jobs;
pub(super) use copy_jobs::*;

#[path = "bridge/json_migrations.rs"]
mod json_migrations;
pub(super) use json_migrations::*;

#[path = "bridge/language.rs"]
mod language;
pub(super) use language::*;

#[path = "bridge/model_textures.rs"]
mod model_textures;
#[path = "bridge/blockstates.rs"]
mod blockstates;
pub use blockstates::normalize_blockstate_model_resources;
pub use model_textures::normalize_model_texture_references;
pub(super) use model_textures::normalize_legacy_item_model_predicates;

fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = WalkDir::new(root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path()).collect();
    files.sort();
    files
}

fn named_directories(root: &Path, name: &str) -> Vec<PathBuf> {
    WalkDir::new(root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_dir() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|entry| entry.into_path()).collect()
}

fn resource_roots(root: &Path, name: &str) -> Vec<PathBuf> {
    let candidates = if name == "assets" {
        vec![root.join("src/main/resources/assets"), root.join("assets"), root.join("src/main/resources")]
    } else {
        vec![root.join("src/main/resources/data"), root.join("data")]
    };
    let mut roots: Vec<PathBuf> = candidates.into_iter().filter(|p| p.exists()).collect();
    roots.extend(named_directories(root, name));
    roots
}

fn relative_components(path: &Path) -> Vec<String> {
    path.components().filter_map(|component| match component {
        Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
        _ => None,
    }).collect()
}

fn relative_key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn rewrite_namespace_string(value: &str, source_modid: &str, target_modid: &str) -> String {
    let source = source_modid.trim().to_lowercase();
    let target = target_modid.trim().to_lowercase();
    if source.is_empty() || target.is_empty() || source == target { return value.to_owned(); }
    let prefix = format!("{source}:");
    if value.to_lowercase().starts_with(&prefix) {
        return format!("{target}{}", &value[source.len()..]);
    }
    let tag_prefix = format!("#{source}:");
    if value.to_lowercase().starts_with(&tag_prefix) {
        return format!("#{target}{}", &value[source.len() + 1..]);
    }
    value.to_owned()
}

fn rewrite_namespace(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::String(text) => Value::String(rewrite_namespace_string(&text, source_modid, target_modid)),
        Value::Array(values) => Value::Array(values.into_iter().map(|v| rewrite_namespace(v, source_modid, target_modid)).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k, rewrite_namespace(v, source_modid, target_modid))).collect()),
        other => other,
    }
}


fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))
        .with_context(|| format!("Writing imported resource {}", path.display()))
}

fn copy_if_missing(source: &Path, destination: &Path) -> Result<bool> {
    if !source.is_file() || destination.exists() { return Ok(false); }
    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::copy(source, destination)
        .with_context(|| format!("Copying {} to {}", source.display(), destination.display()))?;
    Ok(true)
}

fn remap_first_component(relative: &Path, source_modid: &str, target_modid: &str) -> PathBuf {
    let parts = relative_components(relative);
    if parts.len() < 2 || !parts[0].eq_ignore_ascii_case(source_modid.trim()) {
        return relative.to_path_buf();
    }
    let mut output = PathBuf::from(target_modid.trim());
    for part in parts.iter().skip(1) { output.push(part); }
    output
}

fn lowercase_sound_path(relative: &Path) -> PathBuf {
    let parts = relative_components(relative);
    if parts.len() < 3 || !parts[1].eq_ignore_ascii_case("sounds") { return relative.to_path_buf(); }
    let mut output = PathBuf::new();
    for part in &parts[..parts.len() - 1] { output.push(part); }
    output.push(parts.last().unwrap().to_lowercase());
    output
}

fn contains_generated_data_directory(relative: &Path) -> bool {
    let generated = ["dimension", "dimension_type", "biome", "biomes"];
    relative_components(relative).iter().skip(1)
        .any(|part| generated.contains(&part.to_lowercase().as_str()))
}

/// Native port of oldVer/mcreator_source_bridge.py::_copy_source_resources.
/// What to do with one source resource file. Jobs are planned sequentially, in
/// the same order and with the same first-wins de-duplication as the original
/// single-threaded implementation, and then executed in parallel.
pub fn copy_source_resources(
    source_root: &Path,
    output_resources: &Path,
    source_modid: Option<&str>,
    target_modid: Option<&str>,
) -> Result<usize> {
    use rayon::prelude::*;

    let source_modid = source_modid.unwrap_or("").trim();
    let target_modid = target_modid.unwrap_or("").trim();
    let has_modids = !source_modid.is_empty() && !target_modid.is_empty();
    let mut jobs = Vec::<ResourceJob>::new();
    let mut seen = HashSet::<String>::new();

    // ---- Plan: assets (sequential, preserves first-wins precedence) ----
    for assets_root in resource_roots(source_root, "assets") {
        for source in files_under(&assets_root) {
            let Ok(relative) = source.strip_prefix(&assets_root) else { continue };
            if !seen.insert(relative_key(relative)) { continue; }
            let mut relative = relative.to_path_buf();
            if has_modids {
                relative = remap_first_component(&relative, source_modid, target_modid);
            }
            let relative_parts = relative_components(&relative);
            let is_language_file = relative_parts.len() >= 3
                && relative_parts[1].eq_ignore_ascii_case("lang");
            let extension_is = |ext: &str| source.extension().and_then(|v| v.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case(ext));
            // Forge 1.12 stores entity loot tables under assets/<namespace>/loot_tables.
            // NeoForge 1.21.1 resolves these as datapack resources under
            // data/<namespace>/loot_table (singular).
            if relative_parts.len() >= 3
                && relative_parts[1].eq_ignore_ascii_case("loot_tables")
                && extension_is("json")
            {
                let namespace = relative_parts.first().map(String::as_str).unwrap_or(target_modid);
                let mut destination_relative = PathBuf::from(namespace).join("loot_table");
                for part in relative_parts.iter().skip(2) {
                    destination_relative.push(part);
                }
                jobs.push(ResourceJob {
                    index: jobs.len(),
                    source,
                    destination: output_resources.join("data").join(destination_relative),
                    kind: ResourceJobKind::LegacyLootTableJson,
                });
                continue;
            }
            if is_language_file && extension_is("lang") {
                let locale = source.file_stem().and_then(|value| value.to_str()).unwrap_or("en_us").to_ascii_lowercase();
                let mut language_relative = relative.clone();
                language_relative.set_file_name(format!("{locale}.json"));
                let destination = output_resources.join("assets").join(language_relative);
                jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::Lang });
                continue;
            }
            if extension_is("json") && has_modids {
                let is_sounds_json = relative.file_name().and_then(|v| v.to_str())
                    .is_some_and(|v| v.eq_ignore_ascii_case("sounds.json"));
                let destination = output_resources.join("assets").join(&relative);
                jobs.push(ResourceJob {
                    index: jobs.len(), source, destination,
                    kind: ResourceJobKind::AssetJson { is_language_file, is_sounds_json },
                });
                continue;
            }
            let parts = relative_components(&relative);
            if parts.len() >= 3 && parts[1].eq_ignore_ascii_case("sounds") && extension_is("ogg") {
                relative = lowercase_sound_path(&relative);
            }
            let destination = output_resources.join("assets").join(&relative);
            let legacy_particle_texture = parts.len() >= 4
                && parts[1].eq_ignore_ascii_case("textures")
                && parts[2].eq_ignore_ascii_case("particles")
                && (extension_is("png") || extension_is("mcmeta"));
            jobs.push(ResourceJob {
                index: jobs.len(),
                source: source.clone(),
                destination,
                kind: ResourceJobKind::Plain,
            });
            // NeoForge's particle descriptions resolve sprites under
            // textures/particle/, while legacy Forge packs commonly keep the
            // same files under textures/particles/. Copy the legacy assets to
            // the modern singular folder and retain the original paths for
            // any source code that still refers to them directly.
            if legacy_particle_texture {
                let mut modern_relative = PathBuf::new();
                for (index, part) in parts.iter().enumerate() {
                    modern_relative.push(if index == 2 { "particle" } else { part.as_str() });
                }
                let modern_destination = output_resources.join("assets").join(modern_relative);
                jobs.push(ResourceJob {
                    index: jobs.len(),
                    source,
                    destination: modern_destination,
                    kind: ResourceJobKind::Plain,
                });
            }
        }
    }

    // ---- Plan: data ----
    seen.clear();
    for data_root in resource_roots(source_root, "data") {
        for source in files_under(&data_root) {
            let Ok(relative) = source.strip_prefix(&data_root) else { continue };
            if !seen.insert(relative_key(relative)) || contains_generated_data_directory(relative) { continue; }
            let mut relative = relative.to_path_buf();
            let parts = relative_components(&relative);
            if has_modids && parts.first().is_some_and(|part| part.eq_ignore_ascii_case(source_modid)) {
                relative = remap_first_component(&relative, source_modid, target_modid);
            }
            let parts = relative_components(&relative);
            if !target_modid.is_empty() && parts.len() >= 3
                && parts[1].eq_ignore_ascii_case("forge") && parts[2].eq_ignore_ascii_case("biome_modifier") {
                let mut migrated = PathBuf::from(target_modid);
                migrated.push("neoforge");
                migrated.push("biome_modifier");
                for part in parts.iter().skip(3) { migrated.push(part); }
                relative = migrated;
            }
            let destination = output_resources.join("data").join(&relative);
            let is_json = source.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("json"));
            if is_json && has_modids {
                let relative_parts = relative_components(&relative);
                let is_recipe = relative_parts.len() >= 2 && relative_parts[1].eq_ignore_ascii_case("recipes");
                jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::DataJson { is_recipe } });
                continue;
            }
            jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::Plain });
        }
    }

    // ---- Execute ----
    // Jobs that target the same destination (case-insensitively, so case-folding
    // filesystems behave too) stay in plan order on one thread; everything else
    // runs concurrently.
    let mut groups = BTreeMap::<String, Vec<&ResourceJob>>::new();
    for job in &jobs {
        groups.entry(job.destination.to_string_lossy().to_ascii_lowercase()).or_default().push(job);
    }
    let groups: Vec<Vec<&ResourceJob>> = groups.into_values().collect();
    let mut outcomes: Vec<(usize, Result<usize>)> = groups.par_iter().flat_map_iter(|group| {
        group.iter().map(|job| (job.index, run_resource_job(job, source_modid, target_modid))).collect::<Vec<_>>()
    }).collect();

    // Report the first error in plan order, like the sequential version did.
    outcomes.sort_by_key(|(index, _)| *index);
    let mut copied = 0usize;
    for (_, outcome) in outcomes {
        copied += outcome?;
    }
    for source_root in [source_root] {
        copied += migrate_legacy_structure_resources(source_root, output_resources, source_modid, target_modid)?;
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn remaps_asset_namespaces_and_sound_sample_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let namespace = source.join("assets/chaospersists");
        fs::create_dir_all(namespace.join("sounds/entity")).unwrap();
        fs::create_dir_all(namespace.join("models/item")).unwrap();
        fs::write(namespace.join("sounds/entity/ROAR.OGG"), b"OggS").unwrap();
        fs::write(namespace.join("models/item/ore.json"), serde_json::to_vec(&json!({
            "parent":"chaospersists:item/generated",
            "texture":"#chaospersists:items/ore",
            "vanilla":"minecraft:item/generated"
        })).unwrap()).unwrap();
        fs::write(namespace.join("sounds.json"), serde_json::to_vec(&json!({
            "chaospersists.entity.roar":{"sounds":[{"name":"chaospersists:sounds/Entity/ROAR"}]}
        })).unwrap()).unwrap();

        let copied = copy_source_resources(&source, &output, Some("chaospersists"), Some("targetmod")).unwrap();
        assert!(copied >= 3);
        assert!(output.join("assets/targetmod/sounds/entity/roar.ogg").is_file());
        let model: Value = serde_json::from_slice(&fs::read(output.join("assets/targetmod/models/item/ore.json")).unwrap()).unwrap();
        assert_eq!(model["parent"], "targetmod:item/generated");
        assert_eq!(model["texture"], "#targetmod:items/ore");
        assert_eq!(model["vanilla"], "minecraft:item/generated");
        let sounds: Value = serde_json::from_slice(&fs::read(output.join("assets/targetmod/sounds.json")).unwrap()).unwrap();
        assert_eq!(sounds["chaospersists.entity.roar"]["sounds"][0]["name"], "targetmod:sounds/entity/roar");
    }

    #[test]
    fn migrates_legacy_recipe_result_item_to_modern_id_and_remaps_namespace() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let recipe_dir = source.join("data/oldmod/recipes");
        fs::create_dir_all(&recipe_dir).unwrap();
        fs::write(recipe_dir.join("ruby.json"), serde_json::to_vec(&json!({
            "type": "minecraft:crafting_shaped",
            "pattern": ["R"],
            "key": {"R": {"item": "oldmod:ruby_ore"}},
            "result": {"item": "oldmod:ruby", "count": 2}
        })).unwrap()).unwrap();

        copy_source_resources(&source, &output, Some("oldmod"), Some("newmod")).unwrap();
        let migrated: Value = serde_json::from_slice(
            &fs::read(output.join("data/newmod/recipes/ruby.json")).unwrap()
        ).unwrap();
        assert_eq!(migrated["key"]["R"]["item"], "newmod:ruby_ore");
        assert_eq!(migrated["result"]["id"], "newmod:ruby");
        assert_eq!(migrated["result"]["count"], 2);
        assert!(migrated["result"].get("item").is_none());
    }

    #[test]
    fn skips_generated_data_and_migrates_forge_biome_modifiers() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let generated = source.join("data/demo/dimension_type");
        let modifier = source.join("data/demo/forge/biome_modifier");
        let feature = source.join("data/demo/worldgen/placed_feature");
        fs::create_dir_all(&generated).unwrap();
        fs::create_dir_all(&modifier).unwrap();
        fs::create_dir_all(&feature).unwrap();
        fs::write(generated.join("dimension.json"), b"{\"ignored\":true}").unwrap();
        fs::write(modifier.join("add_ore.json"), serde_json::to_vec(&json!({
            "type":"forge:add_features","features":["demo:ore"]
        })).unwrap()).unwrap();
        fs::write(feature.join("ore.json"), serde_json::to_vec(&json!({"feature":"demo:ore"})).unwrap()).unwrap();

        let copied = copy_source_resources(&source, &output, Some("demo"), Some("newmod")).unwrap();
        assert_eq!(copied, 2);
        assert!(!output.join("data/newmod/dimension_type/dimension.json").exists());
        let migrated: Value = serde_json::from_slice(&fs::read(output.join("data/newmod/neoforge/biome_modifier/add_ore.json")).unwrap()).unwrap();
        assert_eq!(migrated["type"], "neoforge:add_features");
        assert_eq!(migrated["features"][0], "newmod:ore");
        let worldgen: Value = serde_json::from_slice(&fs::read(output.join("data/newmod/worldgen/placed_feature/ore.json")).unwrap()).unwrap();
        assert_eq!(worldgen["feature"], "newmod:ore");
    }

    #[test]
    fn preserves_existing_plain_files_and_copies_animated_texture_metadata() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let src_assets = source.join("assets/demo/textures/item");
        let dst_assets = output.join("assets/demo/textures/item");
        fs::create_dir_all(&src_assets).unwrap();
        fs::create_dir_all(&dst_assets).unwrap();
        fs::write(src_assets.join("icon.png"), b"new-png").unwrap();
        fs::write(src_assets.join("icon.png.mcmeta"), b"{\"animation\":{}}").unwrap();
        fs::write(dst_assets.join("icon.png"), b"existing-png").unwrap();

        copy_source_resources(&source, &output, Some("demo"), Some("demo")).unwrap();
        assert_eq!(fs::read(dst_assets.join("icon.png")).unwrap(), b"existing-png");
        assert_eq!(fs::read(dst_assets.join("icon.png.mcmeta")).unwrap(), b"{\"animation\":{}}");
    }

    #[test]
    fn rewrites_resource_location_values_but_not_object_keys() {
        let value = json!({"#demo:old_tag":"demo:item/a","unchanged":"minecraft:stone"});
        let result = rewrite_namespace(value, "demo", "other");
        assert_eq!(result["#demo:old_tag"], "other:item/a");
        assert_eq!(rewrite_namespace_string("#demo:old_tag", "demo", "other"), "#other:old_tag");
        assert_eq!(result["unchanged"], "minecraft:stone");
    }

    #[test]
    fn migrates_legacy_lis_mob_loot_tables_into_modern_datapack_resources() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let loot = source.join("assets/lostinfinity/loot_tables/deviantbear.json");
        fs::create_dir_all(loot.parent().unwrap()).unwrap();
        fs::write(&loot, serde_json::to_vec(&json!({
            "pools": [{
                "name": "lostinfinity:deviantbear",
                "rolls": 1,
                "entries": [{
                    "type": "item",
                    "name": "lostinfinity:deviantbearhide",
                    "weight": 1,
                    "functions": [
                        {"function": "set_count", "count": {"min": 1, "max": 2}},
                        {"function": "looting_enchant", "count": {"min": 0, "max": 1}}
                    ]
                }]
            }]
        })).unwrap()).unwrap();
        let supermutant = loot.with_file_name("supermutantbear.json");
        fs::write(&supermutant, serde_json::to_vec(&json!({
            "pools": [{
                "name": "lostinfinity:deviantbear",
                "rolls": 1,
                "entries": [{
                    "type": "item",
                    "name": "lostinfinity:supermutated_hide",
                    "weight": 1,
                    "functions": [
                        {"function": "set_count", "count": {"min": 1, "max": 1}},
                        {"function": "looting_enchant", "count": {"min": 0, "max": 1}}
                    ]
                }]
            }]
        })).unwrap()).unwrap();

        copy_source_resources(&source, &output, Some("lostinfinity"), Some("ported")).unwrap();
        let supermutant_path = output.join("data/ported/loot_table/supermutantbear.json");
        assert!(supermutant_path.is_file(), "supermutant loot table was not moved with the normal deviant table");
        let supermutant_table: Value = serde_json::from_slice(&fs::read(supermutant_path).unwrap()).unwrap();
        assert_eq!(supermutant_table["type"], "minecraft:entity");
        assert_eq!(supermutant_table["pools"][0]["entries"][0]["name"], "ported:supermutated_hide");
        let migrated_path = output.join("data/ported/loot_table/deviantbear.json");
        assert!(migrated_path.is_file(), "legacy loot table was not moved to the 1.21 datapack path");
        assert!(!output.join("assets/ported/loot_tables/deviantbear.json").exists());
        let table: Value = serde_json::from_slice(&fs::read(migrated_path).unwrap()).unwrap();
        assert_eq!(table["type"], "minecraft:entity");
        assert_eq!(table["pools"][0]["name"], "ported:deviantbear");
        let entry = &table["pools"][0]["entries"][0];
        assert_eq!(entry["type"], "minecraft:item");
        assert_eq!(entry["name"], "ported:deviantbearhide");
        assert_eq!(entry["functions"][0]["function"], "minecraft:set_count");
        assert_eq!(entry["functions"][0]["count"]["type"], "minecraft:uniform");
        assert_eq!(entry["functions"][0]["count"]["min"], 1);
        assert_eq!(entry["functions"][0]["count"]["max"], 2);
        assert_eq!(entry["functions"][1]["function"], "minecraft:enchanted_count_increase");
        assert_eq!(entry["functions"][1]["enchantment"], "minecraft:looting");
        assert_eq!(entry["functions"][1]["count"]["type"], "minecraft:uniform");
    }

    #[test]
    fn migrates_legacy_lang_names_to_target_namespace_json() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let language = source.join("assets/oldmod/lang/en_US.lang");
        fs::create_dir_all(language.parent().unwrap()).unwrap();
        fs::write(&language,
            "item.ruby_sword.name=Ruby Sword\nitem.ruby_sword.desc=§6Legendary weapon\n"
        ).unwrap();

        copy_source_resources(&source, &output, Some("oldmod"), Some("newmod")).unwrap();
        let migrated_path = output.join("assets/newmod/lang/en_us.json");
        assert!(migrated_path.is_file());
        let migrated: Value = serde_json::from_slice(&fs::read(migrated_path).unwrap()).unwrap();
        assert_eq!(migrated["item.newmod.ruby_sword"], "Ruby Sword");
        assert_eq!(migrated["item.newmod.ruby_sword.desc"], "§6Legendary weapon");
    }

    #[test]
    fn rewrites_legacy_json_language_keys_and_keeps_vanilla_keys() {
        let input = json!({
            "item.oldmod.ruby_sword.name": "Ruby Sword",
            "tile.ruby_ore.name": "Ruby Ore",
            "item.ruby_staff.description": "A staff",
            "item.minecraft.diamond.name": "Diamond"
        });
        let output = rewrite_language_payload(input, "oldmod", "newmod");
        assert_eq!(output["item.newmod.ruby_sword"], "Ruby Sword");
        assert_eq!(output["block.newmod.ruby_ore"], "Ruby Ore");
        assert_eq!(output["item.newmod.ruby_staff.description"], "A staff");
        assert_eq!(output["item.minecraft.diamond.name"], "Diamond");
    }

    #[test]
    fn normalizes_namespaced_model_textures_against_copied_files() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let texture = resources.join("assets/newmod/textures/items/RubySword.PNG");
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&texture, b"texture").unwrap();

        let model = resources.join("assets/newmod/models/item/ruby_sword.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({
            "parent":"minecraft:item/handheld",
            "textures":{"layer0":"oldmod:Textures/Items/RUBYSWORD.PNG","particle":"minecraft:item/diamond"}
        })).unwrap()).unwrap();

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 1);
        let rewritten: Value = serde_json::from_slice(&fs::read(model).unwrap()).unwrap();
        assert_eq!(rewritten["textures"]["layer0"], "newmod:item/rubysword");
        assert!(resources.join("assets/newmod/textures/item/rubysword.png").is_file(),
            "legacy items/ texture must be copied into the item atlas folder");
        assert_eq!(rewritten["textures"]["particle"], "minecraft:item/diamond");
        assert!(resources.join("assets/newmod/textures/items/rubysword.png").is_file());
    }

    #[test]
    fn fixes_directional_legacy_block_models_that_inherit_cube_all() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let legacy_textures = resources.join("assets/newmod/textures/blocks");
        fs::create_dir_all(&legacy_textures).unwrap();
        for name in [
            "nicronium_infuser",
            "nicronium_infuser_bottom",
            "nicronium_infuser_top",
            "nicronium_infuser_on",
            "nicronium_infuser_on_top",
        ] {
            fs::write(legacy_textures.join(format!("{name}.png")), b"legacy block texture").unwrap();
        }

        let models = resources.join("assets/newmod/models/block");
        fs::create_dir_all(&models).unwrap();
        for (model_name, side_texture, top_texture) in [
            ("nicronium_infuser", "nicronium_infuser", "nicronium_infuser_top"),
            ("nicronium_infuser_on", "nicronium_infuser_on", "nicronium_infuser_on_top"),
        ] {
            fs::write(
                models.join(format!("{model_name}.json")),
                serde_json::to_vec(&json!({
                    "parent": "block/cube_all",
                    "textures": {
                        "particle": format!("oldmod:blocks/{top_texture}"),
                        "down": "oldmod:blocks/nicronium_infuser_bottom",
                        "up": format!("oldmod:blocks/{top_texture}"),
                        "north": format!("oldmod:blocks/{side_texture}"),
                        "east": format!("oldmod:blocks/{side_texture}"),
                        "south": format!("oldmod:blocks/{side_texture}"),
                        "west": format!("oldmod:blocks/{side_texture}")
                    }
                })).unwrap(),
            ).unwrap();
        }

        // A real cube_all model using its expected shared texture must remain unchanged.
        let all_model = models.join("all_faces.json");
        fs::write(&all_model, serde_json::to_vec(&json!({
            "parent": "minecraft:block/cube_all",
            "textures": {"all": "oldmod:blocks/nicronium_infuser", "particle": "oldmod:blocks/nicronium_infuser"}
        })).unwrap()).unwrap();

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 3);
        for model_name in ["nicronium_infuser", "nicronium_infuser_on"] {
            let model: Value = serde_json::from_slice(&fs::read(
                models.join(format!("{model_name}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["parent"], "block/cube");
            assert_eq!(model["textures"]["down"], "newmod:block/nicronium_infuser_bottom");
            assert_eq!(model["textures"]["up"], if model_name.ends_with("_on") {
                "newmod:block/nicronium_infuser_on_top"
            } else {
                "newmod:block/nicronium_infuser_top"
            });
        }
        let all: Value = serde_json::from_slice(&fs::read(all_model).unwrap()).unwrap();
        assert_eq!(all["parent"], "minecraft:block/cube_all");
        assert_eq!(all["textures"]["all"], "newmod:block/nicronium_infuser");
        for name in [
            "nicronium_infuser",
            "nicronium_infuser_bottom",
            "nicronium_infuser_top",
            "nicronium_infuser_on",
            "nicronium_infuser_on_top",
        ] {
            assert!(resources.join(format!("assets/newmod/textures/block/{name}.png")).is_file());
        }
    }

    #[test]
    fn converts_legacy_namespaced_item_predicates_to_custom_model_data() {
        let mut model = json!({
            "overrides": [
                {
                    "predicate": {"lostinfinity:mode": 1.0},
                    "model": "lostinfinity:item/bladesofduality_flipped"
                },
                {
                    "predicate": {"lostinfinity:characters": 0.33},
                    "model": "lostinfinity:item/sword_of_selection_io"
                },
                {
                    "predicate": {"lostinfinity:characters": 0.66},
                    "model": "lostinfinity:item/sword_of_selection_pz"
                },
                {
                    "predicate": {"lostinfinity:characters": 0.83},
                    "model": "lostinfinity:item/sword_of_selection_09"
                },
                {
                    "predicate": {"lostinfinity:characters": 0.99},
                    "model": "lostinfinity:item/sword_of_selection_alpha"
                },
                {
                    "predicate": {"lostinfinity:characters": 1.16},
                    "model": "lostinfinity:item/sword_of_selection_final"
                },
                {
                    "predicate": {"lostinfinity:empty": 1.0},
                    "model": "lostinfinity:item/infinity_trident_empty"
                },
                {
                    "predicate": {"minecraft:pulling": 1.0},
                    "model": "minecraft:item/bow_pulling_0"
                },
                {
                    "predicate": {"lostinfinity:mode": 1.0, "minecraft:pulling": 1.0},
                    "model": "lostinfinity:item/ambiguous"
                }
            ]
        });
        assert!(normalize_legacy_item_model_predicates(&mut model, "lostinfinity", "converted"));
        let overrides = model["overrides"].as_array().unwrap();
        assert_eq!(overrides[0]["predicate"]["custom_model_data"], 1);
        assert!(overrides[0]["predicate"].get("lostinfinity:mode").is_none());
        assert_eq!(overrides[1]["predicate"]["custom_model_data"], 1);
        assert_eq!(overrides[2]["predicate"]["custom_model_data"], 2);
        assert_eq!(overrides[3]["predicate"]["custom_model_data"], 3);
        assert_eq!(overrides[4]["predicate"]["custom_model_data"], 4);
        assert_eq!(overrides[5]["predicate"]["custom_model_data"], 5);
        assert_eq!(overrides[6]["predicate"]["custom_model_data"], 1);
        assert_eq!(overrides[7]["predicate"]["minecraft:pulling"], 1.0);
        assert!(overrides[7]["predicate"].get("custom_model_data").is_none());
        assert_eq!(overrides[8]["predicate"]["lostinfinity:mode"], 1.0);
        assert_eq!(overrides[8]["predicate"]["minecraft:pulling"], 1.0);

        assert!(!normalize_legacy_item_model_predicates(&mut model, "lostinfinity", "converted"),
            "normalizing the converted model a second time must be a no-op");
    }

    #[test]
    fn relocates_legacy_block_item_and_adhoc_textures_into_atlas_folders() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures");
        for (path, body) in [
            ("blocks/acid_lantern.png", "block"),
            ("blocks/acid_lantern.png.mcmeta", "{\"animation\":{}}"),
            ("items/abyssal_curse.png", "item"),
            ("3d/sword_of_insanity.png", "sword"),
            ("entity/deviant/skin.png", "entity"),
        ] {
            let file = textures.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, body).unwrap();
        }
        let write_model = |relative: &str, value: Value| {
            let model = resources.join("assets/newmod/models").join(relative);
            fs::create_dir_all(model.parent().unwrap()).unwrap();
            fs::write(&model, serde_json::to_vec(&value).unwrap()).unwrap();
            model
        };
        let block = write_model("block/acid_lantern.json", json!({
            "parent":"block/cube_all","textures":{"all":"newmod:blocks/acid_lantern"}}));
        let item = write_model("item/abyssal_curse.json", json!({
            "parent":"item/generated","textures":{"layer0":"newmod:items/abyssal_curse"}}));
        let adhoc = write_model("item/sword_of_insanity.json", json!({
            "parent":"item/handheld","textures":{"layer0":"newmod:3d/sword_of_insanity"}}));
        let already_modern = write_model("block/fine.json", json!({
            "parent":"block/cube_all","textures":{"all":"newmod:block/fine","particle":"minecraft:block/stone"}}));
        fs::create_dir_all(textures.join("block")).unwrap();
        fs::write(textures.join("block/fine.png"), b"fine").unwrap();

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 3);
        let read = |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };
        assert_eq!(read(&block)["textures"]["all"], "newmod:block/acid_lantern");
        assert_eq!(read(&item)["textures"]["layer0"], "newmod:item/abyssal_curse");
        assert_eq!(read(&adhoc)["textures"]["layer0"], "newmod:item/3d/sword_of_insanity");
        assert_eq!(read(&already_modern)["textures"]["all"], "newmod:block/fine");
        assert_eq!(read(&already_modern)["textures"]["particle"], "minecraft:block/stone");

        // Files exist where the atlas looks, animation sidecars travel with them,
        // and the legacy copies stay for code that loads them by direct path.
        assert!(textures.join("block/acid_lantern.png").is_file());
        assert!(textures.join("block/acid_lantern.png.mcmeta").is_file());
        assert!(textures.join("item/abyssal_curse.png").is_file());
        assert!(textures.join("item/3d/sword_of_insanity.png").is_file());
        assert!(textures.join("blocks/acid_lantern.png").is_file());
        assert!(textures.join("entity/deviant/skin.png").is_file());

        // Idempotent: a second pass (the porter runs one after native model generation) is a no-op.
        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 0);
    }

    #[test]
    fn copies_legacy_plural_particle_textures_to_modern_particle_folder() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("output");
        let textures = source.join("assets/lostinfinity/textures/particles");
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("blood_drop.png"), b"blood texture").unwrap();
        fs::write(textures.join("blood_drop.png.mcmeta"), br#"{"animation":{}}"#).unwrap();

        copy_source_resources(&source, &output, Some("lostinfinity"), Some("ported")).unwrap();

        let legacy = output.join("assets/ported/textures/particles/blood_drop.png");
        let modern = output.join("assets/ported/textures/particle/blood_drop.png");
        let modern_meta = output.join("assets/ported/textures/particle/blood_drop.png.mcmeta");
        assert_eq!(fs::read(&legacy).unwrap(), b"blood texture");
        assert_eq!(fs::read(&modern).unwrap(), b"blood texture");
        assert_eq!(fs::read(&modern_meta).unwrap(), br#"{"animation":{}}"#);
    }

    #[test]
    fn unprefixed_vanilla_texture_references_resolve_to_minecraft_namespace() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures/blocks");
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("own_ore.png"), b"ore").unwrap();
        let model = resources.join("assets/newmod/models/block/mixed.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({
            "parent":"block/cube",
            "textures":{"down":"blocks/dirt","up":"blocks/own_ore","north":"newmod:blocks/own_ore"}
        })).unwrap()).unwrap();
        normalize_model_texture_references(resources, "oldmod", "newmod").unwrap();
        let rewritten: Value = serde_json::from_slice(&fs::read(model).unwrap()).unwrap();
        assert_eq!(rewritten["textures"]["down"], "minecraft:block/dirt");
        assert_eq!(rewritten["textures"]["up"], "newmod:block/own_ore");
        assert_eq!(rewritten["textures"]["north"], "newmod:block/own_ore");
    }


    #[test]
    fn resolves_bare_legacy_block_texture_stems_from_plural_texture_folder() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures/Blocks");
        fs::create_dir_all(&textures).unwrap();
        for name in ["EmberLeaf", "EmberVine"] {
            fs::write(textures.join(format!("{name}.PNG")), b"plant texture").unwrap();
        }

        let block_models = resources.join("assets/newmod/models/block");
        fs::create_dir_all(&block_models).unwrap();
        for name in ["emberleaf", "embervine"] {
            fs::write(
                block_models.join(format!("{name}.json")),
                serde_json::to_vec(&json!({
                    "parent": "minecraft:block/cross",
                    "textures": { "cross": name }
                })).unwrap(),
            ).unwrap();
        }

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 2);
        for name in ["emberleaf", "embervine"] {
            let model: Value = serde_json::from_slice(&fs::read(
                block_models.join(format!("{name}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["cross"], format!("newmod:block/{name}"));
            assert!(resources.join(format!("assets/newmod/textures/block/{name}.png")).is_file());
        }
        assert!(resources.join("assets/newmod/textures/Blocks/EmberLeaf.PNG").is_file());
        assert!(resources.join("assets/newmod/textures/Blocks/EmberVine.PNG").is_file());
    }

    #[test]
    fn migrates_legacy_nbt_and_csv_structure_resources_into_datapack_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let structures = source.join("src/main/resources/assets/oldmod/structures");
        fs::create_dir_all(structures.join("rooms")).unwrap();
        fs::create_dir_all(structures.join("predefined")).unwrap();
        let original_nbt = b"legacy-structure-template-bytes";
        fs::write(structures.join("rooms/entry.nbt"), original_nbt).unwrap();
        fs::write(structures.join("predefined/layout.csv"), "0entry:0:0\n").unwrap();

        let copied = copy_source_resources(&source, &output, Some("oldmod"), Some("ported")).unwrap();
        assert!(copied >= 4, "expected both original and migrated structure resources to be counted");
        let migrated_bytes = fs::read(output.join("data/ported/structures/rooms/entry.nbt")).unwrap();
        assert_eq!(migrated_bytes, original_nbt, "structure NBT must be copied byte-for-byte");
        assert_eq!(fs::read_to_string(output.join("data/ported/legacy_grid/predefined/layout.csv")).unwrap(),
            "0entry:0:0\n");
        // Original assets are still preserved for any code that expects them.
        assert!(output.join("assets/ported/structures/rooms/entry.nbt").is_file());
    }

}
