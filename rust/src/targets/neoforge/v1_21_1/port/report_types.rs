//! NeoForge 1.21.1 report DTOs and target-facing plan types.
//!
//! These types define the stable output contract for port analysis and the
//! report-facing data consumed by target emitters and orchestration stages.

use super::*;

#[derive(Debug, Clone, Serialize)]
pub struct NativeItemPlan {
    pub registry_name: String,
    pub source_class: String,
    pub kind: String,
    pub stack_size: u32,
    pub source_path: String,
    pub lore: Vec<String>,
    pub food: Option<NativeFoodPlan>,
    pub durability: Option<u32>,
    pub rarity: Option<String>,
    pub fire_resistant: bool,
    pub craft_remainder: Option<String>,
    pub no_repair: bool,
    pub generated_as: String,
    pub warnings: Vec<String>,
    pub method_mappings: Vec<ItemMethodMapping>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeFoodEffectPlan {
    pub effect: String,
    pub duration_ticks: u32,
    pub amplifier: u32,
    pub probability: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeFoodPlan {
    pub nutrition: u32,
    pub saturation: f32,
    pub always_edible: bool,
    pub fast: bool,
    pub wolf_favorite_meat: bool,
    pub effects: Vec<NativeFoodEffectPlan>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeBlockEntityPlan {
    pub registry_name: String,
    pub source_class: String,
    pub source_path: String,
    pub associated_blocks: Vec<String>,
    pub state_fields: Vec<crate::conversion::blocks::block_entity::BlockEntityStateField>,
    pub integer_grid_sync: Option<crate::conversion::blocks::gui::NativeGuiIntegerGridSyncPlan>,
    pub generated_class: String,
    pub generated_as: String,
    pub gui: Option<NativeGuiPlan>,
    pub warnings: Vec<String>,
}
 
#[derive(Debug, Clone, Serialize)]
pub struct NativeBlockPlan {
    pub registry_name: String,
    pub source_class: String,
    pub source_path: String,
    pub hardness: f64,
    pub resistance: f64,
    pub light_level: u32,
    pub shape: String,
    pub harvest_level: u32,
    pub destroy_tool: Option<String>,
    pub step_sound: Option<String>,
    pub requires_correct_tool: bool,
    pub random_ticks: bool,
    pub plant_like: bool,
    pub waterloggable: bool,
    pub has_gravity: bool,
    pub recovered_properties: Map<String, Value>,
    pub generated_as: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeEntityModelPlan {
    pub entity_registry_name: String,
    pub source_entity_class: String,
    pub source_renderer_class: String,
    pub source_model_class: String,
    pub source_path: String,
    pub generated_class: String,
    pub animation_count: usize,
    pub part_count: usize,
    pub cube_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct NativeEntityModelSource {
    pub(super) plan: NativeEntityModelPlan,
    pub(super) shadow_size: f64,
    pub(super) model_java: String,
    pub(super) animation_java: Option<String>,
    pub(super) mutation_texture_refs: BTreeMap<u32, String>,
}

#[derive(Debug, Clone)]
pub(super) struct NativeProjectileModelSource {
    pub(super) registry_name: String,
    pub(super) generated_class: String,
    pub(super) texture_path: String,
    /// Static axis rotations recovered from the legacy projectile renderer, in call order.
    pub(super) renderer_rotations: Vec<[f32; 4]>,
    pub(super) model_java: String,
    pub(super) animation_java: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeRawCubePickupPlan {
    pub entity_registry_name: String,
    pub source_entity_class: String,
    pub item_ids: Vec<String>,
    pub texture_paths: BTreeMap<String, String>,
    pub visual_scale: f64,
    pub generated_as: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) struct NativeArmorModelSource {
    pub(super) source_path: String,
    pub(super) generated_class: String,
    pub(super) model_java: String,
    pub(super) animation_java: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeEntityPlan {
    pub registry_name: String,
    pub source_class: String,
    pub health: f64,
    pub width: f64,
    pub height: f64,
    pub ai_classes: Vec<String>,
    pub ai_tasks: Vec<AiTask>,
    pub flying_mob: bool,
    pub water_mob: bool,
    pub render_scale: Option<f64>,
    pub spawn_rules: crate::discovery::mod_graph::SpawnBehavior,
    pub generated_as: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectilePlan {
    pub registry_name: String,
    pub source_class: String,
    pub bound_item: Option<String>,
    #[serde(default)]
    pub bound_items: Vec<String>,
    #[serde(default)]
    pub return_behavior_recovered: bool,
    #[serde(default)]
    pub impact_effects_recovered: bool,
    #[serde(default)]
    pub impact_behavior: String,
    pub generated_as: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeArmorPlan {
    pub source_prefix: String,
    pub material_id: String,
    pub armor_texture: String,
    pub piece_classes: Vec<String>,
    pub registry_names: Vec<String>,
    pub custom_model_classes: Vec<String>,
    pub durability_multiplier: u32,
    pub enchantability: u32,
    pub defense: BTreeMap<String, u32>,
    pub piece_lore: BTreeMap<String, Vec<String>>,
    pub method_mappings: BTreeMap<String, Vec<ItemMethodMapping>>,
    pub generated_as: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NeoForgePortReport {
    pub conversion_state: String,
    pub behavior_fully_reconstructed: bool,
    pub target_project: NeoForgeProjectReport,
    pub source_metadata: ModMetadata,
    pub source_version: SourceVersionDetection,
    pub source_mod_id: String,
    pub target_mod_id: String,
    pub source_roots: Vec<String>,
    pub source_file_counts: BTreeMap<String, usize>,
    pub items: Vec<NativeItemPlan>,
    pub detected_item_methods: Vec<ItemMethodMapping>,
    pub detected_legacy_api_methods: Vec<LegacyApiMethodMapping>,
    pub target_api_knowledge: Vec<TargetApiMethod>,
    pub blocks: Vec<NativeBlockPlan>,
    pub fluids: Vec<NativeFluidSource>,
    pub block_entities: Vec<NativeBlockEntityPlan>,
    pub custom_guis: Vec<NativeGuiPlan>,
    pub health_overlay: Option<NativeHealthOverlayPlan>,
    pub native_combat: Option<NativeCombatPlan>,
    #[serde(default)]
    pub tool_charge_systems: Vec<crate::conversion::items::tool_charges::NativeToolChargePlan>,
    pub multi_life: Option<NativeMultiLifePlan>,
    pub entities: Vec<NativeEntityPlan>,
    pub entity_models: Vec<NativeEntityModelPlan>,
    pub raw_cube_pickups: Vec<NativeRawCubePickupPlan>,
    pub armor_sets: Vec<NativeArmorPlan>,
    pub creative_tabs: BTreeMap<String, Vec<String>>,
    pub projectiles: Vec<String>,
    pub native_projectiles: Vec<NativeProjectilePlan>,
    pub legacy_item_actions: Vec<LegacyItemActionPlan>,
    pub legacy_held_items: Vec<LegacyHeldItemPlan>,
    pub legacy_effect_ticks: Vec<LegacyEffectTickPlan>,
    pub legacy_block_actions: Vec<LegacyBlockActionPlan>,
    pub legacy_mob_interactions: LegacyMobInteractionReport,
    pub resource_files_copied: usize,
    pub native_recipes: NativeRecipeReport,
    pub machine_recipes: Vec<NativeMachineRecipePlan>,
    pub recipe_viewers: crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::NativeRecipeViewerReport,
    pub generated_java_files: Vec<String>,
    pub generated_resource_files: Vec<String>,
    pub detected_domains: Vec<String>,
    pub docs_guidance: BTreeMap<String, Vec<DocSearchResult>>,
    pub analysis_file: PathBuf,
    pub warnings: Vec<String>,
}

