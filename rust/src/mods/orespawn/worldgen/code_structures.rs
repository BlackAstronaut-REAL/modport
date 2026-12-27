//! Bakes structures that a legacy mod builds in code (`world.setBlock` loops) into NBT templates.
//!
//! OreSpawn 1.7.10 has no structure files: `GenericDungeon.makeFrogPond(world, x, y, z)` and its
//! siblings place every block procedurally. The bytecode interpreter in `legacy_fixed_placements`
//! runs each builder once with a deterministic `Random`, records every block and spawner write, and
//! this module stores the result as a vanilla structure template plus a feature that places it.
//! Placement chance, biome list and dimension are read from the `add*` methods in `OreSpawnWorld`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};
use fastnbt::Value;
use flate2::{write::GzEncoder, Compression};
use serde_json::json;

use crate::bytecode::{decode_instructions, ClassFile};
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::worldgen::fixed_placements::{record_structure_builder, Recorded};

const BUILDER_CLASSES: [&str; 4] = ["GenericDungeon", "NightmareDungeon", "RubyBirdDungeon", "BasiliskMaze"];
const DATA_VERSION: i32 = 3955;

#[derive(Debug, Clone)]
pub struct CodeStructure {
    pub name: String,
    pub class: String,
    pub method: String,
    pub chance: i32,
    pub biomes: Vec<String>,
    pub biome_tag: Option<String>,
    pub size: (i32, i32, i32),
    pub origin_offset: (i32, i32, i32),
    /// Chunk-provider class whose dimension owns this (trees); `None` for overworld structures.
    pub provider: Option<String>,
    /// Custom dimension suffixes this structure generates in.
    pub dims: Vec<String>,
    /// Whether it also generates in the overworld/nether/end.
    pub base_world: bool,
    /// Other providers that run identical tree code and reuse these templates.
    pub shared_with: Vec<String>,
    /// Generates as a real jigsaw-free Structure (locatable, `/place structure`); trees stay small features.
    pub as_structure: bool,
    /// One template per variant; structures have exactly one.
    nbt: Vec<Vec<u8>>,
}

fn snake(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (i, ch) in chars.iter().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 && (chars[i - 1].is_ascii_lowercase() || chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase())) {
            out.push('_');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

fn structure_name(class: &str, method: &str) -> String {
    let base = method.strip_prefix("make").unwrap_or(method);
    let base = snake(base);
    match (class, base.as_str()) {
        ("GenericDungeon", "dungeon") => "dungeon".to_owned(),
        ("GenericDungeon", other) => other.to_owned(),
        (c, "dungeon") => snake(c),
        (c, other) => format!("{}_{other}", snake(c)),
    }
}

pub use crate::registries::block_ids::block_id_for_key;

use crate::registries::block_ids::block_state_for_key;

/// The legacy generators rolled once per chunk with their whole chance table active; as independent
/// features that is far denser and overlaps, so every structure chance is stretched by this factor.
const STRUCTURE_RARITY: i32 = 4;

/// Guaranteed-item chests (the castles' bottom-floor reward chests), written as small loot tables at the end.
static FIXED_LOOT: std::sync::Mutex<BTreeMap<String, Vec<String>>> = std::sync::Mutex::new(BTreeMap::new());

/// The four reward chests of the tallest castles each get their own share of the set: the Royal (king) castle gives
/// the Royal armor and sword, the Queen castle the Queen armor and battle axe.
fn castle_reward_tables(mod_id: &str, recorded: &Recorded) -> BTreeMap<(i32, i32, i32), String> {
    let mut out = BTreeMap::new();
    let Some(loot) = recorded.loot.as_deref() else { return out };
    let queen = if loot.ends_with("chests/enormous_castle_q") { true } else if loot.ends_with("chests/enormous_castle") { false } else { return out };
    let name = if queen { "queen_castle" } else { "royal_castle" };
    let mut by_floor: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
    for ((x, y, z), (key, _)) in &recorded.blocks {
        if key == "field_150486_ae" && !recorded.chest_lists.contains_key(&(*x, *y, *z)) { by_floor.entry(*y).or_default().push((*x, *z)); }
    }
    for (y, chests) in by_floor {
        if chests.len() != 4 { continue; }
        let (min_x, max_x) = (chests.iter().map(|c| c.0).min().unwrap(), chests.iter().map(|c| c.0).max().unwrap());
        let (min_z, max_z) = (chests.iter().map(|c| c.1).min().unwrap(), chests.iter().map(|c| c.1).max().unwrap());
        for (x, z) in chests {
            let slot = if x == min_x && z != min_z && z != max_z { 0 } else if x == max_x && z != min_z && z != max_z { 1 } else if z == min_z { 2 } else { 3 };
            let items: Vec<&str> = match (queen, slot) {
                (false, 0) => vec!["theprinceegg"], (true, 0) => vec!["theprincessegg"],
                (false, 1) => vec!["royalhelmet", "royalbody"], (true, 1) => vec!["queenhelmet", "queenbody"],
                (false, 2) => vec!["royallegs", "royalboots"], (true, 2) => vec!["queenlegs", "queenboots"],
                (false, _) => vec!["royal"], (true, _) => vec!["queenbattleaxe"],
            };
            let table = format!("fixed_{name}_{slot}");
            FIXED_LOOT.lock().unwrap().insert(table.clone(), items.iter().map(|i| format!("{mod_id}:orespawn_{i}")).collect());
            out.insert((x, y, z), format!("{mod_id}:chests/{table}"));
        }
    }
    out
}

static LIST_LOOT: std::sync::Mutex<BTreeMap<String, crate::source::forge::v1_7_10::worldgen::chest_loot::LootTable>> = std::sync::Mutex::new(BTreeMap::new());

/// Remembers the loot table of every named list a recorded structure rolled into its chests, so each chest can
/// keep the list (for example a castle floor's level list) that filled it.
fn register_lists(loot: &crate::source::forge::v1_7_10::worldgen::chest_loot::LootIndex, class: &str, recorded: &Recorded) {
    for field in recorded.chest_lists.values() {
        let key = format!("list_{}", field.to_lowercase());
        if LIST_LOOT.lock().unwrap().contains_key(&key) { continue; }
        if let Some(table) = loot.table_for_list(class, field) { LIST_LOOT.lock().unwrap().insert(key, table); }
    }
}

static STRUCTURE_LOOT: std::sync::Mutex<BTreeMap<String, crate::source::forge::v1_7_10::worldgen::chest_loot::LootTable>> = std::sync::Mutex::new(BTreeMap::new());

static ENTITY_IDS: std::sync::Mutex<BTreeMap<String, String>> = std::sync::Mutex::new(BTreeMap::new());

fn compact_name(name: &str) -> String {
    name.rsplit(['.', ':', '/']).next().unwrap_or(name).chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase()
}

/// Registers the ported entities (class simple name or registry id, plus the registry id) so spawner
/// names recorded from bytecode resolve to the ids that were actually registered.
pub fn set_entity_ids(entities: impl IntoIterator<Item = (String, String)>) {
    let mut map = ENTITY_IDS.lock().unwrap();
    map.clear();
    for (class, registry) in entities {
        map.insert(compact_name(&class), registry.clone());
        map.insert(compact_name(&registry), registry);
    }
}

fn legacy_entity_id(mod_id: &str, name: &str) -> String {
    let vanilla = match name {
        "Zombie" => "zombie", "Skeleton" => "skeleton", "Spider" => "spider", "CaveSpider" => "cave_spider",
        "Creeper" => "creeper", "Blaze" => "blaze", "Enderman" => "enderman", "Silverfish" => "silverfish",
        "Ghast" => "ghast", "Slime" => "slime", "PigZombie" => "zombified_piglin", "LavaSlime" => "magma_cube",
        "Witch" => "witch", "Villager" => "villager", "Chicken" => "chicken", "Pig" => "pig", "Cow" => "cow",
        "Sheep" => "sheep", "Wolf" => "wolf", "Bat" => "bat", "Squid" => "squid",
        _ => "",
    };
    if !vanilla.is_empty() { return format!("minecraft:{vanilla}"); }
    let compact = compact_name(name);
    if let Some(registry) = ENTITY_IDS.lock().unwrap().get(&compact) { return format!("{mod_id}:{registry}"); }
    format!("{mod_id}:{compact}")
}

fn is_air(key: &str) -> bool { key == "field_150350_a" }

/// Minimum corner of the blocks `bake` keeps (air is dropped for surface structures).
fn kept_min(recorded: &Recorded) -> Option<(i32, i32, i32)> {
    let keep_air = recorded.blocks.keys().map(|p| p.1).min()? < -2;
    let mut lo = (i32::MAX, i32::MAX, i32::MAX);
    for ((x, y, z), (key, _)) in &recorded.blocks {
        if keep_air || !is_air(key) { lo = (lo.0.min(*x), lo.1.min(*y), lo.2.min(*z)); }
    }
    (lo.0 != i32::MAX).then_some(lo)
}

fn bake(index: &CompiledRegistryIndex, mod_id: &str, recorded: &Recorded, forced_lo: Option<(i32, i32, i32)>) -> Option<(Vec<u8>, (i32, i32, i32), (i32, i32, i32))> {
    // Surface builders write large air boxes; dropping them keeps templates small and placement cheap.
    // Anything reaching below the build origin is a dungeon, where the air is the carved room.
    let keep_air = recorded.blocks.keys().map(|p| p.1).min()? < -2;
    let (mut lo, mut hi) = ((i32::MAX, i32::MAX, i32::MAX), (i32::MIN, i32::MIN, i32::MIN));
    for ((x, y, z), (key, _)) in &recorded.blocks {
        if !keep_air && is_air(key) { continue; }
        lo = (lo.0.min(*x), lo.1.min(*y), lo.2.min(*z));
        hi = (hi.0.max(*x), hi.1.max(*y), hi.2.max(*z));
    }
    if lo.0 == i32::MAX { return None; }
    if let Some(forced) = forced_lo { lo = forced; }
    let size = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1, hi.2 - lo.2 + 1);
    if size.0 > 192 || size.1 > 192 || size.2 > 192 { return None; }
    let spawners: BTreeMap<(i32, i32, i32), &str> = recorded.spawners.iter().map(|(x, y, z, n)| ((*x, *y, *z), n.as_str())).collect();
    let castle_rewards = castle_reward_tables(mod_id, recorded);
    let mut palette: Vec<String> = Vec::new();
    let mut blocks = Vec::new();
    for (&(x, y, z), (key, meta)) in &recorded.blocks {
        if !keep_air && is_air(key) { continue; }
        let state = block_state_for_key(index, mod_id, key, *meta);
        let slot = match palette.iter().position(|p| *p == state) {
            Some(i) => i,
            None => { palette.push(state.clone()); palette.len() - 1 }
        };
        let mut entry = BTreeMap::new();
        entry.insert("pos".to_owned(), Value::List(vec![Value::Int(x - lo.0), Value::Int(y - lo.1), Value::Int(z - lo.2)]));
        entry.insert("state".to_owned(), Value::Int(slot as i32));
        if let Some(mob) = spawners.get(&(x, y, z)) {
            let mut spawn = BTreeMap::new();
            let mut ent = BTreeMap::new();
            ent.insert("id".to_owned(), Value::String(legacy_entity_id(mod_id, mob)));
            let mut data = BTreeMap::new();
            data.insert("entity".to_owned(), Value::Compound(ent.into_iter().collect()));
            spawn.insert("SpawnData".to_owned(), Value::Compound(data.into_iter().collect()));
            spawn.insert("id".to_owned(), Value::String("minecraft:mob_spawner".into()));
            entry.insert("nbt".to_owned(), Value::Compound(spawn.into_iter().collect()));
        }
        if let (Some(table), true) = (&recorded.loot, key == "field_150486_ae") {
            let mut chest = BTreeMap::new();
            chest.insert("id".to_owned(), Value::String("minecraft:chest".into()));
            let own = castle_rewards.get(&(x, y, z)).cloned()
                .or_else(|| recorded.chest_lists.get(&(x, y, z)).map(|f| format!("{mod_id}:chests/list_{}", f.to_lowercase())));
            chest.insert("LootTable".to_owned(), Value::String(own.unwrap_or_else(|| table.clone())));
            entry.insert("nbt".to_owned(), Value::Compound(chest.into_iter().collect()));
        }
        blocks.push(Value::Compound(entry.into_iter().collect()));
    }
    let palette_nbt: Vec<Value> = palette.iter().map(|state| {
        let (name, props) = match state.split_once('[') {
            Some((n, p)) => (n, Some(p.trim_end_matches(']'))),
            None => (state.as_str(), None),
        };
        let mut compound = BTreeMap::new();
        compound.insert("Name".to_owned(), Value::String(name.to_owned()));
        if let Some(props) = props {
            let map: BTreeMap<String, Value> = props.split(',').filter_map(|kv| kv.split_once('='))
                .map(|(k, v)| (k.to_owned(), Value::String(v.to_owned()))).collect();
            compound.insert("Properties".to_owned(), Value::Compound(map.into_iter().collect()));
        }
        Value::Compound(compound.into_iter().collect())
    }).collect();
    let mut root = BTreeMap::new();
    root.insert("DataVersion".to_owned(), Value::Int(DATA_VERSION));
    root.insert("size".to_owned(), Value::List(vec![Value::Int(size.0), Value::Int(size.1), Value::Int(size.2)]));
    root.insert("palette".to_owned(), Value::List(palette_nbt));
    root.insert("blocks".to_owned(), Value::List(blocks));
    root.insert("entities".to_owned(), Value::List(Vec::new()));
    let raw = fastnbt::to_bytes(&Value::Compound(root.into_iter().collect())).ok()?;
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&raw).ok()?;
    // Template origin is the minimum corner; the placement offset shifts it back to the build origin.
    Some((gz.finish().ok()?, size, (lo.0, lo.1, lo.2)))
}

