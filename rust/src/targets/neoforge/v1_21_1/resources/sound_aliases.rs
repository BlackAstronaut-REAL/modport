//! Sound events that the original mod registered under a name its `sounds.json` never defined.
//!
//! Legacy mods often returned `modid:little_splt` or `modid:rat_hit` from `getLivingSound` while the actual files were
//! `little_splat.ogg` / `rathit.ogg`, so the call was silently mute. When the intended target is unambiguous (same name
//! without underscores, one edit away, or numbered variants such as `frog1`/`frog2`), define the missing event.

use std::{fs, path::Path};

use regex::Regex;
use serde_json::{json, Map, Value};
use walkdir::WalkDir;

fn edit_distance_at_most_one(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > 1 { return false; }
    let (mut i, mut j, mut edits) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] { i += 1; j += 1; continue; }
        edits += 1;
        if edits > 1 { return false; }
        match a.len().cmp(&b.len()) {
            std::cmp::Ordering::Greater => i += 1,
            std::cmp::Ordering::Less => j += 1,
            std::cmp::Ordering::Equal => { i += 1; j += 1; }
        }
    }
    edits + (a.len() - i) + (b.len() - j) <= 1
}

/// Returns the list of events that were aliased as `(event, target)` pairs.
pub fn alias_missing_events(output_root: &Path, mod_id: &str) -> Vec<(String, String)> {
    let assets = output_root.join("src/main/resources/assets").join(mod_id);
    let json_path = assets.join("sounds.json");
    let Ok(text) = fs::read_to_string(&json_path) else { return Vec::new() };
    let Ok(Value::Object(mut sounds)) = serde_json::from_str::<Value>(&text) else { return Vec::new() };

    let register = crate::parsing::regex_cache::cached_regex(r#"SOUND_EVENTS\.register\("([a-z0-9_.]+)""#).unwrap();
    let mut registered = std::collections::BTreeSet::new();
    for entry in WalkDir::new(output_root.join("src/main/java")).into_iter().filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "java"))
    {
        if let Ok(source) = fs::read_to_string(entry.path()) {
            registered.extend(register.captures_iter(&source).map(|c| c[1].to_owned()));
        }
    }
    let stems: Vec<String> = WalkDir::new(assets.join("sounds")).into_iter().filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "ogg"))
        .filter_map(|e| e.path().strip_prefix(assets.join("sounds")).ok()
            .map(|p| p.with_extension("").to_string_lossy().replace('\\', "/")))
        .collect();

    let mut aliased = Vec::new();
    let missing: Vec<String> = registered.iter().filter(|n| !sounds.contains_key(*n)).cloned().collect();
    for name in &missing {
        let compact = name.replace('_', "");
        let numbered: Vec<&String> = stems.iter().filter(|s| {
            s.strip_prefix(name.as_str()).is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
        }).collect();
        let existing_key = sounds.keys().find(|k| k.replace('_', "") == compact && *k != name)
            .or_else(|| sounds.keys().find(|k| *k != name && edit_distance_at_most_one(k, name)))
            .cloned();
        let entry = if !numbered.is_empty() {
            let list: Vec<Value> = numbered.iter().map(|s| json!(format!("{mod_id}:{s}"))).collect();
            Some((json!({"category": "master", "sounds": list}), numbered[0].clone()))
        } else if let Some(key) = existing_key {
            let target = sounds.get(&key).cloned().unwrap_or(Value::Null);
            Some((target, key))
        } else if let Some(stem) = stems.iter().find(|s| s.replace('_', "") == compact || edit_distance_at_most_one(s, name)) {
            Some((json!({"category": "master", "sounds": [format!("{mod_id}:{stem}")]}), stem.clone()))
        } else {
            None
        };
        if let Some((value, target)) = entry {
            sounds.insert(name.clone(), value);
            aliased.push((name.clone(), target));
        }
    }
    if !aliased.is_empty() {
        let ordered: Map<String, Value> = sounds.into_iter().collect();
        let _ = fs::write(&json_path, serde_json::to_vec_pretty(&Value::Object(ordered)).unwrap_or_default());
    }
    aliased
}
