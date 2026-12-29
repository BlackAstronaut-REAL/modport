//! Natural mob spawn rules recovered from compiled legacy mods.
//!
//! Recognizes calls shaped `(Class, int weight, int min, int max, EnumCreatureType, ...)`
//! (Forge's `EntityRegistry.addSpawn` and mod-local `SpawnEntry` constructors) and emits
//! NeoForge `add_spawns` biome modifiers. BiomeDictionary types and direct biome-field
//! references are retained, with separate output for distinct spawn weights/counts.

use anyhow::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::discovery::compiled_registry::CompiledRegistryIndex;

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
    /// Static biome holders named directly (`DimensionInit.biomeShadowSea`), `"Owner.field"`.
    pub biome_fields: Vec<String>,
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
    let mut rules: Vec<SpawnRule> = Vec::new();
    let mut seen: BTreeMap<(String, i32, i32, i32, String), usize> = BTreeMap::new();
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
            let mut fields: Vec<String> = Vec::new();
            // `Biome[] ocean = toArray(BiomeDictionary.getBiomes(Type.OCEAN));` kept in a local
            // and passed to the spawn constructor later.
            let mut pending_types: Vec<String> = Vec::new();
            let mut local_types: BTreeMap<u16, Vec<String>> = BTreeMap::new();
            let mut loaded_types: Vec<String> = Vec::new();
            for i in &instructions {
                let astore = match i.opcode {
                    0x3a => i.operands.first().map(|b| *b as u16),
                    0x4b..=0x4e => Some((i.opcode - 0x4b) as u16),
                    _ => None,
                };
                if let Some(slot) = astore {
                    if pending_types.is_empty() { local_types.remove(&slot); }
                    else { local_types.insert(slot, std::mem::take(&mut pending_types)); }
                    continue;
                }
                let aload = match i.opcode {
                    0x19 => i.operands.first().map(|b| *b as u16),
                    0x2a..=0x2d => Some((i.opcode - 0x2a) as u16),
                    _ => None,
                };
                if let Some(slot) = aload {
                    if entity.is_some() {
                        if let Some(found) = local_types.get(&slot) { loaded_types.extend(found.iter().cloned()); }
                    }
                    continue;
                }
                if matches!(i.opcode, 0x12 | 0x13 | 0x14) {
                    let idx = if i.opcode == 0x12 { i.operands.first().map(|b| *b as u16) }
                        else { i.operands.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) };
                    if let Some(ConstantValue::Class(name)) = idx.and_then(|idx| class.constant(idx)) {
                        entity = Some(simple(&name));
                        loaded_types.clear();
                        ints.clear();
                        creature = None;
                        types.clear();
                        fields.clear();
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
                                fields.clear();
                            } else if owner.ends_with("BiomeDictionary$Type") && creature.is_some() {
                                types.push(name);
                            } else if owner.ends_with("BiomeDictionary$Type") {
                                pending_types.push(name);
                            } else if creature.is_some() && class.member_reference(idx)
                                .is_some_and(|(_, _, descriptor)| descriptor.ends_with("/Biome;") || descriptor.ends_with("/BiomeGenBase;"))
                            {
                                fields.push(format!("{}.{name}", simple(&owner)));
                            }
                        }
                    }
                    0xb7 | 0xb8 if i.operands.len() >= 2 => {
                        let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                        let Some((_, _, descriptor)) = class.member_reference(idx) else { continue };
                        if !descriptor.starts_with("(Ljava/lang/Class;III")
                            || !(descriptor.contains("EnumCreatureType;") || descriptor.contains("EntityClassification;"))
                        {
                            continue;
                        }
                        for ty in loaded_types.drain(..) { if !types.contains(&ty) { types.push(ty); } }
                        if let (Some(entity), Some(kind)) = (entity.clone(), creature.clone()) {
                            if spawn_ints.len() >= 3 {
                                let n = spawn_ints.len();
                                let rule = SpawnRule {
                                    entity_class: entity, weight: spawn_ints[n - 3], min_count: spawn_ints[n - 2],
                                    max_count: spawn_ints[n - 1], creature_type: kind, biome_types: types.clone(),
                                    biome_fields: fields.clone(),
                                };
                                let key = (
                                    rule.entity_class.clone(), rule.weight, rule.min_count,
                                    rule.max_count, rule.creature_type.clone()
                                );
                                if let Some(index) = seen.get(&key).copied() {
                                    let existing = &mut rules[index];
                                    for ty in rule.biome_types {
                                        if !existing.biome_types.contains(&ty) { existing.biome_types.push(ty); }
                                    }
                                    for field in rule.biome_fields {
                                        if !existing.biome_fields.contains(&field) { existing.biome_fields.push(field); }
                                    }
                                } else {
                                    seen.insert(key, rules.len());
                                    rules.push(rule);
                                }
                            }
                        }
                        entity = None;
                        ints.clear();
                        creature = None;
                        types.clear();
                        fields.clear();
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
    biome_by_field: &BTreeMap<String, String>,
) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for (rule_index, rule) in rules.iter().enumerate() {
        let Some(registry) = registry_by_class.get(&rule.entity_class) else {
            if std::env::var_os("MODPORT_SPAWN_DEBUG").is_some() { eprintln!("spawn: no entity for {}", rule.entity_class); }
            continue;
        };
        let same_entity_rule_count = rules.iter()
            .filter(|candidate| candidate.entity_class == rule.entity_class).count();
        let rule_ordinal = rules[..rule_index].iter()
            .filter(|candidate| candidate.entity_class == rule.entity_class).count() + 1;
        let rule_suffix = if same_entity_rule_count > 1 {
            format!("_rule_{rule_ordinal}")
        } else {
            String::new()
        };
        let min = rule.min_count.max(1);
        let max = rule.max_count.max(min);
        let mut targets: Vec<Value> = Vec::new();
        // Mod-owned biomes named directly (custom-dimension mobs) go in one
        // explicit biome list so they never leak into overworld biomes.
        let mut own: Vec<String> = rule.biome_fields.iter()
            .filter_map(|field| biome_by_field.get(field))
            .map(|slug| format!("{mod_id}:{slug}")).collect();
        own.sort();
        own.dedup();
        if !own.is_empty() { targets.push(json!(own)); }
        let mut tags: Vec<&'static str> = rule.biome_types.iter().filter_map(|t| biome_tag(t)).collect();
        tags.sort_unstable();
        tags.dedup();
        targets.extend(tags.into_iter().map(|tag| json!(tag)));
        if targets.is_empty() {
            targets.push(json!(match category(&rule.creature_type) {
                "water_creature" => "#minecraft:is_ocean",
                _ => "#minecraft:is_overworld",
            }));
        }
        for (n, biomes) in targets.iter().enumerate() {
            let mut suffix = if n == 0 { String::new() } else { format!("_{n}") };
            // The same mob can spawn in several of the mod's own dimensions.
            if let Some(first) = rule.biome_fields.first().and_then(|f| f.strip_prefix("DIM.")) { suffix = format!("_{first}{suffix}"); }
            let relative = format!("data/{mod_id}/neoforge/biome_modifier/spawn_{registry}{rule_suffix}{suffix}.json");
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
    fn preserves_multiple_spawn_entries_for_one_entity() {
        let dir = tempfile::tempdir().unwrap();
        let rules = vec![
            SpawnRule { entity_class: "EntitySkyworm".into(), weight: 8, min_count: 1, max_count: 2, creature_type: "monster".into(), biome_types: vec!["PLAINS".into()], biome_fields: vec![] },
            SpawnRule { entity_class: "EntitySkyworm".into(), weight: 24, min_count: 2, max_count: 4, creature_type: "monster".into(), biome_types: vec!["FOREST".into()], biome_fields: vec![] },
        ];
        let mut map = BTreeMap::new();
        map.insert("EntitySkyworm".to_owned(), "deviant_skyworm".to_owned());
        let files = write_spawn_rules(dir.path(), "demo", &rules, &map, &BTreeMap::new()).unwrap();
        assert_eq!(files.len(), 2);
        assert_ne!(files[0], files[1]);
        assert!(files[0].contains("spawn_deviant_skyworm_rule_1"));
        assert!(files[1].contains("spawn_deviant_skyworm_rule_2"));
        let first: Value = serde_json::from_str(&fs::read_to_string(dir.path().join(&files[0])).unwrap()).unwrap();
        let second: Value = serde_json::from_str(&fs::read_to_string(dir.path().join(&files[1])).unwrap()).unwrap();
        assert_eq!(first["spawners"]["weight"], 8);
        assert_eq!(second["spawners"]["weight"], 24);
        assert_eq!(first["spawners"]["maxCount"], 2);
        assert_eq!(second["spawners"]["maxCount"], 4);
    }

    #[test]
    fn writes_add_spawns_biome_modifiers_for_known_entities_only() {
        let dir = tempfile::tempdir().unwrap();
        let rules = vec![
            SpawnRule { entity_class: "EntityBear".into(), weight: 10, min_count: 0, max_count: 3, creature_type: "creature".into(), biome_types: vec![], biome_fields: vec![] },
            SpawnRule { entity_class: "Unknown".into(), weight: 5, min_count: 1, max_count: 1, creature_type: "monster".into(), biome_types: vec![], biome_fields: vec![] },
            SpawnRule { entity_class: "EntityEel".into(), weight: 15, min_count: 1, max_count: 1, creature_type: "monster".into(), biome_types: vec![], biome_fields: vec!["DimensionInit.biomeShadowSea".into()] },
        ];
        let mut map = BTreeMap::new();
        map.insert("EntityBear".to_owned(), "bear".to_owned());
        map.insert("EntityEel".to_owned(), "eel".to_owned());
        let mut biomes = BTreeMap::new();
        biomes.insert("DimensionInit.biomeShadowSea".to_owned(), "shadow_sea".to_owned());
        let files = write_spawn_rules(dir.path(), "demo", &rules, &map, &biomes).unwrap();
        assert_eq!(files, vec![
            "data/demo/neoforge/biome_modifier/spawn_bear.json".to_owned(),
            "data/demo/neoforge/biome_modifier/spawn_eel.json".to_owned(),
        ]);
        let eel = fs::read_to_string(dir.path().join(&files[1])).unwrap();
        assert!(eel.contains("demo:shadow_sea") && !eel.contains("is_overworld"), "{eel}");
        let text = fs::read_to_string(dir.path().join(&files[0])).unwrap();
        assert!(text.contains("neoforge:add_spawns") && text.contains("demo:bear") && text.contains("\"minCount\": 1"));
    }
}