/// Adds a persistent mob to a baked template, so it spawns whenever the template is placed.
fn add_template_entity(gz_bytes: &[u8], id: &str, rel: (i32, i32, i32)) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(gz_bytes).read_to_end(&mut raw).ok()?;
    let mut root: Value = fastnbt::from_bytes(&raw).ok()?;
    let Value::Compound(map) = &mut root else { return None };
    let mut nbt = BTreeMap::new();
    nbt.insert("id".to_owned(), Value::String(id.to_owned()));
    nbt.insert("PersistenceRequired".to_owned(), Value::Byte(1));
    let mut entity = BTreeMap::new();
    entity.insert("pos".to_owned(), Value::List(vec![Value::Double(rel.0 as f64 + 0.5), Value::Double(rel.1 as f64), Value::Double(rel.2 as f64 + 0.5)]));
    entity.insert("blockPos".to_owned(), Value::List(vec![Value::Int(rel.0), Value::Int(rel.1), Value::Int(rel.2)]));
    entity.insert("nbt".to_owned(), Value::Compound(nbt.into_iter().collect()));
    map.insert("entities".to_owned(), Value::List(vec![Value::Compound(entity.into_iter().collect())]));
    let raw = fastnbt::to_bytes(&root).ok()?;
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&raw).ok()?;
    gz.finish().ok()
}

struct Rule {
    chance: i32,
    biomes: Vec<String>,
    dimension: &'static str,
    /// Custom dimension suffixes (`DimensionID3` -> "3") whose `generate` branch calls this method.
    dims: BTreeSet<String>,
    /// Also reached from the overworld/nether/end generators (or from nowhere we can see).
    base_world: bool,
}

/// Which custom dimension branch of `OreSpawnWorld.generate` calls each `add*` method.
fn dimension_branches(world: &ClassFile) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for m in world.methods.iter().filter(|m| m.name == "generate" && m.descriptor.starts_with("(Ljava/util/Random;II")) {
        let Some(code) = &m.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut current: Option<String> = None;
        let mut branch_end = usize::MAX;
        for (n, i) in instructions.iter().enumerate() {
            if i.offset >= branch_end { current = None; branch_end = usize::MAX; }
            let reference = (0xb2..=0xb9).contains(&i.opcode)
                .then(|| world.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]]))).flatten();
            let Some((owner, name, _)) = reference else { continue };
            if i.opcode == 0xb2 {
                if owner.ends_with("OreSpawnMain") {
                    if let Some(suffix) = name.strip_prefix("DimensionID") {
                        if suffix.chars().all(|c| c.is_ascii_digit()) {
                            current = Some(suffix.to_owned());
                            // The comparison's skip target marks the end of this dimension's branch.
                            branch_end = instructions.get(n + 1).filter(|j| j.opcode == 0xa0 && j.operands.len() >= 2)
                                .map(|j| (j.offset as i64 + i16::from_be_bytes([j.operands[0], j.operands[1]]) as i64) as usize)
                                .unwrap_or(usize::MAX);
                        }
                    }
                }
            } else if name.starts_with("add") {
                if let Some(c) = &current { out.entry(name).or_default().insert(c.clone()); }
            }
        }
    }
    out
}

