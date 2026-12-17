//! `GameRegistry.addRecipe` / `addShapelessRecipe` / `addSmelting` calls from decompiled 1.7.10 sources.
//!
//! These are the main crafting source of Forge 1.7.10 mods that register recipes in code instead of JSON.
//! Vanilla items and blocks are written as obfuscated `field_*` names; they are looked up in the embedded 1.7.10
//! field table and mapped to 1.21 ids. Mod items resolve through their `registerItem` / `registerBlock` strings.

use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;
use serde_json::{json, Map, Value};

use crate::source::java::split_top_level;

const FIELDS: &str = include_str!("source/forge/v1_7_10/mappings/item_block_fields.csv");

fn mcp_name(field: &str) -> Option<&'static str> {
    FIELDS.lines().find_map(|line| {
        let (srg, name) = line.split_once(',')?;
        (srg == field).then_some(name)
    })
}

fn camel_to_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 { out.push('_'); }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// MCP 1.7.10 name (+ metadata) -> 1.21 item id.
fn vanilla_id(name: &str, meta: i32) -> Option<String> {
    let dye = ["ink_sac", "red_dye", "green_dye", "cocoa_beans", "lapis_lazuli", "purple_dye", "cyan_dye", "light_gray_dye",
        "gray_dye", "pink_dye", "lime_dye", "yellow_dye", "light_blue_dye", "magenta_dye", "orange_dye", "bone_meal"];
    let planks = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"];
    let flowers = ["poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip", "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy"];
    let id = match name {
        "dye" => dye.get(meta.max(0) as usize).copied().unwrap_or("ink_sac").to_owned(),
        "planks" => format!("{}_planks", planks.get(meta.max(0) as usize).copied().unwrap_or("oak")),
        "red_flower" => flowers.get(meta.max(0) as usize).copied().unwrap_or("poppy").to_owned(),
        "coal" => if meta == 1 { "charcoal".to_owned() } else { "coal".to_owned() },
        "web" => "cobweb".to_owned(),
        // 1.7.10 spawn eggs carry the entity network id as item damage.
        "spawn_egg" => {
            let entity = match meta {
                50 => "creeper", 51 => "skeleton", 52 => "spider", 54 => "zombie", 55 => "slime", 56 => "ghast",
                57 => "zombified_piglin", 58 => "enderman", 59 => "cave_spider", 60 => "silverfish", 61 => "blaze",
                62 => "magma_cube", 65 => "bat", 66 => "witch", 90 => "pig", 91 => "sheep", 92 => "cow",
                93 => "chicken", 94 => "squid", 95 => "wolf", 96 => "mooshroom", 98 => "ocelot", 100 => "horse",
                120 => "villager", _ => return None,
            };
            format!("{entity}_spawn_egg")
        }
        "cooked_fished" => "cooked_cod".to_owned(),
        "fished" => "cod".to_owned(),
        "bed" => "red_bed".to_owned(),
        "wooden_door" => "oak_door".to_owned(),
        "chicken" => "chicken".to_owned(),
        "ender_eye" => "ender_eye".to_owned(),
        "sandstone" => "sandstone".to_owned(),
        "brick_block" => "bricks".to_owned(),
        "stonebrick" => "stone_bricks".to_owned(),
        "fireball" => "fire_charge".to_owned(),
        "reeds" => "sugar_cane".to_owned(),
        "tallgrass" => "short_grass".to_owned(),
        "spawn_egg" | "air" => return None,
        other => camel_to_snake(other),
    };
    Some(id)
}

/// A 1.7.10 `Items.field_*` / `Blocks.field_*` reference as a 1.21 item id (`minecraft:apple`), metadata 0.
pub fn vanilla_item_for_field(field: &str) -> Option<String> {
    let name = field.trim_start_matches("Items.").trim_start_matches("Blocks.");
    mcp_name(name).and_then(|name| vanilla_id(name, 0))
        .or_else(|| vanilla_id(name, 0))
        .map(|id| format!("minecraft:{id}"))
}

