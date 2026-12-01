//! Natural mob spawn rules recovered from compiled legacy mods.
//!
//! Recognizes calls shaped `(Class, int weight, int min, int max, EnumCreatureType, ...)`
//! (Forge's `EntityRegistry.addSpawn` and mod-local `SpawnEntry` constructors) and emits
//! NeoForge `add_spawns` biome modifiers. The legacy biome arguments (BiomeDictionary
//! lookups, per-biome arrays) are not resolved; spawns target the overworld biome tag.

use anyhow::Result;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, PartialEq)]
pub struct SpawnRule {
    pub entity_class: String,
    pub weight: i32,
    pub min_count: i32,
    pub max_count: i32,
    /// Legacy `EnumCreatureType` constant name (monster, creature, ambient, waterCreature...).
    pub creature_type: String,
    /// `BiomeDictionary.Type` constant names used to build the biome array (empty = unrestricted).
    pub biome_types: Vec<String>,
}

fn simple(name: &str) -> String { name.rsplit('/').next().unwrap_or(name).to_owned() }

fn int_const(class: &ClassFile, opcode: u8, operands: &[u8]) -> Option<i32> {
    match opcode {
        0x02..=0x08 => Some(opcode as i32 - 3),
        0x10 => operands.first().map(|b| *b as i8 as i32),
        0x11 => Some(i16::from_be_bytes([*operands.first()?, *operands.get(1)?]) as i32),
        0x12 | 0x13 => {
            let index = if opcode == 0x12 { *operands.first()? as u16 }
                else { u16::from_be_bytes([*operands.first()?, *operands.get(1)?]) };
            match class.constant(index)? { ConstantValue::Integer(v) => Some(v), _ => None }
        }
        _ => None,
    }
}

pub fn scan_spawn_rules(index: &CompiledRegistryIndex) -> Vec<SpawnRule> {
    let mut rules = Vec::new();
    let mut seen = BTreeSet::new();
    let mut classes: Vec<_> = index.parsed_classes.values().collect();
    classes.sort_by_key(|c| c.this_name().unwrap_or("").to_owned());
    for class in classes {
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            let mut entity: Option<String> = None;
            let mut ints: Vec<i32> = Vec::new();
            let mut creature: Option<String> = None;
            let mut spawn_ints: Vec<i32> = Vec::new();
            let mut types: Vec<String> = Vec::new();
            for i in &instructions {
                if matches!(i.opcode, 0x12 | 0x13 | 0x14) {
                    let idx = if i.opcode == 0x12 { i.operands.first().map(|b| *b as u16) }
                        else { i.operands.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) };
                    if let Some(ConstantValue::Class(name)) = idx.and_then(|idx| class.constant(idx)) {
                        entity = Some(simple(&name));
                        ints.clear();
                        creature = None;
                        types.clear();
                        continue;
                    }
                }
                if let Some(v) = int_const(class, i.opcode, &i.operands) {
                    if entity.is_some() { ints.push(v); }
                    continue;
                }
                match i.opcode {
                    0xb2 if i.operands.len() >= 2 => {
                        let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                        if let Some((owner, name, _)) = class.member_reference(idx) {
                            if owner.ends_with("EnumCreatureType") || owner.ends_with("EntityClassification") {
                                creature = Some(name);
                                spawn_ints = ints.clone();
                                types.clear();
                            } else if owner.ends_with("BiomeDictionary$Type") && creature.is_some() {
                                types.push(name);
                            }
                        }
                    }
                    0xb7 | 0xb8 if i.operands.len() >= 2 => {
                        let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                        let Some((_, _, descriptor)) = class.member_reference(idx) else { continue };
                        if !descriptor.starts_with("(Ljava/lang/Class;III") || !descriptor.contains("EnumCreatureType;") {
                            continue;
                        }
                        if let (Some(entity), Some(kind)) = (entity.clone(), creature.clone()) {
                            if spawn_ints.len() >= 3 {
                                let n = spawn_ints.len();
                                let rule = SpawnRule {
                                    entity_class: entity, weight: spawn_ints[n - 3], min_count: spawn_ints[n - 2],
                                    max_count: spawn_ints[n - 1], creature_type: kind, biome_types: types.clone(),
                                };
                                if seen.insert(rule.entity_class.clone()) { rules.push(rule); }
                                else if let Some(r) = rules.iter_mut().find(|r| r.entity_class == rule.entity_class) {
                                    for t in rule.biome_types { if !r.biome_types.contains(&t) { r.biome_types.push(t); } }
                                }
                            }
                        }
                        entity = None;
                        ints.clear();
                        creature = None;
                        types.clear();
                    }
                    _ => {}
                }
            }
        }
    }
    rules
}