fn biome_id(name: &str) -> Option<&'static str> {
    Some(match name {
        "Plains" => "minecraft:plains", "Forest" => "minecraft:forest", "Desert" => "minecraft:desert",
        "Taiga" => "minecraft:taiga", "Swampland" => "minecraft:swamp", "Ocean" => "minecraft:ocean",
        "River" => "minecraft:river", "Jungle" => "minecraft:jungle", "Ice Plains" => "minecraft:snowy_plains",
        "Extreme Hills" => "minecraft:windswept_hills", "Birch Forest" => "minecraft:birch_forest",
        "Roofed Forest" => "minecraft:dark_forest", "Savanna" => "minecraft:savanna", "Beach" => "minecraft:beach",
        "Mesa" => "minecraft:badlands", "Mushroom Island" => "minecraft:mushroom_fields",
        "Cold Taiga" => "minecraft:snowy_taiga", "Megatiga" | "Mega Taiga" => "minecraft:old_growth_pine_taiga",
        "Birch Forest Hills" => "minecraft:birch_forest", "ForestHills" | "Forest Hills" => "minecraft:forest",
        "JungleHills" | "Jungle Hills" => "minecraft:jungle", "DesertHills" | "Desert Hills" => "minecraft:desert",
        "TaigaHills" | "Taiga Hills" => "minecraft:taiga", "Ice Mountains" => "minecraft:snowy_slopes",
        "Frozen Ocean" => "minecraft:frozen_ocean", "FrozenRiver" | "Frozen River" => "minecraft:frozen_river",
        "Deep Ocean" => "minecraft:deep_ocean", "Extreme Hills+" => "minecraft:windswept_forest",
        "Extreme Hills Edge" => "minecraft:windswept_hills", "Cold Beach" => "minecraft:snowy_beach",
        "Stone Beach" => "minecraft:stony_shore", "Savanna Plateau" => "minecraft:savanna_plateau",
        "Mesa Plateau" | "Mesa Plateau F" => "minecraft:wooded_badlands", "Sunflower Plains" => "minecraft:sunflower_plains",
        "Roofed Forest Mountains" => "minecraft:dark_forest", "Mushroom Island Shore" => "minecraft:mushroom_fields",
        "Hell" => "minecraft:nether_wastes", "The End" | "Sky" => "minecraft:the_end",
        _ => return None,
    })
}

fn const_int(class: &ClassFile, i: &crate::bytecode::Instruction) -> Option<i32> {
    match i.opcode {
        0x02..=0x08 => Some(i.opcode as i32 - 3),
        0x10 => i.operands.first().map(|b| *b as i8 as i32),
        0x11 => Some(i16::from_be_bytes([*i.operands.first()?, *i.operands.get(1)?]) as i32),
        0x12 => match class.constant(*i.operands.first()? as u16)? {
            crate::bytecode::ConstantValue::Integer(v) => Some(v),
            _ => None,
        },
        _ => None,
    }
}

/// Reads placement chance, biomes and dimension for every `add*` method in `OreSpawnWorld` that calls a builder.
fn placement_rules(index: &CompiledRegistryIndex) -> BTreeMap<String, Rule> {
    let mut rules = BTreeMap::new();
    let Some(world) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.ends_with("/OreSpawnWorld") || n == "OreSpawnWorld")) else {
        return rules;
    };
    let branches = dimension_branches(world);
    let mut dimension_of: BTreeMap<String, &'static str> = BTreeMap::new();
    for (method_name, dim) in [("generateSurface", "#minecraft:is_overworld"), ("generateNether", "#minecraft:is_nether"), ("generateEnd", "#minecraft:is_end")] {
        for m in world.methods.iter().filter(|m| m.name == method_name) {
            let Some(code) = &m.code else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            for i in instructions.iter().filter(|i| (0xb6..=0xb9).contains(&i.opcode)) {
                let Some((_, callee, _)) = world.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) else { continue };
                if callee.starts_with("add") { dimension_of.insert(callee, dim); }
            }
        }
    }
    for m in world.methods.iter().filter(|m| m.name.starts_with("add")) {
        let Some(code) = &m.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut builders = Vec::new();
        let mut chance = None;
        let mut biomes = Vec::new();
        for (n, i) in instructions.iter().enumerate() {
            if !(0x12..=0x13).contains(&i.opcode) && !(0xb6..=0xb9).contains(&i.opcode) { continue; }
            if (0xb6..=0xb9).contains(&i.opcode) {
                let Some((owner, callee, _)) = world.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])) else { continue };
                let simple = owner.rsplit('/').next().unwrap_or(&owner).to_owned();
                if BUILDER_CLASSES.contains(&simple.as_str()) && (callee.starts_with("make") || callee == "buildBasiliskMaze") { builders.push((simple, callee.clone())); }
                if chance.is_none() && owner.ends_with("java/util/Random") && callee == "nextInt" && n > 0 {
                    chance = const_int(world, &instructions[n - 1]);
                }
            } else if let Some(next) = instructions.get(n + 1) {
                let idx = if i.opcode == 0x12 { i.operands[0] as u16 } else { u16::from_be_bytes([i.operands[0], i.operands[1]]) };
                if (0xb6..=0xb9).contains(&next.opcode) {
                    if let (Some(crate::bytecode::ConstantValue::String(text)), Some((_, callee, _))) =
                        (world.constant(idx), world.member_reference(u16::from_be_bytes([next.operands[0], next.operands[1]])))
                    {
                        if callee == "equals" { if let Some(b) = biome_id(&text) { biomes.push(b.to_owned()); } }
                    }
                }
            }
        }
        if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() && !builders.is_empty() {
            eprintln!("rule {} builders={:?} dims={:?} surface={}", m.name, builders, branches.get(&m.name), dimension_of.contains_key(&m.name));
        }
        let dimension = dimension_of.get(&m.name).copied().unwrap_or("#minecraft:is_overworld");
        for (class, method) in builders {
            let dims = branches.get(&m.name).cloned().unwrap_or_default();
            let base_world = dims.is_empty() || dimension_of.contains_key(&m.name);
            // Several add* methods can drive one builder (addGenericDungeon, addD4GenericDungeon, ...): merge them.
            let rule = Rule { chance: chance.unwrap_or(200).clamp(1, 5000), biomes: biomes.clone(), dimension, dims, base_world };
            match rules.entry(format!("{class}.{method}")) {
                std::collections::btree_map::Entry::Occupied(mut e) => {
                    let old = e.get_mut();
                    old.dims.extend(rule.dims);
                    old.base_world |= rule.base_world && dimension_of.contains_key(&m.name);
                    old.chance = old.chance.min(rule.chance);
                }
                std::collections::btree_map::Entry::Vacant(e) => { e.insert(rule); }
            }
        }
    }
    rules
}

/// Runs every parameterless OreSpawn builder and bakes the ones that complete.
pub fn recover_code_structures(index: &CompiledRegistryIndex, mod_id: &str) -> Vec<CodeStructure> {
    let rules = placement_rules(index);
    let loot = crate::source::forge::v1_7_10::worldgen::chest_loot::LootIndex::scan(index, mod_id);
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut tasks: Vec<(&'static str, String)> = Vec::new();
    for class in BUILDER_CLASSES {
        let Some(info) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(class))) else { continue };
        for method in info.methods.iter()
            .filter(|m| (m.name.starts_with("make") || m.name == "buildBasiliskMaze") && m.descriptor == "(Lnet/minecraft/world/World;III)V")
            .map(|m| m.name.clone()) {
            tasks.push((class, method));
        }
    }
    // Recording and baking a builder is independent per method, so the slow part runs on every core; the results
    // are folded back in the original order below so names, loot and duplicates resolve exactly as before.
    let baked: Vec<Option<(Option<crate::source::forge::v1_7_10::worldgen::chest_loot::LootTable>, Option<(Vec<u8>, (i32, i32, i32), (i32, i32, i32))>)>> = {
        use rayon::prelude::*;
        tasks.par_iter().map(|(class, method)| {
            let Some(mut recorded) = record_structure_builder(index, class, method, &[]) else {
                if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[structure-unrecorded] {class}.{method}"); }
                return None;
            };
            let name = structure_name(class, method);
            let table = loot.table_for(class, method);
            register_lists(&loot, class, &recorded);
            if table.is_some() { recorded.loot = Some(format!("{mod_id}:chests/{name}")); }
            let result = bake(index, mod_id, &recorded, None);
            if result.is_none() && std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[structure-unbaked] {class}.{method}"); }
            Some((table, result))
        }).collect()
    };
    for ((class, method), result) in tasks.into_iter().zip(baked) {
        {
            let Some((table, baked)) = result else { continue };
            let name = structure_name(class, &method);
            if let Some(table) = table {
                STRUCTURE_LOOT.lock().unwrap().insert(name.clone(), table);
            }
            let Some((nbt, size, origin_offset)) = baked else { continue };
            if !seen.insert(name.clone()) { continue; }
            let rule = rules.get(&format!("{class}.{method}"));
            let (biomes, tag) = match rule {
                Some(r) if r.biomes.len() > 0 && r.dimension == "#minecraft:is_overworld" => (r.biomes.clone(), None),
                Some(r) => (Vec::new(), Some(r.dimension.to_owned())),
                None => (Vec::new(), None),
            };
            out.push(CodeStructure {
                name, class: class.to_owned(), method,
                // A first `nextInt(2..8)` is a sub-roll rather than the chunk gate; keep those rare.
                // Non-overworld builders (Ruby, Nightmare) wait for their dimension's own generator.
                chance: if class != "GenericDungeon" && rule.map(|r| r.dims.is_empty()).unwrap_or(true) { 0 } else {
                    rule.map(|r| STRUCTURE_RARITY * if r.chance < 25 { 250 } else { r.chance }).unwrap_or(0)
                },
                biomes, biome_tag: tag, size, origin_offset, provider: None, dims: rule.map(|r| r.dims.iter().cloned().collect()).unwrap_or_default(), base_world: rule.map(|r| r.base_world).unwrap_or(true), shared_with: Vec::new(), as_structure: true, nbt: vec![nbt],
            });
        }
    }
    // The challenge dungeons (enormous castles) roll a random level 1-6 per build, which sets how many floors they
    // get. One recording would freeze a single height, so record one per level and weight the low levels higher:
    // level 1 appears six times as often as level 6.
    for s in out.iter_mut().filter(|s| s.method == "makeEnormousCastle" || s.method == "makeEnormousCastleQ") {
        use rayon::prelude::*;
        let class = s.class.clone();
        let method = s.method.clone();
        let has_loot = STRUCTURE_LOOT.lock().unwrap().contains_key(&s.name);
        let loot_name = format!("{mod_id}:chests/{}", s.name);
        let tries: Vec<((i32, i32, i32), Vec<u8>, (i32, i32, i32))> = (1u64..=48).into_par_iter().filter_map(|seed| {
            let mut recorded = crate::source::forge::common::worldgen::fixed_placements::record_builder(index, &class, &method, seed * 7919, &[], false)?;
            if has_loot { recorded.loot = Some(loot_name.clone()); }
            register_lists(&loot, &class, &recorded);
            let (nbt, size, offset) = bake(index, mod_id, &recorded, None)?;
            Some((size, nbt, offset))
        }).collect();
        let mut by_height: BTreeMap<i32, (Vec<u8>, (i32, i32, i32))> = BTreeMap::new();
        let (mut max_x, mut max_z) = (s.size.0, s.size.2);
        for (size, nbt, offset) in tries { max_x = max_x.max(size.0); max_z = max_z.max(size.2); by_height.entry(size.1).or_insert((nbt, offset)); }
        if by_height.len() < 2 { continue; }
        let (heights, levels): (Vec<_>, Vec<_>) = by_height.into_iter().take(6).map(|(h, v)| (h, v)).unzip();
        let count = levels.len();
        let mut nbt = Vec::new();
        for (rank, (bytes, _)) in levels.iter().enumerate() { for _ in 0..(count - rank) { nbt.push(bytes.clone()); } }
        s.origin_offset = levels[0].1;
        s.size = (max_x, *heights.last().unwrap(), max_z);
        s.nbt = nbt;
    }
    out
}

