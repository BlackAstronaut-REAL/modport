//! Forge 1.7.10 SRG/MCP item and block field mappings.
//!
//! These mappings are consumed by recipe parsing and other recognizers that
//! need to translate 1.7.10 registry fields into modern item identifiers.

const FIELDS: &str = include_str!("mappings/item_block_fields.csv");

pub(crate) fn mcp_name(field: &str) -> Option<&'static str> {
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
pub(crate) fn vanilla_id(name: &str, meta: i32) -> Option<String> {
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

