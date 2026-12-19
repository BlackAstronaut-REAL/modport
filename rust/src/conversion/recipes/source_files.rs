//! Locate recipe JSON resources under standard assets/data trees.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn recipe_source_files(source_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();
    for root in source_roots {
        if !root.exists() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() || !entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json")) {
                continue;
            }
            let path = entry.path();
            let lower = path.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
            let recipe_directory = lower.contains("/recipes/") || lower.contains("/recipe/");
            if !recipe_directory || !(lower.contains("/assets/") || lower.contains("/data/")) {
                continue;
            }
            let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()).to_string_lossy().to_lowercase();
            if seen.insert(key) { candidates.push(path.to_path_buf()); }
        }
    }
    candidates.sort_by_key(|path| (path.components().count(), path.to_string_lossy().to_ascii_lowercase()));
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_legacy_plural_and_modern_singular_recipe_directories() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let legacy = root.join("assets/legacy/recipes/old.json");
        let modern = root.join("data/modern/recipe/new.json");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::create_dir_all(modern.parent().unwrap()).unwrap();
        std::fs::write(&legacy, "{}").unwrap();
        std::fs::write(&modern, "{}").unwrap();

        let files = recipe_source_files(&[root]);
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|path| path.ends_with("old.json")));
        assert!(files.iter().any(|path| path.ends_with("new.json")));
    }

    #[test]
    fn discovers_recipe_resources_across_assets_and_data_roots() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let data = root.join("data/demo/recipes/tools/sword.json");
        let assets = root.join("assets/demo/recipes/legacy.json");
        fs::create_dir_all(data.parent().unwrap()).unwrap();
        fs::create_dir_all(assets.parent().unwrap()).unwrap();
        fs::write(&data, b"{}").unwrap();
        fs::write(&assets, b"{}").unwrap();
        let paths = recipe_source_files(&[root.to_path_buf()]);
        assert_eq!(paths.len(), 2);
        assert!(paths.iter().any(|path| path.ends_with("tools/sword.json")));
        assert!(paths.iter().any(|path| path.ends_with("legacy.json")));
    }
}
