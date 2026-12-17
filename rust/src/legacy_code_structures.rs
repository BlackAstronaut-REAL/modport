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
use crate::compiled_registry::CompiledRegistryIndex;
use crate::legacy_fixed_placements::{record_structure_builder, Recorded};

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

const COLORS: [&str; 16] = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"];
const WOODS: [&str; 6] = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"];

fn facing_from_meta(meta: i32) -> &'static str {
    match meta & 3 { 0 => "east", 1 => "west", 2 => "south", _ => "north" }
}

fn side_facing(meta: i32) -> &'static str {
    match meta & 7 { 2 => "north", 3 => "south", 4 => "west", _ => "east" }
}

/// Maps a 1.7.10 `Blocks` SRG field plus metadata to a 1.21 block state string.
fn vanilla_state(field: &str, meta: i32) -> String {
    let plain = |id: &str| format!("minecraft:{id}");
    let id = match field.trim_start_matches("field_") {
        "150350_a" | "150326_M" => "air",
        "150474_ac" => "spawner",
        "150357_h" => "bedrock",
        "150486_ae" => return format!("minecraft:chest[facing={}]", side_facing(meta)),
        "150343_Z" => "obsidian",
        "150371_ca" => return plain(match meta { 1 => "chiseled_quartz_block", 2 | 3 | 4 => "quartz_pillar", _ => "quartz_block" }),
        "150348_b" => "stone",
        "150411_aY" => "iron_bars",
        "150347_e" => "cobblestone",
        "150364_r" => {
            let wood = ["oak", "spruce", "birch", "jungle"][(meta & 3) as usize];
            let axis = match (meta >> 2) & 3 { 1 => "x", 2 => "z", _ => "y" };
            return format!("minecraft:{wood}_log[axis={axis}]");
        }
        "150362_t" => return format!("minecraft:{}_leaves[persistent=true]", ["oak", "spruce", "birch", "jungle"][(meta & 3) as usize]),
        "150406_ce" => return format!("minecraft:{}_terracotta", COLORS[(meta & 15) as usize]),
        "150404_cg" => return format!("minecraft:{}_carpet", COLORS[(meta & 15) as usize]),
        "150448_aq" => return format!("minecraft:rail[shape={}]", if meta & 1 == 1 { "east_west" } else { "north_south" }),
        "150318_D" => return format!("minecraft:powered_rail[shape={}]", if meta & 1 == 1 { "east_west" } else { "north_south" }),
        "150319_E" => "detector_rail",
        "150408_cc" => "activator_rail",
        "150424_aL" => "netherrack",
        "150480_ab" => "fire",
        "150478_aa" | "150429_aA" => {
            let torch = if field.ends_with("150478_aa") { "torch" } else { "redstone_torch" };
            return match meta {
                1 => format!("minecraft:{}[facing=east]", wall(torch)),
                2 => format!("minecraft:{}[facing=west]", wall(torch)),
                3 => format!("minecraft:{}[facing=south]", wall(torch)),
                4 => format!("minecraft:{}[facing=north]", wall(torch)),
                _ => format!("minecraft:{torch}"),
            };
        }
        "150451_bX" => "redstone_block",
        "150349_c" => "grass_block",
        "150484_ah" => "diamond_block",
        "150355_j" | "150358_i" => "water",
        "150353_l" => "lava",
        "150341_Y" => "mossy_cobblestone",
        "150426_aN" => "glowstone",
        "150417_aV" => return plain(["stone_bricks", "mossy_stone_bricks", "cracked_stone_bricks", "chiseled_stone_bricks"][(meta & 3) as usize]),
        "150377_bs" => "end_stone",
        "150370_cb" => return format!("minecraft:quartz_stairs[facing={},half={}]", facing_from_meta(meta), if meta & 4 != 0 { "top" } else { "bottom" }),
        "150344_f" => return format!("minecraft:{}_planks", WOODS[(meta as usize).min(5)]),
        "150340_R" => "gold_block",
        "150359_w" => "glass",
        "150328_O" => return plain(["poppy", "blue_orchid", "allium", "azure_bluet", "red_tulip", "orange_tulip", "white_tulip", "pink_tulip", "oxeye_daisy"][(meta as usize).min(8)]),
        "150327_N" => "dandelion",
        "150386_bk" => "nether_brick_fence",
        "150369_x" => "lapis_ore",
        "150339_S" => "iron_block",
        "150322_A" => return plain(match meta { 1 => "chiseled_sandstone", 2 => "cut_sandstone", _ => "sandstone" }),
        "150333_U" => {
            let kind = ["smooth_stone", "sandstone", "oak", "cobblestone", "brick", "stone_brick", "nether_brick", "quartz"][(meta & 7) as usize];
            let kind = if kind == "oak" { "oak_slab".to_owned() } else { format!("{kind}_slab") };
            return format!("minecraft:{kind}[type={}]", if meta & 8 != 0 { "top" } else { "bottom" });
        }
        "150442_at" => "lever",
        "150410_aZ" => "glass_pane",
        "150422_aJ" => "oak_fence",
        "150346_d" => "dirt",
        "150368_y" => "lapis_block",
        "150454_av" => return format!("minecraft:iron_door[half={}]", if meta & 8 != 0 { "upper" } else { "lower" }),
        "150466_ao" => return format!("minecraft:oak_door[half={}]", if meta & 8 != 0 { "upper" } else { "lower" }),
        "150430_aB" => "stone_button",
        "150471_bO" => "oak_button",
        "150354_m" => "sand",
        "150433_aE" => "snow_block",
        "150432_aD" => "ice",
        "150412_bA" => "emerald_ore",
        "150392_bi" => "lily_pad",
        "150360_v" => "sponge",
        "150477_bB" => return format!("minecraft:ender_chest[facing={}]", side_facing(meta)),
        "150475_bE" => "emerald_block",
        "150385_bj" => "nether_bricks",
        "150380_bt" => "dragon_egg",
        "150366_p" => "iron_ore",
        "150365_q" => "coal_ore",
        "150345_g" => "oak_sapling",
        "150329_H" => "short_grass",
        "150468_ap" => return format!("minecraft:ladder[facing={}]", side_facing(meta)),
        "150352_o" => "gold_ore",
        "150351_n" => "gravel",
        "150320_F" => "sticky_piston",
        "150331_J" => "piston",
        "150469_bN" => return format!("minecraft:potatoes[age={}]", meta & 7),
        "150459_bM" => return format!("minecraft:carrots[age={}]", meta & 7),
        "150464_aj" => return format!("minecraft:wheat[age={}]", meta & 7),
        "150462_ai" => "crafting_table",
        "150460_al" => "furnace",
        "150458_ak" => "farmland",
        "150436_aH" => "sugar_cane",
        "150425_aM" => "soul_sand",
        "150415_aT" => "oak_trapdoor",
        "150374_bv" => "redstone_lamp[lit=true]",
        "150342_X" => "bookshelf",
        "150338_P" => "brown_mushroom",
        "150337_Q" => "red_mushroom",
        "150335_W" => "tnt",
        "150330_I" => "dead_bush",
        "150321_G" => "cobweb",
        _ => "stone",
    };
    plain(id)
}

