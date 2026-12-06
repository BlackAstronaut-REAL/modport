//! 1.21 data-pack layout normalisation, applied to every ported mod.
//!
//! 1.21 renamed the data folders to singular (`recipes` -> `recipe`, `loot_tables` -> `loot_table`,
//! `advancements` -> `advancement`, `structures` -> `structure`, `tags/blocks` -> `tags/block`, ...) and changed
//! recipe results to the item-stack form (`{"id": ..}` instead of `"item"` / a bare string). Writers elsewhere in the
//! porter may still emit the old shapes, so this runs last and fixes whatever is on disk.

use std::{fs, path::Path};

use serde_json::Value;
use walkdir::WalkDir;

const RENAMES: [(&str, &str); 4] = [
    ("recipes", "recipe"), ("loot_tables", "loot_table"), ("advancements", "advancement"), ("structures", "structure"),
];
const TAG_RENAMES: [(&str, &str); 5] = [
    ("blocks", "block"), ("items", "item"), ("fluids", "fluid"), ("entity_types", "entity_type"), ("functions", "function"),
];

fn merge_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    for entry in WalkDir::new(from).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file()) {
        let relative = entry.path().strip_prefix(from).unwrap();
        let target = to.join(relative);
        if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
        if target.exists() { continue; } // the singular copy is already correct and wins
        fs::rename(entry.path(), &target).or_else(|_| fs::copy(entry.path(), &target).map(|_| ()))?;
    }
    fs::remove_dir_all(from)
}

fn fix_stack(value: &mut Value) {
    match value {
        Value::String(id) => { *value = serde_json::json!({ "id": id.clone() }); }
        Value::Object(map) => {
            if !map.contains_key("id") {
                if let Some(item) = map.remove("item") { map.insert("id".to_owned(), item); }
            }
        }
        _ => {}
    }
}

fn fix_recipe(path: &Path) {
    let Ok(bytes) = fs::read(path) else { return };
    let Ok(mut json) = serde_json::from_slice::<Value>(&bytes) else { return };
    let Some(object) = json.as_object_mut() else { return };
    let Some(result) = object.get_mut("result") else { return };
    let before = result.clone();
    fix_stack(result);
    if *result != before {
        let _ = fs::write(path, serde_json::to_vec_pretty(&json).unwrap_or(bytes));
    }
}

/// Rename the legacy data folders under `src/main/resources/data/*` and fix recipe results. Returns renamed folders.
pub fn normalize(output_root: &Path) -> Vec<String> {
    let mut changed = Vec::new();
    let data = output_root.join("src/main/resources/data");
    let Ok(namespaces) = fs::read_dir(&data) else { return changed };
    for namespace in namespaces.filter_map(Result::ok).filter(|e| e.path().is_dir()) {
        let root = namespace.path();
        for (old, new) in RENAMES {
            let from = root.join(old);
            if from.is_dir() && merge_dir(&from, &root.join(new)).is_ok() {
                changed.push(format!("{}/{old} -> {new}", namespace.file_name().to_string_lossy()));
            }
        }
        for (old, new) in TAG_RENAMES {
            let from = root.join("tags").join(old);
            if from.is_dir() && merge_dir(&from, &root.join("tags").join(new)).is_ok() {
                changed.push(format!("{}/tags/{old} -> {new}", namespace.file_name().to_string_lossy()));
            }
        }
        let recipes = root.join("recipe");
        if recipes.is_dir() {
            for entry in WalkDir::new(&recipes).into_iter().filter_map(Result::ok)
                .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x == "json"))
            {
                fix_recipe(entry.path());
            }
        }
    }
    changed
}