/// Custom-dimension suffixes whose `generate` branch calls `OreSpawnWorld.addVeggies`.
/// Returns the suffix used by OreSpawn's provider class naming convention.
///
/// This mapping belongs to the OreSpawn adapter; generic dimension conversion
/// must not assume the OreSpawn provider prefix.
pub fn provider_suffix(provider_class: &str) -> &str {
    provider_class
        .rsplit('/')
        .next()
        .unwrap_or(provider_class)
        .trim_start_matches("WorldProviderOreSpawn")
}

/// Checks whether the generated OreSpawn block registry contains the Duplicator log.
pub fn has_duplicator_block(output_root: &Path, package: &str) -> bool {
    let path = output_root
        .join("src/main/java")
        .join(package.replace('.', "/"))
        .join("registry/ModBlocks.java");
    fs::read_to_string(path).is_ok_and(|text| text.contains("\"orespawn_duplicatorlog\""))
}

pub fn veggie_dimension_suffixes(index: &CompiledRegistryIndex) -> Vec<String> {
    let Some(world) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some("OreSpawnWorld"))) else { return Vec::new() };
    let found: Vec<String> = dimension_branches(world).get("addVeggies").map(|s| s.iter().cloned().collect()).unwrap_or_default();
    if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("veggie dims {found:?}"); }
    found
}

/// Utopia-style giant trees: `OreSpawnWorld.addHugeTree` rolls one of three builders on the Magic
/// Apple item (square, circular, round) with random type/radius. The builders take block arguments, so
/// each style is recorded for several type/radius/seed combinations and mixed as variants.
pub fn recover_huge_trees(index: &CompiledRegistryIndex, mod_id: &str) -> Vec<CodeStructure> {
    let Some(world) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some("OreSpawnWorld"))) else { return Vec::new() };
    let Some(dims) = dimension_branches(world).get("addHugeTree").cloned() else { return Vec::new() };
    let class = "ItemMagicApple";
    // (method, style name, share of the 1-in-50 chunk roll in percent); the styles are independent of each other.
    use rayon::prelude::*;
    let styles = [("MakeBigSquareTree", "square", 25), ("MakeBigCircularTree", "circular", 60), ("MakeBigRoundTree", "round", 15)];
    let built: Vec<Option<CodeStructure>> = styles.par_iter().map(|&(method, style, percent)| {
        let mut jobs: Vec<(i32, i32, &str, u64)> = Vec::new();
        let mut seed = 7000u64;
        for tree_type in 0..4 {
            for radius in [4, 5, 6] {
                for leaf in ["field_150362_t", "os:MyAppleLeaves"] {
                    // Apple leaves only decorate the non-jungle types, rarely: keep them to one radius.
                    if leaf.starts_with("os:") && (tree_type == 3 || radius != 6) { continue; }
                    seed += 7919;
                    jobs.push((tree_type, radius, leaf, seed));
                }
            }
        }
        // Each recording is an independent interpreter run, so they spread across cores; order is kept.
        let mut runs: Vec<Recorded> = {
            use rayon::prelude::*;
            jobs.par_iter().filter_map(|&(tree_type, radius, leaf, seed)| {
                // ints: x y z, tree_type, radius; booleans: no chests or critters; Round has none.
                let ints = [0, 0, 0, tree_type, radius, 1];
                crate::source::forge::common::worldgen::fixed_placements::record_tree_method(index, class, method, &ints, &["field_150364_r", leaf, "field_150341_Y"], seed)
            }).collect::<Vec<_>>()
        };
        // Roots only reach a few blocks below the grass line; the original filled until stone.
        for r in &mut runs { r.blocks.retain(|(_, y, _), _| *y >= -4); }
        let lo = runs.iter().filter_map(kept_min).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.min(b.2)))?;
        let baked: Vec<_> = {
            use rayon::prelude::*;
            runs.par_iter().filter_map(|r| bake(index, mod_id, r, Some(lo))).collect()
        };
        if baked.is_empty() { return None; }
        let size = baked.iter().fold((0, 0, 0), |a, b| (a.0.max(b.1.0), a.1.max(b.1.1), a.2.max(b.1.2)));
        Some(CodeStructure {
            name: format!("huge_tree_{style}"), class: class.to_owned(), method: method.to_owned(),
            chance: 50 * 100 / percent, biomes: Vec::new(), biome_tag: None, size, origin_offset: lo,
            provider: None, dims: dims.iter().cloned().collect(), base_world: false, shared_with: Vec::new(), as_structure: false,
            nbt: baked.into_iter().map(|b| b.0).collect(),
        })
    }).collect();
    let mut out: Vec<CodeStructure> = built.into_iter().flatten().collect();
    // The gem trees: a 1% branch of the original roll (about one per 5000 chunks, so rare enough to be missed).
    // They are built out of gold/emerald/diamond or obsidian/ruby/amethyst blocks with `tree_type` -1.
    let gem_sets: [(&str, [&str; 3]); 2] = [
        ("gem_gold", ["field_150340_R", "field_150475_bE", "field_150484_ah"]),
        ("gem_ruby", ["field_150343_Z", "os:MyBlockRubyBlock", "os:MyBlockAmethystBlock"]),
    ];
    for (style, blocks) in gem_sets {
        let runs: Vec<Recorded> = (0..2u64).into_par_iter().filter_map(|k| {
            let ints = [0, 0, 0, -1, 6, 1];
            crate::source::forge::common::worldgen::fixed_placements::record_tree_method(index, class, "MakeBigSquareTree", &ints, &blocks, 9100 + k * 7919)
        }).collect();
        // Recordings with tree_type -1 also carry stray far-away writes; a radius-6 tree stays inside this box.
        let runs: Vec<Recorded> = runs.into_iter().map(|mut r| { r.blocks.retain(|(x, y, z), _| *y >= -4 && *y <= 160 && x.abs() <= 30 && z.abs() <= 30); r }).collect();
        if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[gem] {style}: {} runs, blocks {:?} lo {:?} hi {:?}", runs.len(), runs.iter().map(|r| r.blocks.len()).collect::<Vec<_>>(), runs.iter().filter_map(kept_min).next(), runs.first().map(|r| (r.blocks.keys().map(|p| p.0).max(), r.blocks.keys().map(|p| p.1).max(), r.blocks.keys().map(|p| p.2).max()))); }
        let Some(lo) = runs.iter().filter_map(kept_min).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.min(b.2))) else { continue };
        // The original dropped The King (gold tree) or The Queen (ruby tree) at the foot of the trunk when it grew.
        let boss = if style == "gem_gold" { "the_king" } else { "the_queen" };
        let baked: Vec<_> = runs.iter().filter_map(|r| {
            let (nbt, size, off) = bake(index, mod_id, r, Some(lo))?;
            // The boss stands on top of the crown, above the highest block near the trunk's axis.
            let top = r.blocks.iter().filter(|(p, (k, _))| p.0.abs() <= 1 && p.2.abs() <= 1 && !is_air(k)).map(|(p, _)| p.1).max().unwrap_or(4) + 1;
            let nbt = add_template_entity(&nbt, &format!("{mod_id}:{boss}"), (0 - lo.0, top - lo.1, 0 - lo.2))?;
            Some((nbt, size, off))
        }).collect();
        if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[gem] {style}: {} baked", baked.len()); }
        if baked.is_empty() { continue; }
        let size = baked.iter().fold((0, 0, 0), |a, b| (a.0.max(b.1.0), a.1.max(b.1.1), a.2.max(b.1.2)));
        out.push(CodeStructure {
            name: format!("huge_tree_{style}"), class: class.to_owned(), method: "MakeBigSquareTree".to_owned(),
            // Rare: the original roll was about 1 in 5000 trees; each style gets 1-in-9000 chunks.
            chance: 40000, biomes: Vec::new(), biome_tag: None, size, origin_offset: lo,
            provider: None, dims: dims.iter().cloned().collect(), base_world: false, shared_with: Vec::new(), as_structure: false,
            nbt: baked.into_iter().map(|b| b.0).collect(),
        });
    }
    out
}