fn wall(torch: &str) -> &'static str {
    if torch == "torch" { "wall_torch" } else { "redstone_wall_torch" }
}

/// Target block id (`mod:name`, or `minecraft:name`) for a recorded block key; properties are dropped.
pub fn block_id_for_key(index: &CompiledRegistryIndex, mod_id: &str, key: &str) -> String {
    let state = match key.strip_prefix("os:") {
        Some(field) => os_state(index, field).replace("@mod:", &format!("{mod_id}:")),
        None => vanilla_state(key, 0),
    };
    state.split('[').next().unwrap_or(&state).to_owned()
}

fn os_state(index: &CompiledRegistryIndex, field: &str) -> String {
    let suffix = format!("#{field}");
    match index.field_registry.iter().find(|(key, _)| key.ends_with(&suffix) || key.as_str() == field).map(|(_, v)| v) {
        Some(name) => format!("@mod:{name}"),
        None => "minecraft:stone".to_owned(),
    }
}

/// The legacy generators rolled once per chunk with their whole chance table active; as independent
/// features that is far denser and overlaps, so every structure chance is stretched by this factor.
const STRUCTURE_RARITY: i32 = 4;

static STRUCTURE_LOOT: std::sync::Mutex<BTreeMap<String, crate::legacy_chest_loot::LootTable>> = std::sync::Mutex::new(BTreeMap::new());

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
    let mut palette: Vec<String> = Vec::new();
    let mut blocks = Vec::new();
    for (&(x, y, z), (key, meta)) in &recorded.blocks {
        if !keep_air && is_air(key) { continue; }
        let state = match key.strip_prefix("os:") {
            Some(field) => os_state(index, field),
            None => vanilla_state(key, *meta),
        };
        let state = state.replace("@mod:", &format!("{mod_id}:"));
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
            chest.insert("LootTable".to_owned(), Value::String(table.clone()));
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
    let loot = crate::legacy_chest_loot::LootIndex::scan(index, mod_id);
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for class in BUILDER_CLASSES {
        let Some(info) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(class))) else { continue };
        let methods: Vec<String> = info.methods.iter()
            .filter(|m| (m.name.starts_with("make") || m.name == "buildBasiliskMaze") && m.descriptor == "(Lnet/minecraft/world/World;III)V")
            .map(|m| m.name.clone()).collect();
        for method in methods {
            let Some(mut recorded) = record_structure_builder(index, class, &method, &[]) else {
                if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[structure-unrecorded] {class}.{method}"); }
                continue;
            };
            let name = structure_name(class, &method);
            if let Some(table) = loot.table_for(class, &method) {
                recorded.loot = Some(format!("{mod_id}:chests/{name}"));
                STRUCTURE_LOOT.lock().unwrap().insert(name.clone(), table);
            }
            let Some((nbt, size, origin_offset)) = bake(index, mod_id, &recorded, None) else {
                if std::env::var_os("MODPORT_STRUCT_DEBUG").is_some() { eprintln!("[structure-unbaked] {class}.{method}"); }
                continue;
            };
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
                biomes, biome_tag: tag, size, origin_offset, provider: None, dims: rule.map(|r| r.dims.iter().cloned().collect()).unwrap_or_default(), base_world: rule.map(|r| r.base_world).unwrap_or(true), shared_with: Vec::new(), nbt: vec![nbt],
            });
        }
    }
    out
}