fn ore_tag(name: &str) -> Option<&'static str> {
    Some(match name {
        "plankWood" => "minecraft:planks", "logWood" => "minecraft:logs", "stickWood" => "c:rods/wooden",
        "cobblestone" => "c:cobblestones", "stone" => "c:stones", "ingotIron" => "c:ingots/iron",
        "ingotGold" => "c:ingots/gold", "gemDiamond" => "c:gems/diamond", "gemEmerald" => "c:gems/emerald",
        "dustRedstone" => "c:dusts/redstone", "sand" => "c:sands", "treeLeaves" => "minecraft:leaves",
        _ => return None,
    })
}

pub(crate) struct Resolver {
    mod_id: String,
    /// field name -> mod registry id (`orespawn:orespawn_foo`)
    fields: BTreeMap<String, String>,
    /// registry paths that actually exist in the generated mod
    existing: BTreeSet<String>,
    vanilla_hit: Regex,
    new_stack: Regex,
    /// `ItemStack Name = new ItemStack(...)` locals reused as recipe ingredients.
    stack_vars: BTreeMap<String, String>,
}

impl Resolver {
    fn mod_item(&self, field: &str) -> Option<String> {
        let id = self.fields.get(field)?;
        let path = id.split_once(':').map(|(_, p)| p).unwrap_or(id);
        self.existing.contains(path).then(|| id.clone())
    }

    /// An ingredient / result expression -> `(item id or "#tag", count, is_tag)`.
    pub(crate) fn resolve(&self, expr: &str) -> Option<(String, u32, bool)> {
        let expr = expr.trim();
        if let Some(init) = self.stack_vars.get(expr) {
            if init != expr { return self.resolve(init); }
        }
        if let Some(inner) = expr.strip_prefix("new ItemStack(").and_then(|e| e.strip_suffix(')')) {
            let parts = split_top_level(inner, ',');
            let (id, _, tag) = self.resolve_with_meta(parts.first()?, parts.get(2).and_then(|m| m.trim().parse().ok()).unwrap_or(0))?;
            let count = parts.get(1).and_then(|c| c.trim().parse().ok()).unwrap_or(1);
            return Some((id, count, tag));
        }
        self.resolve_with_meta(expr, 0)
    }

    fn resolve_with_meta(&self, expr: &str, meta: i32) -> Option<(String, u32, bool)> {
        let expr = expr.trim().trim_start_matches("(Item)").trim_start_matches("(Block)").trim();
        if expr.starts_with('"') {
            let name = expr.trim_matches('"');
            return ore_tag(name).map(|t| (t.to_owned(), 1, true));
        }
        let expr = expr.strip_prefix("Item.func_150898_a(").and_then(|e| e.strip_suffix(')')).unwrap_or(expr).trim();
        if let Some(c) = self.vanilla_hit.captures(expr) {
            let name = mcp_name(&c[1])?;
            return vanilla_id(name, meta).map(|id| (format!("minecraft:{id}"), 1, false));
        }
        let field = expr.rsplit('.').next().unwrap_or(expr);
        self.mod_item(field).map(|id| (id, 1, false))
    }
}

fn parse_call(text: &str, name: &str) -> Vec<Vec<String>> {
    let needle = format!("GameRegistry.{name}(");
    let mut calls = Vec::new();
    let mut from = 0;
    while let Some(pos) = text[from..].find(&needle) {
        let start = from + pos + needle.len();
        let bytes = text.as_bytes();
        let (mut depth, mut i, mut in_str, mut in_chr) = (1i32, start, false, false);
        while i < bytes.len() && depth > 0 {
            let b = bytes[i];
            if in_str { if b == b'\\' { i += 1; } else if b == b'"' { in_str = false; } }
            else if in_chr { if b == b'\\' { i += 1; } else if b == b'\'' { in_chr = false; } }
            else { match b { b'"' => in_str = true, b'\'' => in_chr = true, b'(' | b'{' => depth += 1, b')' | b'}' => depth -= 1, _ => {} } }
            i += 1;
        }
        if depth == 0 { calls.push(split_top_level(&text[start..i - 1], ',').into_iter().map(|s| s.to_string()).collect()); }
        from = i.max(start);
    }
    calls
}