const TREE_PROVIDERS: [&str; 3] = ["ChunkProviderOreSpawn4", "ChunkProviderOreSpawn5", "ChunkProviderOreSpawn6"];
const TREE_VARIANTS: u64 = 6;

/// Records the chunk providers' tree builders under several seeds, so the generated world mixes
/// a handful of pre-baked shapes instead of running block-by-block code at generation time.
pub fn recover_provider_trees(index: &CompiledRegistryIndex, mod_id: &str) -> Vec<CodeStructure> {
    let loot = crate::source::forge::v1_7_10::worldgen::chest_loot::LootIndex::scan(index, mod_id);
    let mut out: Vec<CodeStructure> = Vec::new();
    for provider in TREE_PROVIDERS {
        let Some(class) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(provider))) else { continue };
        let methods: Vec<String> = class.methods.iter()
            .filter(|m| m.descriptor == "(Lnet/minecraft/world/World;IIILnet/minecraft/world/chunk/Chunk;)V"
                && (m.name == "ScragglyTreeWithBranches" || m.name.ends_with("CrystalTree") || m.name == "ScragglyCrystalTreeWithBranches"))
            .map(|m| m.name.clone()).collect();
        for method in methods {
            let runs: Vec<Recorded> = {
                use rayon::prelude::*;
                (0..TREE_VARIANTS).into_par_iter()
                    .filter_map(|k| crate::source::forge::common::worldgen::fixed_placements::record_builder(index, provider, &method, 1000 + k * 7919, &[], true))
                    .collect()
            };
            let Some(lo) = runs.iter().filter_map(kept_min)
                .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.min(b.2))) else { continue };
            let name = format!("tree_{}", snake(&method));
            // Trees that place a chest use the lists of the helper they call (e.g. Trees.addSomething).
            let table = loot.table_for(provider, &method);
            let runs: Vec<Recorded> = runs.into_iter().map(|mut r| {
                if table.is_some() { r.loot = Some(format!("{mod_id}:chests/{name}")); }
                r
            }).collect();
            let baked: Vec<_> = runs.iter().filter_map(|r| bake(index, mod_id, r, Some(lo))).collect();
            if baked.is_empty() { continue; }
            if let Some(table) = table { STRUCTURE_LOOT.lock().unwrap().insert(name.clone(), table); }
            // The same tree code ships in several providers; share one set of templates.
            if let Some(existing) = out.iter_mut().find(|s| s.name == name && s.provider.is_some()) {
                existing.shared_with.push(provider.to_owned());
                continue;
            }
            let size = baked.iter().fold((0, 0, 0), |a, b| (a.0.max(b.1.0), a.1.max(b.1.1), a.2.max(b.1.2)));
            out.push(CodeStructure {
                name, class: provider.to_owned(), method, chance: 0, biomes: Vec::new(), biome_tag: None,
                size, origin_offset: lo, provider: Some(provider.to_owned()), dims: Vec::new(), base_world: false, shared_with: Vec::new(), as_structure: false,
                nbt: baked.into_iter().map(|b| b.0).collect(),
            });
        }
    }
    out
}

impl CodeStructure {
    pub fn variants(&self) -> usize { self.nbt.len() }
}

fn feature_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ConcurrentLinkedQueue;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.levelgen.feature.FeaturePlaceContext;
import net.minecraft.world.level.levelgen.feature.configurations.FeatureConfiguration;
import net.minecraft.world.level.levelgen.structure.BoundingBox;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.minecraft.world.level.saveddata.SavedData;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.ChunkEvent;
import net.neoforged.neoforge.event.tick.LevelTickEvent;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/**
 * Places a baked code-built legacy structure template; offsets come from the template recorder.
 * Feature placement may only touch the chunks around the one being generated, so the part of a large
 * template outside that area is queued and placed chunk by chunk as the neighbouring chunks load.
 */
public class CodeStructureFeature extends Feature<CodeStructureFeature.Config> {{
    public record Config(String template, int variants, int offsetX, int offsetY, int offsetZ) implements FeatureConfiguration {{
        public static final Codec<Config> CODEC = RecordCodecBuilder.create(i -> i.group(
            Codec.STRING.fieldOf("template").forGetter(Config::template),
            Codec.INT.fieldOf("variants").forGetter(Config::variants),
            Codec.INT.fieldOf("offset_x").forGetter(Config::offsetX),
            Codec.INT.fieldOf("offset_y").forGetter(Config::offsetY),
            Codec.INT.fieldOf("offset_z").forGetter(Config::offsetZ)
        ).apply(i, Config::new));
    }}

    private static final DeferredRegister<Feature<?>> FEATURES = DeferredRegister.create(Registries.FEATURE, "{mod_id}");
    public static final DeferredHolder<Feature<?>, CodeStructureFeature> TYPE =
        FEATURES.register("code_structure", () -> new CodeStructureFeature(Config.CODEC));

    public static void register(IEventBus bus) {{
        FEATURES.register(bus);
        NeoForge.EVENT_BUS.addListener(CodeStructureFeature::onLevelTick);
        NeoForge.EVENT_BUS.addListener(CodeStructureFeature::onChunkLoad);
    }}

    public CodeStructureFeature(Codec<Config> codec) {{
        super(codec);
    }}

    /** A template whose far parts are still waiting for their chunks. */
    private static final class Entry {{
        final String id;
        final BlockPos origin;
        final long seed;
        final int minCx, maxCx, minCz, maxCz;
        final Set<Long> done = new HashSet<>();

        Entry(String id, BlockPos origin, long seed, int minCx, int maxCx, int minCz, int maxCz) {{
            this.id = id; this.origin = origin; this.seed = seed;
            this.minCx = minCx; this.maxCx = maxCx; this.minCz = minCz; this.maxCz = maxCz;
        }}

        boolean covers(int cx, int cz) {{ return cx >= minCx && cx <= maxCx && cz >= minCz && cz <= maxCz; }}
        int total() {{ return (maxCx - minCx + 1) * (maxCz - minCz + 1); }}
    }}

    private record Fresh(ServerLevel level, Entry entry) {{}}
    private static final ConcurrentLinkedQueue<Fresh> FRESH = new ConcurrentLinkedQueue<>();

    private static final class Pending extends SavedData {{
        final List<Entry> entries = new ArrayList<>();

        static Pending get(ServerLevel level) {{
            return level.getDataStorage().computeIfAbsent(new SavedData.Factory<>(Pending::new, Pending::load, null), "{mod_id}_pending_structures");
        }}

        static Pending load(CompoundTag tag, HolderLookup.Provider registries) {{
            Pending pending = new Pending();
            ListTag list = tag.getList("entries", 10);
            for (int i = 0; i < list.size(); i++) {{
                CompoundTag t = list.getCompound(i);
                Entry e = new Entry(t.getString("id"), new BlockPos(t.getInt("x"), t.getInt("y"), t.getInt("z")), t.getLong("seed"),
                    t.getInt("minCx"), t.getInt("maxCx"), t.getInt("minCz"), t.getInt("maxCz"));
                for (long v : t.getLongArray("done")) e.done.add(v);
                pending.entries.add(e);
            }}
            return pending;
        }}

        @Override
        public CompoundTag save(CompoundTag tag, HolderLookup.Provider registries) {{
            ListTag list = new ListTag();
            for (Entry e : entries) {{
                CompoundTag t = new CompoundTag();
                t.putString("id", e.id);
                t.putInt("x", e.origin.getX()); t.putInt("y", e.origin.getY()); t.putInt("z", e.origin.getZ());
                t.putLong("seed", e.seed);
                t.putInt("minCx", e.minCx); t.putInt("maxCx", e.maxCx); t.putInt("minCz", e.minCz); t.putInt("maxCz", e.maxCz);
                t.putLongArray("done", e.done.stream().mapToLong(Long::longValue).toArray());
                list.add(t);
            }}
            tag.put("entries", list);
            return tag;
        }}
    }}