/// Custom-dimension suffixes whose `generate` branch calls `OreSpawnWorld.addVeggies`.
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
    let mut out = Vec::new();
    // (method, style name, share of the 1-in-50 chunk roll in percent)
    for (method, style, percent) in [("MakeBigSquareTree", "square", 25), ("MakeBigCircularTree", "circular", 60), ("MakeBigRoundTree", "round", 15)] {
        let mut runs: Vec<Recorded> = Vec::new();
        let mut seed = 7000u64;
        for tree_type in 0..4 {
            for radius in [4, 5, 6] {
                for leaf in ["field_150362_t", "os:MyAppleLeaves"] {
                    // Apple leaves only decorate the non-jungle types, rarely: keep them to one radius.
                    if leaf.starts_with("os:") && (tree_type == 3 || radius != 6) { continue; }
                    seed += 7919;
                    // ints: x y z, tree_type, radius; booleans: no chests or critters; Round has none.
                    let ints = [0, 0, 0, tree_type, radius, 1];
                    if let Some(r) = crate::legacy_fixed_placements::record_tree_method(index, class, method, &ints, &["field_150364_r", leaf, "field_150341_Y"], seed) {
                        runs.push(r);
                    }
                }
            }
        }
        // Roots only reach a few blocks below the grass line; the original filled until stone.
        for r in &mut runs { r.blocks.retain(|(_, y, _), _| *y >= -4); }
        let Some(lo) = runs.iter().filter_map(kept_min).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.min(b.2))) else { continue };
        let baked: Vec<_> = runs.iter().filter_map(|r| bake(index, mod_id, r, Some(lo))).collect();
        if baked.is_empty() { continue; }
        let size = baked.iter().fold((0, 0, 0), |a, b| (a.0.max(b.1.0), a.1.max(b.1.1), a.2.max(b.1.2)));
        out.push(CodeStructure {
            name: format!("huge_tree_{style}"), class: class.to_owned(), method: method.to_owned(),
            chance: 50 * 100 / percent, biomes: Vec::new(), biome_tag: None, size, origin_offset: lo,
            provider: None, dims: dims.iter().cloned().collect(), base_world: false, shared_with: Vec::new(),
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
    let loot = crate::legacy_chest_loot::LootIndex::scan(index, mod_id);
    let mut out: Vec<CodeStructure> = Vec::new();
    for provider in TREE_PROVIDERS {
        let Some(class) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(provider))) else { continue };
        let methods: Vec<String> = class.methods.iter()
            .filter(|m| m.descriptor == "(Lnet/minecraft/world/World;IIILnet/minecraft/world/chunk/Chunk;)V"
                && (m.name == "ScragglyTreeWithBranches" || m.name.ends_with("CrystalTree") || m.name == "ScragglyCrystalTreeWithBranches"))
            .map(|m| m.name.clone()).collect();
        for method in methods {
            let runs: Vec<Recorded> = (0..TREE_VARIANTS)
                .filter_map(|k| crate::legacy_fixed_placements::record_builder(index, provider, &method, 1000 + k * 7919, &[], true))
                .collect();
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
                size, origin_offset: lo, provider: Some(provider.to_owned()), dims: Vec::new(), base_world: false, shared_with: Vec::new(),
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

    private static void onLevelTick(LevelTickEvent.Post event) {{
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
        level.getServer().execute(() -> fill(level, pending, pos.x, pos.z));
    }}

    @Override
    public boolean place(FeaturePlaceContext<Config> context) {{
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
            new StructurePlaceSettings().setIgnoreEntities(true).setBoundingBox(clip), RandomSource.create(seed), 2);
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
    fs::write(&entrypoint, entry)?;

    let mut written = vec![
        format!("src/main/java/{}/worldgen/CodeStructureFeature.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ];
    let feature_type = format!("{mod_id}:code_structure");
    for s in structures {
        let mut files: Vec<(String, Vec<u8>)> = if s.nbt.len() == 1 {
            vec![(format!("data/{mod_id}/structure/code/{}.nbt", s.name), s.nbt[0].clone())]
        } else {
            s.nbt.iter().enumerate().map(|(k, n)| (format!("data/{mod_id}/structure/code/{}_{k}.nbt", s.name), n.clone())).collect()
        };
        if s.chance > 0 {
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
        if let Some(table) = STRUCTURE_LOOT.lock().unwrap().get(&s.name) {
            files.push((format!("data/{mod_id}/loot_table/chests/{}.json", s.name), serde_json::to_vec_pretty(&crate::legacy_chest_loot::table_json(table))?));
        }
        for (relative, bytes) in files {
            let path = resources_root.join(&relative);
            if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
            fs::write(&path, bytes)?;
            written.push(relative);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_states_map() {
        assert_eq!(structure_name("GenericDungeon", "makeFrogPond"), "frog_pond");
        assert_eq!(structure_name("NightmareDungeon", "makeDungeon"), "nightmare_dungeon");
        assert_eq!(vanilla_state("field_150406_ce", 14), "minecraft:red_terracotta");
        assert_eq!(vanilla_state("field_150364_r", 4), "minecraft:oak_log[axis=x]");
    }

    #[test]
    #[ignore = "needs the compiled OreSpawn jar tree"]
    fn orespawn_builders_bake() {
        let root = std::path::PathBuf::from(std::env::var("OS_COMPILED").expect("OS_COMPILED"));
        let index = crate::compiled_registry::scan_compiled_registrations(&[root]).unwrap();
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
        let index = crate::compiled_registry::scan_compiled_registrations(&[root]).unwrap();
        let _ = crate::legacy_fixed_placements::record_builder(&index, "ChunkProviderOreSpawn5", "TallCrystalTree", 1000, &[], true);
    }
}