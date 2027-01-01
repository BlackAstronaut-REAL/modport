//! Custom block drops (`getItemDropped` / `quantityDropped`) from decompiled 1.7.10 block classes.
//!
//! The generic port writes a "drops itself" loot table for every block. Blocks that override the drop (ores that give
//! gems, crops that give produce, spawner blocks, tape) get an accurate table instead. Only the simple shapes are read:
//! `return Item;`, `return null;` and `return A;` / `return A + rand.nextInt(B);` / `this == Field ? A + ... : 0`.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use regex::Regex;
use serde_json::{json, Value};

fn body_after<'a>(text: &'a str, signature: &Regex) -> Option<&'a str> {
    let m = signature.find(text)?;
    let rest = &text[m.end()..];
    let mut depth = 1i32;
    for (i, c) in rest.char_indices() {
        match c { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(&rest[..i]); } } _ => {} }
    }
    None
}

/// `(min, max)` dropped for this field, `None` when the shape is not understood.
fn quantity(body: &str, field: &str) -> Option<(i64, i64)> {
    let body = body.trim();
    let plain = crate::parsing::regex_cache::cached_regex(r"^return\s+(\d+)\s*;$").ok()?;
    if let Some(c) = plain.captures(body) { let n: i64 = c[1].parse().ok()?; return Some((n, n)); }
    let range = crate::parsing::regex_cache::cached_regex(r"^return\s+(\d+)\s*\+\s*\w+\.nextInt\((\d+)\)\s*;$").ok()?;
    if let Some(c) = range.captures(body) { let (a, b): (i64, i64) = (c[1].parse().ok()?, c[2].parse().ok()?); return Some((a, a + b - 1)); }
    let ternary = crate::parsing::regex_cache::cached_regex(r"^return\s+this\s*==\s*(?:OreSpawnMain\.)?(\w+)\s*\?\s*(\d+)(?:\s*\+\s*\w+\.nextInt\((\d+)\))?\s*:\s*(\d+)\s*;$").ok()?;
    if let Some(c) = ternary.captures(body) {
        let hit = &c[1] == field;
        let (a, b): (i64, i64) = (c[2].parse().ok()?, c.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(1));
        let other: i64 = c[4].parse().ok()?;
        return Some(if hit { (a, a + b - 1) } else { (other, other) });
    }
    None
}

pub fn write_block_drops(
    resources_root: &Path,
    mod_id: &str,
    java_files: &BTreeMap<String, PathBuf>,
) -> usize {
    let Some(main_path) = java_files.get("OreSpawnMain") else { return 0 };
    let Ok(main) = fs::read_to_string(main_path) else { return 0 };
    let (Ok(reg), Ok(assign)) = (
        crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.register(Item|Block)\((\w+),\s*"([^"]+)""#),
        crate::parsing::regex_cache::cached_regex(r"(\w+)\s*=\s*\(?new\s+(\w+)\("),
    ) else { return 0 };

    let mut id_of = BTreeMap::<String, String>::new();
    for c in reg.captures_iter(&main) {
        let name = c[3].to_ascii_lowercase();
        let name = if name.starts_with(&format!("{mod_id}_")) { name } else { format!("{mod_id}_{name}") };
        id_of.insert(c[2].to_owned(), name);
    }
    let mut fields_of_class = BTreeMap::<String, Vec<String>>::new();
    for c in assign.captures_iter(&main) {
        if id_of.contains_key(&c[1]) { fields_of_class.entry(c[2].to_owned()).or_default().push(c[1].to_owned()); }
    }

    let dir = resources_root.join("data").join(mod_id).join("loot_table/blocks");
    let item_sig = crate::parsing::regex_cache::cached_regex(r"Item\s+func_149650_a\([^)]*\)\s*\{").unwrap();
    let qty_sig = crate::parsing::regex_cache::cached_regex(r"int\s+func_149745_a\([^)]*\)\s*\{").unwrap();
    let fortune_sig = crate::parsing::regex_cache::cached_regex(r"int\s+func_149679_a\([^)]*\)\s*\{").unwrap();
    let item_ref = crate::parsing::regex_cache::cached_regex(r"^return\s+(?:OreSpawnMain\.)?(\w+)\s*;$").unwrap();
    let block_item_ref = crate::parsing::regex_cache::cached_regex(r"^return\s+Item\.func_150898_a\((?:OreSpawnMain\.)?(\w+)\)\s*;$").unwrap();

    let mut written = 0usize;
    for (class, fields) in &fields_of_class {
        let Some(path) = java_files.get(class) else { continue };
        let Ok(text) = fs::read_to_string(path) else { continue };
        let Some(item_body) = body_after(&text, &item_sig) else { continue };
        let item_body = item_body.trim();
        let qty_body = body_after(&text, &fortune_sig).or_else(|| body_after(&text, &qty_sig));
        for field in fields {
            let Some(block_name) = id_of.get(field) else { continue };
            let target = dir.join(format!("{block_name}.json"));
            let drop_item: Option<String> = if item_body == "return null;" { None } else if let Some(c) = block_item_ref.captures(item_body) {
                let f = c[1].to_owned();
                if f == "this" || &f == field { continue; } // plain self drop, already written
                match id_of.get(&f) { Some(name) => Some(format!("{mod_id}:{name}")), None => continue }
            } else if let Some(c) = item_ref.captures(item_body) {
                match id_of.get(&c[1]) { Some(name) => Some(format!("{mod_id}:{name}")), None => continue }
            } else { continue };
            let count = qty_body.map(|b| quantity(b, field)).unwrap_or(Some((1, 1)));
            let Some((min, max)) = count else { continue };
            let pools: Vec<Value> = match drop_item {
                Some(item) if max > 0 => {
                    let mut entry = json!({"type": "minecraft:item", "name": item});
                    if (min, max) != (1, 1) {
                        entry["functions"] = json!([{"function": "minecraft:set_count",
                            "count": if min == max { json!(min) } else { json!({"type": "minecraft:uniform", "min": min, "max": max}) }}]);
                    }
                    vec![json!({"rolls": 1.0, "entries": [entry], "conditions": [{"condition": "minecraft:survives_explosion"}]})]
                }
                _ => Vec::new(),
            };
            if fs::create_dir_all(&dir).is_ok()
                && fs::write(&target, serde_json::to_vec_pretty(&json!({"type": "minecraft:block", "pools": pools})).unwrap_or_default()).is_ok()
            {
                written += 1;
            }
        }
    }
    written
}