    private static void fill(ServerLevel level, Pending pending, int cx, int cz) {{
        if (!level.hasChunk(cx, cz)) return;
        Iterator<Entry> it = pending.entries.iterator();
        while (it.hasNext()) {{
            Entry e = it.next();
            long key = ChunkPos.asLong(cx, cz);
            if (e.covers(cx, cz) && !e.done.contains(key)) {{
                var template = level.getServer().getStructureManager().get(ResourceLocation.parse(e.id)).orElse(null);
                if (template != null) {{
                    BoundingBox clip = new BoundingBox(cx << 4, level.getMinBuildHeight(), cz << 4,
                        (cx << 4) + 15, level.getMaxBuildHeight() - 1, (cz << 4) + 15);
                    template.placeInWorld(level, e.origin, e.origin,
                        new StructurePlaceSettings().setIgnoreEntities(true).setBoundingBox(clip), RandomSource.create(e.seed), 2);
                }}
                e.done.add(key);
                pending.setDirty();
            }}
            if (e.done.size() >= e.total()) {{
                it.remove();
                pending.setDirty();
            }}
        }}
    }}

    private record Loaded(ServerLevel level, int x, int z) {{}}

    private static final java.util.Queue<Loaded> LOADED = new ConcurrentLinkedQueue<>();

    private static void onLevelTick(LevelTickEvent.Post event) {{
        if (event.getLevel() instanceof ServerLevel loadedLevel && !LOADED.isEmpty()) {{
            List<Loaded> other = new ArrayList<>();
            Loaded loaded;
            int handled = 0;
            while (handled < 16 && (loaded = LOADED.poll()) != null) {{
                if (loaded.level() != loadedLevel) {{ other.add(loaded); continue; }}
                handled++;
                fill(loadedLevel, Pending.get(loadedLevel), loaded.x(), loaded.z());
            }}
            LOADED.addAll(other);
        }}
        if (!(event.getLevel() instanceof ServerLevel level) || FRESH.isEmpty()) return;
        Pending pending = Pending.get(level);
        List<Fresh> keep = new ArrayList<>();
        Fresh fresh;
        while ((fresh = FRESH.poll()) != null) {{
            if (fresh.level() != level) {{ keep.add(fresh); continue; }}
            Entry e = fresh.entry();
            pending.entries.add(e);
            pending.setDirty();
            for (int cx = e.minCx; cx <= e.maxCx; cx++) {{
                for (int cz = e.minCz; cz <= e.maxCz; cz++) {{
                    fill(level, pending, cx, cz);
                }}
            }}
        }}
        FRESH.addAll(keep);
    }}

    private static void onChunkLoad(ChunkEvent.Load event) {{
        if (!(event.getLevel() instanceof ServerLevel level)) return;
        ChunkPos pos = event.getChunk().getPos();
        Pending pending = Pending.get(level);
        if (pending.entries.isEmpty()) return;
        // Queued, not executed: MinecraftServer.execute runs inline while the server waits on a chunk, which can deadlock.
        LOADED.add(new Loaded(level, pos.x, pos.z));
    }}

    @Override
    public boolean place(FeaturePlaceContext<Config> context) {{
        long slowStart = System.nanoTime();
        boolean result = placeTimed(context);
        long slowMs = (System.nanoTime() - slowStart) / 1000000L;
        if (slowMs > 250) {{
            org.slf4j.LoggerFactory.getLogger("orespawn").warn("Slow worldgen feature {{}} took {{}} ms at {{}}", getClass().getSimpleName(), slowMs, context.origin());
        }}
        return result;
    }}

    private boolean placeTimed(FeaturePlaceContext<Config> context) {{
        Config config = context.config();
        ServerLevel level = context.level().getLevel();
        if (level.getServer() == null) return false;
        String id = config.variants() > 1
            ? config.template() + "_" + context.random().nextInt(config.variants())
            : config.template();
        var template = level.getServer().getStructureManager().get(ResourceLocation.parse(id)).orElse(null);
        if (template == null) return false;
        // Legacy builders receive the ground block's position, so the template sits one below the heightmap hit.
        BlockPos origin = context.origin().below().offset(config.offsetX(), config.offsetY(), config.offsetZ());
        // Flag 2 only (no neighbour or shape updates) keeps big templates cheap during chunk generation,
        // and clipping to the chunks this feature may touch stops it from loading neighbours.
        ChunkPos chunk = new ChunkPos(context.origin());
        BoundingBox clip = new BoundingBox(chunk.getMinBlockX() - 16, level.getMinBuildHeight(), chunk.getMinBlockZ() - 16,
            chunk.getMaxBlockX() + 16, level.getMaxBuildHeight() - 1, chunk.getMaxBlockZ() + 16);
        long seed = context.random().nextLong();
        StructurePlaceSettings settings = new StructurePlaceSettings().setIgnoreEntities(true);
        BoundingBox full = template.getBoundingBox(settings, origin);
        boolean placed = template.placeInWorld(context.level(), origin, origin,
            new StructurePlaceSettings().setIgnoreEntities(false).setBoundingBox(clip), RandomSource.create(seed), 2);
        int minCx = full.minX() >> 4, maxCx = full.maxX() >> 4, minCz = full.minZ() >> 4, maxCz = full.maxZ() >> 4;
        if (minCx < chunk.x - 1 || maxCx > chunk.x + 1 || minCz < chunk.z - 1 || maxCz > chunk.z + 1) {{
            Entry entry = new Entry(id, origin, seed, minCx, maxCx, minCz, maxCz);
            for (int cx = chunk.x - 1; cx <= chunk.x + 1; cx++) {{
                for (int cz = chunk.z - 1; cz <= chunk.z + 1; cz++) {{
                    entry.done.add(ChunkPos.asLong(cx, cz));
                }}
            }}
            FRESH.add(new Fresh(level, entry));
        }}
        return placed;
    }}
}}
"#)
}


fn structure_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import java.util.Optional;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.ServerLevelAccessor;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.structure.BoundingBox;
import net.minecraft.world.level.levelgen.structure.Structure;
import net.minecraft.world.level.levelgen.structure.StructureType;
import net.minecraft.world.level.levelgen.structure.TemplateStructurePiece;
import net.minecraft.world.level.levelgen.structure.pieces.StructurePieceType;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.minecraft.world.level.levelgen.structure.pieces.StructurePieceSerializationContext;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplateManager;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/**
 * A real Structure (locatable, `/place structure`, structure sets) that stamps one baked code-built legacy
 * template. Chunk-crossing is handled by the structure system itself: every chunk places its slice of the piece.
 */
public class CodeTemplateStructure extends Structure {{
    public static final MapCodec<CodeTemplateStructure> CODEC = RecordCodecBuilder.mapCodec(i -> i.group(
        settingsCodec(i),
        Codec.STRING.fieldOf("template").forGetter(s -> s.template),
        Codec.INT.fieldOf("variants").forGetter(s -> s.variants),
        Codec.INT.fieldOf("offset_x").forGetter(s -> s.offsetX),
        Codec.INT.fieldOf("offset_y").forGetter(s -> s.offsetY),
        Codec.INT.fieldOf("offset_z").forGetter(s -> s.offsetZ)
    ).apply(i, CodeTemplateStructure::new));

    private static final DeferredRegister<StructureType<?>> TYPES = DeferredRegister.create(Registries.STRUCTURE_TYPE, "{mod_id}");
    private static final DeferredRegister<StructurePieceType> PIECES = DeferredRegister.create(Registries.STRUCTURE_PIECE, "{mod_id}");
    public static final DeferredHolder<StructureType<?>, StructureType<CodeTemplateStructure>> TYPE =
        TYPES.register("code_template", () -> () -> CODEC);
    public static final DeferredHolder<StructurePieceType, StructurePieceType> PIECE =
        PIECES.register("code_template", () -> (StructurePieceType) (ctx, tag) -> new Piece(ctx, tag));

    public static void register(IEventBus bus) {{
        TYPES.register(bus);
        PIECES.register(bus);
        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(CodeTemplateStructure::onChunkLoad);
    }}

    /** Chunk/piece pairs that the structure system actually stamped this session. */
    private static final java.util.Set<Long> PLACED = java.util.concurrent.ConcurrentHashMap.newKeySet();

    /**
     * Safety net: in some chunks inside a big template the structure system never calls the piece (the chunk keeps
     * plain terrain). A new chunk that intersects a known piece but was never stamped is stamped here, one tick later.
     */
    private static void onChunkLoad(net.neoforged.neoforge.event.level.ChunkEvent.Load event) {{
        if (!(event.getLevel() instanceof net.minecraft.server.level.ServerLevel level) || !event.isNewChunk()) return;
        ChunkPos cp = event.getChunk().getPos();
        level.getServer().execute(() -> heal(level, cp));
    }}