/// Maps a legacy `BiomeDictionary.Type` to the closest NeoForge biome tag.
fn biome_tag(ty: &str) -> Option<&'static str> {
    Some(match ty.to_ascii_uppercase().as_str() {
        "OCEAN" | "WATER" => "#minecraft:is_ocean",
        "RIVER" => "#minecraft:is_river",
        "MOUNTAIN" | "HILLS" => "#minecraft:is_mountain",
        "END" => "#minecraft:is_end",
        "NETHER" => "#minecraft:is_nether",
        "FOREST" | "CONIFEROUS" => "#minecraft:is_forest",
        "JUNGLE" => "#minecraft:is_jungle",
        "SWAMP" | "WET" => "#minecraft:is_swamp",
        "BEACH" => "#minecraft:is_beach",
        "SAVANNA" => "#minecraft:is_savanna",
        "MESA" => "#minecraft:is_badlands",
        "TAIGA" | "SNOWY" | "COLD" => "#minecraft:is_taiga",
        "PLAINS" | "SANDY" | "DRY" | "HOT" | "OVERWORLD" => "#minecraft:is_overworld",
        _ => return None,
    })
}

fn category(kind: &str) -> &'static str {
    match kind.to_ascii_lowercase().as_str() {
        "monster" => "monster",
        "creature" => "creature",
        "ambient" => "ambient",
        "watercreature" | "water_creature" => "water_creature",
        _ => "creature",
    }
}

/// Writes one `neoforge:add_spawns` biome modifier per recovered rule whose entity exists.
/// `registry_by_class` maps the legacy simple class name to the generated entity registry id.
pub fn write_spawn_rules(
    resources_root: &Path,
    mod_id: &str,
    rules: &[SpawnRule],
    registry_by_class: &BTreeMap<String, String>,
) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for rule in rules {
        let Some(registry) = registry_by_class.get(&rule.entity_class) else { continue };
        let min = rule.min_count.max(1);
        let max = rule.max_count.max(min);
        let mut tags: Vec<&'static str> = rule.biome_types.iter().filter_map(|t| biome_tag(t)).collect();
        tags.sort_unstable();
        tags.dedup();
        if tags.is_empty() {
            tags.push(match category(&rule.creature_type) {
                "water_creature" => "#minecraft:is_ocean",
                _ => "#minecraft:is_overworld",
            });
        }
        for (n, biomes) in tags.iter().enumerate() {
            let suffix = if n == 0 { String::new() } else { format!("_{n}") };
            let relative = format!("data/{mod_id}/neoforge/biome_modifier/spawn_{registry}{suffix}.json");
            let path = resources_root.join(&relative);
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            let value = json!({
                "type": "neoforge:add_spawns",
                "biomes": biomes,
                "spawners": {
                    "type": format!("{mod_id}:{registry}"),
                    "weight": rule.weight.max(1),
                    "minCount": min,
                    "maxCount": max,
                }
            });
            fs::write(&path, serde_json::to_string_pretty(&value)?)?;
            written.push(relative);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_add_spawns_biome_modifiers_for_known_entities_only() {
        let dir = tempfile::tempdir().unwrap();
        let rules = vec![
            SpawnRule { entity_class: "EntityBear".into(), weight: 10, min_count: 0, max_count: 3, creature_type: "creature".into(), biome_types: vec![] },
            SpawnRule { entity_class: "Unknown".into(), weight: 5, min_count: 1, max_count: 1, creature_type: "monster".into(), biome_types: vec![] },
        ];
        let mut map = BTreeMap::new();
        map.insert("EntityBear".to_owned(), "bear".to_owned());
        let files = write_spawn_rules(dir.path(), "demo", &rules, &map).unwrap();
        assert_eq!(files, vec!["data/demo/neoforge/biome_modifier/spawn_bear.json".to_owned()]);
        let text = fs::read_to_string(dir.path().join(&files[0])).unwrap();
        assert!(text.contains("neoforge:add_spawns") && text.contains("demo:bear") && text.contains("\"minCount\": 1"));
    }
}
