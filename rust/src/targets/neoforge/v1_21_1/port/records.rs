//! Internal normalized source records used by NeoForge conversion stages.
//!
//! These are target-pipeline working records, not part of the public report DTO API.

use super::*;

pub(super) struct ItemRecord {
    pub(super) id: String,
    pub(super) class_name: String,
    pub(super) source_path: String,
    pub(super) source_text: String,
    pub(super) stack_size: u32,
    pub(super) kind: String,
    pub(super) lore: Vec<String>,
    pub(super) projectile_entity: Option<String>,
    pub(super) food: Option<FoodRecord>,
    pub(super) durability: Option<u32>,
    pub(super) rarity: Option<String>,
    pub(super) fire_resistant: bool,
    pub(super) craft_remainder: Option<String>,
    pub(super) no_repair: bool,
    pub(super) warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct ToolRecord {
    pub(super) id: String,
    pub(super) class_name: String,
    pub(super) source_path: String,
    pub(super) kind: String,
    pub(super) tier_field: String,
    pub(super) harvest_level: i32,
    pub(super) tag: String,
    pub(super) uses: u32,
    pub(super) efficiency: f32,
    pub(super) damage_bonus: f32,
    pub(super) enchantability: u32,
    pub(super) attribute_damage: f32,
    pub(super) attribute_speed: f32,
    pub(super) durability: u32,
    pub(super) unbreakable: bool,
    pub(super) no_repair: bool,
    pub(super) lore: Vec<String>,
    pub(super) source_text: String,
    pub(super) warnings: Vec<String>,
}


pub(super) struct BlockRecord {
    pub(super) id: String,
    pub(super) class_name: String,
    pub(super) source_path: String,
    pub(super) properties: Map<String, Value>,
    pub(super) plant_like: bool,
    pub(super) shape: String,
    pub(super) source_text: String,
    pub(super) warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct ArmorPieceRecord {
    pub(super) id: String,
    pub(super) class_name: String,
    pub(super) part: String,
    pub(super) source_path: String,
    pub(super) model_source_path: Option<String>,
    pub(super) generated_model_class: Option<String>,
    pub(super) durability: u32,
    pub(super) lore: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct ArmorSetRecord {
    pub(super) source_prefix: String,
    pub(super) material_id: String,
    pub(super) texture_asset: String,
    pub(super) armor_texture_path: Option<String>,
    pub(super) durability_multiplier: u32,
    pub(super) enchantability: u32,
    pub(super) defense: BTreeMap<String, u32>,
    pub(super) toughness: f32,
    pub(super) knockback_resistance: f32,
    pub(super) unbreakable: bool,
    pub(super) pieces: Vec<ArmorPieceRecord>,
    pub(super) warnings: Vec<String>,
}

