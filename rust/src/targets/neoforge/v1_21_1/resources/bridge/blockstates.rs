//! Legacy blockstate migrations for NeoForge 1.21.1.

use anyhow::Result;
use serde_json::Value;
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

fn normalize_model_reference(value: &mut Value, resources_root: &Path, target_mod_id: &str) -> bool {
    let mut changed = false;
    match value {
        Value::Object(object) => {
            if let Some(Value::String(model_id)) = object.get_mut("model") {
                let (namespace, model_path) = model_id
                    .split_once(':')
                    .unwrap_or(("minecraft", model_id.as_str()));
                if namespace.eq_ignore_ascii_case(target_mod_id)
                    && !model_path.contains('/')
                    && !model_path.trim().is_empty()
                    && !Path::new(model_path).components().any(|part| {
                        matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_))
                    })
                {
                    let file = resources_root.join("assets").join(namespace)
                        .join("models/block").join(format!("{model_path}.json"));
                    if file.is_file() {
                        *model_id = format!("{namespace}:block/{model_path}");
                        changed = true;
                    }
                }
            }
            for child in object.values_mut() {
                changed |= normalize_model_reference(child, resources_root, target_mod_id);
            }
        }
        Value::Array(values) => {
            for child in values {
                changed |= normalize_model_reference(child, resources_root, target_mod_id);
            }
        }
        _ => {}
    }
    changed
}

/// Modern blockstates use the empty key for blocks with no state properties.
/// Legacy 1.12 resources often use "normal" and omit the "block/" prefix from
/// model identifiers even when the corresponding file lives in models/block.
pub fn normalize_blockstate_model_resources(
    resources_root: &Path,
    target_mod_id: &str,
) -> Result<usize> {
    let blockstate_root = resources_root.join("assets").join(target_mod_id).join("blockstates");
    if !blockstate_root.is_dir() {
        return Ok(0);
    }

    let mut files = Vec::<PathBuf>::new();
    for entry in WalkDir::new(&blockstate_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
        {
            files.push(entry.into_path());
        }
    }
    files.sort();

    let mut rewritten = 0usize;
    for path in files {
        let Ok(bytes) = fs::read(&path) else { continue; };
        let Ok(mut state) = serde_json::from_slice::<Value>(&bytes) else { continue; };
        let mut changed = false;

        if let Some(variants) = state.get_mut("variants").and_then(Value::as_object_mut) {
            if let Some(normal) = variants.remove("normal") {
                // Prefer an already-present modern default when a malformed or
                // merged legacy file contains both keys.
                if !variants.contains_key("") {
                    variants.insert(String::new(), normal);
                }
                changed = true;
            }
        }

        changed |= normalize_model_reference(&mut state, resources_root, target_mod_id);
        if changed {
            fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&state)?))?;
            rewritten += 1;
        }
    }
    Ok(rewritten)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn normalizes_legacy_normal_key_and_unqualified_block_model_paths() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let namespace = resources.join("assets/example");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::create_dir_all(namespace.join("models/block")).unwrap();
        fs::write(namespace.join("models/block/crystallized_soil.json"), "{}").unwrap();
        fs::write(namespace.join("models/block/emberleaf_stage1.json"), "{}").unwrap();
        fs::write(
            namespace.join("blockstates/crystallized_soil.json"),
            r#"{"variants":{"normal":{"model":"example:crystallized_soil"}}}"#,
        ).unwrap();
        fs::write(
            namespace.join("blockstates/emberleaf.json"),
            r#"{"variants":{"age=0":{"model":"example:emberleaf_stage1"},"age=7":{"model":"example:block/emberleaf_stage1"}}}"#,
        ).unwrap();

        assert_eq!(normalize_blockstate_model_resources(resources, "example").unwrap(), 2);

        let soil: Value = serde_json::from_slice(
            &fs::read(namespace.join("blockstates/crystallized_soil.json")).unwrap()
        ).unwrap();
        assert!(soil["variants"].get("normal").is_none());
        assert_eq!(soil["variants"][""]["model"], "example:block/crystallized_soil");

        let crop: Value = serde_json::from_slice(
            &fs::read(namespace.join("blockstates/emberleaf.json")).unwrap()
        ).unwrap();
        assert_eq!(crop["variants"]["age=0"]["model"], "example:block/emberleaf_stage1");
        assert_eq!(crop["variants"]["age=7"]["model"], "example:block/emberleaf_stage1");
        assert_eq!(normalize_blockstate_model_resources(resources, "example").unwrap(), 0);
    }

    #[test]
    fn modern_default_variant_wins_when_legacy_normal_key_also_exists() {
        let temp = tempdir().unwrap();
        let namespace = temp.path().join("assets/example");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::write(
            namespace.join("blockstates/test.json"),
            r#"{"variants":{"":{"model":"minecraft:block/stone"},"normal":{"model":"minecraft:block/dirt"}}}"#,
        ).unwrap();

        assert_eq!(normalize_blockstate_model_resources(temp.path(), "example").unwrap(), 1);
        let state: Value = serde_json::from_slice(
            &fs::read(namespace.join("blockstates/test.json")).unwrap()
        ).unwrap();
        assert_eq!(state["variants"][""]["model"], "minecraft:block/stone");
        assert!(state["variants"].get("normal").is_none());
    }

    #[test]
    fn only_adds_block_prefix_when_the_corresponding_block_model_exists() {
        let temp = tempdir().unwrap();
        let namespace = temp.path().join("assets/example");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::write(
            namespace.join("blockstates/orphan.json"),
            r#"{"variants":{"normal":{"model":"example:missing_model"}}}"#,
        ).unwrap();

        assert_eq!(normalize_blockstate_model_resources(temp.path(), "example").unwrap(), 1);
        let state: Value = serde_json::from_slice(
            &fs::read(namespace.join("blockstates/orphan.json")).unwrap()
        ).unwrap();
        assert_eq!(state["variants"][""]["model"], "example:missing_model");
    }
}