    private static void heal(net.minecraft.server.level.ServerLevel level, ChunkPos cp) {{
        if (!level.hasChunk(cp.x, cp.z)) return;
        if (PLACED.size() > 400000) PLACED.clear();
        java.util.Set<net.minecraft.world.level.levelgen.structure.StructureStart> starts = new java.util.LinkedHashSet<>(
            level.structureManager().startsForStructure(cp, s -> s instanceof CodeTemplateStructure));
        for (int dx = -4; dx <= 4; dx++) {{
            for (int dz = -4; dz <= 4; dz++) {{
                var neighbour = level.getChunkSource().getChunkNow(cp.x + dx, cp.z + dz);
                if (neighbour == null) continue;
                for (var entry : neighbour.getAllStarts().entrySet()) {{
                    if (entry.getKey() instanceof CodeTemplateStructure && entry.getValue().isValid()) starts.add(entry.getValue());
                }}
            }}
        }}
        if (starts.isEmpty()) return;
        BoundingBox box = new BoundingBox(cp.getMinBlockX(), level.getMinBuildHeight() + 1, cp.getMinBlockZ(), cp.getMaxBlockX(), level.getMaxBuildHeight() - 1, cp.getMaxBlockZ());
        for (var start : starts) {{
            var pieces = start.getPieces();
            if (pieces.isEmpty()) continue;
            BoundingBox first = pieces.get(0).getBoundingBox();
            BlockPos pivot = new BlockPos(first.getCenter().getX(), first.minY(), first.getCenter().getZ());
            for (var piece : pieces) {{
                if (piece instanceof Piece p && p.getBoundingBox().intersects(box) && !PLACED.contains(p.placeKey(cp))) {{
                    p.postProcess(level, level.structureManager(), level.getChunkSource().getGenerator(), RandomSource.create(cp.toLong()), box, cp, pivot);
                }}
            }}
        }}
    }}

    private final String template;
    private final int variants, offsetX, offsetY, offsetZ;

    public CodeTemplateStructure(StructureSettings settings, String template, int variants, int offsetX, int offsetY, int offsetZ) {{
        super(settings);
        this.template = template;
        this.variants = variants;
        this.offsetX = offsetX;
        this.offsetY = offsetY;
        this.offsetZ = offsetZ;
    }}

    @Override
    protected Optional<GenerationStub> findGenerationPoint(GenerationContext context) {{
        ChunkPos chunk = context.chunkPos();
        RandomSource random = context.random();
        int x = chunk.getMinBlockX() + random.nextInt(16);
        int z = chunk.getMinBlockZ() + random.nextInt(16);
        int y = context.chunkGenerator().getFirstOccupiedHeight(x, z, Heightmap.Types.WORLD_SURFACE_WG, context.heightAccessor(), context.randomState());
        if (y <= context.heightAccessor().getMinBuildHeight() + 1) return Optional.empty();
        String id = variants > 1 ? template + "_" + random.nextInt(variants) : template;
        ResourceLocation location = ResourceLocation.parse(id);
        // Legacy builders receive the ground block's position, so the template sits one below the heightmap hit.
        BlockPos origin = new BlockPos(x, y, z).below().offset(offsetX, offsetY, offsetZ);
        StructureTemplateManager manager = context.structureTemplateManager();
        if (manager.get(location).isEmpty()) return Optional.empty();
        return Optional.of(new GenerationStub(origin, builder -> builder.addPiece(new Piece(manager, location, origin))));
    }}

    @Override
    public StructureType<?> type() {{
        return TYPE.get();
    }}

    public static final class Piece extends TemplateStructurePiece {{
        public Piece(StructureTemplateManager manager, ResourceLocation location, BlockPos origin) {{
            super(PIECE.get(), 0, manager, location, location.toString(), settings(), origin);
        }}

        public Piece(StructurePieceSerializationContext context, CompoundTag tag) {{
            super(PIECE.get(), tag, context.structureTemplateManager(), location -> settings());
        }}

        private static StructurePlaceSettings settings() {{
            return new StructurePlaceSettings().setIgnoreEntities(true);
        }}

        long placeKey(ChunkPos chunk) {{
            return this.templatePosition.asLong() * 31L + chunk.toLong();
        }}

        @Override
        public void postProcess(net.minecraft.world.level.WorldGenLevel level, net.minecraft.world.level.StructureManager manager, net.minecraft.world.level.chunk.ChunkGenerator generator, RandomSource random, BoundingBox box, ChunkPos chunkPos, BlockPos pivot) {{
            PLACED.add(placeKey(chunkPos));
            super.postProcess(level, manager, generator, random, box, chunkPos, pivot);
        }}

        @Override
        protected void handleDataMarker(String name, BlockPos pos, ServerLevelAccessor level, RandomSource random, BoundingBox box) {{
        }}
    }}
}}
"#)
}

