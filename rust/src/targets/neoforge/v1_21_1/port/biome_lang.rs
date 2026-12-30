//! Display names for every generated biome so recipe viewers and the world UI don't show
//! raw `biome.<mod>.<id>` keys.

use std::fs;
use std::path::Path;

use anyhow::Result;
use serde_json::{json, Map, Value};

const WORDS: &[&str] = &[
    "infinite", "murk", "shadow", "sea", "molten", "celestial", "void", "cartographer", "realm",
    "grandmaster", "outpost", "non", "existence", "crystal", "chaos", "plains", "forest", "desert",
    "mountain", "mountains", "hills", "island", "islands", "swamp", "jungle", "ocean", "river",
    "cave", "caves", "nether", "end", "village", "mania", "utopian", "extreme", "lost", "dark",
    "light", "fire", "ice", "snow", "frozen", "ash", "blight", "toxic", "acid", "sky", "star",
    "moon", "sun", "storm", "ruin", "ruins", "wasteland", "wastes", "garden", "meadow", "tundra",
];

fn split_concatenated(word: &str) -> Vec<String> {
    // Longest-first dictionary segmentation; leaves the word whole when it can't be covered.
    let mut dictionary = WORDS.to_vec();
    dictionary.sort_by_key(|w| std::cmp::Reverse(w.len()));
    fn go(rest: &str, dictionary: &[&str]) -> Option<Vec<String>> {
        if rest.is_empty() { return Some(Vec::new()); }
        for word in dictionary {
            if let Some(tail) = rest.strip_prefix(word) {
                if let Some(mut parts) = go(tail, dictionary) {
                    parts.insert(0, (*word).to_owned());
                    return Some(parts);
                }
            }
        }
        None
    }
    go(word, &dictionary).unwrap_or_else(|| vec![word.to_owned()])
}

pub(super) fn display_name(path: &str) -> String {
    let path = path.strip_prefix("dim_").unwrap_or(path);
    let mut words = Vec::new();
    for piece in path.split(['_', '-']).filter(|p| !p.is_empty()) {
        if piece.len() > 8 && piece.chars().all(|c| c.is_ascii_lowercase()) {
            words.extend(split_concatenated(piece));
        } else {
            words.push(piece.to_owned());
        }
    }
    words.iter().map(|word| {
        let mut chars = word.chars();
        chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}

/// Adds `biome.<namespace>.<path>` entries for each `data/<ns>/worldgen/biome/*.json`.
pub(super) fn write(resources_root: &Path) -> Result<usize> {
    let data = resources_root.join("data");
    let Ok(namespaces) = fs::read_dir(&data) else { return Ok(0) };
    let mut added = 0;
    for namespace in namespaces.flatten() {
        let ns = namespace.file_name().to_string_lossy().into_owned();
        let Ok(biomes) = fs::read_dir(namespace.path().join("worldgen/biome")) else { continue };
        let lang_path = resources_root.join("assets").join(&ns).join("lang/en_us.json");
        let mut lang: Map<String, Value> = fs::read(&lang_path).ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|value| value.as_object().cloned()).unwrap_or_default();
        let before = lang.len();
        for biome in biomes.flatten() {
            let path = biome.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") { continue; }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
            lang.entry(format!("biome.{ns}.{stem}")).or_insert_with(|| json!(display_name(stem)));
        }
        if lang.len() != before {
            added += lang.len() - before;
            if let Some(parent) = lang_path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&lang_path, serde_json::to_vec_pretty(&Value::Object(lang))?)?;
        }
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::display_name;

    #[test]
    fn names_biomes_from_ids() {
        assert_eq!(display_name("utopian_plains"), "Utopian Plains");
        assert_eq!(display_name("dim_village_mania"), "Village Mania");
        assert_eq!(display_name("infinitemurk"), "Infinite Murk");
        assert_eq!(display_name("moltensea"), "Molten Sea");
        assert_eq!(display_name("zzzzzzzzzz"), "Zzzzzzzzzz");
    }
}