fn object_array(arg: &str) -> Vec<String> {
    let inner = arg.trim().trim_start_matches("new Object[]").trim().trim_start_matches('{').trim_end_matches('}');
    split_top_level(inner, ',').into_iter().map(|s| s.to_string()).collect()
}

fn ingredient(id: &str, tag: bool) -> Value { if tag { json!({"tag": id.trim_start_matches('#')}) } else { json!({"item": id}) } }


/// Item resolver over every `GameRegistry` registration found in `texts` and the items that exist in the generated mod.
pub(crate) fn build_resolver(texts: &str, output_root: &Path, mod_id: &str) -> Result<Resolver> {
    let reg = Regex::new(r#"GameRegistry\.register(?:Item|Block)\((\w+),\s*"([^"]+)""#)?;
    let mut fields = BTreeMap::new();
    for c in reg.captures_iter(texts) {
        let name = c[2].to_ascii_lowercase();
        let name = if name.starts_with(&format!("{mod_id}_")) { name } else { format!("{mod_id}_{name}") };
        fields.insert(c[1].to_owned(), format!("{mod_id}:{name}"));
    }
    let mut existing = BTreeSet::new();
    let items_java = output_root.join("src/main/java");
    for entry in walkdir::WalkDir::new(&items_java).into_iter().filter_map(Result::ok)
        .filter(|e| e.file_name() == "ModItems.java")
    {
        if let Ok(text) = fs::read_to_string(entry.path()) {
            let re = Regex::new(r#"\.register[A-Za-z]*\("([a-z0-9_./-]+)""#)?;
            existing.extend(re.captures_iter(&text).map(|c| c[1].to_owned()));
        }
    }
    Ok(Resolver {
        mod_id: mod_id.to_owned(), fields, existing,
        vanilla_hit: Regex::new(r"(?:Items|Blocks)\.(field_\d+_\w+)")?,
        new_stack: Regex::new(r"^$")?,
        stack_vars: {
            let var_re = Regex::new(r"ItemStack\s+(\w+)\s*=\s*(new ItemStack\([^;]*\))\s*;")?;
            let mut vars = BTreeMap::new();
            for c in var_re.captures_iter(texts) { vars.entry(c[1].to_owned()).or_insert_with(|| c[2].to_owned()); }
            vars
        },
    })
}

/// All source text that registers items/blocks or recipes (shared by the recipe and drop writers).
pub(crate) fn registration_texts(java_files: &BTreeMap<String, PathBuf>) -> String {
    let mut texts = String::new();
    for path in java_files.values() {
        if let Ok(text) = fs::read_to_string(path) {
            if text.contains("GameRegistry.add") || text.contains("GameRegistry.registerItem") || text.contains("GameRegistry.registerBlock") {
                texts.push_str(&text);
                texts.push('\n');
            }
        }
    }
    texts
}

pub fn write_recipes(
    output_root: &Path,
    resources_root: &Path,
    mod_id: &str,
    java_files: &BTreeMap<String, PathBuf>,
) -> Result<(usize, usize)> {
    let mut texts = String::new();
    for path in java_files.values() {
        if let Ok(text) = fs::read_to_string(path) {
            if text.contains("GameRegistry.add") || text.contains("GameRegistry.registerItem") || text.contains("GameRegistry.registerBlock") {
                texts.push_str(&text);
                texts.push('\n');
            }
        }
    }
    if !texts.contains("GameRegistry.addRecipe(") && !texts.contains("GameRegistry.addShapelessRecipe(") && !texts.contains("GameRegistry.addSmelting(") {
        return Ok((0, 0));
    }

    let resolver = build_resolver(&texts, output_root, mod_id)?;


    let debug = std::env::var_os("MODPORT_RECIPE_DEBUG").is_some();
    let dir = resources_root.join("data").join(mod_id).join("recipe");
    fs::create_dir_all(&dir)?;
    let (mut written, mut skipped) = (0usize, 0usize);
    let mut used = BTreeSet::<String>::new();
    let mut emit = |dir: &Path, base: &str, value: Value| -> Result<bool> {
        let mut name = base.to_owned();
        let mut n = 2;
        while used.contains(&name) || dir.join(format!("{name}.json")).exists() { name = format!("{base}_{n}"); n += 1; }
        used.insert(name.clone());
        fs::write(dir.join(format!("{name}.json")), serde_json::to_vec_pretty(&value)?)?;
        Ok(true)
    };
    let leaf = |id: &str| id.split_once(':').map(|(_, p)| p.to_owned()).unwrap_or_else(|| id.to_owned());

    for args in parse_call(&texts, "addRecipe") {
        let Some(out) = args.first().and_then(|a| resolver.resolve(a)) else { if debug { eprintln!("RECIPE-SKIP result: {:?}", args.first()); } skipped += 1; continue };
        let items = object_array(args.get(1).map(String::as_str).unwrap_or(""));
        let mut pattern = Vec::<String>::new();
        let mut idx = 0;
        while idx < items.len() && items[idx].trim().starts_with('"') {
            pattern.push(items[idx].trim().trim_matches('"').to_owned());
            idx += 1;
        }
        let mut key = Map::new();
        let mut ok = !pattern.is_empty();
        while idx + 1 < items.len() {
            let ch = items[idx].trim().trim_matches('\'').to_owned();
            match resolver.resolve(&items[idx + 1]) {
                Some((id, _, tag)) => { key.insert(ch, ingredient(&id, tag)); }
                None => { if debug { eprintln!("RECIPE-SKIP shaped ingredient: {}", items[idx + 1].trim()); } ok = false }
            }
            idx += 2;
        }
        let used_chars: BTreeSet<char> = pattern.iter().flat_map(|row| row.chars()).filter(|c| *c != ' ').collect();
        if !ok || used_chars.iter().any(|c| !key.contains_key(&c.to_string())) { skipped += 1; continue; }
        emit(&dir, &format!("{}_shaped", leaf(&out.0)), json!({
            "type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern, "key": key,
            "result": {"id": out.0, "count": out.1}
        }))?;
        written += 1;
    }
    for args in parse_call(&texts, "addShapelessRecipe") {
        let Some(out) = args.first().and_then(|a| resolver.resolve(a)) else { if debug { eprintln!("RECIPE-SKIP result: {:?}", args.first()); } skipped += 1; continue };
        let mut ingredients = Vec::new();
        let mut ok = true;
        for item in object_array(args.get(1).map(String::as_str).unwrap_or("")) {
            match resolver.resolve(&item) {
                Some((id, count, tag)) => for _ in 0..count.max(1) { ingredients.push(ingredient(&id, tag)); },
                None => { if debug { eprintln!("RECIPE-SKIP shapeless ingredient: {}", item.trim()); } ok = false }
            }
        }
        if !ok || ingredients.is_empty() || ingredients.len() > 9 { skipped += 1; continue; }
        emit(&dir, &format!("{}_shapeless", leaf(&out.0)), json!({
            "type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ingredients,
            "result": {"id": out.0, "count": out.1}
        }))?;
        written += 1;
    }
    for args in parse_call(&texts, "addSmelting") {
        if args.len() < 3 { skipped += 1; continue; }
        let (Some(input), Some(out)) = (resolver.resolve(&args[0]), resolver.resolve(&args[1])) else { if debug { eprintln!("RECIPE-SKIP smelt: {:?}", &args[..2]); } skipped += 1; continue };
        let xp = args[2].trim().trim_end_matches(['F', 'f']).parse::<f64>().unwrap_or(0.0);
        if dir.join(format!("smelting_{}.json", leaf(&input.0))).exists() { continue; }
        emit(&dir, &format!("smelting_{}", leaf(&input.0)), json!({
            "type": "minecraft:smelting", "category": "misc", "ingredient": ingredient(&input.0, input.2),
            "result": {"id": out.0, "count": out.1}, "experience": xp, "cookingtime": 200
        }))?;
        written += 1;
    }
    Ok((written, skipped))
}

/// Drop recipes that mention unresolved SRG names or unregistered mod items, and
/// delete byte-identical duplicates so each recipe shows once in recipe viewers.
pub fn clean_recipes(output_root: &Path, resources_root: &Path, mod_id: &str) -> usize {
    let dir = resources_root.join("data").join(mod_id).join("recipe");
    let Ok(entries) = fs::read_dir(&dir) else { return 0; };
    let mut registered = std::collections::BTreeSet::<String>::new();
    let id_regex = regex::Regex::new(r#"\.register(?:Simple\w*)?\(\s*"([a-z0-9_./-]+)""#).expect("register id regex");
    let mut stack = vec![output_root.join("src/main/java")];
    while let Some(folder) = stack.pop() {
        let Ok(read) = fs::read_dir(&folder) else { continue; };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() { stack.push(path); }
            else if path.extension().is_some_and(|e| e == "java") {
                if let Ok(text) = fs::read_to_string(&path) {
                    for cap in id_regex.captures_iter(&text) { registered.insert(cap[1].to_owned()); }
                }
            }
        }
    }
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    fn collect_ids(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map {
                    if matches!(key.as_str(), "item" | "id") {
                        if let Some(text) = inner.as_str() { out.push(text.to_owned()); }
                    }
                    collect_ids(inner, out);
                }
            }
            serde_json::Value::Array(list) => for inner in list { collect_ids(inner, out); },
            _ => {}
        }
    }
    let prefix = format!("{mod_id}:");
    if std::env::var_os("MODPORT_RECIPE_DEBUG").is_some() { eprintln!("recipe cleanup scanning {} files, ruby shovel {}", files.len(), files.iter().filter(|f| f.to_string_lossy().contains("rubyshovel")).count()); }
    let mut seen = std::collections::BTreeSet::<String>::new();
    let mut removed = 0usize;
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else { continue; };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else { continue; };
        let mut ids = Vec::new();
        collect_ids(&value, &mut ids);
        let broken = ids.iter().any(|id| {
            let leaf = id.rsplit(':').next().unwrap_or(id);
            leaf.starts_with("field_") || leaf.starts_with("func_")
                || id.strip_prefix(&prefix).is_some_and(|name| !registered.contains(name))
        });
        let mut normalized = value.clone();
        if let Some(rows) = normalized.get("pattern").and_then(|p| p.as_array()).map(|rows| rows.iter().filter_map(|r| r.as_str().map(str::to_owned)).collect::<Vec<_>>()) {
            let mut grid: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
            let width = grid.iter().map(Vec::len).max().unwrap_or(0);
            for row in grid.iter_mut() { row.resize(width, ' '); }
            grid.retain(|row| row.iter().any(|c| *c != ' '));
            let used: Vec<usize> = (0..width).filter(|c| grid.iter().any(|row| row[*c] != ' ')).collect();
            if let (Some(first), Some(last)) = (used.first(), used.last()) {
                let trimmed: Vec<serde_json::Value> = grid.iter().map(|row| serde_json::Value::String(row[*first..=*last].iter().collect())).collect();
                normalized["pattern"] = serde_json::Value::Array(trimmed);
            }
        }
        let canonical = serde_json::to_string(&normalized).unwrap_or_default();
        if broken || !seen.insert(canonical) {
            if std::env::var_os("MODPORT_RECIPE_DEBUG").is_some() { eprintln!("recipe cleanup removed {} broken={} ids={:?}", path.display(), broken, ids); }
            let _ = fs::remove_file(&path);
            removed += 1;
        }
    }
    removed
}
