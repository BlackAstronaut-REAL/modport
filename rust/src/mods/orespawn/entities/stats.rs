//! Mob health / attack / armor from `OreSpawnMain.get_mobstats(config, mobs, "Name", health, attack, defense)`.
//!
//! The original mobs read `OreSpawnMain.Name_stats.health` (and `.attack`, `.defense`) at runtime, which the generic attribute
//! extraction cannot follow, so the generated attributes fell back to 10 health / 3 attack. The default values are patched in here.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

fn norm(s: &str) -> String { s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase() }

pub fn write(output_root: &Path, package: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let Some(main_path) = java_files.get("OreSpawnMain") else { return Ok((0, 0)) };
    let Ok(main) = fs::read_to_string(main_path) else { return Ok((0, 0)) };
    let stats_re = crate::parsing::regex_cache::cached_regex(r#"(\w+)_stats = this\.get_mobstats\(\w+,\s*\w+,\s*"([^"]+)",\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)\)"#)?;
    let mut stats: BTreeMap<String, (i64, i64, i64)> = BTreeMap::new();
    for c in stats_re.captures_iter(&main) {
        if let (Ok(h), Ok(a), Ok(d)) = (c[3].parse(), c[4].parse(), c[5].parse()) { stats.insert(c[1].to_owned(), (h, a, d)); }
    }
    if stats.is_empty() { return Ok((0, 0)); }

    let package_path = package.replace('.', "/");
    let java_root = output_root.join("src/main/java").join(&package_path);
    let entities_java = fs::read_to_string(java_root.join("registry/ModEntities.java")).unwrap_or_default();
    let holder_re = crate::parsing::regex_cache::cached_regex(r#"EntityType<Converted(\w+)>>\s+(ENTITY_\w+)\s*="#)?;
    let mut holders: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in holder_re.captures_iter(&entities_java) { holders.entry(c[1].to_owned()).or_default().push(c[2].to_owned()); }

    let attr_path = java_root.join("entity/ModEntityAttributes.java");
    let Ok(mut attrs) = fs::read_to_string(&attr_path) else { return Ok((0, 0)) };
    let usage = crate::parsing::regex_cache::cached_regex(r"OreSpawnMain\.(\w+)_stats\.(health|attack|defense)")?;
    let health_body = crate::parsing::regex_cache::cached_regex(r"(?s)int mygetMaxHealth\(\)\s*\{(.*?)\n   \}")?;
    let literal = crate::parsing::regex_cache::cached_regex(r"return\s+(\d+)\s*;")?;
    let (mut done, mut missed) = (0usize, 0usize);
    for (class, path) in java_files {
        let Some(fields) = holders.get(class) else { continue };
        let Ok(text) = fs::read_to_string(path) else { continue };
        let used: Vec<(String, String)> = usage.captures_iter(&text).map(|c| (c[1].to_owned(), c[2].to_owned())).collect();
        if used.is_empty() && !health_body.is_match(&text) { continue; }
        let pick = |kind: &str| -> Option<i64> {
            let (h, at, d) = (0, 1, 2);
            let _ = (h, at, d);
            let pool: Vec<&String> = used.iter().filter(|(_, w)| w == kind).map(|(n, _)| n).collect();
            let name = pool.iter().find(|n| norm(n) == norm(class)).or_else(|| pool.first())?;
            let &(health, attack, defense) = stats.get(name.as_str())?;
            Some(match kind { "health" => health, "attack" => attack, _ => defense })
        };
        let mut health = pick("health");
        if let Some(c) = health_body.captures(&text) {
            let body = &c[1];
            if let Some(lit) = literal.captures(body) { health = lit[1].parse().ok(); }
            else if let Some(u) = usage.captures(body) {
                if let Some(&(hh, _, _)) = stats.get(&u[1]) { health = Some(hh); }
            }
        }
        let (attack, defense) = (pick("attack"), pick("defense"));
        for field in fields {
            let block = crate::parsing::regex_cache::cached_regex(&format!(r"(?s)event\.put\(ModEntities\.{field}\.get\(\),.*?\.build\(\)\);"))?;
            let Some(m) = block.find(&attrs) else { missed += 1; continue };
            let mut body = m.as_str().to_owned();
            let mut set = |body: &mut String, attr: &str, value: i64| {
                let re = crate::parsing::regex_cache::cached_regex(&format!(r"\.add\(Attributes\.{attr},\s*[-0-9.]+D?\)")).unwrap();
                let line = format!(".add(Attributes.{attr}, {value}D)");
                if re.is_match(body) { *body = re.replace(body, line.as_str()).into_owned(); }
                else { *body = body.replacen(".build()", &format!("{line}\n                .build()"), 1); }
            };
            if let Some(v) = health { set(&mut body, "MAX_HEALTH", v); }
            if let Some(v) = attack { set(&mut body, "ATTACK_DAMAGE", v); }
            if let Some(v) = defense { set(&mut body, "ARMOR", v); }
            attrs.replace_range(m.range(), &body);
            done += 1;
        }
    }
    fs::write(&attr_path, attrs)?;
    Ok((done, missed))
}
