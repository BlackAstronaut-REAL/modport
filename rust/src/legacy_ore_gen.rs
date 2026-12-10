//! Ore generation from `OreSpawnWorld.generateSurface/generateNether` (and `ChunkOreGenerator` for the custom dimensions).
//!
//! The original rolls `rate + nextInt(n)` veins per chunk at a random y in 0..127 and discards the ones outside
//! `mindepth..maxdepth`. That becomes `minecraft:ore` configured/placed features whose count is scaled by the kept y fraction,
//! attached through `neoforge:add_features` biome modifiers (overworld, nether and the OreSpawn dimension biomes).

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;
use serde_json::{json, Value};

struct Rule { name: String, block: String, size: i64, min_count: f64, max_count: f64, ymin: i64, ymax: i64, nether: bool }

fn vanilla_block(field: &str) -> Option<&'static str> {
    Some(match field {
        "field_150482_ag" => "minecraft:diamond_ore", "field_150484_ah" => "minecraft:diamond_block",
        "field_150412_bA" => "minecraft:emerald_ore", "field_150475_bE" => "minecraft:emerald_block",
        "field_150352_o" => "minecraft:gold_ore", "field_150340_R" => "minecraft:gold_block",
        _ => return None,
    })
}

fn registry_id(mod_id: &str, name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with(&format!("{mod_id}_")) { format!("{mod_id}:{lower}") } else { format!("{mod_id}:{mod_id}_{lower}") }
}

fn counts(rate: f64, extra: f64, ymin: i64, ymax: i64) -> (f64, f64) {
    let fraction = ((ymax.min(127) - ymin.max(0) + 1).max(1) as f64) / 128.0;
    (rate * fraction, (rate + extra) * fraction)
}

fn placement(rule: &Rule, multiplier: f64) -> Vec<Value> {
    let (lo, hi) = (rule.min_count * multiplier, rule.max_count * multiplier);
    let mean = (lo + hi) / 2.0;
    let mut out = Vec::new();
    if mean < 1.0 {
        out.push(json!({"type": "minecraft:rarity_filter", "chance": (1.0 / mean.max(0.02)).round().max(1.0) as i64}));
    } else {
        out.push(json!({"type": "minecraft:count", "count": {"type": "minecraft:uniform", "min_inclusive": lo.floor().max(1.0) as i64, "max_inclusive": hi.ceil().max(lo.ceil()).max(1.0) as i64}}));
    }
    out.push(json!({"type": "minecraft:in_square"}));
    out.push(json!({"type": "minecraft:height_range", "height": {"type": "minecraft:uniform",
        "min_inclusive": {"absolute": rule.ymin}, "max_inclusive": {"absolute": rule.ymax.min(127)}}}));
    out.push(json!({"type": "minecraft:biome"}));
    out
}