pub fn write_code_structures(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    structures: &[CodeStructure],
    dim_biomes: &BTreeMap<String, String>,
) -> Result<Vec<String>> {
    if structures.is_empty() { return Ok(Vec::new()); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let worldgen_dir = java_root.join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    fs::write(worldgen_dir.join("CodeStructureFeature.java"), feature_java(package, mod_id))
        .context("writing CodeStructureFeature.java")?;

    let any_structure = structures.iter().any(|s| s.as_structure && s.chance > 0);
    if any_structure {
        fs::write(worldgen_dir.join("CodeTemplateStructure.java"), structure_java(package, mod_id))
            .context("writing CodeTemplateStructure.java")?;
    }
    let entrypoint = java_root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entrypoint).with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.CodeStructureFeature;\n");
    if !entry.contains(&import) {
        let marker = format!("package {package};\n");
        entry = entry.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("CodeStructureFeature.register(modEventBus);") {
        if !entry.contains(constructor) { anyhow::bail!("NeoForgeMod constructor marker was not found"); }
        entry = entry.replacen(constructor, &format!("{constructor}\n        CodeStructureFeature.register(modEventBus);"), 1);
    }
    if any_structure {
        let import = format!("import {package}.worldgen.CodeTemplateStructure;\n");
        if !entry.contains(&import) {
            let marker = format!("package {package};\n");
            entry = entry.replacen(&marker, &format!("{marker}\n{import}"), 1);
        }
        if !entry.contains("CodeTemplateStructure.register(modEventBus);") {
            entry = entry.replacen("CodeStructureFeature.register(modEventBus);", "CodeStructureFeature.register(modEventBus);\n        CodeTemplateStructure.register(modEventBus);", 1);
        }
    }
    fs::write(&entrypoint, entry)?;

    let mut written = vec![
        format!("src/main/java/{}/worldgen/CodeStructureFeature.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ];
    if any_structure { written.push(format!("src/main/java/{}/worldgen/CodeTemplateStructure.java", package.replace('.', "/"))); }
    let feature_type = format!("{mod_id}:code_structure");
    // Custom-dimension structures share one structure set per dimension: each random_spread cell holds exactly one
    // structure (weighted by the original per-chunk odds), so structures from different sets cannot pile up.
    let merged_dims = merged_dimension_groups(structures, dim_biomes);
    for s in structures {
        let mut files: Vec<(String, Vec<u8>)> = if s.nbt.len() == 1 {
            vec![(format!("data/{mod_id}/structure/code/{}.nbt", s.name), s.nbt[0].clone())]
        } else {
            s.nbt.iter().enumerate().map(|(k, n)| (format!("data/{mod_id}/structure/code/{}_{k}.nbt", s.name), n.clone())).collect()
        };
        if s.chance > 0 {
            let mut targets: Vec<String> = s.dims.iter().filter_map(|d| dim_biomes.get(d).cloned()).collect();
            if s.base_world || targets.is_empty() {
                match (&s.biome_tag, s.biomes.is_empty()) {
                    (Some(tag), _) => targets.push(tag.clone()),
                    (None, false) => targets.extend(s.biomes.iter().cloned()),
                    (None, true) => targets.push("#minecraft:is_overworld".to_owned()),
                }
            }
            // A biome list cannot hold tags, so mixed targets go through a biome tag of our own.
            let biomes = if targets.len() == 1 {
                json!(targets[0])
            } else if targets.iter().all(|t| !t.starts_with('#')) {
                json!(targets)
            } else {
                let relative = format!("data/{mod_id}/tags/worldgen/biome/code_{}.json", s.name);
                let path = resources_root.join(&relative);
                if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
                fs::write(&path, serde_json::to_vec_pretty(&json!({ "values": targets }))?)?;
                written.push(relative);
                json!(format!("#{mod_id}:code_{}", s.name))
            };
            if s.as_structure {
                let structure = json!({
                    "type": format!("{mod_id}:code_template"), "biomes": biomes, "step": "surface_structures",
                    "spawn_overrides": {}, "terrain_adaptation": "none",
                    "template": format!("{mod_id}:code/{}", s.name), "variants": s.nbt.len(),
                    "offset_x": s.origin_offset.0, "offset_y": s.origin_offset.1, "offset_z": s.origin_offset.2,
                });
                // The original rolled 1-in-`chance` per chunk; random_spread's density is one per spacing^2 chunks.
                let spacing = ((s.chance as f64).sqrt().round() as i32).max(2);
                let salt = s.name.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) & 0x7fff_ffff;
                let set = json!({ "structures": [{ "structure": format!("{mod_id}:code_{}", s.name), "weight": 1 }],
                    "placement": { "type": "minecraft:random_spread", "spacing": spacing, "separation": (spacing / 2).max(1), "salt": salt } });
                files.push((format!("data/{mod_id}/worldgen/structure/code_{}.json", s.name), serde_json::to_vec_pretty(&structure)?));
                if !is_merged_structure(s) {
                    files.push((format!("data/{mod_id}/worldgen/structure_set/code_{}.json", s.name), serde_json::to_vec_pretty(&set)?));
                }
            } else {
                let configured = json!({ "type": feature_type, "config": {
                "template": format!("{mod_id}:code/{}", s.name), "variants": s.nbt.len(),
                "offset_x": s.origin_offset.0, "offset_y": s.origin_offset.1, "offset_z": s.origin_offset.2,
            }});
            let placed = json!({ "feature": format!("{mod_id}:code_{}", s.name), "placement": [
                { "type": "minecraft:rarity_filter", "chance": s.chance },
                { "type": "minecraft:in_square" },
                { "type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE_WG" },
                { "type": "minecraft:biome" },
            ]});
            let modifier = json!({ "type": "neoforge:add_features", "biomes": biomes,
                "features": format!("{mod_id}:code_{}", s.name), "step": "surface_structures" });
            for (path, value) in [
                (format!("data/{mod_id}/worldgen/configured_feature/code_{}.json", s.name), configured),
                (format!("data/{mod_id}/worldgen/placed_feature/code_{}.json", s.name), placed),
                (format!("data/{mod_id}/neoforge/biome_modifier/code_{}.json", s.name), modifier),
            ] {
                files.push((path, serde_json::to_vec_pretty(&value)?));
            }
            }
        }
        if let Some(table) = STRUCTURE_LOOT.lock().unwrap().get(&s.name) {
            files.push((format!("data/{mod_id}/loot_table/chests/{}.json", s.name), serde_json::to_vec_pretty(&crate::source::forge::v1_7_10::worldgen::chest_loot::table_json(table))?));
        }
        for (relative, bytes) in files {
            let path = resources_root.join(&relative);
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&path, bytes)?;
            written.push(relative);
        }
    }
    for (dim, members) in &merged_dims {
        let density: f64 = members.iter().map(|(_, chance)| 1.0 / (*chance as f64)).sum();
        let spacing = ((1.0 / density).sqrt().round() as i32).max(3);
        let separation = ((spacing as f64 * 0.6).ceil() as i32).clamp(1, spacing - 1);
        let salt = dim.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) & 0x7fff_ffff;
        // The Islands generator rolled 1-in-100 per chunk (with a long cooldown after each build) and then picked
        // from a fixed table: challenge castles 3 of 19, the small dungeon 4 of 19, everything else 1 of 19 and the
        // cloud shark dungeon on its own 1-in-300.
        let islands = dim == "dim_islands";
        let (spacing, separation) = if islands { (12, 7) } else { (spacing, separation) };
        // Extreme (the mountain dimension) is meant to be mostly empty wilderness, so everything there is rarer.
        let (spacing, separation) = if dim.contains("extreme") { (spacing * 5, separation * 5) } else { (spacing, separation) };
        let entries: Vec<serde_json::Value> = members.iter().map(|(name, chance)| json!({
            "structure": format!("{mod_id}:code_{name}"),
            "weight": if islands {
                match name.as_str() { "enormous_castle" | "enormous_castle_q" => 8, "dungeon" => 20, "cloud_shark_dungeon" => 3, _ => 10 }
            } else { ((100000.0 / (*chance as f64)).round() as i64).max(1) },
        })).collect();
        let mut placement = json!({
            "type": "minecraft:random_spread", "spacing": spacing, "separation": separation, "salt": salt });
        // Keep clear of a dimension's own structure set (for example its villages) when one exists.
        let suffix = dim.strip_prefix("dim_").unwrap_or(dim);
        if let Ok(listing) = fs::read_dir(resources_root.join(format!("data/{mod_id}/worldgen/structure_set"))) {
            let other = listing.flatten().filter_map(|entry| entry.path().file_stem().and_then(|n| n.to_str()).map(str::to_owned))
                .find(|name| !name.starts_with("code_") && name.ends_with(suffix));
            if let Some(other) = other {
                placement["exclusion_zone"] = json!({ "other_set": format!("{mod_id}:{other}"), "chunk_count": 4 });
            }
        }
        let set = json!({ "structures": entries, "placement": placement });
        let relative = format!("data/{mod_id}/worldgen/structure_set/code_dim_{dim}.json");
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_vec_pretty(&set)?)?;
        written.push(relative);
    }
    for (key, items) in FIXED_LOOT.lock().unwrap().iter() {
        let relative = format!("data/{mod_id}/loot_table/chests/{key}.json");
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let pools: Vec<_> = items.iter().map(|item| serde_json::json!({ "rolls": 1, "entries": [{ "type": "minecraft:item", "name": item }] })).collect();
        fs::write(&path, serde_json::to_vec_pretty(&serde_json::json!({ "type": "minecraft:chest", "pools": pools }))?)?;
        written.push(relative);
    }
    for (key, table) in LIST_LOOT.lock().unwrap().iter() {
        let relative = format!("data/{mod_id}/loot_table/chests/{key}.json");
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_vec_pretty(&crate::source::forge::v1_7_10::worldgen::chest_loot::table_json(table))?)?;
        written.push(relative);
    }
    Ok(written)
}

fn is_merged_structure(s: &CodeStructure) -> bool {
    s.as_structure && s.chance > 0 && !s.dims.is_empty() && !s.base_world
}

/// Structures per custom dimension (keyed by the dimension's biome name without namespace) with their odds.
fn merged_dimension_groups(structures: &[CodeStructure], dim_biomes: &BTreeMap<String, String>) -> BTreeMap<String, Vec<(String, i32)>> {
    let mut groups: BTreeMap<String, Vec<(String, i32)>> = BTreeMap::new();
    for s in structures.iter().filter(|s| is_merged_structure(s)) {
        for dim in &s.dims {
            let Some(biome) = dim_biomes.get(dim) else { continue };
            let key = biome.rsplit(':').next().unwrap_or(biome).to_owned();
            let members = groups.entry(key).or_default();
            if !members.iter().any(|(name, _)| name == &s.name) { members.push((s.name.clone(), s.chance)); }
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_suffix_matches_orespawn_dimension_class_names() {
        assert_eq!(provider_suffix("xol/lostinfinity/WorldProviderOreSpawn6"), "6");
        assert_eq!(provider_suffix("WorldProviderOreSpawn"), "");
        assert_eq!(provider_suffix("other/Provider"), "Provider");
    }

    #[test]
    fn duplicator_detection_only_matches_the_generated_block_registry() {
        let output = tempfile::tempdir().unwrap();
        assert!(!has_duplicator_block(output.path(), "com.example"));

        let registry = output
            .path()
            .join("src/main/java/com/example/registry/ModBlocks.java");
        fs::create_dir_all(registry.parent().unwrap()).unwrap();
        fs::write(&registry, "register(\"example_block\");").unwrap();
        assert!(!has_duplicator_block(output.path(), "com.example"));

        fs::write(&registry, "register(\"orespawn_duplicatorlog\");").unwrap();
        assert!(has_duplicator_block(output.path(), "com.example"));
    }

    #[test]
    fn names_and_states_map() {
        assert_eq!(structure_name("GenericDungeon", "makeFrogPond"), "frog_pond");
        assert_eq!(structure_name("NightmareDungeon", "makeDungeon"), "nightmare_dungeon");
        let index = crate::discovery::compiled_registry::CompiledRegistryIndex::default();
        assert_eq!(
            crate::registries::block_ids::block_state_for_key(&index, "orespawn", "field_150406_ce", 14),
            "minecraft:red_terracotta"
        );
        assert_eq!(
            crate::registries::block_ids::block_state_for_key(&index, "orespawn", "field_150364_r", 4),
            "minecraft:oak_log[axis=x]"
        );
    }

    #[test]
    #[ignore = "needs the compiled OreSpawn jar tree"]
    fn orespawn_builders_bake() {
        let root = std::path::PathBuf::from(std::env::var("OS_COMPILED").expect("OS_COMPILED"));
        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&[root]).unwrap();
        let found = recover_code_structures(&index, "orespawn");
        for s in &found { eprintln!("{} chance={} dims={:?} base={} size={:?}", s.name, s.chance, s.dims, s.base_world, s.size); }
        assert!(found.len() > 10);
    }
}

#[cfg(test)]
mod tree_debug {
    #[test]
    #[ignore = "needs the compiled OreSpawn jar tree"]
    fn tall_crystal_tree_runs() {
        let root = std::path::PathBuf::from(std::env::var("OS_COMPILED").expect("OS_COMPILED"));
        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&[root]).unwrap();
        let _ = crate::source::forge::common::worldgen::fixed_placements::record_builder(&index, "ChunkProviderOreSpawn5", "TallCrystalTree", 1000, &[], true);
    }
}