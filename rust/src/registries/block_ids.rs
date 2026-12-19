//! Shared legacy registry-field to NeoForge block-state mapping.
//!
//! This mapping is used by compiled dimensions, structure templates, and loot
//! recovery. It is intentionally separate from the OreSpawn structure baker.

use crate::discovery::compiled_registry::CompiledRegistryIndex;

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

/// Resolve a legacy recorded block key and metadata into a fully namespaced target block state.
pub fn block_state_for_key(index: &CompiledRegistryIndex, mod_id: &str, key: &str, meta: i32) -> String {
    let state = match key.strip_prefix("os:") {
        Some(field) => os_state(index, field),
        None => vanilla_state(key, meta),
    };
    state.replace("@mod:", &format!("{mod_id}:"))
}