pub fn write(output_root: &Path, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let (Some(main_path), Some(world_path)) = (java_files.get("OreSpawnMain"), java_files.get("OreSpawnWorld")) else { return Ok((0, 0)) };
    let (Ok(main), Ok(world)) = (fs::read_to_string(main_path), fs::read_to_string(world_path)) else { return Ok((0, 0)) };

    let stats_re = Regex::new(r#"(\w+)_stats = this\.get_orestats\(\w+,\s*\w+,\s*"[^"]+",\s*(-?\d+),\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)\)"#)?;
    let mut stats: BTreeMap<String, (i64, i64, i64, i64)> = BTreeMap::new();
    for c in stats_re.captures_iter(&main) {
        if let (Ok(a), Ok(b), Ok(d), Ok(e)) = (c[2].parse(), c[3].parse(), c[4].parse(), c[5].parse()) { stats.insert(c[1].to_owned(), (a, b, d, e)); }
    }
    let reg_re = Regex::new(r#"GameRegistry\.registerBlock\((\w+),\s*"([^"]+)""#)?;
    let blocks: BTreeMap<String, String> = reg_re.captures_iter(&main).map(|c| (c[1].to_owned(), registry_id(mod_id, &c[2]))).collect();
    let block_of = |field: &str| -> Option<String> {
        let field = field.trim_start_matches("OreSpawnMain.").trim_start_matches("Blocks.");
        vanilla_block(field).map(str::to_owned).or_else(|| blocks.get(field).cloned())
    };

    let slice = |start: &str, end: &str| -> String {
        let Some(a) = world.find(start) else { return String::new() };
        let b = world[a + start.len()..].find(end).map_or(world.len(), |i| a + start.len() + i);
        world[a..b].to_owned()
    };
    let surface = world.find("public void generateRuby(").or_else(|| world.find("public void generateOres("))
        .map(|i| world[i..].to_owned()).unwrap_or_default();
    let nether = slice("private void generateNether(", "\n   public ");

    let mut surface_rules: Vec<Rule> = Vec::new();
    // `patchy = X.rate + random.nextInt(n)` veins.
    let loop_a = Regex::new(r"(?s)if \(OreSpawnMain\.(\w+)_stats\.rate > 0\) \{\s*(?:int )?patchy = OreSpawnMain\.\w+_stats\.rate \+ random\.nextInt\((\d+)\);(.*?)new WorldGenMinable\(([\w.]+),")?;
    // `for (i < X.rate)` veins.
    let loop_b = Regex::new(r"(?s)if \(OreSpawnMain\.(\w+)_stats\.rate > 0\) \{\s*for\(int i = 0; i < OreSpawnMain\.\w+_stats\.rate; \+\+i\) \{(.*?)new WorldGenMinable\(([\w.]+),")?;
    let mut seen = std::collections::BTreeSet::new();
    for c in loop_a.captures_iter(&surface) {
        let name = c[1].to_owned();
        if name == "SpawnOres" || name == "Ruby" || !seen.insert(name.clone()) { continue; }
        let (Some(&(rate, size, lo, hi)), Some(block)) = (stats.get(&name), block_of(&c[4])) else { continue };
        let extra: f64 = c[2].parse::<f64>().unwrap_or(1.0) - 1.0;
        let (min_count, max_count) = counts(rate as f64, extra.max(0.0), lo, hi);
        surface_rules.push(Rule { name, block, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    for c in loop_b.captures_iter(&surface) {
        let name = c[1].to_owned();
        if !seen.insert(name.clone()) { continue; }
        let (Some(&(rate, size, lo, hi)), Some(block)) = (stats.get(&name), block_of(&c[3])) else { continue };
        let (min_count, max_count) = counts(rate as f64, 0.0, lo, hi);
        surface_rules.push(Rule { name, block, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    // Ruby ore: originally dropped beneath lava; approximated as single ore blocks in the lower stone.
    if let (Some(&(rate, _, lo, hi)), Some(block)) = (stats.get("Ruby"), blocks.get("MyOreRubyBlock")) {
        let (min_count, max_count) = counts(rate as f64, 4.0, lo, hi);
        surface_rules.push(Rule { name: "Ruby".into(), block: block.clone(), size: 1, min_count, max_count, ymin: lo, ymax: hi, nether: false });
    }
    // Ant trolls: 4 + nextInt(4) veins of 4 at y 5..50.
    for field in ["RedAntTroll", "TermiteTroll"] {
        if let Some(block) = blocks.get(field) {
            let (min_count, max_count) = counts(4.0, 3.0, 5, 50);
            surface_rules.push(Rule { name: field.to_owned(), block: block.clone(), size: 4, min_count, max_count, ymin: 5, ymax: 50, nether: false });
        }
    }
    // Mob spawn blocks: `SpawnOres`, one random block per vein, ~1/104 per attempt each.
    if let Some(&(rate, size, lo, hi)) = stats.get("SpawnOres") {
        if let Some(start) = surface.find("SpawnOres_stats.rate > 0") {
            let case_re = Regex::new(r"case \d+:\s*b = OreSpawnMain\.(\w+);")?;
            let region = &surface[start..];
            let mut spawn_blocks = std::collections::BTreeSet::new();
            for c in case_re.captures_iter(region) {
                if let Some(id) = blocks.get(&c[1]) { spawn_blocks.insert(id.clone()); }
            }
            let (min_count, max_count) = counts((rate as f64 + 11.0) / 104.0, 0.0, lo, hi);
            for id in spawn_blocks {
                surface_rules.push(Rule { name: format!("spawn_{}", id.rsplit(':').next().unwrap_or("x")), block: id, size, min_count, max_count, ymin: lo, ymax: hi, nether: false });
            }
        }
    }
    let mut nether_rules: Vec<Rule> = Vec::new();
    for (name, field, size, count_lo, count_hi) in [("lavafoam", "MyLavafoamBlock", 6, 15.0, 24.0), ("ruby", "MyOreRubyBlock", 2, 5.0, 9.0)] {
        if nether.contains(field) {
            if let Some(block) = blocks.get(field) {
                nether_rules.push(Rule { name: format!("nether_{name}"), block: block.clone(), size, min_count: count_lo, max_count: count_hi, ymin: 10, ymax: 117, nether: true });
            }
        }
    }

    // Crystal dimension ores (ChunkProviderOreSpawn5.generateCrystalOres): veins replace crystal stone only.
    let mut crystal_rules: Vec<Rule> = Vec::new();
    let crystal_stone = blocks.get("CrystalStone").cloned();
    if let (Some(path), Some(_)) = (java_files.get("ChunkProviderOreSpawn5"), crystal_stone.as_ref()) {
        if let Ok(text) = fs::read_to_string(path) {
            if let Some(start) = text.find("public void generateCrystalOres(") {
                let body = &text[start..];
                let vein = Regex::new(r"(?s)patchy = (\d+) \+ random\.nextInt\((\d+)\);(.*?)this\.generateOre\([^;]*?chunk, ([\w.]+), (\d+), OreSpawnMain\.CrystalStone\)")?;
                let cond = Regex::new(r"randPosY ([<>]) (\d+)")?;
                let case_re = Regex::new(r"case \d+:\s*b = OreSpawnMain\.(\w+);")?;
                for c in vein.captures_iter(body) {
                    let (Ok(base), Ok(spread), Ok(size)) = (c[1].parse::<i64>(), c[2].parse::<i64>(), c[5].parse::<i64>()) else { continue };
                    let (mut ymin, mut ymax) = (0, 127);
                    if let Some(k) = cond.captures(&c[3]) {
                        let n: i64 = k[2].parse().unwrap_or(0);
                        if &k[1] == "<" { ymax = n - 1 } else { ymin = n + 1 }
                    }
                    let chosen = c[4].trim_start_matches("OreSpawnMain.").to_owned();
                    let names: Vec<String> = if chosen == "b" {
                        case_re.captures_iter(&c[3]).map(|k| k[1].to_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
                    } else { vec![chosen] };
                    let share = names.len().max(1) as f64;
                    // One chunk in 20 adds 30 more attempts to the first (spawn block) group.
                    let bonus = if c[4].trim() == "b" { 1.5 } else { 0.0 };
                    for field in names {
                        let Some(block) = blocks.get(&field) else { continue };
                        let (lo, hi) = counts(base as f64 + bonus, (spread - 1) as f64, ymin, ymax);
                        crystal_rules.push(Rule { name: format!("crystal_{}", field.to_ascii_lowercase()), block: block.clone(), size, min_count: lo / share, max_count: hi / share, ymin, ymax, nether: false });
                    }
                }
            }
        }
    }
    let data = output_root.join("src/main/resources/data").join(mod_id);
    let (feature_dir, placed_dir, modifier_dir) = (data.join("worldgen/configured_feature"), data.join("worldgen/placed_feature"), data.join("neoforge/biome_modifier"));
    for dir in [&feature_dir, &placed_dir, &modifier_dir] { fs::create_dir_all(dir)?; }
    let mut written = 0usize;

    // (scope, rules, multiplier, biomes)
    let dim_biomes: Vec<String> = ["utopia", "extreme", "village_mania", "chaos"].iter()
        .filter(|slug| data.join(format!("worldgen/biome/dim_{slug}.json")).exists())
        .map(|slug| format!("{mod_id}:dim_{slug}")).collect();
    let scopes: Vec<(&str, &[Rule], f64, Value)> = vec![
        ("overworld", &surface_rules, 1.0, json!("#minecraft:is_overworld")),
        ("nether", &nether_rules, 1.0, json!("#minecraft:is_nether")),
        ("dimensions", &surface_rules, 1.0, json!(dim_biomes)),
        ("crystal", &crystal_rules, 1.0, json!(if data.join("worldgen/biome/dim_crystal.json").exists() { vec![format!("{mod_id}:dim_crystal")] } else { vec![] })),
    ];
    for (scope, rules, multiplier, biomes) in scopes {
        if rules.is_empty() || biomes == json!([]) { continue; }
        let mut features = Vec::new();
        for rule in rules {
            let id = format!("legacy_ore_{scope}_{}", rule.name.to_ascii_lowercase());
            let target = if rule.name.starts_with("crystal_") { json!({"predicate_type": "minecraft:block_match", "block": crystal_stone.clone().unwrap_or_default()}) }
                else if rule.nether { json!({"predicate_type": "minecraft:tag_match", "tag": "minecraft:base_stone_nether"}) }
                else { json!({"predicate_type": "minecraft:tag_match", "tag": "minecraft:stone_ore_replaceables"}) };
            fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "type": "minecraft:ore",
                "config": {"size": rule.size.max(1), "discard_chance_on_air_exposure": 0.0,
                    "targets": [{"target": target, "state": {"Name": rule.block}}]}
            }))?)?;
            fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "feature": format!("{mod_id}:{id}"), "placement": placement(rule, multiplier)
            }))?)?;
            features.push(format!("{mod_id}:{id}"));
            written += 1;
        }
        fs::write(modifier_dir.join(format!("legacy_ores_{scope}.json")), serde_json::to_string_pretty(&json!({
            "type": "neoforge:add_features", "biomes": biomes, "features": features, "step": "underground_ores"
        }))?)?;
    }
    if data.join("worldgen/biome/dim_crystal.json").exists() {
        if let Some(stone) = &crystal_stone {
            // Tourmaline / tiger's eye: rare chunks with a bundle of diagonal crystal columns (approximated as one vein).
            let mut vein_features = Vec::new();
            for (name, field, size, chance, lo, hi) in [("pink_tourmaline", "CrystalCrystal", 32, 30, 30, 34), ("tigers_eye", "TigersEye", 8, 30, 5, 9)] {
                let Some(block) = blocks.get(field) else { continue };
                let id = format!("legacy_crystal_{name}");
                fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "type": "minecraft:ore",
                    "config": {"size": size, "discard_chance_on_air_exposure": 0.0,
                        "targets": [{"target": {"predicate_type": "minecraft:block_match", "block": stone}, "state": {"Name": block}}]}
                }))?)?;
                fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "feature": format!("{mod_id}:{id}"), "placement": [
                        {"type": "minecraft:rarity_filter", "chance": chance}, {"type": "minecraft:in_square"},
                        {"type": "minecraft:height_range", "height": {"type": "minecraft:uniform", "min_inclusive": {"absolute": lo}, "max_inclusive": {"absolute": hi}}},
                        {"type": "minecraft:biome"}]
                }))?)?;
                vein_features.push(format!("{mod_id}:{id}"));
                written += 1;
            }
            if !vein_features.is_empty() {
                fs::write(modifier_dir.join("legacy_crystal_veins.json"), serde_json::to_string_pretty(&json!({
                    "type": "neoforge:add_features", "biomes": [format!("{mod_id}:dim_crystal")], "features": vein_features, "step": "underground_ores"
                }))?)?;
            }
        }
        // Rice (1 chunk in 10) and quinoa (1 in 20): five plants on crystal grass.
        if let Some(grass) = blocks.get("CrystalGrass") {
            let mut crop_features = Vec::new();
            for (name, field, chance) in [("rice", "MyRicePlant", 10), ("quinoa", "MyQuinoaPlant1", 20)] {
                let Some(block) = blocks.get(field) else { continue };
                let id = format!("legacy_crystal_{name}");
                fs::write(feature_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "type": "minecraft:random_patch",
                    "config": {"tries": 5, "xz_spread": 7, "y_spread": 3, "feature": {
                        "feature": {"type": "minecraft:simple_block", "config": {"to_place": {"type": "minecraft:simple_state_provider", "state": {"Name": block}}}},
                        "placement": [{"type": "minecraft:block_predicate_filter", "predicate": {"type": "minecraft:all_of", "predicates": [
                            {"type": "minecraft:matching_blocks", "blocks": "minecraft:air"},
                            {"type": "minecraft:matching_blocks", "offset": [0, -1, 0], "blocks": grass}]}}]}}
                }))?)?;
                fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                    "feature": format!("{mod_id}:{id}"), "placement": [
                        {"type": "minecraft:rarity_filter", "chance": chance}, {"type": "minecraft:in_square"},
                        {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG"}, {"type": "minecraft:biome"}]
                }))?)?;
                crop_features.push(format!("{mod_id}:{id}"));
                written += 1;
            }
            if !crop_features.is_empty() {
                fs::write(modifier_dir.join("legacy_crystal_crops.json"), serde_json::to_string_pretty(&json!({
                    "type": "neoforge:add_features", "biomes": [format!("{mod_id}:dim_crystal")], "features": crop_features, "step": "vegetal_decoration"
                }))?)?;
            }
        }
    }
    // Extreme runs the generator three times per chunk.
    if let Some(extreme) = data.join("worldgen/biome/dim_extreme.json").exists().then(|| format!("{mod_id}:dim_extreme")) {
        let mut features = Vec::new();
        for rule in &surface_rules {
            let base = format!("legacy_ore_dimensions_{}", rule.name.to_ascii_lowercase());
            let id = format!("{base}_extra");
            fs::write(placed_dir.join(format!("{id}.json")), serde_json::to_string_pretty(&json!({
                "feature": format!("{mod_id}:{base}"), "placement": placement(rule, 2.0)
            }))?)?;
            features.push(format!("{mod_id}:{id}"));
        }
        if !features.is_empty() {
            fs::write(modifier_dir.join("legacy_ores_extreme_extra.json"), serde_json::to_string_pretty(&json!({
                "type": "neoforge:add_features", "biomes": [extreme], "features": features, "step": "underground_ores"
            }))?)?;
        }
    }
    Ok((written, 0))
}
