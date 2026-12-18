//! First source-driven NeoForge 1.21.1 conversion pass.
//!
//! Accepts source folders or archives, discovers registered item/block classes,
//! copies data/assets, materializes simple native registrations and resources,
//! and records the content that still needs behavioral adapters.

use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use walkdir::WalkDir;

use crate::archive::extract_archive;
use crate::metadata::{infer_mod_metadata, ModMetadata};
use crate::mod_graph::{scan_mod_graph, AiTask, EntityMetadata};
use crate::mcreator_armor::{compiled_armor_stats, discover_armor_sources, source_armor_stats, ArmorSetSource};
use crate::mcreator_block::{
    discover_block_sources, is_plant_source, source_block_properties_with_registry_map, BlockSource,
};
use crate::mcreator_equipment::{compiled_tool_materials, discover_equipment_sources, source_tool_materials, EquipmentSource, ToolMaterialStats};
use crate::legacy_item_actions::{
    scan_legacy_block_actions, scan_legacy_item_actions, LegacyBlockActionPlan,
    LegacyItemActionPlan, LegacyTeleportRoute,
};
use crate::legacy_held_items::{LegacyEffectTickPlan, LegacyHeldItemPlan};
use crate::legacy_mob_interactions::{
    scan_legacy_mob_interactions_with_compiled, scan_legacy_specific_block_interactions,
    LegacyDeviantEntityInput, LegacyMobInteractionReport, LegacyMutationAttackBehavior,
};
use crate::mcreator_projectile::{discover_projectile_sources, ProjectileSource};
use crate::neoforge_docs::{default_docs_root, DocSearchResult, NeoForgeDocsIndex};
use crate::native_recipe_bridge::{export_native_recipes, NativeBrewingRecipe, NativeRecipeReport};
use crate::native_block_entity::discover_block_entities;
use crate::native_fluid::{discover_native_fluids, normalize_fluid_textures, NativeFluidSource};
use crate::native_gui::{discover_block_guis, NativeGuiPlan};
use crate::native_health::NativeHealthOverlayPlan;
use crate::native_combat::NativeCombatPlan;
use crate::native_multilife::NativeMultiLifePlan;
use crate::native_machine_recipes::{discover_compiled_native_machine_recipes, discover_native_machine_recipes, write_machine_recipe_resources, NativeMachineRecipePlan};
use crate::native_lore::{extract_legacy_lore, lore_component_expressions, LegacyLanguageLoreIndex};
use crate::localization::{CreativeTabCatalog, CustomCreativeTab};
use crate::item_method_dictionary::{map_legacy_item_methods, ItemMethodMapping};
use crate::legacy_api_dictionary::{map_legacy_api_methods, map_legacy_api_usages, LegacyApiMethodMapping};
use crate::source_version::{detect_source_version, SourceVersionDetection};
use crate::target_api_dictionary::{target_api_dictionary, TargetApiMethod};
use crate::neoforge_project::{create_neoforge_project, NeoForgeProjectReport, DEFAULT_NEOFORGE_VERSION};
use crate::resource_bridge::copy_source_resources;
use crate::scan::scan_project;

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
struct NativeEntityModelSource {
    plan: NativeEntityModelPlan,
    shadow_size: f64,
    model_java: String,
    animation_java: Option<String>,
    mutation_texture_refs: BTreeMap<u32, String>,
}

#[derive(Debug, Clone)]
struct NativeProjectileModelSource {
    registry_name: String,
    generated_class: String,
    texture_path: String,
    model_java: String,
    animation_java: Option<String>,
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
struct NativeArmorModelSource {
    source_path: String,
    generated_class: String,
    model_java: String,
    animation_java: Option<String>,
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
    pub spawn_rules: crate::mod_graph::SpawnBehavior,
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
    pub tool_charge_systems: Vec<crate::native_tool_charges::NativeToolChargePlan>,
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
    pub generated_java_files: Vec<String>,
    pub generated_resource_files: Vec<String>,
    pub detected_domains: Vec<String>,
    pub docs_guidance: BTreeMap<String, Vec<DocSearchResult>>,
    pub analysis_file: PathBuf,
    pub warnings: Vec<String>,
}

struct PreparedSources {
    roots: Vec<PathBuf>,
    origins: Vec<PreparedSourceOrigin>,
    // Keep extracted JARs alive until every source/bytecode pass has completed.
    _temporary_roots: Vec<TempDir>,
    warnings: Vec<String>,
}

struct PreparedSourceOrigin {
    staged_root: PathBuf,
    original: PathBuf,
    is_archive_or_loose_file: bool,
}

impl PreparedSources {
    fn display_source_path(&self, source_path: &str) -> String {
        let path = Path::new(source_path);
        for origin in &self.origins {
            let Ok(relative) = path.strip_prefix(&origin.staged_root) else { continue };
            let relative = relative.to_string_lossy().replace('\\', "/");
            if origin.is_archive_or_loose_file {
                return format!("{}!/{relative}", origin.original.display());
            }
            return origin.original.join(relative).to_string_lossy().replace('\\', "/");
        }
        source_path.to_owned()
    }
}

struct ItemRecord {
    id: String,
    class_name: String,
    source_path: String,
    source_text: String,
    stack_size: u32,
    kind: String,
    lore: Vec<String>,
    projectile_entity: Option<String>,
    food: Option<FoodRecord>,
    durability: Option<u32>,
    rarity: Option<String>,
    fire_resistant: bool,
    craft_remainder: Option<String>,
    no_repair: bool,
    warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct FoodEffectRecord {
    effect: String,
    duration_ticks: u32,
    amplifier: u32,
    probability: f32,
}

#[derive(Debug, Clone)]
struct FoodRecord {
    nutrition: u32,
    saturation: f32,
    always_edible: bool,
    fast: bool,
    wolf_favorite_meat: bool,
    effects: Vec<FoodEffectRecord>,
}

#[derive(Debug, Clone)]
struct ToolRecord {
    id: String,
    class_name: String,
    source_path: String,
    kind: String,
    tier_field: String,
    harvest_level: i32,
    tag: String,
    uses: u32,
    efficiency: f32,
    damage_bonus: f32,
    enchantability: u32,
    attribute_damage: f32,
    attribute_speed: f32,
    durability: u32,
    lore: Vec<String>,
    source_text: String,
    warnings: Vec<String>,
}

#[derive(Debug, Clone, Default)]
struct ProjectileHealthConditions {
    attacker_health_min_fraction: Option<f32>,
    attacker_health_max_fraction: Option<f32>,
    target_health_min_fraction: Option<f32>,
    target_health_max_fraction: Option<f32>,
}

#[derive(Debug, Clone)]
struct ProjectileImpactRule {
    form: u8,
    divisor: u32,
    multiplier: f32,
    additional_target_multiplier: f32,
    true_damage_multiplier: Option<f32>,
    upgraded_true_damage_multiplier: Option<f32>,
    damage_classes: Vec<String>,
    attacker_min_fraction: Option<f32>,
    attacker_max_fraction: Option<f32>,
    target_min_fraction: Option<f32>,
    target_max_fraction: Option<f32>,
    target_effect: Option<String>,
    target_effect_required: Option<bool>,
    consume_target_effect: bool,
    apply_target_effect_duration: Option<u32>,
}

#[derive(Debug, Clone)]
struct ProjectileReturnProfile {
    item_lock_tag: String,
    return_distance: f32,
    initial_speed: f32,
    maximum_speed: f32,
    speed_increment: f32,
    flight_timeout_ticks: u32,
    essence_tag: Option<String>,
}

#[derive(Debug, Clone)]
struct ProjectileSplitProfile {
    delay_ticks: u32,
    child_count: u32,
    child_velocity: f32,
    child_inaccuracy: f32,
    sound_id: Option<String>,
    sound_volume: f32,
    sound_pitch: f32,
}

#[derive(Debug, Clone)]
struct ProjectileImpactProfile {
    area_radius: Option<f32>,
    rules: Vec<ProjectileImpactRule>,
    boost_negative_effects_on_hit: bool,
    return_behavior: Option<ProjectileReturnProfile>,
    block_impact_only: bool,
    accumulate_pierced_targets: bool,
    excluded_entity_class: Option<String>,
    selection_patterns: Vec<String>,
    zero_gravity: bool,
    split_behavior: Option<ProjectileSplitProfile>,
}

#[derive(Debug, Clone)]
struct ProjectileRecord {
    id: String,
    class_name: String,
    source_path: String,
    bound_item: Option<String>,
    bound_items: Vec<String>,
    primary_bound_items: Vec<String>,
    is_arrow: bool,
    is_fireball: bool,
    impact: Option<ProjectileImpactProfile>,
}

/// Infer the return-to-owner contract from bytecode/decompiled source patterns.
fn projectile_return_profile(source_text: &str) -> Option<ProjectileReturnProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let lower = source.to_ascii_lowercase();
    let rebound = crate::regex_cache::cached_regex(
        r"(?is)\b(?:rebound|returning)\s*=\s*true"
    ).ok()?.is_match(&source);
    let owner = crate::regex_cache::cached_regex(
        r"(?is)(?:getThrower|func_85052_h|getOwner)\s*\("
    ).ok()?.is_match(&source);
    let inventory = crate::regex_cache::cached_regex(
        r"(?is)(?:func_70441_a|addItemStackToInventory|inventory\s*\.\s*add)"
    ).ok()?.is_match(&source);
    if !rebound || !owner || !inventory { return None; }

    let lock_tag = crate::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|setInteger|putInt)\s*\(\s*"([^"]+)"\s*,\s*0\s*\)"#
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let return_distance = crate::regex_cache::cached_regex(
        r"(?is)(?:length|func_72433_c)\s*\(\s*\)\s*<\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.1 && *value <= 32.0)?;
    let initial_speed = crate::regex_cache::cached_regex(
        r"(?is)(?:double|float)\s+speed\s*=\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)?;
    let maximum_speed = crate::regex_cache::cached_regex(
        r"(?is)speed\s*<\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value >= initial_speed && *value <= 16.0)?;
    let speed_increment = crate::regex_cache::cached_regex(
        r"(?is)speed\s*\+=\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)?;
    let flight_timeout_ticks = crate::regex_cache::cached_regex(
        r"(?is)(?:ticksExisted|field_70173_aa|tickCount)\s*>\s*(\d+)"
    ).ok().and_then(|regex| regex.captures(&source))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| (1..=12_000).contains(value))
        .unwrap_or(40);
    let essence_tag = if lower.contains("++this.essence") {
        crate::regex_cache::cached_regex(
            r#"(?is)(?:func_74768_a|setInteger|putInt)\s*\(\s*"([^"]+)"\s*,\s*this\s*\.\s*essence\s*\)"#
        ).ok().and_then(|regex| regex.captures(&source))
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
    } else { None };
    Some(ProjectileReturnProfile {
        item_lock_tag: lock_tag, return_distance, initial_speed, maximum_speed,
        speed_increment, flight_timeout_ticks, essence_tag,
    })
}

/// Recover delayed splitting from the projectile's own tick method. This is
/// source-pattern driven: a disabled flag is armed by a launcher, then a timer
/// spawns same-class children with inherited ownership and recovered heading.
fn source_projectile_split_profile(source_text: &str) -> Option<ProjectileSplitProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let tick_pattern = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\([^)]*\)\s*\{"
    ).ok()?;
    let tick = tick_pattern.find(&source)?;
    let open = tick.end().checked_sub(1)?;
    let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;

    let flag = crate::regex_cache::cached_regex(
        r"(?is)\bboolean\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*false\b"
    ).ok()?.captures(&source)?.get(1)?.as_str().to_owned();
    if !body.contains(&flag) { return None; }

    let class_name = crate::regex_cache::cached_regex(
        r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&source)?.get(1)?.as_str().to_owned();
    let delay_ticks = crate::regex_cache::cached_regex(
        r"(?is)\b(?:field_70173_aa|ticksExisted|tickCount)\s*>=\s*(\d+)"
    ).ok()?.captures(&body)?.get(1)?.as_str().parse::<u32>().ok()?;
    if !(1..=1200).contains(&delay_ticks) { return None; }

    let child_constructor = format!(r"(?is)\bnew\s+{}\s*\(", regex::escape(&class_name));
    let child_constructor = crate::regex_cache::cached_regex(&child_constructor).ok()?;
    if !child_constructor.is_match(&body)
        || (!body.contains("setThrower") && !body.contains("setOwner"))
        || (!body.contains("func_70186_c") && !body.contains("setThrowableHeading") && !body.contains(".shoot("))
    {
        return None;
    }

    // Fear Bomb's client tick has a separate two-particle loop before the
    // server-side split loop. Select the loop that actually constructs children.
    let loop_pattern = crate::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).ok()?;
    let child_count = loop_pattern.captures_iter(&body).find_map(|capture| {
        let matched = capture.get(0)?;
        let open = matched.end() + body[matched.end()..].find('{')?;
        let (loop_body, _) = crate::source::java::extract_balanced(&body, open, '{', '}').ok()?;
        if !child_constructor.is_match(&loop_body) { return None; }
        capture.get(1)?.as_str().parse::<u32>().ok()
    })?;
    if !(1..=256).contains(&child_count) { return None; }

    let heading = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_70186_c|setThrowableHeading|shoot)\s*\("
    ).ok()?.find(&body)?;
    let open = heading.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let child_velocity = arguments.get(3).and_then(|value| parse_projectile_number(value))
        .filter(|value| (0.05..=16.0).contains(value))?;
    let child_inaccuracy = arguments.get(4).and_then(|value| parse_projectile_number(value))
        .filter(|value| *value <= 64.0)?;

    let sound_id = crate::regex_cache::cached_regex(
        r"(?is)\bSoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&body).and_then(|capture| capture.get(1))
        .and_then(|capture| entity_sound_id(capture.as_str()));
    let sound_call = crate::regex_cache::cached_regex(
        r"(?is)(?:func_184185_a|playSound)\s*\("
    ).ok()?.find(&body);
    let (sound_volume, sound_pitch) = if let Some(call) = sound_call {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        (
            arguments.get(1).and_then(|value| parse_projectile_number(value)).unwrap_or(1.0),
            arguments.get(2).and_then(|value| parse_projectile_number(value)).unwrap_or(1.0),
        )
    } else {
        (1.0, 1.0)
    };

    Some(ProjectileSplitProfile {
        delay_ticks, child_count, child_velocity, child_inaccuracy,
        sound_id, sound_volume, sound_pitch,
    })
}

fn projectile_selection_patterns(source_text: &str) -> Vec<String> {
    let source = crate::source::java::strip_java_comments(source_text);
    let Some(patterns) = crate::regex_cache::cached_regex(
        r#"(?is)\bPattern\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Pattern\s*\.\s*compile\s*\(\s*"([^"]+)"\s*\)"#
    ).ok() else { return Vec::new(); };
    let patterns = patterns.captures_iter(&source).filter_map(|capture| Some((
        capture.get(1)?.as_str().to_owned(), capture.get(2)?.as_str().to_owned()
    ))).collect::<BTreeMap<_, _>>();
    // Find the declaration, not the first call site inside onHit. The
    // call commonly appears before the helper declaration in legacy classes.
    let Some(method) = crate::regex_cache::cached_regex(
        r"(?is)\b(?:(?:private|public|protected)\s+)?(?:(?:static|final|synchronized)\s+)*(?:boolean|Boolean)\s+regexMatch\s*\("
    ).ok().and_then(|regex| regex.find(&source)) else { return Vec::new(); };
    let Some(open) = method.end().checked_sub(1) else { return Vec::new(); };
    let Ok((_, signature_end)) = crate::source::java::extract_balanced(&source, open, '(', ')')
        else { return Vec::new(); };
    let Some(body_open) = source[signature_end..].find('{').map(|offset| signature_end + offset)
        else { return Vec::new(); };
    let Ok((body, _)) = crate::source::java::extract_balanced(&source, body_open, '{', '}')
        else { return Vec::new(); };
    let Some(cases) = crate::regex_cache::cached_regex(
        r"(?is)\bcase\s+(\d+)\s*:\s*return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*matcher\s*\("
    ).ok() else { return Vec::new(); };
    let mut groups = BTreeMap::<usize, String>::new();
    for capture in cases.captures_iter(&body) {
        let Some(index) = capture.get(1).and_then(|value| value.as_str().parse::<usize>().ok()) else { continue; };
        let Some(pattern_name) = capture.get(2).map(|value| value.as_str()) else { continue; };
        let Some(pattern) = patterns.get(pattern_name) else { continue; };
        groups.insert(index, pattern.clone());
    }
    if groups.len() < 4 || !(0..4).all(|index| groups.contains_key(&index)) { return Vec::new(); }
    (0..4).filter_map(|index| groups.get(&index).cloned()).collect()
}

fn projectile_zero_gravity(source_text: &str) -> bool {
    let source = crate::source::java::strip_java_comments(source_text);
    let Some(method) = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_70185_h|getGravityVelocity|getDefaultGravity)\s*\(\s*\)"
    ).ok().and_then(|regex| regex.find(&source)) else { return false; };
    let Some(open) = source[method.start()..method.end()].rfind('(')
        .map(|offset| method.start() + offset) else { return false; };
    let Ok((_, signature_end)) = crate::source::java::extract_balanced(&source, open, '(', ')')
        else { return false; };
    let Some(body_open) = source[signature_end..].find('{').map(|offset| signature_end + offset)
        else { return false; };
    let Ok((body, _)) = crate::source::java::extract_balanced(&source, body_open, '{', '}')
        else { return false; };
    crate::regex_cache::cached_regex(r"(?is)\breturn\s+0(?:\.0+)?[fFdD]?\s*;")
        .ok().is_some_and(|regex| regex.is_match(&body))
}

fn source_projectile_trail_profile(source_text: &str) -> Option<(String, u32)> {
    if source_text.trim().is_empty() {
        return None;
    }
    let source = crate::source::java::strip_java_comments(source_text);
    let tick = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|tick)\s*\("
    ).ok()?.find(&source)?;
    let signature_open = tick.end().checked_sub(1)?;
    let (_, signature_end) = crate::source::java::extract_balanced(
        &source, signature_open, '(', ')'
    ).ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (body, _) = crate::source::java::extract_balanced(
        &source, body_open, '{', '}'
    ).ok()?;
    if !body.contains("field_72995_K") && !body.contains("isClientSide") {
        return None;
    }
    if !body.contains("field_70130_N") || !body.contains("field_70131_O") {
        return None;
    }
    let particle = crate::regex_cache::cached_regex(
        r"(?is)\b(?:ParticleInit|ParticleTypes)\s*\.\s*([A-Z0-9_]+)"
    ).ok()?.captures(&body)?.get(1)?.as_str().to_ascii_lowercase();
    if particle != "laser_fizzle" {
        return None;
    }
    let spawn_call = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_175688_a|addParticle)\s*\(\s*(?:ParticleInit|ParticleTypes)\s*\.\s*LASER_FIZZLE\b"
    ).ok()?.is_match(&body);
    if !spawn_call {
        return None;
    }
    let count = crate::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).ok()?.captures(&body)?.get(1)?.as_str().parse::<u32>().ok()?;
    (1..=32).contains(&count).then_some((particle, count))
}

fn projectile_instruction_integer(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 3),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                crate::bytecode::ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_projectile_trail_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<(String, u32)> {
    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let instructions = crate::bytecode::decode_instructions(
        &tick.code.as_ref()?.code
    ).ok()?;
    let particle = instructions.iter().find_map(|instruction| {
        if instruction.opcode != 0xb2 || instruction.operands.len() < 2 {
            return None;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let (owner, field, _) = class.member_reference(index)?;
        (owner.ends_with("/ParticleInit") || owner.ends_with(".ParticleInit"))
            .then_some(field.to_ascii_lowercase())
    })?;
    if particle != "laser_fizzle" {
        return None;
    }
    let has_particle_spawn = instructions.iter().any(|instruction| {
        if !(0xb6..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| name == "func_175688_a")
    });
    if !has_particle_spawn {
        return None;
    }
    let has_client_guard = instructions.iter().any(|instruction| {
        if !matches!(instruction.opcode, 0xb4 | 0xb2) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| {
            name == "field_72995_K" || name == "isRemote"
        })
    });
    if !has_client_guard {
        return None;
    }
    let particles_per_tick = instructions.iter()
        .filter_map(|instruction| projectile_instruction_integer(class, instruction))
        .find(|value| *value == 4)? as u32;
    Some((particle, particles_per_tick))
}

fn projectile_selection_type_tag(source_text: &str) -> Option<String> {
    let source = crate::source::java::strip_java_comments(source_text);
    crate::regex_cache::cached_regex(
        r#"(?is)\bsetSelectionType\s*\([^;]*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())
}

fn projectile_impact_profile(source_text: &str) -> Option<ProjectileImpactProfile> {
    projectile_impact_profile_with_effects(source_text, &BTreeMap::new())
}

fn projectile_impact_profile_with_effects(
    source_text: &str,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<ProjectileImpactProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let return_behavior = projectile_return_profile(&source);
    let split_behavior = source_projectile_split_profile(&source);
    let hook = crate::regex_cache::cached_regex(
        r"(?is)\bfunc_70184_a\s*\("
    ).ok()?.find(&source)?;
    let open = hook.end().checked_sub(1)?;
    let (_, signature_end) = crate::source::java::extract_balanced(
        &source, open, '(', ')'
    ).ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (body, _) = crate::source::java::extract_balanced(
        &source, body_open, '{', '}'
    ).ok()?;

    let has_any = |needles: &[&str]| needles.iter().any(|needle| body.contains(*needle));
    let boost_negative_effects_on_hit = has_any(&["getActiveEffects", "func_70651_bq"])
        && has_any(&["negativeLostEffect", "isBadEffect", "func_76398_f"])
        && has_any(&["getAmplifier", "func_76458_c"])
        && has_any(&["getDuration", "func_76459_b"])
        && has_any(&["addEffect", "addPotionEffect", "func_70690_d"]);
    let area_radius = if body.contains("func_72872_a") {
        crate::regex_cache::cached_regex(
            r"(?is)func_72314_b\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
        ).ok().and_then(|regex| regex.captures(&body))
            .and_then(|capture| capture.get(1))
            .and_then(|capture| capture.as_str().parse::<f32>().ok())
            .filter(|radius| radius.is_finite() && *radius > 0.0 && *radius <= 128.0)
    } else { None };

    let parse_damage_classes = |arguments: &[String], preferred: usize| -> Vec<String> {
        let candidate = arguments.get(preferred).or_else(|| arguments.get(preferred.saturating_sub(1)));
        candidate.and_then(|value| {
            crate::regex_cache::cached_regex(r#"(?is)"([^"]+)""#).ok()
                .map(|regex| regex.captures_iter(value)
                    .filter_map(|capture| capture.get(1).map(|part| part.as_str().to_owned()))
                    .collect::<Vec<_>>())
        }).unwrap_or_default()
    };
    let parse_multiplier = |arguments: &[String]| -> f32 {
        arguments.get(3)
            .and_then(|argument| crate::regex_cache::cached_regex(
                r"(?is)(\d+(?:\.\d+)?)\s*[fFdD]?"
            ).ok().and_then(|regex| regex.captures(argument)))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 1000.0)
            .unwrap_or(1.0)
    };
    let parse_additional_target_multiplier = |arguments: &[String]| -> f32 {
        arguments.get(3)
            .and_then(|argument| crate::regex_cache::cached_regex(
                r"(?is)\+\s*(\d+(?:\.\d+)?)\s*\*\s*\([^)]*(?:\.size|size)\s*\(\s*\)\s*-\s*1\s*\)"
            ).ok().and_then(|regex| regex.captures(argument)))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 1000.0)
            .unwrap_or(0.0)
    };
    let parse_health_conditions = |fragment: &str| -> ProjectileHealthConditions {
        let mut conditions = ProjectileHealthConditions::default();
        let Ok(pattern) = regex::Regex::new(
            r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*(>=|>|<=|<)\s*(?:(\d+(?:\.\d+)?)\s*[fFdD]?\s*\*\s*\(?\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)?|[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)\s*[fFdD]?|[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)\s*[fFdD]?)"
        ) else { return conditions; };
        for capture in pattern.captures_iter(fragment) {
            let (Some(subject), Some(operator), Some(max_subject)) =
                (capture.get(1), capture.get(2), capture.get(1)) else { continue; };
            let _ = max_subject;
            let coefficient = capture.get(3)
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .unwrap_or(1.0);
            let fraction = if let Some(denominator) = capture.get(4).or_else(|| capture.get(5)) {
                denominator.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0)
                    .map(|value| coefficient / value)
            } else {
                capture.get(6).and_then(|value| value.as_str().parse::<f32>().ok())
                    .map(|value| coefficient * value)
            };
            let Some(fraction) = fraction.filter(|value| value.is_finite() && (0.0..=2.0).contains(value)) else {
                continue;
            };
            let minimum = matches!(operator.as_str(), ">=" | ">");
            match (subject.as_str(), minimum) {
                ("attacker", true) => conditions.attacker_health_min_fraction = Some(
                    conditions.attacker_health_min_fraction.unwrap_or(0.0).max(fraction)
                ),
                ("attacker", false) => conditions.attacker_health_max_fraction = Some(
                    conditions.attacker_health_max_fraction.unwrap_or(2.0).min(fraction)
                ),
                (_, true) => conditions.target_health_min_fraction = Some(
                    conditions.target_health_min_fraction.unwrap_or(0.0).max(fraction)
                ),
                (_, false) => conditions.target_health_max_fraction = Some(
                    conditions.target_health_max_fraction.unwrap_or(2.0).min(fraction)
                ),
            }
        }
        conditions
    };
    let invert_conditions = |mut value: ProjectileHealthConditions| {
        let attacker_min = value.attacker_health_min_fraction;
        let attacker_max = value.attacker_health_max_fraction;
        let target_min = value.target_health_min_fraction;
        let target_max = value.target_health_max_fraction;
        value.attacker_health_min_fraction = attacker_max
            .map(|fraction| (fraction + 0.000001).min(2.0));
        value.attacker_health_max_fraction = attacker_min
            .map(|fraction| (fraction - 0.000001).max(0.0));
        value.target_health_min_fraction = target_max
            .map(|fraction| (fraction + 0.000001).min(2.0));
        value.target_health_max_fraction = target_min
            .map(|fraction| (fraction - 0.000001).max(0.0));
        value
    };

    // Preserve paired damage branches driven by a target potion/effect check.
    // Effect names are resolved through the source mod's registries.
    let mut effect_conditional_rules = Vec::<ProjectileImpactRule>::new();
    let effect_condition = crate::regex_cache::cached_regex(
        r"(?is)\bif\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70644_a|isPotionActive|hasEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\)\s*\{"
    ).ok()?;
    let remove_effect_call = |effect_field: &str| {
        crate::regex_cache::cached_regex(&format!(
            r"(?is)\b(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)",
            regex::escape(effect_field)
        )).ok()
    };
    let add_effect_call = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_70690_d|addPotionEffect|addEffect)\s*\("
    ).ok()?;
    for condition in effect_condition.captures_iter(&body) {
        let Some(effect_field) = condition.get(1).map(|value| value.as_str()) else { continue; };
        let Some(effect_id) = effect_registry_names.get(effect_field).cloned() else { continue; };
        let Some(condition_end) = condition.get(0).map(|value| value.end()) else { continue; };
        let Some(open) = condition_end.checked_sub(1) else { continue; };
        let Ok((if_body, if_end)) =
            crate::source::java::extract_balanced(&body, open, '{', '}') else { continue; };
        let has_removal = remove_effect_call(effect_field)
            .is_some_and(|pattern| pattern.is_match(&if_body));
        let mut branches = vec![(if_body, true, has_removal, None::<u32>)];

        // The opposite path may be an else-if containing the damage call.
        let after_if = body[if_end..].trim_start();
        if let Some(after_else) = after_if.strip_prefix("else") {
            let else_branch = after_else.trim_start();
            if else_branch.starts_with("if") {
                if let Some(condition_open) = else_branch.find('(') {
                    if let Ok((else_condition, condition_end)) =
                        crate::source::java::extract_balanced(else_branch, condition_open, '(', ')') {
                        let after_condition = else_branch[condition_end..].trim_start();
                        if after_condition.starts_with('{') {
                            if let Ok((else_body, _)) =
                                crate::source::java::extract_balanced(after_condition, 0, '{', '}') {
                                let fragment = format!("{else_condition}\n{else_body}");
                                let effect_constructor = crate::regex_cache::cached_regex(&format!(
                                    r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)",
                                    regex::escape(effect_field)
                                )).ok();
                                let duration = if add_effect_call.is_match(&else_body) {
                                    effect_constructor.and_then(|pattern| pattern.captures(&else_body))
                                        .and_then(|capture| capture.get(1))
                                        .and_then(|value| value.as_str().parse::<u32>().ok())
                                        .filter(|ticks| (1..=72_000).contains(ticks))
                                } else { None };
                                branches.push((fragment, false, false, duration));
                            }
                        }
                    }
                }
            } else if else_branch.starts_with('{') {
                if let Ok((else_body, _)) =
                    crate::source::java::extract_balanced(else_branch, 0, '{', '}') {
                    let effect_constructor = crate::regex_cache::cached_regex(&format!(
                        r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)",
                        regex::escape(effect_field)
                    )).ok();
                    let duration = if add_effect_call.is_match(&else_body) {
                        effect_constructor.and_then(|pattern| pattern.captures(&else_body))
                            .and_then(|capture| capture.get(1))
                            .and_then(|value| value.as_str().parse::<u32>().ok())
                            .filter(|ticks| (1..=72_000).contains(ticks))
                    } else { None };
                    branches.push((else_body, false, false, duration));
                }
            }
        }

        for (fragment, required_present, consume, apply_duration) in branches {
            let Some(call) = crate::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(")
                .ok().and_then(|pattern| pattern.find(&fragment)) else { continue; };
            let Some(call_open) = call.end().checked_sub(1) else { continue; };
            let Ok((arguments, _)) =
                crate::source::java::extract_balanced(&fragment, call_open, '(', ')') else { continue; };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(divisor) = arguments.get(2)
                .and_then(|value| value.trim().parse::<u32>().ok())
                .filter(|value| *value > 0) else { continue; };
            let multiplier = parse_multiplier(&arguments);
            effect_conditional_rules.push(ProjectileImpactRule {
                form: 0, divisor, multiplier,
                true_damage_multiplier: None, upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: None, attacker_max_fraction: None,
                target_min_fraction: None, target_max_fraction: None,
                target_effect: Some(effect_id.clone()),
                target_effect_required: Some(required_present),
                consume_target_effect: consume,
                apply_target_effect_duration: apply_duration,
                    additional_target_multiplier: 0.0,
                });
        }
    }

    let mut rules = Vec::new();
    if body.contains("getForm") {
        // Shared color projectiles keep one impact rule per form. The item-use
        // adapter selects the form from the registering item's own registry ID.
        let switch_pattern = crate::regex_cache::cached_regex(
            r"(?is)\bswitch\s*\(\s*(?:(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?getForm\s*\(\s*\))\s*\)\s*\{"
        ).ok()?;
        let switch_match = switch_pattern.find(&body)?;
        let switch_open = switch_match.end().checked_sub(1)?;
        let (switch_body, _) = crate::source::java::extract_balanced(
            &body, switch_open, '{', '}'
        ).ok()?;
        let cases = crate::regex_cache::cached_regex(r"(?is)\bcase\s+(\d+)\s*:").ok()?;
        let default_case = crate::regex_cache::cached_regex(r"(?is)\bdefault\s*:").ok()?;
        let case_labels = cases.find_iter(&switch_body).collect::<Vec<_>>();
        let damage_call = crate::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        for (index, label) in case_labels.iter().enumerate() {
            let form = cases.captures(label.as_str())?.get(1)?.as_str().parse::<u8>().ok()?;
            let case_end = case_labels.get(index + 1).map(|next| next.start())
                .or_else(|| default_case.find(&switch_body)
                    .filter(|default| default.start() > label.end())
                    .map(|default| default.start()))
                .unwrap_or(switch_body.len());
            let case_body = switch_body.get(label.end()..case_end)?;
            let Some(call) = damage_call.find(case_body) else { continue; };
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(
                case_body, call_open, '(', ')'
            ).ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
                .filter(|value| *value > 0)?;
            let multiplier = parse_multiplier(&arguments);
            let mut rule = ProjectileImpactRule {
                form, divisor, multiplier,
                true_damage_multiplier: None,
                upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: None, attacker_max_fraction: None,
                target_min_fraction: None, target_max_fraction: None,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                };
            let condition = parse_health_conditions(case_body);
            rule.attacker_min_fraction = condition.attacker_health_min_fraction;
            rule.attacker_max_fraction = condition.attacker_health_max_fraction;
            rule.target_min_fraction = condition.target_health_min_fraction;
            rule.target_max_fraction = condition.target_health_max_fraction;
            rules.push(rule);
        }
    } else {
        if !effect_conditional_rules.is_empty() {
            rules.extend(effect_conditional_rules);
        } else {
        // Single-form projectiles use the same source-backed damage rules. This
        // covers ordinary thrown weapons as well as conditional true-damage shots.
        let true_call = crate::regex_cache::cached_regex(r"(?is)\bdealTrueDamage\s*\(").ok()?;
        let max_call = crate::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        let first_true = true_call.find(&body);
        let first_max = max_call.find(&body);
        let shared_conditions = parse_health_conditions(&body);

        if let Some(call) = first_true {
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, call_open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let amount = arguments.get(2)?;
            let maximum_health = crate::regex_cache::cached_regex(
                r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(?:\(\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*\)\s*\?\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
            ).ok()?.captures(amount);
            let (fallback_multiplier, upgraded_multiplier) = if amount.contains('?') {
                let captures = crate::regex_cache::cached_regex(
                    r"(?is)\?\s*(\d+(?:\.\d+)?)\s*[fFdD]?\s*:\s*(\d+(?:\.\d+)?)"
                ).ok()?.captures(amount)?;
                let fallback = captures.get(2)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0)?;
                let upgraded = captures.get(1)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0);
                (fallback, upgraded)
            } else if let Some(capture) = maximum_health {
                let value = capture.get(1)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0)?;
                (value, None)
            } else if crate::regex_cache::cached_regex(
                r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*$"
            ).ok()?.is_match(amount) {
                // A direct max-health amount is 100% max-health true damage.
                (1.0, None)
            } else {
                return None;
            };
            let conditions = if first_max.is_some() && first_max.unwrap().start() < call.start() {
                invert_conditions(shared_conditions.clone())
            } else {
                shared_conditions.clone()
            };
            rules.push(ProjectileImpactRule {
                form: 0, divisor: 1, multiplier: 1.0,
                true_damage_multiplier: Some(fallback_multiplier),
                upgraded_true_damage_multiplier: upgraded_multiplier,
                damage_classes: parse_damage_classes(&arguments, 3),
                attacker_min_fraction: conditions.attacker_health_min_fraction,
                attacker_max_fraction: conditions.attacker_health_max_fraction,
                target_min_fraction: conditions.target_health_min_fraction,
                target_max_fraction: conditions.target_health_max_fraction,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
        }

        if let Some(call) = first_max {
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, call_open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
                .filter(|value| *value > 0)?;
            let multiplier = parse_multiplier(&arguments);
            let conditions = if first_true.is_some() && first_true.unwrap().start() < call.start() {
                invert_conditions(shared_conditions.clone())
            } else {
                shared_conditions.clone()
            };
            rules.push(ProjectileImpactRule {
                form: 0, divisor, multiplier,

                true_damage_multiplier: None,
                upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: conditions.attacker_health_min_fraction,
                attacker_max_fraction: conditions.attacker_health_max_fraction,
                target_min_fraction: conditions.target_health_min_fraction,
                target_max_fraction: conditions.target_health_max_fraction,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: parse_additional_target_multiplier(&arguments),
                });
        }
        }
    }
    if rules.is_empty() && return_behavior.is_none() && split_behavior.is_none() { return None; }
    rules.sort_by_key(|rule| rule.form);
    let block_impact_only = body.contains("Type.BLOCK") || body.contains(".BLOCK");
    let accumulate_pierced_targets = block_impact_only
        && source.contains("hitCreatures")
        && source.contains("func_72872_a");
    let excluded_entity_class = crate::regex_cache::cached_regex(
        r"(?is)instanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*ParticleTrojan)"
    ).ok().and_then(|pattern| pattern.captures(&source))
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned());
    let selection_patterns = projectile_selection_patterns(&source);
    let zero_gravity = projectile_zero_gravity(&source);
    Some(ProjectileImpactProfile {
        area_radius,
        rules,
        boost_negative_effects_on_hit,
        return_behavior,
        block_impact_only,
        accumulate_pierced_targets,
        excluded_entity_class,
        selection_patterns,
        zero_gravity,
        split_behavior,
    })
}

#[derive(Debug, Clone)]
struct ProjectileLaunchProfile {
    shot_count: u32,
    velocity: f32,
    inaccuracy: f32,
    cooldown_ticks: u32,
    weapon_form: Option<u8>,
    random_weapon_form_bound: Option<u8>,
    upgraded: bool,
    split_on_launch: bool,
    ammo_tag: Option<String>,
    maximum_ammo: Option<u32>,
}

fn parse_projectile_number(value: &str) -> Option<f32> {
    value.trim()
        .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()
        .filter(|number| number.is_finite() && *number >= 0.0 && *number <= 1024.0)
}

/// Recover generic hand-fired projectile parameters from a legacy item-use
/// method. Only direct volley, launch-heading and cooldown facts are carried.
fn projectile_launch_profile(registry_name: &str, source_text: &str) -> ProjectileLaunchProfile {
    let source = crate::source::java::strip_java_comments(source_text);
    let fallback = ProjectileLaunchProfile {
        shot_count: 1,
        velocity: 1.5,
        inaccuracy: 1.0,
        cooldown_ticks: 0,
        weapon_form: None,
        random_weapon_form_bound: None,
        upgraded: false,
        split_on_launch: false,
        ammo_tag: None,
        maximum_ammo: None,
    };
    let Some(method) = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).ok().and_then(|regex| regex.find(&source)) else {
        return fallback;
    };
    let Some(signature_open) = method.end().checked_sub(1) else { return fallback; };
    let Ok((_, signature_end)) = crate::source::java::extract_balanced(
        &source, signature_open, '(', ')'
    ) else { return fallback; };
    let Some(body_open) = source[signature_end..].find('{').map(|offset| signature_end + offset) else {
        return fallback;
    };
    let Ok((body, _)) = crate::source::java::extract_balanced(&source, body_open, '{', '}') else {
        return fallback;
    };

    let mut profile = fallback;
    if let Some(count) = crate::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).ok().and_then(|regex| regex.captures(&body))
        .and_then(|capture| capture.get(1))
        .and_then(|capture| capture.as_str().parse::<u32>().ok())
        .filter(|count| (1..=128).contains(count)) {
        profile.shot_count = count;
    }

    if let Some(heading) = crate::regex_cache::cached_regex(
        r"(?is)\b(?:func_184538_a|shootFromRotation)\s*\("
    ).ok().and_then(|regex| regex.find(&body)) {
        if let Some(open) = heading.end().checked_sub(1) {
            if let Ok((arguments, _)) = crate::source::java::extract_balanced(
                &body, open, '(', ')'
            ) {
                let arguments = crate::source::java::split_top_level(&arguments, ',');
                if let Some(value) = arguments.get(4).and_then(|value| parse_projectile_number(value)) {
                    profile.velocity = value.clamp(0.05, 16.0);
                }
                if let Some(value) = arguments.get(5).and_then(|value| parse_projectile_number(value)) {
                    profile.inaccuracy = value.clamp(0.0, 64.0);
                }
            }
        }
    }

    profile.upgraded = crate::regex_cache::cached_regex(
        r"(?is)\.(?:setUpgraded|setDouble)\s*\(\s*\)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    // Only the launcher whose item-use path explicitly arms the projectile
    // enables splitting. Other weapons using the same projectile remain normal.
    profile.split_on_launch = crate::regex_cache::cached_regex(
        r"(?is)\.\s*setSplitting\s*\(\s*\)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    // Legacy counted projectiles store a finite reserve on the stack, then
    // decrement it once per use and delete the last item when exhausted.
    if let Some(initial) = crate::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt)\s*\(\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#
    ).ok().and_then(|regex| regex.captures(&body)) {
        let tag = initial.get(1).map(|value| value.as_str().to_owned());
        let maximum = initial.get(2).and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=100_000).contains(value));
        if let (Some(tag), Some(maximum)) = (tag, maximum) {
            let escaped = regex::escape(&tag);
            let decrements = crate::regex_cache::cached_regex(&format!(
                r#"(?is)(?:func_74768_a|putInt)\s*\(\s*"{escaped}"\s*,[\s\S]*?(?:func_74762_e|getInt)\s*\(\s*"{escaped}"\s*\)\s*-\s*1\s*\)"#
            )).ok().is_some_and(|regex| regex.is_match(&body));
            let removes_empty_stack = body.contains("func_190918_g(1)")
                && crate::regex_cache::cached_regex(&format!(
                    r#"(?is)(?:func_74762_e|getInt)\s*\(\s*"{escaped}"\s*\)\s*(?:==|<=)\s*0"#
                )).ok().is_some_and(|regex| regex.is_match(&body));
            if decrements && removes_empty_stack {
                profile.ammo_tag = Some(tag);
                profile.maximum_ammo = Some(maximum);
            }
        }
    }


    let wanted_registry = registry_name.rsplit(':').next().unwrap_or(registry_name);
    if let Some(form) = crate::regex_cache::cached_regex(
        r#"(?is)\bcase\s+"([^"]+)"\s*:\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*setForm\s*\(\s*\(byte\)\s*(\d+)\s*\)"#
    ).ok().and_then(|regex| regex.captures_iter(&body).find(|capture| {
        capture.get(1).is_some_and(|value| value.as_str() == wanted_registry)
    })).and_then(|capture| capture.get(2))
        .and_then(|capture| capture.as_str().parse::<u8>().ok()) {
        profile.weapon_form = Some(form);
    }
    profile.random_weapon_form_bound = crate::regex_cache::cached_regex(
        r"(?is)\.setForm\s*\(\s*\(byte\)\s*[A-Za-z_$][A-Za-z0-9_$.]*\.nextInt\s*\(\s*(\d+)\s*\)\s*\)"
    ).ok().and_then(|regex| regex.captures(&body))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u8>().ok())
        .filter(|bound| (1..=32).contains(bound));

    if let Some(cooldown) = crate::regex_cache::cached_regex(
        r"(?is)\bgetCooldown\s*\([^)]*\)\s*\{"
    ).ok().and_then(|regex| regex.find(&source)) {
        if let Some(open) = source[cooldown.start()..cooldown.end()].rfind('{')
            .map(|offset| cooldown.start() + offset) {
            if let Ok((cooldown_body, _)) = crate::source::java::extract_balanced(
                &source, open, '{', '}'
            ) {
                if let Some(milliseconds) = crate::regex_cache::cached_regex(
                    r"(?is)\breturn\s+(\d+)\s*;"
                ).ok().and_then(|regex| regex.captures(&cooldown_body))
                    .and_then(|capture| capture.get(1))
                    .and_then(|capture| capture.as_str().parse::<u32>().ok())
                    .filter(|value| *value <= 600_000) {
                    profile.cooldown_ticks = milliseconds.saturating_add(49) / 50;
                }
            }
        }
    }
    profile
}

fn generated_projectile_class(projectile: &ProjectileRecord) -> String {
    format!("ConvertedProjectile{}", java_type_identifier(&projectile.class_name))
}

fn projectile_entity_field(projectile: &ProjectileRecord) -> String {
    java_field_name(&projectile.id, "PROJECTILE")
}

fn projectile_launcher_class(item_id: &str) -> String {
    format!("ProjectileLauncher{}", java_type_identifier(item_id))
}

struct BlockRecord {
    id: String,
    class_name: String,
    source_path: String,
    properties: Map<String, Value>,
    plant_like: bool,
    shape: String,
    source_text: String,
    warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct ArmorPieceRecord {
    id: String,
    class_name: String,
    part: String,
    source_path: String,
    model_source_path: Option<String>,
    generated_model_class: Option<String>,
    durability: u32,
    lore: Vec<String>,
}

#[derive(Debug, Clone)]
struct ArmorSetRecord {
    source_prefix: String,
    material_id: String,
    texture_asset: String,
    armor_texture_path: Option<String>,
    durability_multiplier: u32,
    enchantability: u32,
    defense: BTreeMap<String, u32>,
    toughness: f32,
    knockback_resistance: f32,
    pieces: Vec<ArmorPieceRecord>,
    warnings: Vec<String>,
}

pub fn port_to_neoforge(
    input_roots: &[PathBuf],
    output_root: &Path,
    mod_id_override: Option<&str>,
    mod_name_override: Option<&str>,
    package_override: Option<&str>,
    neoforge_version: &str,
    docs_root: Option<&Path>,
    overwrite: bool,
) -> Result<NeoForgePortReport> {
    if input_roots.is_empty() {
        bail!("port-neoforge requires at least one source folder, JAR, ZIP, Java file, or class file");
    }

    // The docs index does not depend on the mod being ported, so load it on a
    // background thread while the source scans run. It is joined before output
    // is touched, exactly where it used to be loaded.
    let docs_path = docs_root.map(Path::to_path_buf).unwrap_or_else(default_docs_root);
    let docs_loader = std::thread::spawn(move || NeoForgeDocsIndex::load(docs_path));

    let prepared = prepare_sources(input_roots)?;
    let roots = &prepared.roots;
    let primary = roots.first().context("No prepared source root")?;
    // Project scan and mod-graph scan are independent; so are the four content
    // discoveries. Results are unwrapped in the original order so the first
    // reported error is unchanged.
    let (scan_result, graph_result) = rayon::join(
        || scan_project(roots),
        || scan_mod_graph(primary, &roots[1..]),
    );
    let scan = scan_result?;
    let source_metadata = scan.metadata.clone();
    let source_version = detect_source_version(roots, Some(&source_metadata));
    let graph = graph_result?;

    let ((equipment_result, block_result), (armor_result, projectile_result)) = rayon::join(
        || rayon::join(|| discover_equipment_sources(roots), || discover_block_sources(roots)),
        || rayon::join(|| discover_armor_sources(roots), || discover_projectile_sources(roots)),
    );
    let equipment = equipment_result?;
    let block_sources = block_result?;
    let armor_sources = armor_result?;
    let projectile_sources = projectile_result?;

    let source_mod_id = if !source_metadata.modid.trim().is_empty() {
        source_metadata.modid.trim().to_owned()
    } else {
        infer_namespace(primary).unwrap_or_default()
    };
    let target_mod_id = mod_id_override
        .map(str::to_owned)
        .unwrap_or_else(|| normalize_mod_id(if source_mod_id.is_empty() {
            primary.file_name().and_then(|value| value.to_str()).unwrap_or("converted_mod")
        } else {
            &source_mod_id
        }));
    let target_mod_name = mod_name_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .or_else(|| (!source_metadata.name.trim().is_empty()).then(|| source_metadata.name.trim().to_owned()))
        .unwrap_or_else(|| display_name_from_id(&target_mod_id));
    let target_package = package_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("com.modport.{}", target_mod_id));
    let mut native_registry_fields =
        crate::recipe_bridge::source_field_registered_names(roots, &source_mod_id);
    // Compiled-only inputs have no Java field declarations to feed the source
    // registry map. Merge registered static fields from bytecode as well, while
    // retaining BTreeSet ambiguity checks in every downstream resolver.
    if let Ok(compiled_index) = crate::compiled_registry::scan_compiled_registrations(roots) {
        for (owner_field, registry_name) in compiled_index.field_registry {
            if let Some((_, field_name)) = owner_field.rsplit_once('#') {
                native_registry_fields
                    .entry(field_name.to_owned())
                    .or_default()
                    .insert(registry_name);
            }
        }
    }

    // Resolve docs and source metadata before touching output. Invalid input
    // should not leave a half-created target project behind.
    let docs = docs_loader.join()
        .map_err(|_| anyhow::anyhow!("NeoForge docs loader thread panicked"))??;
    let detected_domains = detect_domains(roots, &scan, &graph, &equipment, &block_sources, &armor_sources, &projectile_sources);
    let mut docs_guidance = BTreeMap::new();
    for domain in &detected_domains {
        let guidance = docs.guide(domain, None, 8);
        if !guidance.is_empty() {
            docs_guidance.insert(domain.clone(), guidance);
        }
    }

    let target_project = create_neoforge_project(
        output_root, &target_mod_id, &target_mod_name, &target_package,
        neoforge_version, overwrite
    )?;

    let mut warnings = prepared.warnings.clone();
    warnings.extend(scan.notes.iter().cloned());
    warnings.extend(graph.warnings.iter().cloned());
    warnings.extend(target_project.warnings.iter().cloned());

    let resources_root = output_root.join("src/main/resources");
    let mut resource_files_copied = 0usize;
    for root in roots {
        if !root.is_dir() { continue; }
        let metadata = infer_mod_metadata(root);
        let source_namespace = if !metadata.modid.trim().is_empty() {
            metadata.modid.trim().to_owned()
        } else {
            source_mod_id.clone()
        };
        match copy_source_resources(
            root, &resources_root,
            (!source_namespace.is_empty()).then_some(source_namespace.as_str()),
            Some(&target_mod_id),
        ) {
            Ok(count) => resource_files_copied += count,
            Err(error) => warnings.push(format!("Resource import from {} failed: {error:#}", root.display())),
        }
    }

    match crate::resource_bridge::normalize_model_texture_references(
        &resources_root, &source_mod_id, &target_mod_id
    ) {
        Ok(count) if count > 0 => warnings.push(format!(
            "Normalized {} copied model JSON texture reference(s) against the actual target texture files.",
            count
        )),
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not normalize copied model texture references: {error:#}")),
    }

    let resource_fallbacks = discover_blockstate_fallbacks(roots, &source_mod_id, &mut warnings);
    let fluid_candidates: Vec<BlockSource> = block_sources.iter().chain(resource_fallbacks.iter()).cloned().collect();
    let (mut native_fluids, fluid_discovery_warnings) = discover_native_fluids(roots, &fluid_candidates)?;
    warnings.extend(fluid_discovery_warnings);
    let (fluid_texture_files, fluid_texture_warnings) =
        normalize_fluid_textures(&resources_root, &target_mod_id, &mut native_fluids)?;
    warnings.extend(fluid_texture_warnings);
    for fluid in &mut native_fluids {
        fluid.source_path = prepared.display_source_path(&fluid.source_path);
    }
    warnings.extend(native_fluids.iter().flat_map(|fluid| fluid.warnings.iter().cloned()));
    if !native_fluids.is_empty() {
        warnings.push(format!(
            "Reconstructed {} legacy fluid(s) as native NeoForge source/flowing fluids, liquid blocks, buckets and client texture extensions.",
            native_fluids.len()
        ));
    }

    let native_recipes = export_native_recipes(roots, &resources_root, &source_mod_id, &target_mod_id)?;
    warnings.extend(native_recipes.warnings.iter().cloned());
    if !native_recipes.generated.is_empty() {
        warnings.push(format!("{} native datapack recipe(s) were materialized.", native_recipes.generated.len()));
    }

    let language_lore = LegacyLanguageLoreIndex::load(roots, &source_mod_id);
    let mut tool_materials = compiled_tool_materials(roots)?;
    tool_materials.extend(source_tool_materials(roots, &source_mod_id));
    let mut tool_records = collect_native_tools(
        &equipment, &tool_materials, &language_lore, &mut warnings
    );
    for tool in &mut tool_records {
        tool.source_path = prepared.display_source_path(&tool.source_path);
    }
    let mut item_records = collect_items(
        &equipment, &armor_sources, &language_lore, &mut warnings, &source_version.api_release
    );
    let mut all_block_sources = block_sources.clone();
    let registered_block_ids: BTreeSet<String> = all_block_sources.iter()
        .map(|source| normalized_block_id(&source.registry_name))
        .collect();
    all_block_sources.extend(resource_fallbacks.into_iter().filter(|source| {
        !registered_block_ids.contains(&normalized_block_id(&source.registry_name))
    }));
    let mut block_records = collect_blocks(
        &all_block_sources,
        &mut warnings,
        &native_registry_fields,
        &source_mod_id,
        &target_mod_id,
    );
    // Legacy icons are built as "<modid>:" + unlocalizedName, so the per-registration
    // unlocalized name identifies the sprite for blocks and items alike.
    if let Ok(index) = crate::compiled_registry::scan_compiled_registrations(roots) {
        let unloc: BTreeMap<String, &String> = index.registry_unlocalized.iter()
            .map(|(registry, text)| (registry.to_ascii_lowercase(), text)).collect();
        let display: BTreeMap<String, &String> = index.registry_display_names.iter()
            .map(|(registry, text)| (registry.to_ascii_lowercase(), text)).collect();
        for block in &mut block_records {
            if let Some(text) = display.get(&block.id.to_ascii_lowercase()) {
                block.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
            }
            if !block.source_text.contains("// @icon:") {
                if let Some(text) = unloc.get(&block.id.to_ascii_lowercase()) {
                    block.source_text.push_str(&format!("\n// @icon:{text}\n"));
                }
            }
        }
        for tool in &mut tool_records {
            if let Some(text) = display.get(&tool.id.to_ascii_lowercase()) {
                tool.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
            }
            if !tool.source_text.contains("// @icon:") {
                if let Some(text) = unloc.get(&tool.id.to_ascii_lowercase()) {
                    tool.source_text.push_str(&format!("\n// @icon:{text}\n"));
                }
            }
        }
        for item in &mut item_records {
            if let Some(text) = display.get(&item.id.to_ascii_lowercase()) {
                item.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
            }
            if !item.source_text.contains("// @icon:") {
                if let Some(text) = unloc.get(&item.id.to_ascii_lowercase()) {
                    item.source_text.push_str(&format!("\n// @icon:{text}\n"));
                }
            }
        }
    }
    for block in &mut block_records {
        if let Some(shape) = crate::block_model_bridge::source_blockstate_native_shape(
            roots, &source_mod_id, &block.id
        ) {
            if block.shape != shape {
                block.warnings.push(format!(
                    "Recovered the '{}' native blockstate family from source blockstate/model JSON; generated the matching NeoForge block class.",
                    shape
                ));
                block.shape = shape.to_owned();
            }
        } else if let Some((property, minimum, maximum)) =
            crate::block_model_bridge::source_blockstate_integer_property(
                roots, &source_mod_id, &block.id
            )
        {
            block.shape = "integer_property".to_owned();
            block.properties.insert("native_state_property".to_owned(), json!(property));
            block.properties.insert("native_state_min".to_owned(), json!(minimum));
            block.properties.insert("native_state_max".to_owned(), json!(maximum));
            block.warnings.push(format!(
                "Recovered integer blockstate property '{}={minimum}..{maximum}' from source blockstate JSON; generated a matching IntegerProperty.",
                property
            ));
        }
    }
    for item in &mut item_records {
        item.source_path = prepared.display_source_path(&item.source_path);
    }
    for block in &mut block_records {
        block.source_path = prepared.display_source_path(&block.source_path);
    }
    deduplicate_items(&mut item_records, &mut warnings);
    deduplicate_blocks(&mut block_records, &mut warnings);
    let converted_fluid_block_ids: BTreeSet<String> = native_fluids.iter()
        .map(|fluid| fluid.block_registry_name.clone()).collect();
    block_records.retain(|block| !converted_fluid_block_ids.contains(&block.id));
    for block in &mut block_records {
        if let Some(render_info) = crate::block_model_bridge::source_block_model_render_info(
            roots, &source_mod_id, &block.id
        ) {
            block.properties.insert("model_render_type".to_owned(), json!(render_info.render_type));
            if render_info.no_occlusion {
                block.properties.insert("no_occlusion".to_owned(), json!(true));
            }
            if render_info.no_collision {
                block.properties.insert("no_collision".to_owned(), json!(true));
            }
        }
    }
    // The legacy Java block layer controls the real chunk render pass;
    // it takes precedence over model-only heuristics (notably CUTOUT_MIPPED
    // versus TRANSLUCENT for full transparent blocks).
    for block in &mut block_records {
        if let Some(source) = all_block_sources.iter().find(|source| source.class_name == block.class_name) {
            if let Some((kind, no_occlusion)) = crate::legacy_block_render::source_render_type(&source.source_text) {
                block.properties.insert("model_render_type".to_owned(), json!(kind));
                block.properties.insert("legacy_render_type".to_owned(), json!(kind));
                if no_occlusion { block.properties.insert("no_occlusion".to_owned(), json!(true)); }
            }
        }
    }
    // The blockstate selects the model used in-world. Copy each source
    // blockstate and its model/parent chain into the actual NeoForge output.
    for block in &block_records {
        match crate::block_model_bridge::copy_source_block_model_resources(
            roots, &source_mod_id, &target_mod_id, &block.id, output_root
        ) {
            Ok(copied) => resource_files_copied += copied.len(),
            Err(error) => warnings.push(format!(
                "Could not import placed-block model resources for '{}': {error:#}",
                block.id
            )),
        }
    }
    let block_entity_bindings: Vec<(String, String)> = block_records.iter()
        .map(|block| (block.id.clone(), block.class_name.clone())).collect();
    let mut native_guis = discover_block_guis(roots, &block_entity_bindings)?;
    if let Ok(index) = crate::compiled_registry::scan_compiled_registrations(roots) {
        for block in &mut block_records {
            if block.properties.contains_key("model_render_type") { continue; }
            if let Some((kind, no_occlusion)) = crate::legacy_block_render::render_type(&index, &block.class_name) {
                block.properties.insert("model_render_type".to_owned(), json!(kind));
                block.properties.insert("legacy_render_type".to_owned(), json!(kind));
                if no_occlusion { block.properties.insert("no_occlusion".to_owned(), json!(true)); }
            }
        }
    }
    if let Ok(index) = crate::compiled_registry::scan_compiled_registrations(roots) {
        let compiled_guis = crate::native_gui::discover_compiled_block_guis(&index, &block_entity_bindings);
        for gui in compiled_guis {
            if !native_guis.iter().any(|existing| existing.key == gui.key) {
                native_guis.push(gui);
            }
        }
    }
    native_guis.sort_by(|left, right| {
        left.associated_blocks.cmp(&right.associated_blocks)
            .then(left.source_gui_id.cmp(&right.source_gui_id))
            .then(left.key.cmp(&right.key))
    });
    warnings.extend(native_guis.iter().flat_map(|gui| gui.warnings.iter().cloned()));
    let block_entity_sources = discover_block_entities(roots, &block_entity_bindings)?;
    warnings.extend(block_entity_sources.iter().flat_map(|record| record.warnings.iter().cloned()));
    let mut native_block_entities: Vec<NativeBlockEntityPlan> = block_entity_sources.iter()
        .map(|record| NativeBlockEntityPlan {
            registry_name: record.registry_name.clone(),
            source_class: record.source_class.clone(),
            source_path: prepared.display_source_path(&record.source_path),
            associated_blocks: record.associated_blocks.clone(),
            generated_class: generated_block_entity_class(&record.source_class),
            generated_as: if record.associated_blocks.is_empty() {
                "inventoried only; no matching block registration".to_owned()
            } else {
                "native BlockEntity + EntityBlock + BlockEntityType registration placeholder".to_owned()
            },
            gui: None,
            warnings: record.warnings.clone(),
        }).collect();

    for gui in &native_guis {
        for block_id in &gui.associated_blocks {
            if let Some(block_entity) = native_block_entities.iter_mut()
                .find(|entity| entity.associated_blocks.iter().any(|id| id == block_id)) {
                if block_entity.gui.is_none() {
                    block_entity.gui = Some(gui.clone());
                    block_entity.generated_as = "native MenuProvider block entity with recovered GUI texture/slot layout".to_owned();
                } else {
                    warnings.push(format!("Block '{}' has more than one GUI binding; only the first is attached to its generated block entity.", block_id));
                }
            } else {
                native_block_entities.push(NativeBlockEntityPlan {
                    registry_name: format!("{block_id}_container"),
                    source_class: "GeneratedGuiBlockEntity".to_owned(),
                    source_path: gui.source_path.clone(),
                    associated_blocks: vec![block_id.clone()],
                    generated_class: generated_gui_block_entity_class(block_id),
                    generated_as: "synthetic MenuProvider block entity backing a recovered legacy GUI".to_owned(),
                    gui: Some(gui.clone()),
                    warnings: vec![
                        "A synthetic inventory was created to make the recovered GUI openable. Original machine fields, recipes, NBT and ticking behavior remain unported.".to_owned()
                    ],
                });
            }
        }
    }

    let machine_entity_bindings: Vec<(String, Vec<String>)> = native_block_entities.iter()
        .map(|entity| (entity.source_class.clone(), entity.associated_blocks.clone())).collect();
    let mut native_machine_recipes = discover_native_machine_recipes(
        roots, &source_mod_id, &target_mod_id, &machine_entity_bindings, &native_guis
    )?;
    match crate::compiled_registry::scan_compiled_registrations(roots) {
        Ok(compiled_index) => {
            let compiled_recipes = discover_compiled_native_machine_recipes(
                &compiled_index, &target_mod_id, &machine_entity_bindings, &native_guis
            );
            let mut seen: std::collections::BTreeSet<(String, String, String)> =
                native_machine_recipes.iter().map(|recipe| (
                    recipe.source_recipe_class.clone(), recipe.machine_id.clone(), recipe.recipe_id.clone()
                )).collect();
            let mut added = 0usize;
            for recipe in compiled_recipes {
                let key = (
                    recipe.source_recipe_class.clone(), recipe.machine_id.clone(), recipe.recipe_id.clone()
                );
                if seen.insert(key) {
                    native_machine_recipes.push(recipe);
                    added += 1;
                }
            }
            if added > 0 {
                warnings.push(format!(
                    "Recovered {added} compiled-only legacy machine recipe declaration(s) from bytecode."
                ));
            }
        }
        Err(error) => warnings.push(format!(
            "Compiled machine recipe discovery could not index class files: {error:#}"
        )),
    }
    native_machine_recipes.sort_by(|left, right| {
        (&left.machine_id, &left.recipe_id).cmp(&(&right.machine_id, &right.recipe_id))
    });
    for recipe in &native_machine_recipes {
        warnings.extend(recipe.warnings.iter().cloned());
    }
    if !native_machine_recipes.is_empty() {
        let runtime_count = native_machine_recipes.iter().filter(|recipe| recipe.runtime_supported).count();
        warnings.push(format!(
            "Recovered {} legacy custom-machine recipe declaration(s); {} are wired to the generated machine inventory processor, while the rest need source-specific GUI or processing adapters.",
            native_machine_recipes.len(), runtime_count
        ));
    }

    let mut armor_stats = compiled_armor_stats(roots)?;
    armor_stats.extend(source_armor_stats(roots));
    let native_armors = collect_native_armors(
        &armor_sources,
        &equipment,
        &language_lore,
        &armor_stats,
        &item_records,
        &resources_root,
        &target_mod_id,
    )?;
    let mut occupied_item_ids: BTreeSet<String> = item_records.iter().map(|item| item.id.clone()).collect();
    occupied_item_ids.extend(tool_records.iter().map(|tool| tool.id.clone()));
    occupied_item_ids.extend(native_armors.iter().flat_map(|armor| armor.pieces.iter().map(|piece| piece.id.clone())));
    for fluid in &mut native_fluids {
        let base = format!("{}_bucket", fluid.registry_name);
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while occupied_item_ids.contains(&candidate) {
            candidate = format!("{base}_{suffix}");
            suffix += 1;
        }
        fluid.bucket_registry_name = candidate.clone();
        occupied_item_ids.insert(candidate);
    }
    let native_armor_models = collect_native_armor_models(
        &native_armors, &target_mod_id, &target_package, &mut warnings
    );
    let mut native_health_overlay = crate::native_health::discover_health_overlay(roots)
        .or_else(|| crate::native_health::discover_compiled_health_overlay(&graph.class_files, roots))
        .map(|mut plan| {
            plan.source_path = prepared.display_source_path(&plan.source_path);
            plan
        });
    let mut health_overlay_texture = None;
    if let Some(overlay) = native_health_overlay.as_mut() {
        match crate::native_health::copy_health_overlay_texture(roots, &resources_root, &target_mod_id, overlay) {
            Ok(Some(path)) => health_overlay_texture = Some(path),
            Ok(None) => {
                overlay.texture_path = None;
                overlay.digit_start_u = None;
                overlay.decimal_u = None;
                overlay.separator_u = None;
                overlay.compact_suffix_u = None;
                warnings.push(format!(
                    "Recovered the current/max-health HUD from '{}', but its atlas texture could not be located; emitted the readable font-based counter fallback.",
                    overlay.source_class
                ));
            }
            Err(error) => {
                overlay.texture_path = None;
                overlay.digit_start_u = None;
                overlay.decimal_u = None;
                overlay.separator_u = None;
                overlay.compact_suffix_u = None;
                warnings.push(format!("Could not copy the health HUD atlas: {error:#}; emitted the readable font-based counter fallback."));
            }
        }
        warnings.push(format!(
            "Recovered a generic current/max-health HUD from '{}'; it will be emitted as a native NeoForge GUI layer.",
            overlay.source_class
        ));
    }

    let mut native_combat = crate::native_combat::discover_combat_system(roots)
        .or_else(|| crate::native_combat::discover_compiled_combat_system(&graph.class_files))
        .map(|mut plan| {
            plan.source_path = prepared.display_source_path(&plan.source_path);
            plan
        });
    let armor_reduction_inputs = native_armors.iter().map(|armor| {
        crate::native_combat::NativeArmorSetReductionInput {
            registry_names: armor.pieces.iter().map(|piece| piece.id.clone()).collect(),
            piece_classes: armor.pieces.iter().map(|piece| piece.class_name.clone()).collect(),
        }
    }).collect::<Vec<_>>();
    let armor_aura_inputs = native_armors.iter().map(|armor| {
        let classes = armor.pieces.iter().map(|piece| piece.class_name.as_str())
            .collect::<BTreeSet<_>>();
        let mut source_texts = equipment.iter()
            .filter(|source| classes.contains(source.class_name.as_str()))
            .map(|source| source.source_text.clone())
            .collect::<Vec<_>>();
        source_texts.sort();
        source_texts.dedup();
        crate::native_combat::NativeArmorSetAuraInput {
            registry_names: armor.pieces.iter().map(|piece| piece.id.clone()).collect(),
            source_texts,
        }
    }).collect::<Vec<_>>();
    let held_item_reduction_inputs = item_records.iter().map(|item| {
        crate::native_combat::NativeHeldItemReductionInput {
            registry_name: item.id.clone(),
            class_name: item.class_name.clone(),
            source_text: item.source_text.clone(),
        }
    }).chain(tool_records.iter().map(|item| {
        crate::native_combat::NativeHeldItemReductionInput {
            registry_name: item.id.clone(),
            class_name: item.class_name.clone(),
            source_text: item.source_text.clone(),
        }
    })).collect::<Vec<_>>();
    let owner_reactive_entity_inputs = graph.entities.values().map(|entity| {
        let source_path = graph.java_files.get(&entity.class_name).or_else(|| {
            let simple_name = entity.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&entity.class_name);
            graph.java_files.iter().find(|(class_name, _)| {
                class_name.rsplit(['.', '/', '$']).next().unwrap_or(class_name) == simple_name
            }).map(|(_, path)| path)
        });
        let source_text = source_path.and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        crate::native_combat::NativeHeldItemReductionInput {
            registry_name: entity.registry_name.clone(),
            class_name: entity.class_name.clone(),
            source_text,
        }
    }).collect::<Vec<_>>();
    let tool_charge_item_inputs = held_item_reduction_inputs.iter().map(|item| {
        crate::native_tool_charges::NativeToolChargeItemInput {
            registry_name: item.registry_name.clone(),
            class_name: item.class_name.clone(),
        }
    }).collect::<Vec<_>>();
    let tool_charge_block_inputs = block_sources.iter().map(|block| {
        crate::native_tool_charges::NativeToolChargeBlockInput {
            registry_name: block.registry_name.clone(),
            class_name: block.class_name.clone(),
            source_text: block.source_text.clone(),
        }
    }).collect::<Vec<_>>();
    let native_tool_charge_systems =
        crate::native_tool_charges::discover_native_tool_charge_systems(
            &tool_charge_item_inputs, &tool_charge_block_inputs
        );
    if !native_tool_charge_systems.is_empty() {
        let materials = native_tool_charge_systems.iter()
            .map(|plan| plan.materials.len()).sum::<usize>();
        let ores = native_tool_charge_systems.iter().flat_map(|plan| &plan.materials)
            .filter(|material| material.ore_registry_name.is_some() && material.ore_chunk_registry_name.is_some())
            .count();
        warnings.push(format!(
            "Recovered {} crystal-charged mining tool system(s): {materials} charge materials and {ores} matching ore/chunk rules. Each crystal adds 25 charges per material, capped at 250.",
            native_tool_charge_systems.len()
        ));
        for plan in &native_tool_charge_systems {
            if plan.depleted_ore_registry_name.is_some() && !plan.replenishment_ore_registry_names.is_empty() {
                warnings.push(format!(
                    "Depleted ore '{}' is generated as a random-ticking placeholder and replenishes into one of {} registered ore type(s), matching the legacy Starforge ore cycle.",
                    plan.depleted_ore_registry_name.as_deref().unwrap_or("depleted_ore"),
                    plan.replenishment_ore_registry_names.len()
                ));
            }
        }
    }

    let mut projectile_effect_registry_names =
        crate::native_combat::discover_potion_field_registry_names(roots, &graph.class_files);
    for registry_name in projectile_effect_registry_names.values_mut() {
        if !registry_name.contains(':') {
            *registry_name = format!("{target_mod_id}:{registry_name}");
        }
    }
    let melee_potion_effect_items =
        crate::native_combat::discover_melee_potion_effect_items(
            &held_item_reduction_inputs, &projectile_effect_registry_names
        );
    let (projectile_ward_hit_reactions, cooldown_acceleration_hit_reactions, hit_reaction_warnings) =
        crate::native_combat::discover_max_attack_item_hit_reactions(&held_item_reduction_inputs);
    let (owner_reactive_minions, minion_summon_rules, owner_reactive_warnings) =
        crate::native_combat::discover_owner_reactive_minions_with_classes(
            roots, &owner_reactive_entity_inputs, &held_item_reduction_inputs, &graph.class_files
        );
    let (damage_redirect_rules, damage_redirect_warnings) =
        crate::native_combat::discover_damage_redirect_rules(&owner_reactive_entity_inputs);
    let (hotbar_minion_target_reactions, hotbar_minion_target_warnings) =
        crate::native_combat::discover_hotbar_minion_target_reactions(
            &held_item_reduction_inputs, &owner_reactive_minions
        );
    let hotbar_death_save_items =
        crate::native_combat::discover_hotbar_death_save_items(
            &held_item_reduction_inputs, &projectile_effect_registry_names
        );
    let pickle_entity_registry_names = graph.entities.values().map(|entity| (
        entity.class_name.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(&entity.class_name).to_owned(),
        entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name).to_owned(),
    )).collect::<std::collections::BTreeMap<_, _>>();
    let pickle_man_buff_items =
        crate::native_pickle_buff::discover_compiled_pickle_man_buffs(
            &held_item_reduction_inputs, &graph.class_files, &pickle_entity_registry_names
        );
    let world_splitter_items =
        crate::native_world_splitter::discover_compiled_world_splitters(
            &held_item_reduction_inputs,
            &graph.class_files,
            &pickle_entity_registry_names,
            &projectile_effect_registry_names
        );
    if !world_splitter_items.is_empty() {
        warnings.push(format!(
            "Recovered {} compiled stationary area-effect summon(s), including owner exclusion, periodic potion refresh, and lifetime expiry.",
            world_splitter_items.len()
        ));
    }
    let forbidden_blade_area_items =
        crate::native_combat::discover_forbidden_blade_area_items(&held_item_reduction_inputs);
    let name_selection_items =
        crate::native_combat::discover_name_selection_items_with_classes(
            &held_item_reduction_inputs, &graph.class_files
        );
    if native_combat.is_none()
        && (!melee_potion_effect_items.is_empty()
            || !hotbar_death_save_items.is_empty()
            || !forbidden_blade_area_items.is_empty()
            || !pickle_man_buff_items.is_empty()
            || !name_selection_items.is_empty()
            || !projectile_ward_hit_reactions.is_empty()
            || !cooldown_acceleration_hit_reactions.is_empty()
            || !owner_reactive_minions.is_empty()
            || !minion_summon_rules.is_empty()
            || !hotbar_minion_target_reactions.is_empty()
            || !damage_redirect_rules.is_empty())
    {
        native_combat = Some(crate::native_combat::NativeCombatPlan {
            source_class: "ItemCombatAbilityAdapter".to_owned(),
            ..Default::default()
        });
    }
    let hyper_knuckle_execute_items =
        crate::native_combat::discover_hyper_knuckle_execute_items_with_classes(
            &held_item_reduction_inputs, &graph.class_files
        );
    if native_combat.is_none() && !hyper_knuckle_execute_items.is_empty() {
        native_combat = Some(crate::native_combat::NativeCombatPlan {
            source_class: "CompiledWeaponAbilityAdapter".to_owned(),
            ..Default::default()
        });
    }
    if let Some(combat) = native_combat.as_mut() {
        combat.melee_potion_effect_items = melee_potion_effect_items;
        combat.projectile_ward_hit_reactions = projectile_ward_hit_reactions;
        combat.cooldown_acceleration_hit_reactions = cooldown_acceleration_hit_reactions;
        combat.owner_reactive_minions = owner_reactive_minions;
        combat.minion_summon_rules = minion_summon_rules;
        combat.hotbar_minion_target_reactions = hotbar_minion_target_reactions;
        combat.damage_redirect_rules = damage_redirect_rules;
        if !combat.projectile_ward_hit_reactions.is_empty() || !combat.cooldown_acceleration_hit_reactions.is_empty() {
            warnings.push(format!(
                "Recovered {} paired offhand projectile-ward IHitReactive callback(s) and {} hotbar cooldown-acceleration IHitReactive callback(s).",
                combat.projectile_ward_hit_reactions.len(),
                combat.cooldown_acceleration_hit_reactions.len()
            ));
        }
        warnings.extend(hit_reaction_warnings);
        if !combat.owner_reactive_minions.is_empty() || !combat.minion_summon_rules.is_empty() {
            warnings.push(format!(
                "Recovered {} IOwnerReactive minion callback(s) and {} owner-bound ISummon rule(s).",
                combat.owner_reactive_minions.len(),
                combat.minion_summon_rules.len()
            ));
        }
        warnings.extend(owner_reactive_warnings);
        if !combat.hotbar_minion_target_reactions.is_empty() {
            warnings.push(format!(
                "Recovered {} IHotbarHit owner-minion target reaction(s).",
                combat.hotbar_minion_target_reactions.len()
            ));
        }
        warnings.extend(hotbar_minion_target_warnings);
        if !combat.damage_redirect_rules.is_empty() {
            warnings.push(format!(
                "Recovered {} source-backed relay/mount damage redirect rule(s).",
                combat.damage_redirect_rules.len()
            ));
        }
        warnings.extend(damage_redirect_warnings);
        if !combat.melee_potion_effect_items.is_empty() {
            warnings.push(format!(
                "Recovered {} direct melee potion-effect side effect(s) from registered weapon hit hooks.",
                combat.melee_potion_effect_items.len()
            ));
        }
        combat.hotbar_death_save_items = hotbar_death_save_items;
        if !combat.hotbar_death_save_items.is_empty() {
            warnings.push(format!(
                "Recovered {} IHotbarDeath-style lethal max-health damage save hook(s), including cooldown and source-specific rewards.",
                combat.hotbar_death_save_items.len()
            ));
        }
        combat.forbidden_blade_area_items = forbidden_blade_area_items;
        if !combat.forbidden_blade_area_items.is_empty() {
            warnings.push(format!(
                "Recovered {} source-backed two-mode area health-exchange / missing-health damage weapon profile(s).",
                combat.forbidden_blade_area_items.len()
            ));
        }
    if !pickle_man_buff_items.is_empty() {
            warnings.push(format!(
                "Recovered {} compiled item-to-entity buff rule(s): per-stack true damage, scale, and extra-life rewards.",
                pickle_man_buff_items.len()
            ));
        }
        combat.name_selection_items = name_selection_items;
        if !combat.name_selection_items.is_empty() {
            warnings.push(format!(
                "Recovered {} source-driven item selection-mode cycling rule(s), including timed held-item group rotation.",
                combat.name_selection_items.len()
            ));
        }
        combat.hotbar_damage_charge_items =
            crate::native_combat::discover_hotbar_damage_charge_items(&held_item_reduction_inputs, roots);
        if !combat.hotbar_damage_charge_items.is_empty() {
            warnings.push(format!(
                "Recovered {} generic hotbar max-health damage charge hook(s).",
                combat.hotbar_damage_charge_items.len()
            ));
        }
        combat.max_health_attack_items =
            crate::native_combat::discover_max_health_attack_items(&held_item_reduction_inputs, &graph.class_files, roots);
        if !combat.max_health_attack_items.is_empty() {
            warnings.push(format!(
                "Recovered {} item hit hook(s) that delegate to max-health damage.",
                combat.max_health_attack_items.len()
            ));
        }
        combat.melee_true_damage_items =
            crate::native_combat::discover_melee_true_damage_items(&held_item_reduction_inputs);
        if !combat.melee_true_damage_items.is_empty() {
            warnings.push(format!(
                "Recovered {} source-driven max-health true-damage melee weapon(s) with lifesteal and/or kill rewards.",
                combat.melee_true_damage_items.len()
            ));
        }
        combat.effect_damage_rules = crate::native_combat::discover_potion_damage_rules(roots, &graph.class_files);
        let right_click_attacks = crate::native_combat::discover_right_click_true_damage_items_with_classes(
            &held_item_reduction_inputs, &graph.class_files
        );
        if !right_click_attacks.is_empty() {
            warnings.push(format!(
                "Recovered {} source- or bytecode-driven living-entity ray true-damage weapon ability/abilities.",
                right_click_attacks.len()
            ));
        }
        combat.right_click_true_damage_items = right_click_attacks;
        if !hyper_knuckle_execute_items.is_empty() {
            warnings.push(format!(
                "Recovered {} source-backed low-health offhand execute ability/abilities with target teleport, current-health true damage, and full healing.",
                hyper_knuckle_execute_items.len()
            ));
        }
        combat.hyper_knuckle_execute_items = hyper_knuckle_execute_items;
        let mut right_click_max_health = crate::native_combat::discover_right_click_max_health_items_with_effects(
            &held_item_reduction_inputs, &projectile_effect_registry_names
        );
        right_click_max_health.extend(
            crate::native_combat::discover_compiled_sniper_selection_items_with_classes(
                &held_item_reduction_inputs, &graph.class_files
            )
        );
        right_click_max_health.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
        right_click_max_health.dedup_by(|left, right| left.registry_name == right.registry_name);
        if !right_click_max_health.is_empty() {
            warnings.push(format!(
                "Recovered {} potion-scaled direct or chained max-health ray attack(s).",
                right_click_max_health.len()
            ));
        }
        combat.right_click_max_health_items = right_click_max_health;
        let mode_switch_melee = crate::native_combat::discover_mode_switch_melee_items(
            &held_item_reduction_inputs
        );
        if !mode_switch_melee.is_empty() {
            warnings.push(format!(
                "Recovered {} source-driven two-mode melee ability/abilities.",
                mode_switch_melee.len()
            ));
        }
        combat.mode_switch_melee_items = mode_switch_melee;
        let name_selection = crate::native_combat::discover_name_selection_items(
            &held_item_reduction_inputs
        );
        if !name_selection.is_empty() {
            warnings.push(format!(
                "Recovered {} dynamic name-group selection weapon ability/abilities.",
                name_selection.len()
            ));
        }
        combat.name_selection_items = name_selection;
        let phantom_blade_items = crate::native_combat::discover_phantom_blade_items(
            &held_item_reduction_inputs
        );
        if !phantom_blade_items.is_empty() {
            warnings.push(format!(
                "Recovered {} source-driven teleport-and-harmful-effect-transfer weapon ability/abilities.",
                phantom_blade_items.len()
            ));
        }
        combat.phantom_blade_items = phantom_blade_items;

        combat.mining_bonus_drops =
            crate::native_combat::discover_mining_bonus_drops(roots, &held_item_reduction_inputs);
        if !combat.mining_bonus_drops.is_empty() {
            warnings.push(format!(
                "Recovered {} generic tool-specific block-harvest bonus drop rule(s).",
                combat.mining_bonus_drops.len()
            ));
        }
        if !combat.effect_damage_rules.is_empty() {
            warnings.push(format!(
                "Recovered {} source-driven combat effect policy/policies for max-health damage.",
                combat.effect_damage_rules.len()
            ));
        }
        let armor_reduction = crate::native_combat::discover_equipment_damage_reduction(
            roots, &graph.class_files, &armor_reduction_inputs
        );
        let held_item_reductions =
            crate::native_combat::discover_held_item_reductions(&held_item_reduction_inputs);
        let true_damage_reductions = held_item_reductions.iter()
            .filter(|rule| rule.true_damage_reduction.is_some())
            .collect::<Vec<_>>();
        if !true_damage_reductions.is_empty() {
            warnings.push(format!(
                "Recovered {} separate IMaxReducible.trueReduceMaxDamage hook(s) for true-damage hits.",
                true_damage_reductions.len()
            ));
        }
        combat.equipment_reduction = crate::native_combat::merge_held_item_reductions(
            armor_reduction, held_item_reductions
        );
        let held_item_reactions =
            crate::native_combat::discover_held_item_reactions(&held_item_reduction_inputs);
        if !held_item_reactions.is_empty() {
            warnings.push(format!(
                "Recovered {} held-item damage reaction hook(s).",
                held_item_reactions.len()
            ));
        }
        combat.equipment_reduction = crate::native_combat::merge_held_item_reactions(
            combat.equipment_reduction.take(), held_item_reactions
        );
        let entity_class_to_registry_name = graph.entities.values().map(|entity| {
            (
                entity.class_name.rsplit('.').next().unwrap_or(&entity.class_name).to_owned(),
                entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name).to_ascii_lowercase(),
            )
        }).collect::<BTreeMap<_, _>>();
        let (nullable_projectile_reactions, nullable_reaction_warnings) =
            crate::native_nullable::discover_nullable_projectile_reactions(
                &held_item_reduction_inputs, &entity_class_to_registry_name
            );
        warnings.extend(nullable_reaction_warnings);
        if !nullable_projectile_reactions.is_empty() {
            warnings.push(format!(
                "Recovered {} generic IMaxNullable radial projectile reaction(s).",
                nullable_projectile_reactions.len()
            ));
        }
        combat.equipment_reduction = crate::native_nullable::merge_nullable_projectile_reactions(
            combat.equipment_reduction.take(), nullable_projectile_reactions
        );
        let bound_target_restrictions =
            crate::native_combat::discover_bound_target_damage_restrictions(&held_item_reduction_inputs);
        if !bound_target_restrictions.is_empty() {
            warnings.push(format!(
                "Recovered {} expiring entity-binding damage restriction rule(s) from held items.",
                bound_target_restrictions.len()
            ));
        }
        combat.equipment_reduction = crate::native_combat::merge_bound_target_damage_restrictions(
            combat.equipment_reduction.take(), bound_target_restrictions
        );
        let armor_auras = crate::native_combat::discover_armor_set_auras(&armor_aura_inputs);
        if !armor_auras.is_empty() {
            warnings.push(format!(
                "Recovered {} generic full-set armor tick aura(s), including health-scaled life-drain behavior.",
                armor_auras.len()
            ));
        }
        combat.equipment_reduction = crate::native_combat::merge_armor_set_auras(
            combat.equipment_reduction.take(), armor_auras
        );
        if let Some(reduction) = combat.equipment_reduction.as_ref() {
            if !reduction.armor_piece_ids.is_empty() {
                warnings.push(format!(
                    "Recovered generic armor mitigation: {:.1}% per custom armor piece, {:.1}% for a complete set, {:.1}% for an enhanced set, with a {:.1}% minimum damage multiplier.",
                    reduction.per_piece_reduction * 100.0,
                    reduction.normal_set_bonus * 100.0,
                    reduction.enhanced_set_bonus * 100.0,
                    reduction.minimum_multiplier * 100.0
                ));
            }
            if !reduction.held_item_reductions.is_empty() {
                warnings.push(format!(
                    "Recovered {} generic held-item damage mitigation rule(s), including any source-backed health thresholds.",
                    reduction.held_item_reductions.len()
                ));
            }
        }
    }
    if let Some(combat) = native_combat.as_ref().filter(|combat| {
        combat.max_health_fraction || combat.fixed_true_damage || !combat.damage_types.is_empty()
    }) {
        warnings.push(format!(
            "Recovered generic max-health-scaled / fixed true-damage behavior from '{}'; shared damage helpers and the armor-bypassing damage type will be generated. Source-specific item, potion and life hooks remain separate adapters.",
            combat.source_class
        ));
    }

    let mut native_entities = collect_native_entities(&graph.entities);
    if let Some(combat) = native_combat.as_mut() {
        for rule in &mut combat.right_click_true_damage_items {
            if let Some(ghost_class) = rule.ghost_entity_class_name.as_deref() {
                if let Some(entity) = native_entities.iter().find(|entity| {
                    compact(&entity.class_name) == compact(ghost_class)
                }) {
                    rule.ghost_entity_registry_name = Some(normalized_id(&entity.registry_name));
                }
            }
        }
    }
    if let Ok(index) = crate::compiled_registry::scan_compiled_registrations(roots) {
        let flyers = crate::legacy_flying::flying_entity_classes(&index);
        let aquatic_mobs = crate::legacy_flying::water_entity_classes(&index);
        for entity in &mut native_entities {
            let simple = entity.class_name.rsplit(['.', '/']).next().unwrap_or(&entity.class_name);
            if flyers.contains(simple) { entity.flying_mob = true; }
            if aquatic_mobs.contains(simple) { entity.water_mob = true; }
        }
    }
    let native_multi_life = crate::native_multilife::discover_multi_life_entities(&graph, &native_entities);
    if let Some(life) = native_multi_life.as_ref() {
        warnings.push(format!(
            "Recovered persistent multi-life behavior for {} registered entity type(s) from {} source base class(es).",
            life.entities.len(), life.detected_base_classes.len()
        ));
    }

    let native_raw_cube_pickups = collect_native_raw_cube_pickups(
        &graph, &native_entities, &equipment, &item_records
    );
    for pickup in &native_raw_cube_pickups {
        warnings.extend(pickup.warnings.iter().cloned());
    }
    let native_entity_model_sources = collect_native_entity_models(
        &graph, &native_entities, &native_raw_cube_pickups,
        &target_mod_id, &target_package, &mut warnings
    );
    let native_entity_models: Vec<NativeEntityModelPlan> = native_entity_model_sources
        .iter().map(|model| model.plan.clone()).collect();
    for entity in &native_entities {
        if !native_entity_models.iter().any(|model| model.entity_registry_name == normalized_id(&entity.registry_name)) {
            warnings.push(format!(
                "No usable source model/renderer link was recovered for entity '{}'; its generic fallback renderer remains.",
                entity.registry_name
            ));
        }
    }
    // Only bind automatically to generic Item records here. Tiered tools have
    // their own generated classes and should not be pointed at a launcher class
    // that would conflict with their specialized constructor.
    let launchable_item_ids: BTreeSet<String> = item_records.iter().map(|item| item.id.clone()).collect();
    let mut native_projectile_records = collect_native_projectiles(
        &projectile_sources, &equipment, &launchable_item_ids,
        &projectile_effect_registry_names, &graph.class_files
    );
    for projectile in &mut native_projectile_records {
        projectile.source_path = prepared.display_source_path(&projectile.source_path);
    }
    let native_projectile_models = collect_native_projectile_models(
        &graph, &native_projectile_records, roots, &resources_root,
        &source_mod_id, &target_mod_id, &target_package, &mut warnings
    );
    for item in &mut item_records {
        item.projectile_entity = native_projectile_records.iter()
            .find(|projectile| projectile.primary_bound_items.iter().any(|item_id| item_id == &item.id))
            .or_else(|| native_projectile_records.iter()
                .find(|projectile| projectile.bound_items.iter().any(|item_id| item_id == &item.id)))
            .map(|projectile| projectile.id.clone())
            // Only the empty critter cage is thrown; caged items release their mob when used on a block.
            .filter(|_| !(item.class_name == "CritterCage" && !item.id.ends_with("cageempty")));
    }
    let projectile_trails = native_projectile_records.iter()
        .filter_map(|projectile| {
            let source = projectile_sources.iter().find(|source| {
                normalized_id(&source.registry_name) == projectile.id
            })?;
            let profile = source_projectile_trail_profile(&source.source_text).or_else(|| {
                let class_path = compiled_class_path(&graph.class_files, &source.class_name)?;
                let bytes = fs::read(class_path).ok()?;
                let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
                compiled_projectile_trail_profile(&class)
            })?;
            Some(crate::native_combat::NativeProjectileTrailRule {
                projectile_registry_name: projectile.id.clone(),
                particle_registry_name: profile.0,
                particles_per_tick: profile.1,
            })
        })
        .collect::<Vec<_>>();
    if !projectile_trails.is_empty() {
        if native_combat.is_none() {
            native_combat = Some(crate::native_combat::NativeCombatPlan {
                source_class: "ProjectileVisualAdapter".to_owned(),
                ..Default::default()
            });
        }
        if let Some(combat) = native_combat.as_mut() {
            combat.projectile_trails = projectile_trails.clone();
        }
        warnings.push(format!(
            "Recovered {} source-backed client-side projectile trail(s), including legacy particle identity and spawn cadence.",
            projectile_trails.len()
        ));
    }

    let creative_tab_catalog = CreativeTabCatalog::load(roots);
    let creative_tab_assignments = native_creative_tab_assignments(
        &creative_tab_catalog,
        &item_records,
        &tool_records,
        &block_records,
        &native_armors,
        &equipment,
        &block_sources,
        &native_registry_fields,
    );
    if !creative_tab_assignments.is_empty() {
        warnings.push(format!(
            "Assigned {} generated item(s) to recovered legacy/modern vanilla and custom creative tabs.",
            creative_tab_assignments.values().map(BTreeSet::len).sum::<usize>()
        ));
    }
    let mut legacy_mob_interactions = scan_legacy_mob_interactions_with_compiled(
        roots, &equipment, &native_registry_fields, &native_entities, &graph.class_files
    );
    if native_combat.is_none()
        && legacy_mob_interactions.supermutation_ai.iter()
            .any(|behavior| behavior.ranged_projectile_damage_divisor.is_some())
    {
        native_combat = Some(crate::native_combat::NativeCombatPlan {
            source_class: "LegacyRangedProjectileDamageAdapter".to_owned(),
            ..Default::default()
        });
    }
    let (block_interactions, block_interaction_warnings) =
        scan_legacy_specific_block_interactions(&block_sources, &native_registry_fields);
    legacy_mob_interactions.block_interactions = block_interactions;
    legacy_mob_interactions.warnings.extend(block_interaction_warnings);
    let (special_harvests, special_harvest_warnings) =
        crate::legacy_mob_interactions::scan_legacy_special_harvests(&block_sources, &native_registry_fields);
    legacy_mob_interactions.special_harvests = special_harvests;
    legacy_mob_interactions.warnings.extend(special_harvest_warnings);
    legacy_mob_interactions.warnings.sort();
    legacy_mob_interactions.warnings.dedup();
    if !legacy_mob_interactions.is_empty() {
        warnings.push(format!(
            "Recovered {} deviator item(s), {} mob analyzer charge sequence(s), {} species-specific deviant input/output trade(s), {} simple block-use interaction(s), {} ISpecialHarvest block contract(s) ({} executable), and {} projectile block-impact reward branch(es).",
            legacy_mob_interactions.deviator_items.len(),
            legacy_mob_interactions.analyzers.len(),
            legacy_mob_interactions.deviant_entity_inputs.len(),
            legacy_mob_interactions.block_interactions.len(),
            legacy_mob_interactions.special_harvests.len(),
            legacy_mob_interactions.special_harvests.iter().filter(|harvest| harvest.runtime_supported).count(),
            legacy_mob_interactions.projectile_block_drops.len()
        ));
        warnings.extend(legacy_mob_interactions.warnings.iter().cloned());
        if legacy_mob_interactions.deviator_items.iter().any(|item| item.supermutates) {
            let movement_updates = legacy_mob_interactions.supermutation_ai.iter()
                .filter(|behavior| behavior.movement_speed_base.is_some())
                .count();
            let ranged_updates = legacy_mob_interactions.supermutation_ai.iter()
                .filter(|behavior| behavior.ranged_attack_delay_base.is_some())
                .count();
            let mutation_attacks = legacy_mob_interactions.mutation_attacks.len();
            warnings.push(format!(
                "Supermutation supports synchronized mutation state and recovered stage textures, applies {movement_updates} mutation-scaled movement update(s), emits {ranged_updates} mutation-scaled mutable ranged goal(s), and carries {mutation_attacks} mutation-scaled max-health attack profile(s)."
            ));
        }
    }
    let legacy_potion_effects = crate::native_combat::discover_legacy_potion_effects(roots, &graph.class_files);
    let legacy_effect_fields: BTreeSet<String> = legacy_potion_effects.iter()
        .filter(|effect| !effect.field_name.trim().is_empty())
        .map(|effect| effect.field_name.clone())
        .collect();
    let mut legacy_held_items = crate::legacy_held_items::scan_legacy_held_items(
        roots, &equipment, &legacy_effect_fields
    );
    legacy_held_items.retain(|plan| item_records.iter().any(|item| item.id == plan.registry_name));
    if !legacy_held_items.is_empty() {
        warnings.push(format!(
            "Recovered {} registered IHeldTick item behavior(s), including {} held-item sound(s) and {} use-triggered sound/effect action(s).",
            legacy_held_items.len(),
            legacy_held_items.iter().filter(|plan| plan.held_sound_id.is_some()).count(),
            legacy_held_items.iter().filter(|plan| plan.use_sound_id.is_some() || plan.effect_field.is_some()).count()
        ));
        warnings.extend(legacy_held_items.iter().flat_map(|plan| plan.warnings.iter().cloned()));
    }
    let available_projectiles: BTreeMap<String, String> = native_projectile_records.iter()
        .map(|projectile| (projectile.class_name.clone(), projectile.id.clone()))
        .collect();
    let legacy_effect_ticks = crate::legacy_held_items::scan_legacy_effect_tick_runtime_with_classes(
        roots, &legacy_effect_fields, &available_projectiles, &graph.class_files
    );
    if !legacy_effect_ticks.is_empty() {
        warnings.push(format!(
            "Recovered {} potion-driven projectile tick runtime(s), including escalating burst cadence and source-linked projectiles.",
            legacy_effect_ticks.len()
        ));
        warnings.extend(legacy_effect_ticks.iter().flat_map(|plan| plan.warnings.iter().cloned()));
    }
    for item in &legacy_held_items {
        if let Some(effect) = item.effect_field.as_ref() {
            if !legacy_effect_ticks.iter().any(|runtime| &runtime.effect_field == effect) {
                warnings.push(format!(
                    "Item '{}' applies effect '{}', but its periodic living-tick handler was not recovered from the available sources.",
                    item.registry_name, effect
                ));
            }
        }
    }
    let legacy_item_actions = scan_legacy_item_actions(
        roots, &equipment, &source_mod_id, &target_mod_id
    );
    if !legacy_item_actions.is_empty() {
        warnings.push(format!(
            "Recovered {} registered item dimension-action plan(s): {} item-use route(s), {} block-break trigger(s).",
            legacy_item_actions.len(),
            legacy_item_actions
                .iter()
                .map(|action| action.use_routes.len())
                .sum::<usize>(),
            legacy_item_actions
                .iter()
                .filter(|action| action.block_break.is_some())
                .count()
        ));
        warnings.extend(
            legacy_item_actions
                .iter()
                .flat_map(|action| action.warnings.iter().cloned()),
        );
    }
    let legacy_block_actions = scan_legacy_block_actions(
        roots, &block_sources, &source_mod_id, &target_mod_id
    );
    if !legacy_block_actions.is_empty() {
        let routes = legacy_block_actions
            .iter()
            .map(|action| action.use_routes.len())
            .sum::<usize>();
        let tiered_gates = legacy_block_actions.iter()
            .filter(|action| action.security_gate.is_some())
            .count();
        warnings.push(format!(
            "Recovered {} registered portal/gate block action plan(s), including {tiered_gates} tiered clearance gate(s), with {routes} server-side activation route(s).",
            legacy_block_actions.len()
        ));
        warnings.extend(
            legacy_block_actions
                .iter()
                .flat_map(|action| action.warnings.iter().cloned()),
        );
    }
    let native_projectiles: Vec<NativeProjectilePlan> = native_projectile_records.iter().map(|projectile| {
        let mut warnings = Vec::new();
        if projectile.impact.is_none() {
            warnings.push("The source projectile is emitted as a generic ThrowableItemProjectile. Original impact effects, damage, explosions, pickup rules, custom gravity, and specialized physics are not ported.".to_owned());
        }
        if projectile.bound_item.is_none() {
            warnings.push("No registered source item was linked; the generated entity displays a snowball by default and can be summoned, but no launcher item is generated.".to_owned());
        }
        NativeProjectilePlan {
            registry_name: projectile.id.clone(),
            source_class: projectile.class_name.clone(),
            bound_item: projectile.bound_item.clone(),
            bound_items: projectile.bound_items.clone(),
            impact_effects_recovered: projectile.impact.is_some(),
            impact_behavior: projectile.impact.as_ref().map(|profile| {
                if profile.area_radius.is_some() { "form-gated max-health area impact".to_owned() }
                else { "form-gated max-health entity impact".to_owned() }
            }).unwrap_or_else(|| "generic throwable impact".to_owned()),
            generated_as: if projectile.impact.is_some() {
                "native throwable with source-recovered form-specific impact damage".to_owned()
            } else {
                "native ThrowableItemProjectile with ThrownItemRenderer and source-configured launchers for linked registered items".to_owned()
            },
            warnings,
        }
    }).collect();
    let mut generated_java_files = write_native_registries(
        output_root,
        &resources_root,
        &target_package,
        &target_mod_id,
        &item_records,
        &tool_records,
        &block_records,
        &native_fluids,
        &native_armors,
        &native_entities,
        &native_raw_cube_pickups,
        &native_block_entities,
        &native_machine_recipes,
        &native_recipes.brewing,
        &native_projectile_records,
        &creative_tab_assignments,
        &creative_tab_catalog.custom_tabs,
        &native_guis,
        native_health_overlay.as_ref(),
        native_multi_life.as_ref(),
        native_combat.as_ref(),
        &native_tool_charge_systems,
        &native_entity_model_sources,
        &native_projectile_models,
        &native_armor_models,
        &legacy_item_actions,
        &legacy_block_actions,
        &legacy_mob_interactions,
        &graph.class_files,
        &graph.registrations,
        &legacy_held_items,
        &legacy_effect_ticks,
    )?;
    if let Some(life) = native_multi_life.as_ref() {
        generated_java_files.extend(crate::native_multilife::write_multi_life_events_java(
            output_root, &target_package, life
        )?);
    }
    let mut generated_resource_files = write_native_resources(
        &resources_root, &target_mod_id, &item_records, &tool_records, &block_records, &native_armors, &native_fluids
    )?;
    apply_source_armor_names(roots, &source_mod_id, &resources_root, &target_mod_id, &native_armors);
    let mut migrated_language = crate::localization::migrate_legacy_language_entries(
        roots, &source_mod_id, &target_mod_id
    );
    for (tab_id, tab) in &creative_tab_catalog.custom_tabs {
        let key = format!("itemGroup.{target_mod_id}.{tab_id}");
        if !migrated_language.contains_key(&key) {
            let legacy_key = format!("itemGroup.{target_mod_id}.tab_{tab_id}");
            let title = migrated_language.get(&legacy_key).cloned().unwrap_or_else(|| tab.title.clone());
            migrated_language.insert(key, title);
        }
    }
    for gui in &native_guis {
        migrated_language.entry(format!("container.{target_mod_id}.{}", gui.key))
            .or_insert_with(|| display_name_from_id(&gui.key));
    }
    for effect in &legacy_potion_effects {
        migrated_language.entry(format!("effect.{target_mod_id}.{}", effect.registry_name))
            .or_insert_with(|| display_name_from_id(&effect.registry_name));
    }
    if !migrated_language.is_empty() {
        let lang_path = resources_root.join("assets").join(&target_mod_id).join("lang/en_us.json");
        if let Some(parent) = lang_path.parent() { fs::create_dir_all(parent)?; }
        let mut entries = if lang_path.is_file() {
            serde_json::from_slice::<Value>(&fs::read(&lang_path)?).ok()
                .and_then(|value| value.as_object().cloned()).unwrap_or_default()
        } else { Map::new() };
        for (key, value) in migrated_language {
            entries.insert(key, json!(value));
        }
        fs::write(&lang_path, format!("{}\n", serde_json::to_string_pretty(&Value::Object(entries))?))?;
    }
    let mut mode_model_variants = BTreeMap::<String, usize>::new();
    if let Some(combat) = native_combat.as_ref() {
        for rule in &combat.mode_switch_melee_items {
            mode_model_variants.insert(normalized_id(&rule.registry_name), 2);
        }
        for rule in combat.max_health_attack_items.iter().filter(|rule| rule.mode_toggle_tag.is_some()) {
            mode_model_variants.insert(normalized_id(&rule.registry_name), 2);
        }
        for rule in &combat.name_selection_items {
            mode_model_variants.insert(normalized_id(&rule.registry_name), rule.group_patterns.len().max(1));
        }
    }
    generated_resource_files.extend(write_mode_item_model_variants(
        &resources_root, &target_mod_id, &item_records, &tool_records, &mode_model_variants
    )?);
    generated_resource_files.extend(write_missing_entity_texture(&resources_root, &target_mod_id)?);
    if let Some(path) = health_overlay_texture {
        if !generated_resource_files.contains(&path) {
            generated_resource_files.push(path);
        }
    }
    generated_resource_files.extend(fluid_texture_files);
    match write_machine_recipe_resources(&resources_root, &target_mod_id, &native_machine_recipes) {
        Ok(files) => generated_resource_files.extend(files),
        Err(error) => warnings.push(format!("Could not write recovered machine recipe resources: {error:#}")),
    }
    match crate::legacy_biome::relocate_structure_templates(&resources_root) {
        Ok(files) if !files.is_empty() => {
            warnings.push(format!(
                "{} legacy structure template(s) were moved to data/<mod>/structure; placement call sites still require recovery unless emitted by a source-backed worldgen feature.",
                files.len()
            ));
            generated_resource_files.extend(files);
        }
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not relocate structure templates: {error:#}")),
    }
    match crate::compiled_registry::scan_compiled_registrations(input_roots) {
        Ok(index) => {
            let biomes = crate::legacy_biome::scan_legacy_biomes(&index);
            if let Some(combat) = native_combat.as_mut() {
                let mut biome_damage_classes =
                    crate::native_combat::discover_biome_damage_classes(roots, &biomes);
                let compiled_biome_damage_classes =
                    crate::native_combat::discover_compiled_biome_damage_classes(&graph.class_files, &biomes);
                for recovered in compiled_biome_damage_classes {
                    if !biome_damage_classes.iter().any(|existing| existing.biome_slug == recovered.biome_slug) {
                        biome_damage_classes.push(recovered);
                    }
                }
                biome_damage_classes.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
                combat.biome_damage_classes = biome_damage_classes;
                if !combat.biome_damage_classes.is_empty() {
                    warnings.push(format!(
                        "Recovered damage-class allowlists for {} biome(s) from source and compiled return-value behavior.",
                        combat.biome_damage_classes.len()
                    ));
                }
            }
            if !biomes.is_empty() {
                match crate::legacy_biome::write_legacy_biomes(&resources_root, &target_mod_id, &biomes) {
                    Ok(files) => {
                        warnings.push(format!(
                            "{} legacy biome(s) were emitted with recovered climate values; custom decorate hooks are translated separately when a matching source-backed generator/biome pair is recovered.",
                            files.len()
                        ));
                        generated_resource_files.extend(files);
                    }
                    Err(error) => warnings.push(format!("Could not write legacy biomes: {error:#}")),
                }
            }
            let mut biome_fields = crate::legacy_biome::biome_static_fields(&index, &biomes);
            let mut spawn_rules = crate::legacy_spawn::scan_spawn_rules(&index);
            let scanned_dimensions = crate::legacy_dimension::scan_legacy_dimensions(&index);
            let mut dimension_spawns = crate::legacy_bytecode_dimensions::scan_dimension_spawns(&index, &scanned_dimensions);
            let provider_listed: std::collections::BTreeSet<String> = dimension_spawns.iter()
                .flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned)).collect();
            dimension_spawns.extend(crate::legacy_bytecode_dimensions::scan_biome_class_spawns(&index, &scanned_dimensions, &provider_listed));
            for rule in &dimension_spawns {
                for field in &rule.biome_fields {
                    if let Some(slug) = field.strip_prefix("DIM.") {
                        biome_fields.insert(field.clone(), format!("dim_{slug}"));
                    }
                }
            }
            spawn_rules.extend(dimension_spawns);
            let dimension_restricted_classes: BTreeSet<String> = native_entities.iter()
                .filter(|entity| entity.behavior.spawn_rules.dimension_id.is_some_and(|dimension| dimension != 0))
                .map(|entity| compact(&entity.class_name))
                .collect();
            spawn_rules.retain(|rule| {
                !dimension_restricted_classes.contains(&compact(&rule.entity_class))
                    || !rule.biome_fields.is_empty()
                    || !rule.biome_types.is_empty()
            });
            if !spawn_rules.is_empty() {
                let registry_by_class: BTreeMap<String, String> = native_entities.iter()
                    .map(|entity| (entity.class_name.clone(), normalized_id(&entity.registry_name))).collect();
                match crate::legacy_spawn::write_spawn_rules(&resources_root, &target_mod_id, &spawn_rules, &registry_by_class, &biome_fields) {
                    Ok(files) => {
                        if !files.is_empty() {
                            warnings.push(format!(
                                "{} natural spawn biome modifier(s) were emitted; mod biomes named in the spawn call are targeted directly, BiomeDictionary types map to tags, and unrestricted rules fall back to the overworld tag.",
                                files.len()
                            ));
                        }
                        generated_resource_files.extend(files);
                    }
                    Err(error) => warnings.push(format!("Could not write legacy spawn rules: {error:#}")),
                }
            }
            let mut dimensions = crate::legacy_dimension::scan_legacy_dimensions(&index);
            for dim in &mut dimensions {
                if let Some(provider) = dim.biome_provider.clone() {
                    dim.biome_slug = crate::legacy_biome::biome_for_provider(&index, &provider, &biomes);
                }
            }
            if !dimensions.is_empty() {
                let detected_grid_plans = crate::legacy_grid_worldgen::scan_legacy_grid_generators(
                    roots, &index, &dimensions, &source_mod_id, &target_mod_id
                );
                let detected_cartographer_plans =
                    crate::legacy_grid_worldgen::scan_legacy_cartographer_generators(roots, &dimensions);
                let detected_random_template_plans =
                    crate::legacy_grid_worldgen::scan_legacy_outpost_random_generators(roots, &dimensions);
                let mut active_grid_plans = Vec::new();
                let mut active_cartographer_plans = Vec::new();
                let mut active_random_template_plans = Vec::new();
                let detected_mirror_plans =
                    crate::legacy_dimension_mirror::scan_legacy_dimension_mirror_plans(roots, &index, &dimensions);
                let mut active_mirror_plans = Vec::new();
                if !detected_mirror_plans.is_empty() {
                    match crate::legacy_dimension_mirror::write_legacy_dimension_mirror_java(
                        output_root, &target_package, &target_mod_id, &detected_mirror_plans
                    ) {
                        Ok(files) => {
                            generated_java_files.extend(files);
                            active_mirror_plans = detected_mirror_plans.clone();
                            warnings.push(format!(
                                "{} legacy chunk-mirroring dimension handler(s) were translated from chunk-load behavior.",
                                active_mirror_plans.len()
                            ));
                        }
                        Err(error) => warnings.push(format!(
                            "Could not emit legacy chunk-mirroring dimension handler; affected dimensions retain the void fallback: {error:#}"
                        )),
                    }
                }
                let needs_grid_codec = !detected_grid_plans.is_empty()
                    || !detected_cartographer_plans.is_empty()
                    || !detected_random_template_plans.is_empty()
                    || dimensions.iter().any(|dimension| !dimension.fixed_placements.is_empty());
                if needs_grid_codec {
                    match crate::legacy_grid_worldgen::write_legacy_grid_generator_java(
                        output_root, &target_package, &target_mod_id
                    ) {
                        Ok(files) => {
                            generated_java_files.extend(files);
                            active_grid_plans = detected_grid_plans.clone();
                            active_cartographer_plans = detected_cartographer_plans.clone();
                            active_random_template_plans = detected_random_template_plans.clone();
                        }
                        Err(error) => warnings.push(format!(
                            "Could not emit native legacy template chunk generator; affected dimensions retain the conservative fallback: {error:#}"
                        )),
                    }
                }

                let mut detected_noise_plans = crate::legacy_noise_worldgen::scan_legacy_noise_generators(
                    roots, &source_mod_id, &target_mod_id, &index, &dimensions, &biomes, &biome_fields
                );
                let bytecode_noise_plans = crate::legacy_bytecode_dimensions::scan_noise_plans(
                    &index, &dimensions, &biomes, &target_mod_id, &detected_noise_plans
                );
                detected_noise_plans.extend(bytecode_noise_plans);
                let detected_cave_plans = crate::legacy_noise_worldgen::scan_legacy_cave_generators(
                    roots, &index, &detected_noise_plans, &target_mod_id
                );
                let cave_plan = detected_cave_plans.first();
                let mut active_noise_plans = Vec::new();
                if !detected_noise_plans.is_empty() {
                    match crate::legacy_noise_worldgen::write_legacy_noise_generator_java(
                        output_root, &target_package, &target_mod_id, cave_plan
                    ) {
                        Ok(files) => {
                            generated_java_files.extend(files);
                            active_noise_plans = detected_noise_plans.clone();
                        }
                        Err(error) => warnings.push(format!(
                            "Could not emit native legacy octave-noise chunk generator; affected dimensions retain the conservative fallback: {error:#}"
                        )),
                    }
                }

                let detected_decoration_plans = crate::legacy_biome_decoration::scan_legacy_biome_decorations(
                    roots, &index, &active_noise_plans, &biomes, &target_mod_id
                );
                if !detected_decoration_plans.is_empty() {
                    match crate::legacy_biome_decoration::write_legacy_biome_decoration(
                        output_root, &resources_root, &target_package, &target_mod_id,
                        &detected_decoration_plans
                    ) {
                        Ok(files) => {
                            for file in files {
                                if file.ends_with(".java") {
                                    generated_java_files.push(file);
                                } else {
                                    generated_resource_files.push(file);
                                }
                            }
                            warnings.push(format!(
                                "{} custom legacy biome decoration feature(s) were emitted at VEGETAL_DECORATION; source block references were remapped into the target namespace. Coral family geometry currently uses the bounded procedural compatibility generator.",
                                detected_decoration_plans.len()
                            ));
                        }
                        Err(error) => warnings.push(format!(
                            "Could not emit custom legacy biome decoration feature; native terrain remains active but biome decoration was not translated: {error:#}"
                        )),
                    }
                }

                crate::legacy_code_structures::set_entity_ids(native_entities.iter().map(|e| (e.class_name.clone(), normalized_id(&e.registry_name))));
                let mut code_structures = crate::legacy_code_structures::recover_code_structures(&index, &target_mod_id);
                let provider_trees = crate::legacy_code_structures::recover_provider_trees(&index, &target_mod_id);
                code_structures.extend(provider_trees.iter().cloned());
                code_structures.extend(crate::legacy_code_structures::recover_huge_trees(&index, &target_mod_id));
                {
                    let veggie_biomes: Vec<String> = crate::legacy_code_structures::veggie_dimension_suffixes(&index).iter().filter_map(|suffix| {
                        dimensions.iter().filter(|d| !d.void_terrain).find(|d| d.provider_class.rsplit('/').next().unwrap_or(&d.provider_class).trim_start_matches("WorldProviderOreSpawn") == suffix.as_str()).map(|d| {
                            d.biome_slug.as_deref().map(|s| format!("{target_mod_id}:{s}"))
                                .unwrap_or_else(|| crate::legacy_bytecode_dimensions::dimension_biome_id(&target_mod_id, &d.slug))
                        })
                    }).collect();
                    let has_duplicator = output_root.join("src/main/java").join(target_package.replace('.', "/")).join("registry/ModBlocks.java").exists()
                        && fs::read_to_string(output_root.join("src/main/java").join(target_package.replace('.', "/")).join("registry/ModBlocks.java")).is_ok_and(|t| t.contains("\"orespawn_duplicatorlog\""));
                    match crate::legacy_veggies::write(&resources_root, &target_mod_id, &veggie_biomes, has_duplicator) {
                        Ok(files) => generated_resource_files.extend(files),
                        Err(error) => warnings.push(format!("Could not emit veggie decoration: {error:#}")),
                    }
                }
                if !code_structures.is_empty() {
                    match crate::legacy_code_structures::write_code_structures(
                        output_root, &resources_root, &target_package, &target_mod_id, &code_structures,
                        &dimensions.iter().filter(|d| !d.void_terrain).map(|d| {
                            let suffix = d.provider_class.rsplit('/').next().unwrap_or(&d.provider_class)
                                .trim_start_matches("WorldProviderOreSpawn").to_owned();
                            let biome = d.biome_slug.as_deref().map(|s| format!("{target_mod_id}:{s}"))
                                .unwrap_or_else(|| crate::legacy_bytecode_dimensions::dimension_biome_id(&target_mod_id, &d.slug));
                            (suffix, biome)
                        }).collect()
                    ) {
                        Ok(files) => {
                            for file in files {
                                if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                            }
                            let placed = code_structures.iter().filter(|s| s.chance > 0).count();
                            warnings.push(format!(
                                "{} code-built legacy structure(s) were recorded from bytecode and baked into NBT templates; {placed} generate in the world with the chance and biomes read from the original add* methods. Chest loot and some spawner mobs are not translated.",
                                code_structures.len()
                            ));
                        }
                        Err(error) => warnings.push(format!("Could not emit code-built legacy structures: {error:#}")),
                    }
                }

                match crate::legacy_vanilla_machines::write_vanilla_machines(output_root, &resources_root, &target_package, &target_mod_id, &index) {
                    Ok(files) => {
                        if !files.is_empty() {
                            for file in files {
                                if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                            }
                            warnings.push("Legacy workbench and furnace blocks were rebuilt on the vanilla crafting table and furnace so their GUIs, recipes and fuel work.".to_owned());
                        }
                    }
                    Err(error) => warnings.push(format!("Could not rebuild legacy workbench/furnace blocks: {error:#}")),
                }
                {
                    let loot = crate::legacy_chest_loot::LootIndex::scan(&index, &target_mod_id);
                    match crate::legacy_chest_loot::write_hooks(output_root, &target_package, &loot) {
                        Ok(files) if !files.is_empty() => {
                            generated_java_files.extend(files);
                            warnings.push("Items the legacy mod added to vanilla chest categories are appended to the vanilla loot tables.".to_owned());
                        }
                        Ok(_) => {}
                        Err(error) => warnings.push(format!("Could not emit chest loot hooks: {error:#}")),
                    }
                }
                match crate::legacy_item_models::write_item_models(output_root, &resources_root, &target_package, &target_mod_id, &index, &graph.class_files, &mut warnings) {
                    Ok(files) => {
                        if !files.is_empty() {
                            generated_java_files.extend(files);
                            warnings.push("Legacy held 3D item models are rendered through a custom item renderer while held; GL transforms were replayed from bytecode and may need in-game tuning.".to_owned());
                        }
                    }
                    Err(error) => warnings.push(format!("Could not emit held item models: {error:#}")),
                }
                match crate::legacy_recipes::write_recipes(output_root, &output_root.join("src/main/resources"), &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((written, skipped)) => warnings.push(format!("Code-defined crafting recipes: {written} converted from GameRegistry calls, {skipped} skipped (unresolved items, spawn eggs or stack variables).")),
                    Err(error) => warnings.push(format!("Could not convert code-defined recipes: {error:#}")),
                }
                {
                    let removed = crate::legacy_recipes::clean_recipes(output_root, &output_root.join("src/main/resources"), &target_mod_id);
                    if removed > 0 { warnings.push(format!("Recipe cleanup: removed {removed} duplicate or unresolved recipe files.")); }
                }
                match crate::legacy_spawn_eggs::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((done, missed)) => warnings.push(format!("Spawn eggs: {done} eggs now spawn their mob, {missed} left as plain items (mob not found in the port).")),
                    Err(error) => warnings.push(format!("Could not convert spawn eggs: {error:#}")),
                }
                match crate::legacy_projectile_hits::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((done, skipped)) => warnings.push(format!("Thrown projectiles: {done} got damage/effects from their original impact code, {skipped} left without impact logic (no recoverable damage).")),
                    Err(error) => warnings.push(format!("Could not convert projectile impacts: {error:#}")),
                }
                match crate::legacy_dimension_travel::write_entity_travel(output_root, &target_package, &target_mod_id, &graph.java_files, &dimensions) {
                    Ok(0) => {}
                    Ok(n) => warnings.push(format!("{n} entity(ies) that teleported players between dimensions on right-click now do so again (empty hand).")),
                    Err(error) => warnings.push(format!("Could not add dimension travel: {error:#}")),
                }
                match crate::legacy_dimension_travel::write_village_sets(output_root, &target_mod_id, &graph.java_files, &dimensions) {
                    Ok(0) => {}
                    Ok(n) => warnings.push(format!("{n} custom village generator(s) were rebuilt as structure sets with the original spacing.")),
                    Err(error) => warnings.push(format!("Could not add village structure sets: {error:#}")),
                }
                match crate::mod_specific::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn /minersdream command to choose which blocks Miner's Dream destroys.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add mod-specific extras: {error:#}")),
                }
                match crate::legacy_item_uses::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Item uses: Thunder Staff, Squid Zooka, Step Up/Down/Across, Instant Shelter and Miner's Dream now work.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add item uses: {error:#}")),
                }
                match crate::legacy_block_tints::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok(0) => {}
                    Ok(count) => warnings.push(format!("Block tints: {count} blocks (leaves, ant blocks, crystal leaves) now get their original render-time colour.")),
                    Err(error) => warnings.push(format!("Could not add block tints: {error:#}")),
                }
                match crate::legacy_block_transparency::write(output_root) {
                    Ok(0) => {}
                    Ok(count) => warnings.push(format!("Block transparency: {count} block models with transparent textures now use the cutout/translucent render type.")),
                    Err(error) => warnings.push(format!("Could not apply block transparency: {error:#}")),
                }
                match crate::legacy_translucent_mobs::write(output_root, &target_package) {
                    Ok(0) => {}
                    Ok(count) => warnings.push(format!("Translucent mobs: {count} mob textures with semi-transparent pixels now use the translucent render layer.")),
                    Err(error) => warnings.push(format!("Could not apply mob texture transparency: {error:#}")),
                }
                match crate::legacy_sword_hits::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok(0) => {}
                    Ok(count) => warnings.push(format!("Sword hits: {count} swords now apply their original on-hit effects.")),
                    Err(error) => warnings.push(format!("Could not convert sword hit effects: {error:#}")),
                }
                match crate::legacy_food_effects::write(output_root, &target_package, &graph.java_files) {
                    Ok(0) => {}
                    Ok(count) => warnings.push(format!("Food effects: {count} foods now apply their original potion effects when eaten.")),
                    Err(error) => warnings.push(format!("Could not convert food effects: {error:#}")),
                }
                match crate::legacy_beaver_chop::write(output_root, &target_package, graph.java_files.contains_key("Beaver")) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Beaver: now walks to nearby wood, fells the connected tree, heals and plays the chainsaw sound.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add the Beaver chopping goal: {error:#}")),
                }
                match crate::legacy_ultimate_bow::write(output_root, &target_package, &graph.java_files) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Ultimate Bow: now fires instantly at full velocity without ammo (original release-to-fire behaviour), with its built-in Flame/Power.".to_owned()),
                    Err(error) => warnings.push(format!("Could not convert the Ultimate Bow: {error:#}")),
                }
                match crate::legacy_spawn_rules::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((done, missed)) => warnings.push(format!("Natural spawning: {done} addSpawn rule groups became biome spawn modifiers, {missed} skipped (mob or biome not mapped).")),
                    Err(error) => warnings.push(format!("Could not convert spawn rules: {error:#}")),
                }
                match crate::legacy_mob_stats::write(output_root, &target_package, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((done, missed)) => warnings.push(format!("Mob stats: health/attack/armor patched on {done} mob entities from OreSpawnMain stats, {missed} not matched.")),
                    Err(error) => warnings.push(format!("Could not apply mob stats: {error:#}")),
                }
                match crate::legacy_mob_drops::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((written, skipped)) => warnings.push(format!("Mob drops: {written} mob death-drop tables carried over from dropFewItems, {skipped} skipped (bodies using other entity state).")),
                    Err(error) => warnings.push(format!("Could not convert mob drops: {error:#}")),
                }
                match crate::legacy_mob_drops::write_compiled(
                    output_root, &target_package, &target_mod_id, &graph.class_files, &graph.field_registry
                ) {
                    Ok((0, 0)) => {}
                    Ok((written, skipped)) => warnings.push(format!(
                        "Compiled mob drops: {written} straight-line vanilla drop reward table(s) recovered; {skipped} branching, random, dynamic, or unresolved compiled table(s) remain partial."
                    )),
                    Err(error) => warnings.push(format!("Could not recover compiled mob drops: {error:#}")),
                }
                match crate::legacy_crystal_dungeon::write(output_root, &output_root.join("src/main/resources"), &target_package, &target_mod_id, &graph.java_files) {
                    Ok(Some(files)) => {
                        generated_java_files.extend(files);
                        warnings.push("Crystal dimension underground: the 4x4 bedrock maze at y=25 and its scattered chests and spawners are regenerated for every new Crystal chunk.".to_owned());
                    }
                    Ok(None) => {}
                    Err(error) => warnings.push(format!("Could not emit the crystal dungeon: {error:#}")),
                }
                if let Some(tables) = crate::legacy_cages::scan(&graph.java_files, &target_mod_id) {
                    match crate::legacy_cages::write_cages(output_root, &target_package, &target_mod_id, &tables,
                        &native_entities.iter().map(|e| (e.class_name.clone(), normalized_id(&e.registry_name))).collect::<Vec<_>>()) {
                        Ok(files) => {
                            generated_java_files.extend(files);
                            warnings.push("Critter cages: thrown empty cages capture mobs and caged items release them, replayed from the decompiled EntityCage/CritterCage tables.".to_owned());
                        }
                        Err(error) => warnings.push(format!("Could not emit critter cages: {error:#}")),
                    }
                }
                match crate::legacy_enchant_on_create::write_enchant_on_create(output_root, &target_package, &target_mod_id, &index) {
                    Ok(files) => {
                        if !files.is_empty() {
                            generated_java_files.extend(files);
                            warnings.push("Items that enchanted themselves in the legacy onCreated hook now apply those enchantments when crafted.".to_owned());
                        }
                    }
                    Err(error) => warnings.push(format!("Could not emit craft-time enchantments: {error:#}")),
                }
                if crate::legacy_skylands::has_island_generator(&index) {
                    if let Some(d) = dimensions.iter().find(|d| d.slug == "islands" && !d.void_terrain) {
                        let biome = crate::legacy_bytecode_dimensions::dimension_biome_id(&target_mod_id, &d.slug);
                        match crate::legacy_skylands::write_skylands(output_root, &resources_root, &target_package, &target_mod_id, &biome) {
                            Ok(files) => {
                                for file in files {
                                    if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                                }
                                warnings.push("Floating islands were generated for the Islands dimension from the legacy Island entity's shape; they are static (the original drifted them).".to_owned());
                            }
                            Err(error) => warnings.push(format!("Could not emit skyland islands: {error:#}")),
                        }
                    }
                }

                match crate::legacy_dimension::write_legacy_dimensions_with_worldgen_plans(
                    &resources_root, &target_mod_id, &dimensions, &active_grid_plans,
                    &active_noise_plans, &active_cartographer_plans, &active_random_template_plans
                ) {
                    Ok(files) => generated_resource_files.extend(files),
                    Err(error) => warnings.push(format!("Could not write legacy dimensions: {error:#}")),
                }
                match crate::legacy_dimension_mirror::write_mirror_dimension_types(
                    &resources_root, &target_mod_id, &dimensions, &active_mirror_plans
                ) {
                    Ok(files) => generated_resource_files.extend(files),
                    Err(error) => warnings.push(format!("Could not apply legacy mirrored-dimension height settings: {error:#}")),
                }
                {
                    let flats = crate::legacy_bytecode_dimensions::scan_flat_dimensions(&index, &dimensions, &target_mod_id);
                    if !flats.is_empty() {
                        match crate::legacy_bytecode_dimensions::write_flat_dimensions(&resources_root, &target_mod_id, &flats) {
                            Ok(files) => {
                                warnings.push(format!(
                                    "{} dimension(s) use a flat layer table recovered from the compiled chunk provider constructor.",
                                    flats.len()
                                ));
                                let _ = files;
                                match crate::legacy_bytecode_dimensions::write_dimension_content(&resources_root, &target_mod_id, &index, &dimensions, &provider_trees,
                                    &{
                                        let mut listed = crate::legacy_bytecode_dimensions::scan_dimension_spawns(&index, &dimensions).iter()
                                            .flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned).collect::<Vec<_>>())
                                            .collect::<std::collections::BTreeSet<String>>();
                                        let rest = crate::legacy_bytecode_dimensions::scan_biome_class_spawns(&index, &dimensions, &listed);
                                        listed.extend(rest.iter().flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned).collect::<Vec<_>>()));
                                        listed
                                    }) {
                                    Ok(files) => generated_resource_files.extend(files),
                                    Err(error) => warnings.push(format!("Could not write dimension trees and flowers: {error:#}")),
                                }
                            }
                            Err(error) => warnings.push(format!("Could not write flat legacy dimensions: {error:#}")),
                        }
                    }
                }
                match crate::legacy_chaos_dimension::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Chaos dimension: terrain now uses a port of the original Nether-style noise generator.".to_owned()),
                    Err(error) => warnings.push(format!("Could not port the Chaos terrain: {error:#}")),
                }
                match crate::legacy_ore_gen::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                    Ok((0, 0)) => {}
                    Ok((written, _)) => warnings.push(format!("Ore generation: {written} OreSpawn ore veins rebuilt as overworld, nether and custom-dimension features.")),
                    Err(error) => warnings.push(format!("Could not convert ore generation: {error:#}")),
                }
                for dim in &dimensions {
                    if let Some(plan) = active_mirror_plans.iter().find(|plan| plan.dimension_slug == dim.slug) {
                        warnings.push(format!(
                            "Dimension '{}' recovered a chunk-load mirror handler from {}. New chunks copy the matching Overworld terrain and remap its blocks, including the original deep ore bands.",
                            dim.slug, plan.handler_class
                        ));
                    } else if let Some(plan) = active_cartographer_plans.iter().find(|plan| {
                        dim.chunk_generator.as_deref().is_some_and(|class_name| {
                            class_name.eq_ignore_ascii_case(&plan.generator_class)
                        })
                    }) {
                        warnings.push(format!(
                            "Dimension '{}' recovered Cartographer Realm's per-chunk room algorithm from {}: {} connector, {} cross, {} game, {} portal, and {} gate/teleport variants; {} paired stair and {} paired two-level room rules. Dynamic top/bottom template placement and chunk-boundary clipping were emitted.",
                            dim.slug, plan.generator_class, plan.connector_rooms.len(),
                            plan.cross_rooms.len(), plan.game_rooms.len(), plan.portal_rooms.len(),
                            plan.gate_rooms.len() + plan.tele_rooms.len(), plan.stairs.len(), plan.two_level.len()
                        ));
                    } else if let Some(plan) = active_random_template_plans.iter().find(|plan| {
                        dim.chunk_generator.as_deref().is_some_and(|class_name| {
                            class_name.eq_ignore_ascii_case(&plan.generator_class)
                        })
                    }) {
                        let redlight = plan.placements.iter().filter(|placement| {
                            placement.templates.first().is_some_and(|template| template.contains("redlight"))
                        }).count();
                        let hunters = plan.placements.iter().filter(|placement| {
                            placement.templates.first().is_some_and(|template| template.contains("hunters"))
                        }).count();
                        warnings.push(format!(
                            "Dimension '{}' recovered {} seed-selected Redlight and {} seed-selected Hunters arena placements from {}. Original template pools, map anchors, and rotations were emitted.",
                            dim.slug, redlight, hunters, plan.generator_class
                        ));
                    } else if let Some(plan) = active_grid_plans.iter().find(|plan| {
                        dim.chunk_generator.as_deref().is_some_and(|class_name| {
                            class_name.eq_ignore_ascii_case(&plan.generator_class)
                        })
                    }) {
                        warnings.push(format!(
                            "Dimension '{}' recovered a void grid generator from {}: {} piece-code mappings, CSV '{}', {} paired/random placement alternatives. Native template placement and empty terrain were generated.",
                            dim.slug, plan.generator_class, plan.pieces.len(),
                            plan.grid_resource,
                            plan.pieces.values().map(|piece| piece.alternatives.len()).sum::<usize>(),
                        ));
                    } else if let Some(plan) = active_noise_plans.iter().find(|plan| {
                        dim.chunk_generator.as_deref().is_some_and(|class_name| {
                            class_name.eq_ignore_ascii_case(&plan.generator_class)
                        })
                    }) {
                        let boundary = if plan.threshold_block_x == i32::MAX {
                            "none".to_owned()
                        } else {
                            format!("block X={}", plan.threshold_block_x)
                        };
                        warnings.push(format!(
                            "Dimension '{}' recovered a source-backed octave-noise terrain profile from {}: base Y {}, height amplitude +/-{}, noise scale {}, biome boundary {}. Native seed-based terrain, biome selection, and recovered biome decoration were emitted; source-backed custom cave carving was emitted where the companion MapGenCaves override could be recovered.",
                            dim.slug, plan.generator_class, plan.base_height, plan.height_amplitude,
                            plan.noise_scale, boundary
                        ));
                    } else if dim.void_terrain && !dim.fixed_placements.is_empty() {
                        warnings.push(format!(
                            "Dimension '{}' recovered {} fixed legacy template placements from {}. The custom void chunk generator and chunk-clipped structure placement codec were emitted.",
                            dim.slug, dim.fixed_placements.len(),
                            dim.chunk_generator.as_deref().unwrap_or("unknown generator")
                        ));
                    } else if dim.void_terrain {
                        warnings.push(format!(
                            "Dimension '{}' recovered an empty/void terrain generator from {} with biome provider {}. No fixed structure placements were declared by its population method.",
                            dim.slug, dim.chunk_generator.as_deref().unwrap_or("unknown generator"),
                            dim.biome_provider.as_deref().unwrap_or("unknown provider")
                        ));
                    } else {
                        warnings.push(format!(
                            "Dimension '{}' (from {}) was emitted as data-driven JSON using a vanilla noise generator; its {} terrain generator and {} biome provider were not translated. No supported source-backed or bytecode-backed custom generator profile was recovered.",
                            dim.slug, dim.provider_class,
                            dim.chunk_generator.as_deref().unwrap_or("custom"),
                            dim.biome_provider.as_deref().unwrap_or("custom"),
                        ));
                    }
                }
            }
        }
        Err(error) => warnings.push(format!("Could not scan compiled dimensions: {error:#}")),
    }
    if native_combat.is_none() && native_multi_life.is_some() {
        let mut baseline_combat = NativeCombatPlan::default();
        baseline_combat.source_class = "MultiLifeExternalCombatAdapter".to_owned();
        baseline_combat.source_path = "generated/multi-life-external-damage".to_owned();
        native_combat = Some(baseline_combat);
        warnings.push(
            "Generated the shared external-damage bridge so optional combat integrations respect multi-life and equipment defenses.".to_owned()
        );
    }

    if let Some(combat) = native_combat.as_ref() {
        let (java_files, resource_files) = crate::native_combat::write_native_combat(
            output_root, &resources_root, &target_package, &target_mod_id, combat
        )?;
        generated_java_files.extend(java_files);
        generated_resource_files.extend(resource_files);
        warnings.push(format!(
            "Generated generic combat runtime for '{}' (max-health fractions: {}, fixed true damage: {}, hit-result tracking: {}).",
            combat.source_class, combat.max_health_fraction, combat.fixed_true_damage, combat.result_tracking
        ));
    }

    if !pickle_man_buff_items.is_empty() {
        generated_java_files.extend(
            crate::native_pickle_buff::write_pickle_man_buff_java(
                output_root, &target_package, &target_mod_id, &pickle_man_buff_items
            )?
        );
    }
    if !world_splitter_items.is_empty() {
        generated_java_files.extend(
            crate::native_world_splitter::write_world_splitter_java(
                output_root, &target_package, &target_mod_id, &world_splitter_items
            )?
        );
    }

    for charge_plan in &native_tool_charge_systems {
        generated_java_files.extend(
            crate::native_tool_charges::write_native_tool_charge_events_java(
                output_root, &target_package, &target_mod_id, charge_plan
            )?
        );
    }

        if let Some(life) = native_multi_life.as_ref() {
        let files = crate::native_multilife::write_multi_life_events_java(
            output_root, &target_package, life
        )?;
        generated_java_files.extend(files);
        warnings.push(format!(
            "Generated persistent multi-life death handling for {} registered entity type(s).",
            life.entities.len()
        ));
    }

    let mut life_item_ids = item_records.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    life_item_ids.extend(tool_records.iter().map(|tool| tool.id.clone()));
    let armor_life_sets = native_armors.iter().map(|armor| (
        armor.source_prefix.clone(),
        armor.pieces.iter().map(|piece| piece.id.clone()).collect::<Vec<_>>()
    )).collect::<Vec<_>>();
    let life_entity_ids = native_entities.iter().map(|entity| entity.registry_name.clone()).collect::<Vec<_>>();
    let player_life_plan = crate::native_life::discover_player_life_plan(
        &life_item_ids, &armor_life_sets, &life_entity_ids
    );
    // The Life Vessel invokes max-health combat even when the source mod has no
    // separately discoverable damage utility. Emit the shared runtime dependency
    // in that case rather than generating a dangling CombatDamage reference.
    if player_life_plan.life_vessel_item.is_some() && native_combat.is_none() {
        let mut baseline_combat = NativeCombatPlan::default();
        baseline_combat.source_class = "LifeVesselCombatAdapter".to_owned();
        baseline_combat.source_path = "generated/life-vessel".to_owned();
        let (java_files, resource_files) = crate::native_combat::write_native_combat(
            output_root, &resources_root, &target_package, &target_mod_id, &baseline_combat
        )?;
        generated_java_files.extend(java_files);
        generated_resource_files.extend(resource_files);
    }
    let life_files = crate::native_life::write_player_life_events_java(
        output_root, &target_package, &target_mod_id, &player_life_plan
    )?;
    generated_java_files.extend(life_files);
    warnings.push(
        "Generated persistent player extra-life handling and the shared Life Vessel / armor-set event runtime.".to_owned()
    );
    if player_life_plan.life_vessel_item.is_some() {
        warnings.push(
            "Recovered Life Vessel registration; generated 20%-per-max-health-hit charging, full-charge healing/knockback/70%-max-health burst, and soul-bound damage redirection.".to_owned()
        );
    }
    if !player_life_plan.blightcyst_piece_ids.is_empty() {
        warnings.push(
            "Recovered Blightcyst armor pieces; generated non-max-health hit immunity, per-piece/full-set max-health reduction, 25% damage storage, and stored-damage retaliation.".to_owned()
        );
    }
    if !player_life_plan.bionic_veggitron_piece_ids.is_empty() {
        warnings.push(
            "Recovered Bionic Veggitron armor pieces; generated normal-hit immunity, max-health mitigation, and Pickle Man sacrifice handling for true damage.".to_owned()
        );
    }
    if !player_life_plan.bionic_veggitron_piece_ids.is_empty() && player_life_plan.pickle_man_entity.is_none() {
        warnings.push(
            "Bionic Veggitron armor was recovered, but no registered Pickle Man entity ID was found; minion summoning/sacrifice cannot be wired for this input.".to_owned()
        );
    }

    if !player_life_plan.bionic_veggitron_piece_ids.is_empty() && player_life_plan.pickle_item.is_none() {
        warnings.push(
            "Bionic Veggitron armor was recovered, but no registered Space Pickle item ID was found; Pickle Man minions will not be summoned.".to_owned()
        );
    }

if !legacy_potion_effects.is_empty() {
        let (java_files, resource_files) = crate::native_combat::write_legacy_potion_effects(
            output_root, &resources_root, &target_package, &target_mod_id, &legacy_potion_effects
        )?;
        generated_java_files.extend(java_files);
        generated_resource_files.extend(resource_files);
        warnings.push(format!(
            "Registered {} custom legacy potion effect(s) with recovered color, category, and icon metadata.",
            legacy_potion_effects.len()
        ));
    }

    // The first normalization pass only saw copied models. The block and item
    // models generated above also reference legacy `blocks/` and `items/`
    // texture folders, so run it again to point them at the atlas folders.
    if let Err(error) = crate::resource_bridge::normalize_model_texture_references(
        &resources_root, &source_mod_id, &target_mod_id
    ) {
        warnings.push(format!("Could not normalize generated model texture references: {error:#}"));
    }

    let mut items: Vec<NativeItemPlan> = item_records.iter().map(|item| NativeItemPlan {
        registry_name: item.id.clone(),
        source_class: item.class_name.clone(),
        kind: item.kind.clone(),
        stack_size: item.stack_size,
        source_path: item.source_path.clone(),
        lore: item.lore.clone(),
        food: item.food.as_ref().map(|food| NativeFoodPlan {
            nutrition: food.nutrition,
            saturation: food.saturation,
            always_edible: food.always_edible,
            fast: food.fast,
            wolf_favorite_meat: food.wolf_favorite_meat,
            effects: food.effects.iter().map(|effect| NativeFoodEffectPlan {
                effect: effect.effect.clone(),
                duration_ticks: effect.duration_ticks,
                amplifier: effect.amplifier,
                probability: effect.probability,
            }).collect(),
        }),
        durability: item.durability,
        rarity: item.rarity.clone(),
        fire_resistant: item.fire_resistant,
        craft_remainder: item.craft_remainder.clone(),
        no_repair: item.no_repair,
        generated_as: match (
            item.lore.is_empty(), item.food.is_some(), item.durability.is_some(),
            item.rarity.is_some() || item.fire_resistant || item.craft_remainder.is_some() || item.no_repair
        ) {
            (false, true, _, _) => "native Item with FoodProperties and formatted legacy tooltip lore".to_owned(),
            (true, true, _, _) => "native Item with FoodProperties".to_owned(),
            (false, false, true, _) => "native durable Item subclass with formatted legacy tooltip lore".to_owned(),
            (false, false, false, _) => "native Item subclass with formatted legacy tooltip lore".to_owned(),
            (true, false, true, _) => "native durable Item".to_owned(),
            (true, false, false, true) => "native Item with recovered rarity/fire/remainder/no-repair properties".to_owned(),
            (true, false, false, false) => "vanilla Item registration".to_owned(),
        },
        warnings: item.warnings.clone(),
        method_mappings: map_legacy_item_methods(&item.source_text),
    }).collect();
    items.extend(tool_records.iter().map(|tool| NativeItemPlan {
        registry_name: tool.id.clone(),
        source_class: tool.class_name.clone(),
        kind: tool.kind.clone(),
        stack_size: 1,
        source_path: tool.source_path.clone(),
        lore: tool.lore.clone(),
        food: None,
        durability: None,
        rarity: None,
        fire_resistant: false,
        craft_remainder: None,
        no_repair: false,
        generated_as: if tool.lore.is_empty() { native_tool_generated_kind(&tool.kind).to_owned() } else { format!("{} with formatted legacy tooltip lore", native_tool_generated_kind(&tool.kind)) },
        warnings: tool.warnings.clone(),
        method_mappings: equipment.iter()
            .find(|source| source.class_name == tool.class_name)
            .map(|source| map_legacy_item_methods(&source.source_text))
            .unwrap_or_default(),
    }));
    items.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));

    let blocks: Vec<NativeBlockPlan> = block_records.iter().map(|block| NativeBlockPlan {
        registry_name: block.id.clone(),
        source_class: block.class_name.clone(),
        source_path: block.source_path.clone(),
        hardness: block.properties.get("hardness").and_then(Value::as_f64).unwrap_or(1.0),
        resistance: block.properties.get("resistance").and_then(Value::as_f64).unwrap_or(1.0),
        light_level: block.properties.get("light_level").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 15.0) as u32,
        shape: block.shape.clone(),
        harvest_level: block.properties.get("harvest_level").and_then(Value::as_u64).unwrap_or(0) as u32,
        destroy_tool: block.properties.get("destroy_tool").and_then(Value::as_str).map(str::to_owned),
        step_sound: block.properties.get("step_sound").and_then(Value::as_str).map(str::to_owned),
        requires_correct_tool: block.properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false),
        random_ticks: block.properties.get("random_ticks").and_then(Value::as_bool).unwrap_or(false),
        plant_like: block.plant_like,
        waterloggable: block.properties.get("waterloggable").and_then(Value::as_bool).unwrap_or(false),
        has_gravity: block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false),
        recovered_properties: block.properties.clone(),
        generated_as: if block.class_name == "ResourceBlockstateFallback" {
            "native Block + BlockItem inferred from source blockstate; properties defaulted".to_owned()
        } else if block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false) {
            "native FallingBlock + BlockItem with vanilla falling physics".to_owned()
        } else {
            match block.shape.as_str() {
                "cross" => "native non-colliding Block + cross model".to_owned(),
                "crop" => "native CropBlock + AGE state and crop model variants".to_owned(),
                "fence" => "native FenceBlock + directional connection and waterlogged states".to_owned(),
                "wall" => "native WallBlock + wall height, post and waterlogged states".to_owned(),
                "pillar" => "native RotatedPillarBlock + axis state and rotated model variants".to_owned(),
                "slab" => "native SlabBlock + slab type and waterlogged states".to_owned(),
                "stairs" => "native StairBlock + facing, half and shape states".to_owned(),
                _ => "native Block + BlockItem with recovered properties and datapack loot/tags".to_owned(),
            }
        },
        warnings: block.warnings.clone(),
    }).collect();

    let entities: Vec<NativeEntityPlan> = native_entities.iter().map(|entity| NativeEntityPlan {
        registry_name: normalized_id(&entity.registry_name),
        source_class: entity.class_name.clone(),
        health: entity.health,
        width: entity.width,
        height: entity.height,
        ai_classes: entity.ai_classes.clone(),
        ai_tasks: entity.behavior.tasks.clone(),
        flying_mob: entity.flying_mob,
        water_mob: entity.water_mob,
        render_scale: entity.behavior.render_scale,
        spawn_rules: entity.behavior.spawn_rules.clone(),
        generated_as: if entity.behavior.tasks.is_empty() {
            if entity.flying_mob {
                "native flying PathfinderMob with flying navigation and conservative fallback goals".to_owned()
            } else if entity.water_mob {
                "native aquatic PathfinderMob with water navigation and conservative fallback goals".to_owned()
            } else {
                "native PathfinderMob subclass with recovered attributes and conservative fallback goals".to_owned()
            }
        } else if entity.flying_mob {
            "native flying PathfinderMob with inherited/source-ordered AI goals where supported".to_owned()
        } else if entity.water_mob {
            "native aquatic PathfinderMob with inherited/source-ordered AI goals where supported".to_owned()
        } else {
            "native PathfinderMob subclass with recovered attributes and source-ordered AI goals where supported".to_owned()
        },
        warnings: {
            let recovered = entity.behavior.tasks.len();
            let mapped = entity.behavior.tasks.iter()
                .filter(|task| map_ai_task(task).0.is_some()).count();
            if recovered == 0 {
                vec!["No ordered goal registrations were recovered; conservative fallback goals are emitted from the detected AI class evidence.".to_owned()]
            } else if mapped < recovered {
                vec![format!(
                    "{mapped} of {recovered} recovered AI goal registration(s) were mapped to NeoForge; {} unsupported/custom goal(s) remain as TODO comments and in ai_tasks analysis.",
                    recovered - mapped
                )]
            } else {
                vec![format!("All {recovered} recovered source AI goal registration(s) were emitted with their original selector and priority.")]
            }
        },
    }).collect();

    let armor_sets: Vec<NativeArmorPlan> = native_armors.iter().map(|armor| {
        let mut piece_classes: Vec<String> = armor.pieces.iter().map(|piece| piece.class_name.clone()).collect();
        piece_classes.sort();
        piece_classes.dedup();
        let mut registry_names: Vec<String> = armor.pieces.iter().map(|piece| piece.id.clone()).collect();
        registry_names.sort();
        registry_names.dedup();
        let mut custom_model_classes: Vec<String> = armor.pieces.iter()
            .filter_map(|piece| piece.generated_model_class.clone()).collect();
        custom_model_classes.sort();
        custom_model_classes.dedup();
        NativeArmorPlan {
            source_prefix: armor.source_prefix.clone(),
            material_id: armor.material_id.clone(),
            armor_texture: armor.texture_asset.clone(),
            piece_classes,
            registry_names,
            custom_model_classes,
            durability_multiplier: armor.durability_multiplier,
            enchantability: armor.enchantability,
            defense: armor.defense.clone(),
            piece_lore: armor.pieces.iter().filter(|piece| !piece.lore.is_empty())
                .map(|piece| (piece.id.clone(), piece.lore.clone())).collect(),
            method_mappings: armor.pieces.iter().map(|piece| {
                let mappings = equipment.iter()
                    .find(|source| source.class_name == piece.class_name)
                    .map(|source| map_legacy_item_methods(&source.source_text))
                    .unwrap_or_default();
                (piece.id.clone(), mappings)
            }).collect(),
            generated_as: if armor.pieces.iter().any(|piece| piece.generated_model_class.is_some()) {
                "registered native ArmorMaterial and wearable ArmorItem pieces with reconstructed custom model geometry and slot-aware rendering".to_owned()
            } else {
                "registered native ArmorMaterial and wearable ArmorItem pieces".to_owned()
            },
            warnings: armor.warnings.clone(),
        }
    }).collect();

    let projectiles: Vec<String> = projectile_sources.iter().map(|source: &ProjectileSource| {
        format!("{} ({})", source.class_name, source.registry_name)
    }).collect();
    if !projectiles.is_empty() {
        warnings.push(format!(
            "{} projectile class(es) were discovered; {} arrow, throwable, and fireball projectile(s) now have native entity registrations, with linked launcher placeholders where a registered item was recovered.",
            projectiles.len(), native_projectile_records.len()
        ));
    }

    if !tool_records.is_empty() {
        warnings.push(format!("{} registered tool/weapon item(s) were emitted as native NeoForge tool classes; custom attack behavior, mining tags, repair ingredients, and special abilities may need further reconstruction.", tool_records.len()));
    }
    let mut method_catalog = BTreeMap::<String, ItemMethodMapping>::new();
    for mapping in items.iter().flat_map(|item| item.method_mappings.iter()) {
        method_catalog.entry(mapping.source_method.clone()).or_insert_with(|| mapping.clone());
    }
    for mapping in armor_sets.iter().flat_map(|armor| armor.method_mappings.values()).flatten() {
        method_catalog.entry(mapping.source_method.clone()).or_insert_with(|| mapping.clone());
    }
    let detected_item_methods: Vec<ItemMethodMapping> = method_catalog.into_values().collect();
    let legacy_api_version = source_version.api_release_filter();
    let detected_legacy_api_methods = detect_legacy_api_methods(roots, legacy_api_version);
    if !detected_legacy_api_methods.is_empty() {
        warnings.push(format!(
            "Recognized {} distinct versioned legacy Forge API method(s) across Java source declarations and typed call sites. The normalized behavior, candidate source versions, target APIs and adapter notes are included in port-analysis.json; this does not mean custom method bodies have been translated.",
            detected_legacy_api_methods.len()
        ));
    }
    if !detected_item_methods.is_empty() {
        warnings.push(format!(
            "Recognized {} distinct legacy item method(s) against the NeoForge 1.21.1 item API dictionary. Per-item mappings, conversion statuses, and adapter notes are included in port-analysis.json; recognition does not imply that a custom method body was translated.",
            detected_item_methods.len()
        ));
    }
    if items.is_empty() && blocks.is_empty() && native_fluids.is_empty() {
        warnings.push("No registered Java/bytecode item or block subclasses were recovered. The project contains copied resources and source analysis only.".to_owned());
    }
    if !entities.is_empty() {
        let recovered_tasks: usize = native_entities.iter()
            .map(|entity| entity.behavior.tasks.len()).sum();
        let mapped_tasks: usize = native_entities.iter()
            .flat_map(|entity| entity.behavior.tasks.iter())
            .filter(|task| map_ai_task(task).0.is_some()).count();
        warnings.push(format!(
            "{} entity class(es) were emitted as native PathfinderMob subclasses; {mapped_tasks}/{recovered_tasks} recovered ordered AI goal registration(s) have direct NeoForge mappings. Unmapped tasks and source evidence remain in port-analysis.json.",
            entities.len()
        ));
    }
    if !armor_sets.is_empty() {
        warnings.push(format!("{} armor set(s) were emitted as wearable native ArmorMaterial/ArmorItem registrations; source-specific repair recipes, special effects and armor attributes remain partial.", armor_sets.len()));
    }

    if block_records.iter().any(|block| block.plant_like) {
        warnings.push("Plant-like blocks use cross models and non-colliding properties where generated; crop growth, placement rules, age/state variants, drops, and specialized spreading remain pending.".to_owned());
    }
    if block_records.iter().any(|block| block.properties.get("waterloggable").and_then(Value::as_bool).unwrap_or(false)) {
        warnings.push("Waterloggable blocks were detected, but their WATERLOGGED state/property and SimpleWaterloggedBlock update behavior are not yet generated.".to_owned());
    }
    if block_records.iter().any(|block| block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false)) {
        warnings.push("Falling blocks use native FallingBlock physics; custom landing callbacks and specialized fall damage remain unported.".to_owned());
    }
    if block_records.iter().any(|block| block.properties.contains_key("custom_drop")) {
        warnings.push("Custom block drop expressions were detected, but loot-table or getDrops adapters are not yet generated.".to_owned());
    }
    warnings.push("Unsupported custom Java methods, event handlers, networking, capabilities, custom goal implementations, block entities, and renderer/model behavior are not copied blindly; they require dedicated API-aware adapters.".to_owned());

    let source_file_counts = scan.root_scans.iter().flat_map(|root| root.file_counts.iter())
        .fold(BTreeMap::<String, usize>::new(), |mut counts, (extension, count)| {
            *counts.entry(extension.clone()).or_insert(0) += count;
            counts
        });
    {
        let drops = crate::legacy_block_drops::write_block_drops(&output_root.join("src/main/resources"), &target_mod_id, &graph.java_files);
        if drops > 0 {
            warnings.push(format!("Custom block drops: {drops} loot table(s) rewritten from the original getItemDropped/quantityDropped overrides (ores, crops, spawner blocks)."));
        }
    }
    for (event, target) in crate::sound_aliases::alias_missing_events(output_root, &target_mod_id) {
        warnings.push(format!("Sound event `{event}` was never defined in the original sounds.json; it now plays `{target}`, the evident intent."));
    }
    for note in crate::data_layout_121::normalize(output_root) {
        warnings.push(format!("Data folder renamed to the 1.21 layout: {note}"));
    }
    let analysis_file = output_root.join("modport/port-analysis.json");
    let target_api_knowledge = target_api_dictionary();
    let report = NeoForgePortReport {
        conversion_state: "partial_native_content_export".to_owned(),
        behavior_fully_reconstructed: false,
        target_project,
        source_metadata,
        source_version: source_version.clone(),
        source_mod_id: source_mod_id.clone(),
        target_mod_id: target_mod_id.clone(),
        source_roots: input_roots.iter().map(|root| root.to_string_lossy().to_string()).collect(),
        source_file_counts,
        items,
        detected_item_methods,
        detected_legacy_api_methods,
        target_api_knowledge,
        blocks,
        fluids: native_fluids.clone(),
        block_entities: native_block_entities,
        custom_guis: native_guis,
        health_overlay: native_health_overlay.clone(),
        native_combat: native_combat.clone(),
        tool_charge_systems: native_tool_charge_systems.clone(),
        multi_life: native_multi_life.clone(),
        entities,
        entity_models: native_entity_models,
        raw_cube_pickups: native_raw_cube_pickups,
        armor_sets,
        creative_tabs: creative_tab_assignments.iter()
            .map(|(tab, fields)| (tab.clone(), fields.iter().cloned().collect()))
            .collect(),
        projectiles,
        native_projectiles,
        legacy_item_actions,
        legacy_held_items,
        legacy_effect_ticks,
        legacy_block_actions,
        legacy_mob_interactions,
        resource_files_copied,
        native_recipes: native_recipes.clone(),
        machine_recipes: native_machine_recipes.clone(),
        generated_java_files,
        generated_resource_files,
        detected_domains,
        docs_guidance,
        analysis_file: analysis_file.clone(),
        warnings,
    };

    if let Some(parent) = analysis_file.parent() { fs::create_dir_all(parent)?; }
    fs::write(&analysis_file, format!("{}\n", serde_json::to_string_pretty(&report)?))
        .with_context(|| format!("writing conversion analysis {}", analysis_file.display()))?;

    let status = json!({
        "format_version": 1,
        "target": {
            "loader": "NeoForge",
            "minecraft_version": "1.21.1",
            "neoforge_version": neoforge_version,
            "java": 21
        },
        "source_mod_id": source_mod_id,
        "target_mod_id": target_mod_id,
        "source_version": {
            "minecraft_version": report.source_version.minecraft_version,
            "api_release": report.source_version.api_release,
            "loader_family": report.source_version.loader_family,
            "loader_version": report.source_version.loader_version,
            "confidence": report.source_version.confidence,
            "status": report.source_version.status,
            "evidence": report.source_version.evidence,
            "notes": report.source_version.notes
        },
        "display_name": target_mod_name,
        "package": target_package,
        "conversion_state": "partial_native_content_export",
        "behavior_fully_reconstructed": false,
        "analysis_file": "modport/port-analysis.json",
        "converted": {
            "items": report.items.iter().filter(|item| !["Sword", "Axe", "Pickaxe", "Shovel", "Hoe", "Bow", "Fishing Rod", "Shears"].contains(&item.kind.as_str())).count(),
            "tools_and_weapons": report.items.iter().filter(|item| ["Sword", "Axe", "Pickaxe", "Shovel", "Hoe", "Bow", "Fishing Rod", "Shears"].contains(&item.kind.as_str())).count(),
            "blocks": report.blocks.len(),
            "fluids": report.fluids.len(),
            "block_entity_placeholders": report.block_entities.iter().filter(|entity| !entity.associated_blocks.is_empty()).count(),
            "armor_sets": report.armor_sets.len(),
            "armor_pieces": report.armor_sets.iter().map(|armor| armor.registry_names.len()).sum::<usize>(),
            "creative_tab_groups": report.creative_tabs.len(),
            "creative_tab_items": report.creative_tabs.values().map(Vec::len).sum::<usize>(),
            "entity_placeholders": report.entities.len(),
            "entity_models": report.entity_models.len(),
            "entity_animation_clips": report.entity_models.iter().map(|model| model.animation_count).sum::<usize>(),
            "custom_guis": report.custom_guis.len(),
            "health_overlays": report.health_overlay.is_some() as usize,
            "custom_combat_systems": report.native_combat.is_some() as usize,
            "tool_charge_systems": report.tool_charge_systems.len(),
            "multi_life_entity_types": report.multi_life.as_ref().map_or(0, |life| life.entities.len()),
            "block_gui_bindings": report.custom_guis.iter().map(|gui| gui.associated_blocks.len()).sum::<usize>(),
            "throwable_projectiles": report.native_projectiles.len(),
            "held_item_behavior_hooks": report.legacy_held_items.len(),
            "potion_tick_runtimes": report.legacy_effect_ticks.len(),
            "recipes": report.native_recipes.generated.len(),
            "custom_machine_recipes": report.machine_recipes.len(),
            "runtime_machine_recipes": report.machine_recipes.iter().filter(|recipe| recipe.runtime_supported).count(),
            "resource_files": resource_files_copied
        },
        "recognized_but_pending": {
            "legacy_item_methods": report.detected_item_methods.len(),
            "legacy_api_methods": report.detected_legacy_api_methods.len(),
            "target_api_reference_symbols": report.target_api_knowledge.len(),
            "custom_entity_ai_and_models": report.entities.len(),
            "custom_gui_button_and_machine_logic": report.custom_guis.len(),
            "custom_combat_damage_logic": report.native_combat.is_some() as usize,
            "custom_multi_life_logic": report.multi_life.as_ref().map_or(0, |life| life.entities.len()),
            "block_entity_storage_ticking_menus_and_logic": report.block_entities.iter().filter(|entity| !entity.associated_blocks.is_empty()).count(),
            "custom_armor_repair_and_effects": report.armor_sets.len(),
            "custom_projectile_impact_logic": report.native_projectiles.len(),
            "non_throwable_projectile_families": report.projectiles.len().saturating_sub(report.native_projectiles.len())
        },
        "creative_tabs": report.creative_tabs,
        "documentation_domains": report.detected_domains,
        "notes": [
            "Registered simple items and blocks are emitted as native NeoForge registrations.",
            "Registered living entities receive generated PathfinderMob classes, recovered basic attributes, conservative goals, and source-linked native models/animations when recoverable.",
            "Original assets and data JSON are copied with the mod namespace remapped where possible.",
            "Custom source behavior not explicitly converted is listed as pending in port-analysis.json."
        ]
    });
    fs::write(output_root.join("modport/port-status.json"), format!("{}\n", serde_json::to_string_pretty(&status)?))?;

    Ok(report)
}

fn detect_legacy_api_methods(roots: &[PathBuf], version: Option<&str>) -> Vec<LegacyApiMethodMapping> {
    let mut methods = BTreeMap::<(String, String), LegacyApiMethodMapping>::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let mappings = map_legacy_api_methods(&source, version)
                .into_iter()
                .chain(map_legacy_api_usages(&source, version));
            for mapping in mappings {
                methods.entry((mapping.source_owner.clone(), mapping.source_method.clone()))
                    .or_insert(mapping);
            }
        }
    }
    methods.into_values().collect()
}

fn prepare_sources(inputs: &[PathBuf]) -> Result<PreparedSources> {
    let mut roots = Vec::new();
    let mut origins = Vec::new();
    let mut temporary_roots = Vec::new();
    let mut warnings = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        if input.is_dir() {
            let root = fs::canonicalize(input).unwrap_or_else(|_| input.clone());
            roots.push(root.clone());
            origins.push(PreparedSourceOrigin {
                staged_root: root,
                original: input.clone(),
                is_archive_or_loose_file: false,
            });
            continue;
        }
        if !input.is_file() { bail!("Source input does not exist: {}", input.display()); }
        let extension = input.extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase();
        let temp = tempfile::tempdir().context("creating temporary source staging directory")?;
        let root = temp.path().join(format!("source_{index}"));
        match extension.as_str() {
            "jar" | "zip" => {
                extract_archive(input, &root).with_context(|| format!("extracting {}", input.display()))?;
            }
            "java" | "class" => {
                fs::create_dir_all(&root)?;
                fs::copy(input, root.join(input.file_name().context("source file has no filename")?))?;
                warnings.push(format!("Only the loose file {} was supplied; companion sources/resources may be missing.", input.display()));
            }
            _ => bail!("Unsupported source input {}; expected a directory, JAR, ZIP, Java or class file", input.display()),
        }
        roots.push(root.clone());
        origins.push(PreparedSourceOrigin {
            staged_root: root,
            original: input.clone(),
            is_archive_or_loose_file: true,
        });
        temporary_roots.push(temp);
    }
    Ok(PreparedSources { roots, origins, _temporary_roots: temporary_roots, warnings })
}

fn infer_namespace(root: &Path) -> Option<String> {
    let assets = WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok())
        .find(|entry| entry.file_type().is_dir() && entry.file_name().to_string_lossy().eq_ignore_ascii_case("assets"))?;
    let mut namespaces: Vec<String> = fs::read_dir(assets.path()).ok()?.flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name != "minecraft" && name != "forge" && !name.is_empty())
        .collect();
    namespaces.sort();
    namespaces.into_iter().next()
}

fn normalize_mod_id(value: &str) -> String {
    let mut result = String::new();
    let mut separator = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
            separator = false;
        } else if !result.is_empty() && !separator {
            result.push('_');
            separator = true;
        }
        if result.len() >= 64 { break; }
    }
    while result.ends_with('_') { result.pop(); }
    if result.is_empty() { result = "converted_mod".to_owned(); }
    if !result.as_bytes()[0].is_ascii_lowercase() { result.insert_str(0, "mod_"); }
    if result.len() == 1 { result.push_str("_mod"); }
    result
}

fn normalized_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    // 1.13+ resource paths only allow [a-z0-9/._-]; legacy names such as "apple cow" are
    // valid in 1.7.10 but make ResourceLocation throw on 1.21.
    value.rsplit(':').next().unwrap_or(value).trim_matches('/').to_ascii_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/') { c } else { '_' })
        .collect()
}

fn normalized_block_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    value.rsplit(':').next().unwrap_or(value).trim_matches('/')
        .split('/')
        .map(snake_id)
        .collect::<Vec<_>>()
        .join("/")
}

/// Fallback lang name for an id with no source name: drops the mod prefix and splits run-together words
/// (`orespawn_butterflyplant` -> "Butterfly Plant").
fn fallback_display_name(mod_id: &str, registry_id: &str) -> String {
    const SUFFIXES: [&str; 22] = [
        "plant", "tree", "seed", "seeds", "egg", "block", "ore", "stone", "planks", "wood", "leaves", "flower",
        "crystal", "ingot", "nugget", "scale", "apple", "fish", "brick", "bricks", "glass", "torch",
    ];
    let trimmed = registry_id.strip_prefix(&format!("{mod_id}_")).unwrap_or(registry_id);
    trimmed.split(['_', '-', '.', ' ']).filter(|part| !part.is_empty()).map(|part| {
        let lower = part.to_ascii_lowercase();
        let split = SUFFIXES.iter()
            .find(|suffix| lower.len() > suffix.len() + 2 && lower.ends_with(**suffix))
            .map(|suffix| format!("{} {}", &lower[..lower.len() - suffix.len()], suffix))
            .unwrap_or(lower);
        split.split(' ').map(|word| {
            let mut chars = word.chars();
            format!("{}{}", chars.next().unwrap_or_default().to_ascii_uppercase(), chars.as_str())
        }).collect::<Vec<_>>().join(" ")
    }).collect::<Vec<_>>().join(" ")
}

fn display_name_from_id(value: &str) -> String {
    value.split(['_', '-', '.', ' ']).filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            format!("{}{}", chars.next().unwrap_or_default().to_ascii_uppercase(), chars.as_str())
        }).collect::<Vec<_>>().join(" ")
}

fn source_unlocalized_name(source_text: &str) -> Option<String> {
    let pattern = crate::regex_cache::cached_regex(
        r#"(?i)\b(?:setUnlocalizedName|setBlockName|setTranslationKey|setDescriptionId)\s*\(\s*["']([^"']+)["']"#
    ).expect("static unlocalized name regex");
    let raw = pattern.captures(source_text)?.get(1)?.as_str().trim();
    let mut value = raw.rsplit(':').next().unwrap_or(raw).to_owned();
    for prefix in ["item.", "tile.", "block.", "entity."] {
        if value.to_ascii_lowercase().starts_with(prefix) {
            value = value[prefix.len()..].to_owned();
            break;
        }
    }
    (!value.trim().is_empty()).then_some(value)
}

fn localize_generated_entry(
    localization: &mut Map<String, Value>,
    target_key: String,
    mod_id: &str,
    category: &str,
    registry_id: &str,
    source_text: &str,
) {
    if localization.contains_key(&target_key) { return; }
    if let Some(start) = source_text.rfind("// @name:") {
        if let Some(name) = source_text[start + "// @name:".len()..].lines().next() {
            if !name.trim().is_empty() {
                localization.insert(target_key, json!(name.trim()));
                return;
            }
        }
    }
    let translated = source_unlocalized_name(source_text).and_then(|name| {
        let alias = format!("{category}.{mod_id}.{name}");
        localization.get(&alias).cloned().or_else(|| {
            let short = format!("{category}.{name}");
            localization.get(&short).cloned()
        })
    });
    let value = translated.unwrap_or_else(|| json!(fallback_display_name(mod_id, registry_id)));
    localization.insert(target_key, value);
}


fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn java_field_name(value: &str, prefix: &str) -> String {
    let id = normalized_id(value);
    let mut name = String::new();
    let mut word_start = true;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && !name.is_empty() {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        name.insert_str(0, "N_");
    }
    format!("{prefix}_{name}")
}

fn recover_constant_getter(source_text: &str, method_name: &str) -> Option<f64> {
    let declaration = crate::regex_cache::cached_regex(&format!(
        r"(?i)\b{}\s*\(\s*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    let body_start = declaration.find(source_text)?.end();
    let body_end = source_text[body_start..].find('}')? + body_start;
    let body = &source_text[body_start..body_end];
    let returned = crate::regex_cache::cached_regex(r"(?is)\breturn\s+(-?\d+(?:\.\d+)?)[fFdD]?\s*;").ok()?;
    returned.captures(body)?.get(1)?.as_str().parse::<f64>().ok()
}

/// Recover a fixed item maximum-damage value from legacy setters, modern
/// Item.Properties builders, or source/bytecode getter stubs. Per-stack or
/// branch-dependent durability is deliberately left unresolved.
fn recover_static_durability(source_text: &str) -> Option<u32> {
    let call_value = crate::regex_cache::cached_regex(
        r"(?i)(?:setMaxDamage|func_77656_e|\.durability)\s*\(\s*(\d+)"
    ).expect("static durability-call regex")
        .captures(source_text)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok());

    let getter_value = recover_constant_getter(source_text, "getMaxDamage")
        .or_else(|| recover_constant_getter(source_text, "func_77612_l"))
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(|value| value.round().clamp(1.0, 100_000.0) as u32);

    let field_value = crate::regex_cache::cached_regex(
        r"(?i)(?:this\s*\.\s*)?\b(?:maxDamage|MAX_DAMAGE)\s*=\s*(\d+)"
    ).expect("static durability-field regex")
        .captures(source_text)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok());

    call_value.or(getter_value).or(field_value)
        .filter(|value| *value > 0)
        .map(|value| value.min(100_000))
}

fn legacy_food_effect_name(expression: &str) -> Option<&'static str> {
    let numeric_id = crate::regex_cache::cached_regex(r"(?i)\bgetPotionById\s*\(\s*(\d+)\s*\)")
        .expect("static potion ID lookup regex")
        .captures(expression)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .or_else(|| expression.trim().parse::<u32>().ok());

    if let Some(id) = numeric_id {
        return Some(match id {
            1 => "MOVEMENT_SPEED",
            2 => "MOVEMENT_SLOWDOWN",
            3 => "DIG_SPEED",
            4 => "DIG_SLOWDOWN",
            5 => "DAMAGE_BOOST",
            6 => "HEAL",
            7 => "HARM",
            8 => "JUMP",
            9 => "CONFUSION",
            10 => "REGENERATION",
            11 => "DAMAGE_RESISTANCE",
            12 => "FIRE_RESISTANCE",
            13 => "WATER_BREATHING",
            14 => "INVISIBILITY",
            15 => "BLINDNESS",
            16 => "NIGHT_VISION",
            17 => "HUNGER",
            18 => "WEAKNESS",
            19 => "POISON",
            20 => "WITHER",
            21 => "HEALTH_BOOST",
            22 => "ABSORPTION",
            23 => "SATURATION",
            24 => "GLOWING",
            25 => "LEVITATION",
            26 => "LUCK",
            27 => "UNLUCK",
            _ => return None,
        });
    }

    let mut token = expression.trim().to_ascii_lowercase();
    token = token.trim_end_matches(".id").to_owned();
    if let Some((_, tail)) = token.rsplit_once('.') {
        token = tail.to_owned();
    }
    Some(match token.as_str() {
        "movespeed" | "movement_speed" | "speed" => "MOVEMENT_SPEED",
        "moveslowdown" | "movement_slowdown" | "slowness" => "MOVEMENT_SLOWDOWN",
        "digspeed" | "dig_speed" | "haste" => "DIG_SPEED",
        "digslowdown" | "dig_slowdown" | "mining_fatigue" => "DIG_SLOWDOWN",
        "damageboost" | "damage_boost" | "strength" => "DAMAGE_BOOST",
        "heal" | "instant_health" | "instanthealth" => "HEAL",
        "harm" | "instant_damage" | "instantdamage" => "HARM",
        "jump" | "jump_boost" | "jumpboost" => "JUMP",
        "confusion" | "nausea" => "CONFUSION",
        "regeneration" | "regen" => "REGENERATION",
        "damageresistance" | "damage_resistance" | "resistance" => "DAMAGE_RESISTANCE",
        "fireresistance" | "fire_resistance" => "FIRE_RESISTANCE",
        "waterbreathing" | "water_breathing" => "WATER_BREATHING",
        "invisibility" => "INVISIBILITY",
        "blindness" => "BLINDNESS",
        "nightvision" | "night_vision" => "NIGHT_VISION",
        "hunger" => "HUNGER",
        "weakness" => "WEAKNESS",
        "poison" => "POISON",
        "wither" => "WITHER",
        "healthboost" | "health_boost" => "HEALTH_BOOST",
        "absorption" => "ABSORPTION",
        "saturation" => "SATURATION",
        "glowing" => "GLOWING",
        "levitation" => "LEVITATION",
        "luck" => "LUCK",
        "unluck" => "UNLUCK",
        _ => return None,
    })
}

fn legacy_food_number(expression: &str) -> Option<f64> {
    let pattern = crate::regex_cache::cached_regex(
        r"(?i)^\s*(?:\(\s*(?:float|double|int)\s*\)\s*)?(-?\d+(?:\.\d+)?)[fFdD]?\s*$",
    ).expect("static food numeric literal regex");
    pattern.captures(expression)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

fn recover_food_effects(source_text: &str) -> (Vec<FoodEffectRecord>, Vec<String>) {
    let setter = crate::regex_cache::cached_regex(r"(?i)\bsetPotionEffect\s*\(")
        .expect("static food effect setter regex");
    let mut effects = Vec::new();
    let mut warnings = Vec::new();

    for found in setter.find_iter(source_text) {
        let Some(open) = source_text[found.start()..found.end()].rfind('(')
            .map(|offset| offset + found.start()) else { continue };
        let Ok((raw_arguments, _)) =
            crate::source::java::extract_balanced(source_text, open, '(', ')') else {
                warnings.push("A setPotionEffect call had unbalanced arguments and was left unconverted.".to_owned());
                continue;
            };
        let arguments = crate::source::java::split_top_level(&raw_arguments, ',');
        if arguments.is_empty() {
            warnings.push("A setPotionEffect call did not contain a recoverable effect expression.".to_owned());
            continue;
        }

        // 1.12.2 passes a PotionEffect object and probability.
        // 1.7.10/1.8.9 pass potion ID, duration in seconds, amplifier, probability.
        let (effect_expression, duration_expression, amplifier_expression, probability_expression, seconds_duration) =
            if let Some(constructor) = crate::regex_cache::cached_regex(r"(?i)\bnew\s+PotionEffect\s*\(")
                .expect("static PotionEffect constructor regex")
                .find(&arguments[0]) {
                let Some(open) = arguments[0][constructor.start()..constructor.end()].rfind('(')
                    .map(|offset| offset + constructor.start()) else { continue };
                let Ok((effect_arguments, _)) =
                    crate::source::java::extract_balanced(&arguments[0], open, '(', ')') else {
                        warnings.push("A PotionEffect constructor had unbalanced arguments and was left unconverted.".to_owned());
                        continue;
                    };
                let parts = crate::source::java::split_top_level(&effect_arguments, ',');
                if parts.len() < 3 {
                    warnings.push("A PotionEffect constructor did not expose effect, duration, and amplifier arguments.".to_owned());
                    continue;
                }
                (
                    parts[0].trim().to_owned(),
                    parts[1].trim().to_owned(),
                    parts[2].trim().to_owned(),
                    arguments.get(1).map(|value| value.trim().to_owned()).unwrap_or_else(|| "1.0F".to_owned()),
                    false
                )
            } else if arguments.len() >= 4 {
                (
                    arguments[0].trim().to_owned(),
                    arguments[1].trim().to_owned(),
                    arguments[2].trim().to_owned(),
                    arguments[3].trim().to_owned(),
                    true
                )
            } else {
                warnings.push("A setPotionEffect call used an unsupported overload; its food effect was left unconverted.".to_owned());
                continue;
            };

        let Some(effect) = legacy_food_effect_name(&effect_expression) else {
            warnings.push(format!(
                "Food potion effect '{}' was not mapped to a known vanilla MobEffects constant and was left unconverted.",
                effect_expression
            ));
            continue;
        };
        let Some(mut duration) = legacy_food_number(&duration_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant duration and was left unconverted.", effect_expression));
            continue;
        };
        let Some(amplifier) = legacy_food_number(&amplifier_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant amplifier and was left unconverted.", effect_expression));
            continue;
        };
        let Some(probability) = legacy_food_number(&probability_expression) else {
            warnings.push(format!("Food effect '{}' has a non-constant probability and was left unconverted.", effect_expression));
            continue;
        };

        if seconds_duration {
            duration *= 20.0;
        }
        effects.push(FoodEffectRecord {
            effect: effect.to_owned(),
            duration_ticks: duration.round().clamp(1.0, 2_147_483_647.0) as u32,
            amplifier: amplifier.round().clamp(0.0, 255.0) as u32,
            probability: probability.clamp(0.0, 1.0) as f32,
        });
    }

    (effects, warnings)
}

fn recover_food_properties(source: &EquipmentSource, source_release: &str) -> Option<FoodRecord> {
    let identity = format!("{} {}", source.class_name, source.superclass).to_ascii_lowercase();
    if !identity.contains("itemfood") && !identity.contains("fooditem")
        && !source.source_text.to_ascii_lowercase().contains("foodproperties") {
        return None;
    }

    // Scope the superclass call to this class without constructing a brace-heavy
    // regex through format!, which can accidentally turn escaped braces into
    // malformed repetition operators.
    let class_marker = format!("class {}", source.class_name);
    let class_start = source.source_text.find(&class_marker).unwrap_or(0);
    let class_source = &source.source_text[class_start..];
    let super_call = crate::regex_cache::cached_regex(r"(?s)\bsuper\s*\(([^)]*)\)")
        .expect("static food superclass constructor regex");
    let args = super_call.captures(class_source)
        .and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str())
        .unwrap_or("");
    let constructor_arguments = crate::source::java::split_top_level(args, ',');
    let wolf_constructor_flag = constructor_arguments.last()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"));
    let legacy_item_id_constructor = matches!(source_release, "1.7.10" | "1.8.9")
        || (source_release.is_empty() && constructor_arguments.len() >= 4);
    // 1.7.10/1.8.9 ItemFood constructors start with the numeric item ID.
    // 1.12.2 constructors start directly with nutrition.
    let nutrition_index = if legacy_item_id_constructor { 1 } else { 0 };
    let saturation_index = if legacy_item_id_constructor { 2 } else { 1 };
    let nutrition_argument = constructor_arguments.get(nutrition_index)
        .and_then(|value| legacy_food_number(value));
    let saturation_argument = constructor_arguments.get(saturation_index)
        .and_then(|value| legacy_food_number(value));

    let nutrition = recover_constant_getter(&source.source_text, "getHealAmount")
        .or(nutrition_argument)
        .unwrap_or(4.0).round().clamp(0.0, 40.0) as u32;
    let saturation = recover_constant_getter(&source.source_text, "getSaturationModifier")
        .or(saturation_argument)
        .unwrap_or(0.6).clamp(0.0, 20.0) as f32;
    let lower = source.source_text.to_ascii_lowercase();
    Some(FoodRecord {
        nutrition,
        saturation,
        always_edible: lower.contains("setalwaysedible") || lower.contains("alwaysedible"),
        fast: lower.contains("fastfood") || lower.contains("fast_eating") || lower.contains("fastfood()"),
        wolf_favorite_meat: lower.contains(".meat()")
            || wolf_constructor_flag
            || crate::regex_cache::cached_regex(r"(?is)\bisWolfsFavoriteMeat\s*\(\s*\)\s*\{[^}]*\breturn\s+true\s*;")
                .expect("static wolf-food override regex")
                .is_match(&source.source_text),
        effects: Vec::new(),
    })
}

fn food_properties_java(food: &FoodRecord) -> String {
    let mut builder = format!(
        "new FoodProperties.Builder().nutrition({}).saturationModifier({}F)",
        food.nutrition, food.saturation
    );
    if food.always_edible { builder.push_str(".alwaysEdible()"); }
    if food.fast { builder.push_str(".fast()"); }
    for effect in &food.effects {
        builder.push_str(&format!(
            ".effect(() -> new MobEffectInstance(MobEffects.{}, {}, {}), {}F)",
            effect.effect, effect.duration_ticks, effect.amplifier, effect.probability
        ));
    }
    builder.push_str(".build()");
    builder
}

#[derive(Debug, Clone, Default)]
struct RecoveredItemProperties {
    durability: Option<u32>,
    rarity: Option<String>,
    fire_resistant: bool,
    craft_remainder: Option<String>,
    no_repair: bool,
}

fn recover_item_properties(source: &EquipmentSource) -> RecoveredItemProperties {
    let text = &source.source_text;
    let durability = recover_static_durability(text);

    let rarity = crate::regex_cache::cached_regex(
        r"(?i)(?:setRarity|\.rarity)\s*\(\s*(?:(?:EnumRarity|Rarity)\s*\.\s*)?([A-Z_]+)"
    ).expect("static item rarity regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase())
        .filter(|value| matches!(value.as_str(), "COMMON" | "UNCOMMON" | "RARE" | "EPIC"));

    let fire_resistant = crate::regex_cache::cached_regex(r"(?i)(?:setFireResistant|fireResistant)\s*\(")
        .expect("static fire resistance regex")
        .is_match(text);

    let craft_remainder = crate::regex_cache::cached_regex(
        r"(?i)setContainerItem\s*\(\s*(?:net\.minecraft\.init\.)?Items\s*\.\s*([A-Za-z0-9_]+)"
    ).expect("static container item regex")
        .captures(text)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_uppercase());
    let no_repair = crate::regex_cache::cached_regex(r"(?i)setNoRepair\s*\(\s*\)")
        .expect("static no-repair regex")
        .is_match(text);

    RecoveredItemProperties { durability, rarity, fire_resistant, craft_remainder, no_repair }
}

fn item_properties_java(item: &ItemRecord) -> String {
    let mut properties = if let Some(durability) = item.durability {
        format!("new Item.Properties().durability({durability})")
    } else {
        format!("new Item.Properties().stacksTo({})", item.stack_size)
    };
    if let Some(food) = &item.food {
        properties.push_str(&format!(".food({})", food_properties_java(food)));
    }
    if let Some(rarity) = &item.rarity {
        properties.push_str(&format!(".rarity(Rarity.{rarity})"));
    }
    if item.fire_resistant {
        properties.push_str(".fireResistant()");
    }
    if let Some(remainder) = &item.craft_remainder {
        properties.push_str(&format!(".craftRemainder(Items.{remainder})"));
    }
    if item.no_repair {
        properties.push_str(".setNoRepair()");
    }
    properties
}

fn visible_lore_text(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut visible = String::with_capacity(line.len());
    let mut index = 0usize;
    while index < chars.len() {
        if matches!(chars[index], '\u{00a7}' | '&') && index + 1 < chars.len() {
            let code = chars[index + 1].to_ascii_lowercase();
            if matches!(code, '0'..='9' | 'a'..='f' | 'k'..='o' | 'r') {
                index += 2;
                continue;
            }
        }
        visible.push(chars[index]);
        index += 1;
    }
    visible
}

fn merge_compiled_lore_styles(selected_lore: &mut [String], compiled_lore: &[String]) {
    // Source switches identify the correct item variant, while bytecode can
    // retain a formatting constant that the source parser could not resolve.
    // Reuse compiled styling only when the visible text matches that selected
    // source line exactly; never append the other variants from the class.
    for source_line in selected_lore {
        let visible = visible_lore_text(source_line);
        if visible != source_line.as_str() {
            continue;
        }
        let matching_styles: Vec<&String> = compiled_lore.iter().filter(|candidate| {
            candidate.as_str() != source_line.as_str()
                && visible_lore_text(candidate.as_str()) == visible
                && visible_lore_text(candidate.as_str()) != candidate.as_str()
        }).collect();
        // A repeated sentence can occur in two item variants with different
        // colors. Only restore a compiled style when every match agrees.
        if let Some(first) = matching_styles.first() {
            if matching_styles.iter().all(|candidate| candidate.as_str() == first.as_str()) {
                *source_line = first.as_str().to_owned();
            }
        }
    }
}

fn collect_source_lore(
    source_path: &str,
    source_text: &str,
    language_lore: &LegacyLanguageLoreIndex,
    registry: &str,
) -> Vec<String> {
    let (mut lore, has_registry_variant) =
        crate::native_lore::extract_legacy_lore_for_registry(source_text, registry);
    let compiled_lore =
        crate::native_lore::extract_compiled_legacy_lore(Path::new(source_path));
    if has_registry_variant {
        merge_compiled_lore_styles(&mut lore, &compiled_lore);
    } else {
        for line in compiled_lore {
            if !lore.contains(&line) {
                lore.push(line);
            }
        }
    }
    for line in language_lore.for_registry(registry) {
        if !lore.contains(&line) {
            lore.push(line);
        }
    }
    lore
}

fn compact_armor_registry_alias(value: &str) -> String {
    let basename = value.rsplit(':').next().unwrap_or(value).rsplit('/').next().unwrap_or(value);
    let basename = basename.strip_suffix(".png").or_else(|| basename.strip_suffix(".PNG")).unwrap_or(basename);
    basename.chars().filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

/// A legacy ArmorSet has one material/group identifier in addition to its
/// four registered wearable piece IDs. Some legacy scanners also surface the
/// material's atlas basename as a generic item registration. That alias is a
/// render/material resource, not a fifth item.
fn is_armor_group_registry_alias(registry_name: &str, armor_sources: &[ArmorSetSource]) -> bool {
    let candidate = compact_armor_registry_alias(registry_name);
    !candidate.is_empty() && armor_sources.iter().any(|armor| {
        candidate == compact_armor_registry_alias(&armor.registry_name)
    })
}

fn collect_items(
    equipment: &[EquipmentSource],
    armor_sources: &[ArmorSetSource],
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
    source_release: &str,
) -> Vec<ItemRecord> {
    let armor_classes: BTreeSet<String> = armor_sources.iter()
        .flat_map(|armor| armor.fields.values())
        .map(|class| compact(class))
        .collect();
    let stack_regex = crate::regex_cache::cached_regex(r"(?i)(?:setMaxStackSize|stacksTo)\s*\(\s*(\d+)").expect("static regex");
    let mut items = Vec::new();
    for source in equipment {
        // Armor is handled by the dedicated ArmorMaterial/ArmorItem path below;
        // do not accidentally register the same piece as a plain Item too.
        if armor_classes.contains(&compact(&source.class_name))
            || is_armor_group_registry_alias(&source.registry_name, armor_sources)
            || source.tool_type.as_deref().is_some_and(is_native_tool_kind) {
            continue;
        }
        let stack_size = stack_regex.captures(&source.source_text).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .or_else(|| recover_constant_getter(&source.source_text, "getItemStackLimit")
                .filter(|value| value.is_finite() && *value > 0.0)
                .map(|value| value.round().clamp(1.0, 64.0) as u32))
            .unwrap_or(64).clamp(1, 64);
        let mut record_warnings = Vec::new();
        if source.element_type == "tool" || source.tool_type.is_some() {
            record_warnings.push("Tool/weapon registry recovered, but its legacy combat stats, mining rules, durability and use behavior are not yet transferred.".to_owned());
        }
        let lore = collect_source_lore(&source.source_path, &source.source_text, language_lore, &source.registry_name);
        let mut food = recover_food_properties(source, source_release);
        let (food_effects, food_effect_warnings) = recover_food_effects(&source.source_text);
        if let Some(food) = food.as_mut() {
            food.effects = food_effects;
        }
        let item_properties = recover_item_properties(source);
        if lore.is_empty() && food.is_none() && item_properties.durability.is_none()
            && item_properties.rarity.is_none() && !item_properties.fire_resistant
            && item_properties.craft_remainder.is_none() {
            record_warnings.push("Non-tooltip custom item methods are not copied; this entry is emitted as a basic native Item.".to_owned());
        } else if !lore.is_empty() {
            record_warnings.push("Legacy formatted tooltip lore was reconstructed; other custom item methods remain unported.".to_owned());
        }
        record_warnings.extend(food_effect_warnings);
        if source.source_text.contains("addEffect") {
            record_warnings.push("Custom on-food effect callbacks were detected; only static ItemFood#setPotionEffect properties are converted. Callback timing, multiple conditional effects, and custom effect logic remain manual.".to_owned());
        }
        items.push(ItemRecord {
            id: normalized_id(&source.registry_name),
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            source_text: source.source_text.clone(),
            stack_size,
            kind: source.tool_type.clone().unwrap_or_else(|| source.element_type.clone()),
            lore,
            projectile_entity: None,
            food,
            durability: item_properties.durability,
            rarity: item_properties.rarity,
            fire_resistant: item_properties.fire_resistant,
            craft_remainder: item_properties.craft_remainder,
            no_repair: item_properties.no_repair,
            warnings: record_warnings,
        });
    }
    for item in &items {
        if item.id.is_empty() {
            warnings.push(format!("Skipped {} because its registry ID was empty.", item.class_name));
        }
    }
    items.retain(|item| !item.id.is_empty());
    items
}

fn find_compiled_armor_texture_file(
    resources_root: &Path,
    mod_id: &str,
    source: &ArmorSetSource,
) -> Option<PathBuf> {
    let textures_root = resources_root.join("assets").join(mod_id).join("textures");
    let expression = Regex::new(r#"(?i)["']([^"'\r\n]*armor/[^"'\r\n]*\.png)["']"#).ok()?;
    let mut values: Vec<String> = expression.captures_iter(&source.source_text)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect();
    for source_path in &source.source_paths {
        if Path::new(source_path).extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("class")) {
            values.extend(compiled_texture_string_constants(source_path));
        }
    }
    values.sort();
    values.dedup();

    for value in values {
        let normalized = value.replace('\\', "/");
        let lower = normalized.to_ascii_lowercase();
        let relative_start = if let Some(marker) = lower.find("textures/") {
            marker + "textures/".len()
        } else if let Some(marker) = lower.find("models/armor/") {
            marker
        } else if let Some(marker) = lower.find("armor/") {
            marker
        } else {
            continue;
        };
        let relative = normalized[relative_start..]
            .trim_start_matches('/')
            .trim_start_matches(':');
        if !relative.to_ascii_lowercase().contains("armor/") { continue; }
        let png_end = relative.to_ascii_lowercase().find(".png");
        let (relative, is_prefix) = match png_end {
            Some(end) => (&relative[..end + 4], false),
            None => (relative, true),
        };
        let relative_path = Path::new(relative);
        if relative_path.components().any(|part| {
            matches!(part,
                std::path::Component::ParentDir
                | std::path::Component::RootDir
                | std::path::Component::Prefix(_))
        }) {
            continue;
        }

        // Some legacy armor models animate their texture by concatenating a
        // numeric frame onto a constant prefix (e.g. "..._armor_" + frame).
        // Preserve a usable atlas even when the bytecode has no complete .png
        // string constant; the source-selected first frame is a safe fallback.
        if !is_prefix {
            let candidate = textures_root.join(relative_path);
            if candidate.is_file() {
                return Some(candidate);
            }
        } else if relative_path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with('_')) {
            let Some(parent) = relative_path.parent() else { continue; };
            let Some(prefix) = relative_path.file_name().and_then(|name| name.to_str()) else { continue; };
            let directory = textures_root.join(parent);
            let mut matches = fs::read_dir(&directory).ok().into_iter().flatten()
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| {
                    path.is_file()
                        && path.extension().and_then(|extension| extension.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
                        && path.file_name().and_then(|name| name.to_str())
                            .is_some_and(|name| name.starts_with(prefix))
                })
                .collect::<Vec<_>>();
            matches.sort();
            if let Some(candidate) = matches.into_iter().next() {
                return Some(candidate);
            }
        }
    }
    None
}

fn linked_compiled_armor_model_paths(
    item_class_path: &str,
    source_paths: &[String],
) -> Vec<String> {
    let Some(bytes) = read_compiled_source_bytes(item_class_path) else { return Vec::new(); };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { return Vec::new(); };
    let model_internals: BTreeSet<String> = class.constant_pool.iter().filter_map(|entry| match entry.as_ref()? {
        crate::bytecode::ConstantPoolEntry::Class { name_index } => class.utf8(*name_index),
        _ => None,
    }).filter(|name| {
        let lower = name.to_ascii_lowercase();
        let in_model_package = lower.split('/').any(|part| part == "model" || part == "models");
        !lower.starts_with("net/minecraft/") && in_model_package
    }).map(str::to_owned).collect();

    let mut output = Vec::new();
    for model_internal in model_internals {
        let model_simple = model_internal.rsplit('/').next().unwrap_or(&model_internal);
        if let Some(path) = source_paths.iter()
            .filter(|path| Path::new(path).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("class")))
            .find(|path| {
                Path::new(path).file_stem().and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem.eq_ignore_ascii_case(model_simple))
            }) {
            if !output.contains(path) { output.push(path.clone()); }
        }
    }
    output.sort();
    output
}

fn armor_model_name_slot_score(path: &str, part: &str) -> usize {
    let stem = Path::new(path).file_stem().and_then(|value| value.to_str()).unwrap_or(path);
    let normalized = compact(stem);
    let needles: &[&str] = match part {
        "helmet" => &["helmet", "head", "helm", "mask", "visor", "goggle", "face"],
        "body" => &["chestplate", "chest", "torso", "body", "breast", "upperbody"],
        "leggings" => &["leggings", "leg", "pants", "thigh", "greave"],
        "boots" => &["boots", "boot", "feet", "foot", "shoe", "ankle"],
        _ => &[],
    };
    needles.iter().filter(|needle| normalized.contains(**needle)).map(|needle| needle.len()).max().unwrap_or(0)
}

fn armor_model_geometry_slot_score(path: &str, part: &str) -> usize {
    let desired = match part {
        "helmet" => "HEAD",
        "body" => "CHEST",
        "leggings" => "LEGS",
        "boots" => "FEET",
        _ => return 0,
    };
    let Ok(model) = crate::mcreator_model::parse_model_source_with_args(Path::new(path), &[]) else {
        return 0;
    };
    let by_name: HashMap<String, usize> = model.parts.iter().enumerate()
        .map(|(index, model_part)| (model_part.name.clone(), index)).collect();
    model.parts.iter().enumerate().filter(|(index, _)| {
        crate::mcreator_model::inferred_armor_slot_for_part(
            &model, *index, &by_name, &mut BTreeSet::new()
        ) == Some(desired)
    }).count()
}

fn select_armor_model_for_slot(
    linked_models: &[String],
    shared_models: &[String],
    part: &str,
) -> Option<String> {
    let candidates = if !linked_models.is_empty() { linked_models } else { shared_models };
    if candidates.is_empty() { return None; }
    if candidates.len() == 1 { return Some(candidates[0].clone()); }

    let mut ranked: Vec<(usize, String)> = candidates.iter().map(|path| {
        let geometry = armor_model_geometry_slot_score(path, part);
        let name = armor_model_name_slot_score(path, part);
        (geometry.saturating_mul(100) + name, path.clone())
    }).collect();
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    let best_score = ranked.first().map(|entry| entry.0).unwrap_or(0);
    let second_score = ranked.get(1).map(|entry| entry.0).unwrap_or(0);
    (best_score > 0 && best_score > second_score).then(|| ranked[0].1.clone())
}

fn collect_native_armors(
    sources: &[ArmorSetSource],
    equipment: &[EquipmentSource],
    language_lore: &LegacyLanguageLoreIndex,
    stats_index: &BTreeMap<String, BTreeMap<String, f64>>,
    existing_items: &[ItemRecord],
    resources_root: &Path,
    mod_id: &str,
) -> Result<Vec<ArmorSetRecord>> {
    let existing_ids: BTreeSet<String> = existing_items.iter().map(|item| item.id.clone()).collect();
    let equipment_lore: BTreeMap<String, Vec<String>> = equipment.iter()
        .map(|source| (compact(&source.class_name), extract_legacy_lore(&source.source_text)))
        .filter(|(_, lore)| !lore.is_empty())
        .collect();
    let equipment_by_class: BTreeMap<String, &EquipmentSource> = equipment.iter()
        .map(|source| (compact(&source.class_name), source))
        .collect();
    let mut seen_materials = BTreeSet::new();
    let mut seen_piece_ids = existing_ids;
    let mut output = Vec::new();

    for source in sources {
        let fallback_material = format!("{}_armor", snake_id(&source.prefix));
        let candidate_material = normalized_id(&source.registry_name);
        let material_id = if candidate_material.is_empty() {
            fallback_material
        } else {
            candidate_material
        };
        if !seen_materials.insert(material_id.clone()) {
            continue;
        }

        let mut candidates = vec![
            compact(&source.prefix),
            compact(material_id.trim_end_matches("_armor")),
            compact(&source.registry_name),
        ];
        candidates.extend(source.fields.values().map(|field| compact(field)));
        candidates.sort();
        candidates.dedup();

        let selected_stats = candidates.iter()
            .find_map(|key| stats_index.get(key))
            .cloned()
            .unwrap_or_default();

        let durability_multiplier = selected_stats.get("durability")
            .copied().unwrap_or(15.0).round().clamp(1.0, 1000.0) as u32;
        let enchantability = selected_stats.get("enchantability")
            .copied().unwrap_or(10.0).round().clamp(1.0, 100.0) as u32;

        let mut defense = BTreeMap::new();
        for (key, default) in [
            ("helmet", 2.0),
            ("body", 5.0),
            ("leggings", 6.0),
            ("boots", 2.0),
        ] {
            defense.insert(
                key.to_owned(),
                selected_stats.get(key).copied().unwrap_or(default).round().clamp(0.0, 30.0) as u32
            );
        }

        let toughness = selected_stats.get("toughness").copied().unwrap_or(0.0).clamp(0.0, 20.0) as f32;
        let knockback_resistance = selected_stats.get("knockback_resistance")
            .copied().unwrap_or(0.0).clamp(0.0, 1.0) as f32;

        let mut warnings = Vec::new();
        if selected_stats.is_empty() {
            warnings.push("Armor defense, durability and enchantability were not recovered; conservative material defaults were used.".to_owned());
        }
        warnings.push("Unknown repair items and custom armor effects are not transferred yet; generated armor currently repairs with iron ingots.".to_owned());

        let asset_base = snake_id(&source.prefix);
        let mut texture_bases = vec![asset_base.clone(), material_id.trim_end_matches("_armor").to_owned()];
        let mut armor_piece_registry_ids = Vec::new();
        for class in source.fields.values() {
            if let Some(value) = source.registered_piece_ids.get(class) {
                armor_piece_registry_ids.push(value.clone());
            }
            for part in source.fields.keys() {
                if let Some(value) = source.registered_piece_ids.get(&format!("{class}::{part}")) {
                    armor_piece_registry_ids.push(value.clone());
                }
            }
        }
        texture_bases.extend(armor_piece_registry_ids.into_iter().map(|value| {
            let id = normalized_id(&value);
            ["_helmet", "_helm", "_head", "_chestplate", "_chest", "_body", "_leggings", "_boots"]
                .iter().find_map(|suffix| id.strip_suffix(suffix).map(str::to_owned))
                .unwrap_or(id)
        }));
        texture_bases.sort();
        texture_bases.dedup();

        let texture_root = resources_root.join("assets").join(mod_id);
        let mut layer_one = find_armor_layer(&texture_root, &texture_bases, 1);
        let mut layer_two = find_armor_layer(&texture_root, &texture_bases, 2);
        // Many 1.12 mods use getArmorTexture() to point directly at one
        // custom atlas under textures/armor instead of supplying vanilla
        // *_layer_1/2 files. Recover that path from the compiled item class.
        let custom_texture = find_compiled_armor_texture_file(resources_root, mod_id, source);
        let armor_texture_path = custom_texture.as_ref()
            .and_then(|path| path.strip_prefix(texture_root.join("textures")).ok())
            .map(|path| format!("textures/{}", path.to_string_lossy().replace('\\', "/")));
        if let Some(custom_texture) = custom_texture {
            if layer_one.is_none() { layer_one = Some(custom_texture.clone()); }
            if layer_two.is_none() { layer_two = Some(custom_texture); }
        }
        let texture_asset = asset_base;

        let canonical_armor_dir = texture_root.join("textures/models/armor");
        fs::create_dir_all(&canonical_armor_dir)?;
        for (layer, source_path) in [(1usize, layer_one.as_ref()), (2usize, layer_two.as_ref())] {
            if let Some(source_path) = source_path {
                let destination = canonical_armor_dir.join(format!("{texture_asset}_layer_{layer}.png"));
                if source_path != &destination {
                    fs::copy(source_path, &destination)
                        .with_context(|| format!("normalizing armor texture {} to {}", source_path.display(), destination.display()))?;
                }
            } else {
                warnings.push(format!("Armor texture layer {layer} for '{}' was not found; the game will use a missing-texture fallback for that layer.", source.prefix));
            }
        }

        let mut pieces = Vec::new();
        for (part, class) in &source.fields {
            let suffix = match part.as_str() {
                "helmet" => "helmet",
                "body" => "chestplate",
                "leggings" => "leggings",
                "boots" => "boots",
                _ => continue,
            };
            let raw_id = source.registered_piece_ids.get(&format!("{class}::{part}"))
                .or_else(|| source.registered_piece_ids.get(class))
                .map(|value| normalized_id(value))
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("{}_{}", snake_id(&source.prefix), suffix));
            if !seen_piece_ids.insert(raw_id.clone()) {
                warnings.push(format!(
                    "Armor piece registry ID '{}' conflicts with an already registered item or armor piece; skipped that armor slot.",
                    raw_id
                ));
                continue;
            }
            let matching_class_path = source.source_paths.iter()
                .filter(|path| Path::new(path).file_stem().and_then(|stem| stem.to_str()) == Some(class.as_str()))
                .min_by_key(|path| {
                    if Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("class")) { 0 }
                    else { 1 }
                }).cloned().unwrap_or_default();
            // Bind the model referenced by this exact armor class. A set can
            // contain several distinct custom models, so choosing the first
            // ModelArmor class in the group can silently paint every slot with
            // the same geometry.
            let model_candidates: Vec<String> = source.source_paths.iter()
                .filter(|path| {
                    let lower = path.replace('\\', "/").to_ascii_lowercase();
                    let in_model_package = lower.split('/').any(|part| part == "model" || part == "models");
                    in_model_package
                        && Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("class"))
                })
                .cloned().collect();
            let linked_models = linked_compiled_armor_model_paths(
                &matching_class_path, &source.source_paths
            );
            let shared_models = if shared_armor_class_model_fallback(&source.fields, class, &model_candidates).is_some() {
                model_candidates.clone()
            } else {
                Vec::new()
            };
            let model_source_path = select_armor_model_for_slot(
                &linked_models, &shared_models, part
            );
            if (linked_models.len() > 1 || shared_models.len() > 1) && model_source_path.is_none() {
                warnings.push(format!(
                    "Armor item '{}' references multiple custom model classes, but none could be confidently assigned to its {part} slot; no model was guessed.",
                    class
                ));
            }
            let generated_model_class = model_source_path.as_deref().map(|path| {
                let stem = Path::new(path).file_stem().and_then(|value| value.to_str()).unwrap_or("LegacyArmor");
                format!("Converted{}", java_type_identifier(stem))
            });
            let mut piece_lore = equipment_lore.get(&compact(class)).cloned()
                .unwrap_or_else(|| extract_legacy_lore(&source.source_text));
            if !matching_class_path.is_empty() {
                for line in crate::native_lore::extract_compiled_legacy_lore(Path::new(&matching_class_path)) {
                    if !piece_lore.contains(&line) {
                        piece_lore.push(line);
                    }
                }
            }
            for line in language_lore.for_registry(&raw_id) {
                if !piece_lore.contains(&line) {
                    piece_lore.push(line);
                }
            }
            let fallback_durability = ArmorItemTypeDurability::for_part(part, durability_multiplier);
            // Armor sets can override max durability on each concrete piece instead
            // of relying on the shared get_armorstats multiplier. Reuse the item
            // durability recognizer on that exact piece class; keep the standard
            // material formula when the getter is dynamic or cannot be resolved.
            let piece_durability = equipment_by_class.get(&compact(class))
                .and_then(|equipment| recover_static_durability(&equipment.source_text))
                .unwrap_or(fallback_durability);
            pieces.push(ArmorPieceRecord {
                id: raw_id,
                class_name: class.clone(),
                part: part.clone(),
                source_path: matching_class_path,
                model_source_path,
                generated_model_class,
                durability: piece_durability,
                lore: piece_lore,
            });
        }

        if pieces.is_empty() {
            continue;
        }
        pieces.sort_by(|a, b| a.part.cmp(&b.part).then(a.id.cmp(&b.id)));
        output.push(ArmorSetRecord {
            source_prefix: source.prefix.clone(),
            material_id,
            texture_asset,
            armor_texture_path,
            durability_multiplier,
            enchantability,
            defense,
            toughness,
            knockback_resistance,
            pieces,
            warnings,
        });
    }

    output.sort_by(|a, b| a.material_id.cmp(&b.material_id));
    Ok(output)
}

struct ArmorItemTypeDurability;
impl ArmorItemTypeDurability {
    fn for_part(part: &str, multiplier: u32) -> u32 {
        let base = match part {
            "helmet" => 11,
            "body" => 16,
            "leggings" => 15,
            "boots" => 13,
            _ => 1,
        };
        multiplier.saturating_mul(base).clamp(1, 100_000)
    }
}

fn snake_id(value: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                out.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_owned();
    if out.is_empty() { "converted_armor".to_owned() } else { out }
}

fn find_armor_layer(namespace_root: &Path, bases: &[String], layer: usize) -> Option<PathBuf> {
    if !namespace_root.is_dir() { return None; }
    let mut expected = BTreeSet::new();
    for base in bases {
        let base = snake_id(base);
        expected.insert(format!("{base}_layer_{layer}"));
        expected.insert(format!("{base}__layer_{layer}"));
        expected.insert(format!("{base}_{layer}"));
        expected.insert(format!("{base}layer{layer}"));
    }
    let squash = |value: &str| value.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let expected_squashed: BTreeSet<String> = expected.iter().map(|value| squash(value)).collect();
    let mut paths: Vec<PathBuf> = WalkDir::new(namespace_root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("png")))
        // Legacy mods such as OreSpawn keep `<name>_1.png` / `_2.png` loose in assets/<modid>/.
        .filter(|entry| entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase().contains("/armor/")
            || entry.path().parent() == Some(namespace_root))
        .filter(|entry| expected_squashed.contains(&squash(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""))))
        .map(|entry| entry.into_path()).collect();
    paths.sort_by_key(|path| path.to_string_lossy().to_ascii_lowercase());
    if let Some(found) = paths.into_iter().next() { return Some(found); }
    // Loose skins often use a shortened material name (`pink_1.png` for CrystalPink,
    // `peacock_1.png` for PeacockFeather): accept a unique name contained in the set prefix.
    let suffix = format!("{layer}");
    let base_squashed: Vec<String> = bases.iter().map(|base| squash(base)).collect();
    let mut loose: Vec<PathBuf> = fs::read_dir(namespace_root).ok()?.filter_map(|entry| entry.ok()).map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("png")))
        .filter(|path| {
            let stem = squash(path.file_stem().and_then(|v| v.to_str()).unwrap_or(""));
            stem.strip_suffix(&suffix).is_some_and(|name| name.len() >= 4
                && base_squashed.iter().any(|base| base.starts_with(name) || base.ends_with(name)))
        }).collect();
    loose.sort();
    loose.into_iter().next()
}


fn is_native_tool_kind(kind: &str) -> bool {
    matches!(kind, "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Bow" | "Fishing Rod" | "Shears")
}

fn native_tool_generated_kind(kind: &str) -> &'static str {
    match kind {
        "Sword" => "native SwordItem + SimpleTier",
        "Axe" => "native AxeItem + SimpleTier",
        "Pickaxe" => "native PickaxeItem + SimpleTier",
        "Shovel" => "native ShovelItem + SimpleTier",
        "Hoe" => "native HoeItem + SimpleTier",
        "Bow" => "native BowItem",
        "Fishing Rod" => "native FishingRodItem",
        "Shears" => "native ShearsItem",
        _ => "basic Item fallback",
    }
}

fn collect_native_tools(
    equipment: &[EquipmentSource],
    material_stats: &BTreeMap<String, ToolMaterialStats>,
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
) -> Vec<ToolRecord> {
    let numeric_field = |source: &str, names: &[&str]| -> Option<f64> {
        for name in names {
            let regex = crate::regex_cache::cached_regex(&format!(
                r"(?is)(?:this\s*\.\s*)?\b{}\s*=\s*(-?\d+(?:\.\d+)?)\s*[fFdD]?",
                regex::escape(name)
            )).ok()?;
            if let Some(value) = regex.captures(source).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok()) {
                if value.is_finite() { return Some(value); }
            }
        }
        None
    };

    let mut tools = Vec::new();
    let mut seen = BTreeSet::new();

    for source in equipment {
        let Some(kind) = source.tool_type.as_deref().filter(|kind| is_native_tool_kind(kind)) else { continue };
        let id = normalized_id(&source.registry_name);
        if id.is_empty() || !seen.insert(id.clone()) {
            if id.is_empty() { warnings.push(format!("Skipped tool {} because its registry ID was empty.", source.class_name)); }
            continue;
        }

        let stats = material_stats.get(&compact(&id));
        let tiered = matches!(kind, "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe");
        let mut tool_warnings = Vec::new();
        let source_durability = recover_static_durability(&source.source_text);
        let default_durability = match kind {
            "Bow" => 384,
            "Fishing Rod" => 64,
            "Shears" => 238,
            _ => 250,
        };
        let material_uses = stats.and_then(|value| value.uses).filter(|value| *value > 0).map(|value| value as u32);
        let durability = source_durability.or(material_uses).unwrap_or(default_durability).clamp(1, 100_000);

        if tiered && stats.is_none() {
            tool_warnings.push("No associated source/compiled tool material was recovered; used conservative iron-like Tier values.".to_owned());
        }
        if tiered && stats.and_then(|value| value.harvest_level).is_none() {
            tool_warnings.push("Tool harvest level was not recovered; assigned the iron-tool mining restriction tag.".to_owned());
        }
        if tiered {
            tool_warnings.push("Custom incorrect-block tags and repair ingredients are not yet reconstructed; the generated tier uses a vanilla mining tag and iron ingot repairs.".to_owned());
        }
        if matches!(kind, "Bow" | "Fishing Rod" | "Shears") {
            tool_warnings.push("The native vanilla item class preserves its core use mechanic, but custom legacy firing, fishing, shearing, durability, and event behavior is not ported.".to_owned());
        }

        let harvest_level = stats.and_then(|value| value.harvest_level).unwrap_or(2);
        let tag = if harvest_level >= 3 { "DIAMOND" }
            else if harvest_level == 2 { "IRON" } else { "STONE" };
        let uses = source_durability.or(material_uses).unwrap_or(250).clamp(1, 100_000);
        let efficiency = stats.and_then(|value| value.efficiency).unwrap_or(4.0).clamp(0.0, 100.0) as f32;
        let damage_bonus = stats.and_then(|value| value.damage).unwrap_or(1.0).clamp(-20.0, 100.0) as f32;
        let enchantability = stats.and_then(|value| value.enchantability).unwrap_or(10).clamp(0, 100) as u32;
        let (attribute_damage, attribute_speed) = match kind {
            "Sword" => (3.0, -2.4),
            "Axe" => (6.0, -3.1),
            "Pickaxe" => (1.0, -2.8),
            "Shovel" => (1.5, -3.0),
            "Hoe" => (-3.0, 0.0),
            _ => (0.0, 0.0),
        };
        if tiered {
            if let Some(explicit) = numeric_field(&source.source_text, &["attackDamage", "weaponDamage", "damageVsEntity"]) {
                if (explicit - damage_bonus as f64).abs() > 0.05 {
                    tool_warnings.push(format!(
                        "Recovered explicit attack damage {explicit}, but the precise legacy attribute split is ambiguous; emitted the documented vanilla {} attack attribute baseline.",
                        kind.to_ascii_lowercase()
                    ));
                }
            }
        }

        tools.push(ToolRecord {
            id: id.clone(),
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            kind: kind.to_owned(),
            tier_field: java_field_name(&id, "TIER"),
            harvest_level,
            tag: tag.to_owned(),
            uses,
            efficiency,
            damage_bonus,
            enchantability,
            attribute_damage,
            attribute_speed,
            durability,
            lore: collect_source_lore(&source.source_path, &source.source_text, language_lore, &source.registry_name),
            source_text: source.source_text.clone(),
            warnings: tool_warnings,
        });
    }

    tools.sort_by(|a, b| a.id.cmp(&b.id));
    tools
}

fn infer_block_shape(source: &BlockSource, plant_like: bool) -> &'static str {
    let combined = format!(
        "{} {} {} {}",
        source.class_name, source.superclass, source.registry_name, source.source_text
    ).to_ascii_lowercase();

    // CropBlock exposes the AGE state used by legacy crop blockstates. It must
    // be selected before the broader plant-like/cross-model fallback.
    if ["blockcrops", "cropblock", "blockstem", "stemblock"].iter()
        .any(|token| combined.contains(token))
    {
        return "crop";
    }
    if ["blockwall", "wallblock"].iter().any(|token| combined.contains(token)) {
        return "wall";
    }
    if ["blockfence", "fenceblock"].iter().any(|token| combined.contains(token))
        && !combined.contains("fencegate")
    {
        return "fence";
    }
    if ["blocklog", "logblock", "rotatedpillarblock"].iter()
        .any(|token| combined.contains(token))
        || combined.contains("logs_")
        || combined.contains("_log")
    {
        return "pillar";
    }
    if ["blockslab", "slabblock", "blockhalf"].iter().any(|token| combined.contains(token)) {
        return "slab";
    }
    if ["blockstairs", "stairsblock"].iter().any(|token| combined.contains(token)) {
        return "stairs";
    }
    if plant_like { return "cross"; }
    "cube"
}

fn collect_blocks(
    sources: &[BlockSource],
    warnings: &mut Vec<String>,
    registry_fields: &BTreeMap<String, BTreeSet<String>>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Vec<BlockRecord> {
    let mut blocks = Vec::new();
    for source in sources {
        let mut properties = source_block_properties_with_registry_map(source, registry_fields);
        if let Some(drop) = properties.get("custom_drop").and_then(Value::as_str) {
            if drop.is_empty() || properties.get("drop_amount").and_then(Value::as_f64).unwrap_or(1.0) <= 0.0 {
                properties.insert("custom_drop_empty".to_owned(), json!(true));
            } else if let Some(field) = drop.strip_prefix("Items.") {
                if let Some(registries) = registry_fields.get(field) {
                    if let Some(registry) = registries.iter().next() {
                        properties.insert(
                            "custom_drop_resource".to_owned(),
                            json!(format!("{target_mod_id}:{registry}")),
                        );
                    }
                } else {
                    // extract_block_drop only produces Items.* without a registry
                    // lookup for explicit vanilla Items/Blocks fields.
                    properties.insert(
                        "custom_drop_resource".to_owned(),
                        json!(format!("minecraft:{}", normalized_id(field))),
                    );
                }
            } else if let Some((namespace, path)) = drop.split_once(':') {
                let namespace = if namespace.eq_ignore_ascii_case(source_mod_id) {
                    target_mod_id
                } else {
                    namespace
                };
                properties.insert(
                    "custom_drop_resource".to_owned(),
                    json!(format!("{namespace}:{path}")),
                );
            } else {
                properties.insert(
                    "custom_drop_resource".to_owned(),
                    json!(format!("{target_mod_id}:{}", normalized_id(drop))),
                );
            }
        }
        let plant_like = is_plant_source(source);
        let mut block_warnings = Vec::new();
        block_warnings.push(match infer_block_shape(source, plant_like) {
            "slab" => "Legacy slab class detected; native slab state and models are generated, but double-slab merging and custom placement rules remain pending.".to_owned(),
            "stairs" => "Legacy stair class detected; native stair variants/models are generated, but shape calculation and custom placement rules remain pending.".to_owned(),
            "cross" => "Plant-like class detected; a cross model and non-collision fallback are generated; growth and special placement remain pending.".to_owned(),
            _ => "Custom block methods, state properties, interactions, dynamic drops and tick behavior are not copied; this entry uses a simple native Block.".to_owned(),
        });
        if plant_like {
            block_warnings.push("Plant-like source detected; a cross-model and non-collision fallback is emitted, but growth and special placement behavior remain pending.".to_owned());
        }
        if source.class_name == "ResourceBlockstateFallback" {
            block_warnings.push("Only a source blockstate resource was found; a basic Block and BlockItem were synthesized. Original constructor properties, loot behavior, interactions, and special state logic were unavailable.".to_owned());
        }
        let id = normalized_block_id(&source.registry_name);
        if id.is_empty() {
            warnings.push(format!("Skipped block {} because its registry ID was empty.", source.class_name));
            continue;
        }
        blocks.push(BlockRecord {
            id,
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            properties,
            plant_like,
            shape: infer_block_shape(source, plant_like).to_owned(),
            source_text: source.source_text.clone(),
            warnings: block_warnings,
        });
    }
    blocks
}
/// Infer only a minimal native block when the source has a namespaced blockstate
/// JSON but the legacy registration syntax could not be resolved. Prefer the
/// source mod's own namespace so resource remapping stays aligned.
fn discover_blockstate_fallbacks(
    roots: &[PathBuf],
    source_mod_id: &str,
    warnings: &mut Vec<String>,
) -> Vec<BlockSource> {
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    let excluded_namespaces = ["minecraft", "forge", "neoforge", "fabric", "quilt", "c", "builtin"];
    // Hardness, light and sounds live in the registration code, not in blockstate JSON.
    let instance_fragments = crate::compiled_registry::scan_compiled_registrations(roots)
        .map(|index| crate::compiled_block_properties::scan_block_instance_fragments(&index))
        .unwrap_or_default();

    for root in roots {
        if !root.is_dir() { continue; }
        let metadata = crate::metadata::infer_mod_metadata(root);
        let preferred = if !metadata.modid.trim().is_empty() {
            metadata.modid.trim().to_owned()
        } else if let Some(namespace) = infer_namespace(root) {
            namespace
        } else {
            source_mod_id.to_owned()
        };

        let mut assets_roots = Vec::<PathBuf>::new();
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_dir()
                && entry.file_name().to_string_lossy().eq_ignore_ascii_case("assets")
            {
                assets_roots.push(entry.into_path());
            }
        }
        assets_roots.sort();

        for assets_root in assets_roots {
            let Ok(entries) = fs::read_dir(&assets_root) else { continue };
            let mut candidates = Vec::<(String, PathBuf)>::new();
            for entry in entries.flatten() {
                if !entry.path().is_dir() { continue; }
                let namespace = entry.file_name().to_string_lossy().to_string();
                if excluded_namespaces.iter().any(|value| value.eq_ignore_ascii_case(&namespace)) {
                    continue;
                }
                let states = entry.path().join("blockstates");
                if states.is_dir() {
                    candidates.push((namespace, states));
                }
            }

            let selected: Vec<(String, PathBuf)> = if !preferred.is_empty() {
                candidates.iter()
                    .filter(|(namespace, _)| namespace.eq_ignore_ascii_case(&preferred))
                    .cloned()
                    .collect()
            } else if candidates.len() == 1 {
                candidates.clone()
            } else {
                Vec::new()
            };
            if selected.is_empty() && !candidates.is_empty() {
                warnings.push(format!(
                    "Found {} non-vanilla blockstate namespace(s) under {} but none matched source mod ID '{}'; left those resources unregistered rather than importing dependency blocks.",
                    candidates.len(), assets_root.display(), preferred
                ));
                continue;
            }

            for (namespace, states_root) in selected {
                let Ok(files) = fs::read_dir(&states_root) else { continue };
                let mut state_files: Vec<PathBuf> = files.flatten().map(|entry| entry.path())
                    .filter(|path| path.is_file()
                        && path.extension().and_then(|value| value.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("json")))
                    .collect();
                state_files.sort();
                for path in state_files {
                    let Ok(bytes) = fs::read(&path) else { continue };
                    if !serde_json::from_slice::<Value>(&bytes).is_ok_and(|value| value.is_object()) {
                        continue;
                    }
                    let Some(id) = path.file_stem().and_then(|value| value.to_str()).map(str::to_owned) else { continue };
                    let key = format!("{}:{}", namespace.to_ascii_lowercase(), id.to_ascii_lowercase());
                    if !seen.insert(key) { continue; }
                    let recovered_text = instance_fragments.get(&id.to_ascii_lowercase()).cloned().unwrap_or_default();
                    output.push(BlockSource {
                        class_name: "ResourceBlockstateFallback".to_owned(),
                        superclass: "Block".to_owned(),
                        registry_name: id,
                        source_path: path.to_string_lossy().replace('\\', "/"),
                        source_text: recovered_text,
                    });
                }
            }
        }
    }

    if !output.is_empty() {
        warnings.push(format!(
            "{} block(s) were inferred from the mod's blockstate JSON because their Java/bytecode registration could not be recovered. They receive basic Block + BlockItem registrations; source-specific properties and behavior remain unknown.",
            output.len()
        ));
    }
    output
}

fn creative_mode_tab_key(legacy_tab: &str) -> &'static str {
    match legacy_tab {
        "BUILDING_BLOCKS" => "BUILDING_BLOCKS",
        "DECORATIONS" => "NATURAL_BLOCKS",
        "REDSTONE" => "REDSTONE_BLOCKS",
        "TRANSPORTATION" => "FUNCTIONAL_BLOCKS",
        "TOOLS" => "TOOLS_AND_UTILITIES",
        "COMBAT" => "COMBAT",
        "FOOD" => "FOOD_AND_DRINKS",
        "SPAWN_EGGS" => "SPAWN_EGGS",
        "OP_BLOCKS" => "OP_BLOCKS",
        // Modern Minecraft no longer has the old Misc / Materials / Brewing
        // tabs. Ingredients is the closest built-in home for those entries.
        "MISC" | "MATERIALS" | "BREWING" => "INGREDIENTS",
        _ => "INGREDIENTS",
    }
}

fn add_creative_tab_assignment(
    assignments: &mut BTreeMap<String, BTreeSet<String>>,
    catalog: &CreativeTabCatalog,
    class_name: &str,
    source_text: &str,
    fallback_tab: &str,
    item_field: String,
) {
    if let Some(custom_tab) = catalog.resolve_custom(class_name, source_text) {
        assignments.entry(format!("CUSTOM::{custom_tab}"))
            .or_default()
            .insert(item_field);
        return;
    }
    let legacy_tab = catalog.resolve(class_name, source_text)
        .unwrap_or_else(|| fallback_tab.to_owned());
    assignments.entry(creative_mode_tab_key(&legacy_tab).to_owned())
        .or_default()
        .insert(item_field);
}

fn native_creative_tab_assignments(
    catalog: &CreativeTabCatalog,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    equipment: &[EquipmentSource],
    block_sources: &[BlockSource],
    source_registry_fields: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut assignments = BTreeMap::<String, BTreeSet<String>>::new();

    for item in items {
        let fallback = if item.food.is_some() { "FOOD" } else { "MISC" };
        add_creative_tab_assignment(
            &mut assignments, catalog, &item.class_name, &item.source_text, fallback,
            java_field_name(&item.id, "ITEM"),
        );
    }
    for tool in tools {
        let source_text = equipment.iter()
            .find(|source| source.class_name == tool.class_name)
            .map(|source| source.source_text.as_str())
            .unwrap_or("");
        let fallback = if matches!(tool.kind.as_str(), "Sword" | "Axe" | "Bow") {
            "COMBAT"
        } else {
            "TOOLS"
        };
        add_creative_tab_assignment(
            &mut assignments, catalog, &tool.class_name, source_text, fallback,
            java_field_name(&tool.id, "ITEM"),
        );
    }
    for block in blocks {
        let source_text = block_sources.iter()
            .find(|source| source.class_name == block.class_name)
            .map(|source| source.source_text.as_str())
            .unwrap_or("");
        add_creative_tab_assignment(
            &mut assignments, catalog, &block.class_name, source_text, "BUILDING_BLOCKS",
            java_field_name(&block.id, "BLOCK_ITEM"),
        );
    }
    for armor in armors {
        for piece in &armor.pieces {
            let source_text = equipment.iter()
                .find(|source| source.class_name == piece.class_name)
                .map(|source| source.source_text.as_str())
                .unwrap_or("");
            add_creative_tab_assignment(
                &mut assignments, catalog, &piece.class_name, source_text, "COMBAT",
                java_field_name(&piece.id, "ARMOR"),
            );
        }
    }

    // Modern NeoForge tabs own their item lists inside displayItems(). Convert
    // those source holder fields back into the generated ModItems fields.
    let mut generated_fields_by_registry = BTreeMap::<String, BTreeSet<String>>::new();
    for item in items {
        generated_fields_by_registry.entry(item.id.clone()).or_default()
            .insert(java_field_name(&item.id, "ITEM"));
    }
    for tool in tools {
        generated_fields_by_registry.entry(tool.id.clone()).or_default()
            .insert(java_field_name(&tool.id, "ITEM"));
    }
    for block in blocks {
        generated_fields_by_registry.entry(block.id.clone()).or_default()
            .insert(java_field_name(&block.id, "BLOCK_ITEM"));
    }
    for armor in armors {
        for piece in &armor.pieces {
            generated_fields_by_registry.entry(piece.id.clone()).or_default()
                .insert(java_field_name(&piece.id, "ARMOR"));
        }
    }

    let mut explicitly_custom_items = BTreeSet::<String>::new();
    for (tab, source_fields) in &catalog.custom_item_fields {
        let target = assignments.entry(format!("CUSTOM::{tab}")).or_default();
        for source_field in source_fields {
            let Some(registries) = source_registry_fields.get(source_field) else { continue };
            for registry in registries {
                if let Some(generated_fields) = generated_fields_by_registry.get(registry) {
                    for field in generated_fields {
                        target.insert(field.clone());
                        explicitly_custom_items.insert(field.clone());
                    }
                }
            }
        }
    }
    // An explicit displayItems list is authoritative for that content. Do not
    // duplicate the same generated item into a guessed vanilla fallback tab.
    for (tab, fields) in &mut assignments {
        if !tab.starts_with("CUSTOM::") {
            fields.retain(|field| !explicitly_custom_items.contains(field));
        }
    }
    assignments.retain(|_, fields| !fields.is_empty());
    assignments
}

fn generate_creative_tabs_java(
    package: &str,
    mod_id: &str,
    assignments: &BTreeMap<String, BTreeSet<String>>,
    fluids: &[NativeFluidSource],
    custom_tabs: &BTreeMap<String, CustomCreativeTab>,
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.CreativeModeTabs;
import net.minecraft.world.item.ItemStack;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.event.BuildCreativeModeTabContentsEvent;
import net.neoforged.neoforge.registries.DeferredRegister;
import java.util.function.Supplier;

public final class ModCreativeTabs {{
    private static final DeferredRegister<CreativeModeTab> CREATIVE_TABS =
        DeferredRegister.create(Registries.CREATIVE_MODE_TAB, NeoForgeMod.MOD_ID);

    private ModCreativeTabs() {{}}

    public static void register(IEventBus modEventBus) {{
        CREATIVE_TABS.register(modEventBus);
        modEventBus.addListener(ModCreativeTabs::addConvertedItems);
    }}

"#);
    for (id, _tab) in custom_tabs {
        let assignment_key = format!("CUSTOM::{id}");
        let fields = assignments.get(&assignment_key);
        let Some(icon_field) = fields.and_then(|fields| fields.iter().next())
            .or_else(|| assignments.values().flat_map(|fields| fields.iter()).next())
        else { continue };
        let registry_id = serde_json::to_string(id).unwrap_or_else(|_| "\"custom_tab\"".to_owned());
                let field_name = java_field_name(id, "TAB");
        body.push_str(&format!(
            "    public static final Supplier<CreativeModeTab> {field_name} = CREATIVE_TABS.register({registry_id}, () -> CreativeModeTab.builder()\n    .title(Component.translatable(\"itemGroup.{mod_id}.{id}\"))\n    .icon(() -> new ItemStack(ModItems.{icon_field}.get()))\n    .displayItems((parameters, output) -> {{\n"
        ));
        if let Some(fields) = fields {
            for field in fields {
                body.push_str(&format!("        output.accept(ModItems.{field}.get());\n"));
            }
        }
        body.push_str("    }).build());\n\n");
    }

    body.push_str(r#"    public static void addConvertedItems(BuildCreativeModeTabContentsEvent event) {
"#);
    for (tab, fields) in assignments {
        if tab.starts_with("CUSTOM::") { continue; }
        body.push_str(&format!(
            "        if (event.getTabKey().equals(CreativeModeTabs.{tab})) {{\n"
        ));
        for field in fields {
            body.push_str(&format!("            event.accept(ModItems.{field}.get());\n"));
        }
        body.push_str("        }\n");
    }
    if !fluids.is_empty() {
        body.push_str("        if (event.getTabKey().equals(CreativeModeTabs.INGREDIENTS)) {\n");
        for fluid in fluids {
            let bucket_field = java_field_name(&fluid.registry_name, "FLUID_BUCKET");
            body.push_str(&format!("            event.accept(ModFluids.{bucket_field}.get());\n"));
        }
        body.push_str("        }\n");
    }
    body.push_str("    }\n}\n");
    body
}

fn deduplicate_items(items: &mut Vec<ItemRecord>, warnings: &mut Vec<String>) {
    items.sort_by(|a, b| a.id.cmp(&b.id).then(a.class_name.cmp(&b.class_name)));
    let mut seen = BTreeSet::new();
    items.retain(|item| {
        if seen.insert(item.id.clone()) { true }
        else {
            warnings.push(format!("Duplicate item registry ID '{}' was found; retained the first sorted source class.", item.id));
            false
        }
    });
}

fn deduplicate_blocks(blocks: &mut Vec<BlockRecord>, warnings: &mut Vec<String>) {
    blocks.sort_by(|a, b| a.id.cmp(&b.id).then(a.class_name.cmp(&b.class_name)));
    let mut seen = BTreeSet::new();
    blocks.retain(|block| {
        if seen.insert(block.id.clone()) { true }
        else {
            warnings.push(format!("Duplicate block registry ID '{}' was found; retained the first sorted source class.", block.id));
            false
        }
    });
}

fn armor_model_fallback_piece(slots: &BTreeSet<String>) -> Option<&str> {
    if slots.len() == 1 {
        slots.iter().next().map(String::as_str)
    } else {
        None
    }
}

fn shared_armor_class_model_fallback(
    fields: &BTreeMap<String, String>,
    piece_class: &str,
    models: &[String],
) -> Option<String> {
    let all_pieces_share_this_class = !fields.is_empty()
        && fields.values().all(|class| class == piece_class);
    (all_pieces_share_this_class && models.len() == 1).then(|| models[0].clone())
}

fn collect_native_armor_models(
    armors: &[ArmorSetRecord],
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeArmorModelSource> {
    let mut model_slots = BTreeMap::<String, BTreeSet<String>>::new();
    for armor in armors {
        for piece in &armor.pieces {
            if let Some(source_path) = piece.model_source_path.as_ref() {
                model_slots.entry(source_path.clone()).or_default().insert(piece.part.clone());
            }
        }
    }

    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    for armor in armors {
        for piece in &armor.pieces {
            let (Some(source_path), Some(generated_class)) = (
                piece.model_source_path.as_ref(),
                piece.generated_model_class.as_ref(),
            ) else { continue; };
            if !seen.insert(source_path.clone()) { continue; }
            let model_path = Path::new(source_path);
            let parsed = match crate::mcreator_model::parse_model_source_with_args(model_path, &[]) {
                Ok(parsed) => parsed,
                Err(error) => {
                    warnings.push(format!(
                        "Custom armor model '{}' was discovered but could not be reconstructed: {error:#}",
                        model_path.display()
                    ));
                    continue;
                }
            };
            let fallback_piece = model_slots.get(source_path)
                .and_then(armor_model_fallback_piece);
            let generated = match crate::mcreator_model::generate_neoforge_armor_model_sources_for_slot(
                &parsed, generated_class, mod_id, package, fallback_piece
            ) {
                Ok(generated) => generated,
                Err(error) => {
                    warnings.push(format!(
                        "Custom armor model '{}' could not be emitted as a NeoForge model: {error:#}",
                        model_path.display()
                    ));
                    continue;
                }
            };
            output.push(NativeArmorModelSource {
                source_path: source_path.clone(),
                generated_class: generated.class_name,
                model_java: generated.source,
                animation_java: generated.animation_source,
            });
        }
    }
    output.sort_by(|a, b| a.generated_class.cmp(&b.generated_class));
    output
}

fn generate_armor_models_event_java(package: &str, models: &[NativeArmorModelSource]) -> String {
    // Armor model classes live in the sibling client.model package. Import each
    // generated class explicitly so the registration method can resolve its
    // layer location and method reference from the client package.
    let model_imports = models.iter()
        .map(|model| format!("import {package}.client.model.{};", model.generated_class))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
    let mut body = format!(r#"package {package}.client;

{model_imports}
import {package}.NeoForgeMod;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModArmorModels {{
    private ModArmorModels() {{}}

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {{
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({}.LAYER_LOCATION, {}::createBodyLayer);\n",
            model.generated_class, model.generated_class
        ));
    }
    body.push_str("    }\n}\n");
    body
}

fn write_native_registries(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    fluids: &[NativeFluidSource],
    armors: &[ArmorSetRecord],
    entities: &[EntityMetadata],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    block_entities: &[NativeBlockEntityPlan],
    machine_recipes: &[NativeMachineRecipePlan],
    brewing_recipes: &[NativeBrewingRecipe],
    projectiles: &[ProjectileRecord],
    creative_tabs: &BTreeMap<String, BTreeSet<String>>,
    custom_creative_tabs: &BTreeMap<String, CustomCreativeTab>,
    guis: &[NativeGuiPlan],
    health_overlay: Option<&NativeHealthOverlayPlan>,
    multi_life: Option<&NativeMultiLifePlan>,
    native_combat: Option<&NativeCombatPlan>,
    tool_charge_systems: &[crate::native_tool_charges::NativeToolChargePlan],
    entity_models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    armor_models: &[NativeArmorModelSource],
    item_actions: &[LegacyItemActionPlan],
    block_actions: &[LegacyBlockActionPlan],
    mob_interactions: &LegacyMobInteractionReport,
    class_files: &BTreeMap<String, PathBuf>,
    renderer_registrations: &[crate::mod_graph::RendererRegistration],
    held_items: &[LegacyHeldItemPlan],
    effect_ticks: &[LegacyEffectTickPlan],
) -> Result<Vec<String>> {
    let java_base = output_root.join("src/main/java").join(package.replace('.', "/"));
    let registry_root = java_base.join("registry");
    fs::create_dir_all(&registry_root)?;

    fs::write(
        registry_root.join("ModBlocks.java"),
        generate_blocks_java(package, mod_id, blocks, block_entities, tool_charge_systems)
    )?;
    let mut mod_items_java = generate_items_java(
        package, mod_id, items, tools, blocks, armors, projectiles, item_actions, raw_cube_pickups,
        native_combat.map(|combat| combat.max_health_attack_items.as_slice()).unwrap_or(&[])
    );
    for plan in held_items {
        let Some(item) = items.iter().find(|item| item.id == plan.registry_name) else { continue };
        let field = java_field_name(&item.id, "ITEM");
        let Some(previous) = mod_items_java.lines()
            .find(|line| line.contains(&format!(" {field} = ")))
            .map(str::to_owned) else { continue };
        let class_name = crate::legacy_held_items::held_item_class_name(&item.id);
        let replacement = format!(
            "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));",
            id = item.id,
            properties = item_properties_java(item)
        );
        mod_items_java = mod_items_java.replacen(&previous, &replacement, 1);
    }
    fs::write(registry_root.join("ModItems.java"), mod_items_java)?;

    let mut generated = vec![
        format!("src/main/java/{}/registry/ModBlocks.java", package.replace('.', "/")),
        format!("src/main/java/{}/registry/ModItems.java", package.replace('.', "/")),
    ];
    if !fluids.is_empty() {
        fs::write(registry_root.join("ModFluids.java"), generate_mod_fluids_java(package, mod_id, fluids))?;
        generated.push(format!("src/main/java/{}/registry/ModFluids.java", package.replace('.', "/")));
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(client_root.join("ModFluidClient.java"), generate_mod_fluid_client_java(package, fluids))?;
        generated.push(format!("src/main/java/{}/client/ModFluidClient.java", package.replace('.', "/")));
    }

    if !creative_tabs.is_empty() || !custom_creative_tabs.is_empty() || !fluids.is_empty() {
        fs::write(
            registry_root.join("ModCreativeTabs.java"),
            generate_creative_tabs_java(package, mod_id, creative_tabs, fluids, custom_creative_tabs),
        )?;
        generated.push(format!(
            "src/main/java/{}/registry/ModCreativeTabs.java",
            package.replace('.', "/")
        ));
    }

    if !brewing_recipes.is_empty() {
        fs::write(
            registry_root.join("ModBrewingRecipes.java"),
            generate_native_brewing_recipes_java(package, mod_id, brewing_recipes),
        )?;
        generated.push(format!("src/main/java/{}/registry/ModBrewingRecipes.java", package.replace('.', "/")));
    }

    if !guis.is_empty() {
        {
            let sequence_root = java_base.join("blockentity");
            fs::create_dir_all(&sequence_root)?;
            fs::write(sequence_root.join("ModSequenceMenuTarget.java"), generate_sequence_menu_target_java(package))?;
            generated.push(format!("src/main/java/{}/blockentity/ModSequenceMenuTarget.java", package.replace('.', "/")));
        }
        fs::write(
            registry_root.join("ModMachineRecipes.java"),
            crate::native_machine_recipes::generate_machine_recipe_runtime_java(package, machine_recipes),
        )?;
        generated.push(format!("src/main/java/{}/registry/ModMachineRecipes.java", package.replace('.', "/")));
        fs::write(registry_root.join("ModMenus.java"), generate_menu_registry_java(package, guis))?;
        generated.push(format!("src/main/java/{}/registry/ModMenus.java", package.replace('.', "/")));
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(client_root.join("ModScreens.java"), generate_screens_java(package, mod_id, guis))?;
        generated.push(format!("src/main/java/{}/client/ModScreens.java", package.replace('.', "/")));
        if guis.iter().any(|gui| gui.associated_blocks.is_empty()) {
            fs::write(registry_root.join("ModGuiCommands.java"), generate_gui_recovery_commands_java(package, mod_id, guis))?;
            generated.push(format!("src/main/java/{}/registry/ModGuiCommands.java", package.replace('.', "/")));
        }
    }

    if let Some(overlay) = health_overlay {
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(
            client_root.join("HealthValueOverlay.java"),
            crate::native_health::generate_health_overlay_java(package, mod_id, overlay),
        )?;
        generated.push(format!("src/main/java/{}/client/HealthValueOverlay.java", package.replace('.', "/")));
    }

    if tools.iter().any(|tool| matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe")) {
        fs::write(registry_root.join("ModToolTiers.java"), generate_tool_tiers_java(package, tools))?;
        generated.push(format!("src/main/java/{}/registry/ModToolTiers.java", package.replace('.', "/")));
    }

    let active_block_entities: Vec<&NativeBlockEntityPlan> = block_entities.iter()
        .filter(|record| !record.associated_blocks.is_empty())
        .collect();
    if !active_block_entities.is_empty() {
        fs::write(registry_root.join("ModBlockEntities.java"), generate_block_entities_java(package, &active_block_entities))?;
        generated.push(format!("src/main/java/{}/registry/ModBlockEntities.java", package.replace('.', "/")));
        let block_entity_root = java_base.join("blockentity");
        fs::create_dir_all(&block_entity_root)?;
        for record in &active_block_entities {
            fs::write(
                block_entity_root.join(format!("{}.java", record.generated_class)),
                generate_block_entity_java(package, mod_id, record)
            )?;
            generated.push(format!("src/main/java/{}/blockentity/{}.java", package.replace('.', "/"), record.generated_class));
        }
    }

    if !armors.is_empty() {
        fs::write(registry_root.join("ModArmorMaterials.java"), generate_armor_materials_java(package, armors))?;
        generated.push(format!("src/main/java/{}/registry/ModArmorMaterials.java", package.replace('.', "/")));
    }

    if armors.iter().any(|armor| armor.pieces.iter().any(|piece| piece.generated_model_class.is_some())) {
        let item_root = java_base.join("item");
        fs::create_dir_all(&item_root)?;
        for armor in armors {
            for piece in &armor.pieces {
                let Some(model_class) = piece.generated_model_class.as_deref() else { continue; };
                let class_name = custom_armor_item_class_name(&piece.id);
                let path = item_root.join(format!("{class_name}.java"));
                fs::write(&path, generate_custom_armor_item_java(
                    package, &class_name, model_class, &armor.material_id,
                    &piece.part, piece.durability, mod_id,
                    armor.armor_texture_path.as_deref(), &piece.lore
                ))?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }
    }

    if !armor_models.is_empty() {
        let client_root = java_base.join("client");
        let model_root = client_root.join("model");
        fs::create_dir_all(&model_root)?;
        let animation_root = model_root.join("animation");
        for model in armor_models {
            fs::write(model_root.join(format!("{}.java", model.generated_class)), &model.model_java)?;
            generated.push(format!(
                "src/main/java/{}/client/model/{}.java",
                package.replace('.', "/"), model.generated_class
            ));
            if let Some(animation) = model.animation_java.as_ref() {
                fs::create_dir_all(&animation_root)?;
                let animation_class = format!("{}Animation", model.generated_class);
                fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                generated.push(format!(
                    "src/main/java/{}/client/model/animation/{animation_class}.java",
                    package.replace('.', "/")
                ));
            }
        }
        fs::write(client_root.join("ModArmorModels.java"), generate_armor_models_event_java(package, armor_models))?;
        generated.push(format!("src/main/java/{}/client/ModArmorModels.java", package.replace('.', "/")));
    }

    if !projectile_models.is_empty() {
        let model_root = java_base.join("client/model");
        fs::create_dir_all(&model_root)?;
        let animation_root = model_root.join("animation");
        for model in projectile_models {
            fs::write(model_root.join(format!("{}.java", model.generated_class)), &model.model_java)?;
            generated.push(format!(
                "src/main/java/{}/client/model/{}.java",
                package.replace('.', "/"), model.generated_class
            ));
            if let Some(animation) = model.animation_java.as_ref() {
                fs::create_dir_all(&animation_root)?;
                let animation_class = format!("{}Animation", model.generated_class);
                fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                generated.push(format!(
                    "src/main/java/{}/client/model/animation/{animation_class}.java",
                    package.replace('.', "/")
                ));
            }
        }
    }

    let mut additional_sound_ids = BTreeSet::<String>::new();
    for plan in held_items {
        additional_sound_ids.extend(plan.held_sound_id.iter().cloned());
        additional_sound_ids.extend(plan.use_sound_id.iter().cloned());
    }
    additional_sound_ids.extend(effect_ticks.iter().map(|plan| plan.burst_sound_id.clone()));
    additional_sound_ids.extend(projectiles.iter().filter_map(|projectile| {
        projectile.impact.as_ref()
            .and_then(|impact| impact.split_behavior.as_ref())
            .and_then(|split| split.sound_id.clone())
    }));

    for behavior in &mob_interactions.supermutation_ai {
        for sound in [
            behavior.ranged_before_shoot_sound.as_deref(),
            behavior.ranged_attack_sound.as_deref(),
        ].into_iter().flatten() {
            if let Some(sound_id) = entity_sound_id(sound) {
                additional_sound_ids.insert(sound_id);
            }
        }
    }

    if !entities.is_empty() || !projectiles.is_empty() || !held_items.is_empty() || !effect_ticks.is_empty() {
        let entity_root = java_base.join("entity");
        let client_root = java_base.join("client");
        fs::create_dir_all(&entity_root)?;
        fs::create_dir_all(&client_root)?;

        fs::write(
            registry_root.join("ModEntities.java"),
            generate_entities_java(package, mod_id, entities, projectiles, raw_cube_pickups, &additional_sound_ids)
        )?;
        fs::write(registry_root.join("LegacySounds.java"), crate::legacy_sounds::legacy_sounds_java(package))?;
        generated.push(format!("src/main/java/{}/registry/LegacySounds.java", package.replace('.', "/")));
        fs::write(
            client_root.join("ModEntityRenderers.java"),
            generate_entity_renderers_java(
                package, mod_id, resources_root, entities, projectiles, entity_models,
                projectile_models, raw_cube_pickups, renderer_registrations
            )
        )?;

        generated.push(format!("src/main/java/{}/registry/ModEntities.java", package.replace('.', "/")));
        generated.push(format!("src/main/java/{}/client/ModEntityRenderers.java", package.replace('.', "/")));

        if !entity_models.is_empty() {
            let model_root = java_base.join("client/model");
            fs::create_dir_all(&model_root)?;
            let animation_root = model_root.join("animation");
            for model in entity_models {
                fs::write(model_root.join(format!("{}.java", model.plan.generated_class)), &model.model_java)?;
                generated.push(format!("src/main/java/{}/client/model/{}.java", package.replace('.', "/"), model.plan.generated_class));
                if let Some(animation) = model.animation_java.as_ref() {
                    fs::create_dir_all(&animation_root)?;
                    let animation_class = format!("{}Animation", model.plan.generated_class);
                    fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                    generated.push(format!("src/main/java/{}/client/model/animation/{animation_class}.java", package.replace('.', "/")));
                }
            }
        }

        if !entities.is_empty() {
            fs::write(entity_root.join("ModEntityAttributes.java"), generate_entity_attributes_java(package, entities))?;
            generated.push(format!("src/main/java/{}/entity/ModEntityAttributes.java", package.replace('.', "/")));
            fs::write(
                entity_root.join("ModEntitySpawnPlacements.java"),
                generate_entity_spawn_placements_java(package, entities)
            )?;
            generated.push(format!("src/main/java/{}/entity/ModEntitySpawnPlacements.java", package.replace('.', "/")));

            for entity in entities {
                let class_name = generated_entity_class(entity);
                let raw_pickup = raw_cube_pickups.iter().find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
                let has_mutation_state = mob_interactions.deviant_entity_classes
                    .iter().any(|class| class == &entity.class_name);
                let mutation_attack = mob_interactions.mutation_attacks.iter()
                    .find(|attack| attack.entity_class == entity.class_name);
                fs::write(
                    entity_root.join(format!("{class_name}.java")),
                    generate_entity_java_with_mutation(
                        package, entity, raw_pickup,
                        mob_interactions.deviant_entity_inputs.iter()
                            .find(|interaction| interaction.entity_class == entity.class_name),
                        has_mutation_state,
                        mob_interactions.imax_attack_immune_entity_classes.iter()
                            .any(|class| class == &entity.class_name),
                        mob_interactions.conditional_damage_immune_entity_classes.iter()
                            .any(|class| class == &entity.class_name),
                        mob_interactions.max_attack_entity_hooks.iter()
                            .find(|hooks| hooks.entity_class == entity.class_name),
                        mutation_attack,
                        mob_interactions.supermutation_ai.iter()
                            .find(|behavior| behavior.entity_class == entity.class_name),
                        mob_interactions.supermutation_ai.iter()
                            .find(|behavior| behavior.entity_class == entity.class_name)
                            .and_then(|behavior| behavior.ranged_projectile_class.as_deref())
                            .and_then(|class_name| projectiles.iter().find(|projectile| {
                                compact(&projectile.class_name) == compact(class_name)
                            })),
                    )
                )?;
                generated.push(format!("src/main/java/{}/entity/{class_name}.java", package.replace('.', "/")));
            }
        }

        for projectile in projectiles {
            let class_name = generated_projectile_class(projectile);
            fs::write(
                entity_root.join(format!("{class_name}.java")),
                generate_projectile_java(package, projectile)
            )?;
            generated.push(format!("src/main/java/{}/entity/{class_name}.java", package.replace('.', "/")));
        }
    }

    if !armors.is_empty()
        || !entities.is_empty()
        || !projectiles.is_empty()
        || !held_items.is_empty()
        || !effect_ticks.is_empty()
        || !active_block_entities.is_empty()
        || !fluids.is_empty()
        || !creative_tabs.is_empty()
        || !custom_creative_tabs.is_empty()
        || health_overlay.is_some()
        || multi_life.is_some()
        || native_combat.is_some()
        || !tool_charge_systems.is_empty()
        || item_actions.iter().any(|action| {
            action.block_break.is_some() || !action.fluid_contact_routes.is_empty()
        })
        || mob_interactions.needs_event_handlers()
        || block_actions.iter().any(|action| {
            !action.use_routes.is_empty()
                || !action.jump_routes.is_empty()
                || action.same_dimension_teleport.is_some()
                || action.random_dimension_grid.is_some()
                || action.random_same_dimension_grid.is_some()
                || action.dimensionalizer_puzzle.is_some()
        })
    {
        fs::write(java_base.join("NeoForgeMod.java"), generate_mod_entrypoint(
            package,
            mod_id,
            !armors.is_empty(),
            !entities.is_empty(),
            !entities.is_empty() || !projectiles.is_empty() || !held_items.is_empty() || !effect_ticks.is_empty(),
            !active_block_entities.is_empty(),
            !guis.is_empty(),
            !fluids.is_empty(),
            multi_life.is_some(),
            native_combat.as_ref().is_some_and(|combat| !combat.biome_damage_classes.is_empty()),
            !held_items.is_empty() || !effect_ticks.is_empty(),
            native_combat.is_some(),
            !creative_tabs.is_empty() || !custom_creative_tabs.is_empty() || !fluids.is_empty(),
        ))?;
        generated.push(format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")));
    }

    let has_generated_item_classes = !raw_cube_pickups.is_empty()
        || !held_items.is_empty()
        || !effect_ticks.is_empty()
        || items.iter().any(|item| !item.lore.is_empty() || item.projectile_entity.is_some())
        || tools.iter().any(|tool| !tool.lore.is_empty())
        || item_actions.iter().any(|action| !action.use_routes.is_empty())
        || native_combat.is_some_and(|combat| !combat.max_health_attack_items.is_empty())
        || armors.iter().flat_map(|armor| &armor.pieces).any(|piece| !piece.lore.is_empty());
    if has_generated_item_classes {
        let item_root = java_base.join("item");
        fs::create_dir_all(&item_root)?;

        if !held_items.is_empty() || !effect_ticks.is_empty() {
            if !held_items.is_empty() {
                fs::write(item_root.join("LegacyHeldItem.java"), crate::legacy_held_items::generate_held_item_interface_java(package))?;
                generated.push(format!("src/main/java/{}/item/LegacyHeldItem.java", package.replace('.', "/")));
            }
            fs::write(
                item_root.join("LegacyHeldItemEvents.java"),
                crate::legacy_held_items::generate_held_item_events_java(package, held_items, effect_ticks)
            )?;
            generated.push(format!("src/main/java/{}/item/LegacyHeldItemEvents.java", package.replace('.', "/")));
            for plan in held_items {
                let Some(item) = items.iter().find(|item| item.id == plan.registry_name) else { continue };
                let class_name = crate::legacy_held_items::held_item_class_name(&item.id);
                fs::write(
                    item_root.join(format!("{class_name}.java")),
                    crate::legacy_held_items::generate_held_item_java(package, &class_name, plan, &item.lore)
                )?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }

        if let Some(pickup) = raw_cube_pickups.first() {
            let entity = entities.iter().find(|entity| normalized_id(&entity.registry_name) == pickup.entity_registry_name)
                .ok_or_else(|| anyhow::anyhow!("raw cube pickup references missing entity '{}'", pickup.entity_registry_name))?;
            let raw_item_class = "RawCubeItem";
            fs::write(
                item_root.join(format!("{raw_item_class}.java")),
                generate_raw_cube_item_java(package, entity, pickup)
            )?;
            generated.push(format!("src/main/java/{}/item/{raw_item_class}.java", package.replace('.', "/")));
        }

        for item in items.iter().filter(|item| {
            !raw_cube_pickups.iter().any(|pickup| pickup.item_ids.contains(&item.id))
                && !held_items.iter().any(|plan| plan.registry_name == item.id)
                && (!item.lore.is_empty() || item.projectile_entity.is_some()
                || item_actions.iter().any(|action| action.registry_name == item.id && !action.use_routes.is_empty())
                || native_combat.is_some_and(|combat| combat.max_health_attack_items.iter()
                    .any(|rule| rule.registry_name == item.id)))
        }) {
            let action = item_actions.iter().find(|action| {
                action.registry_name == item.id && !action.use_routes.is_empty()
            }).filter(|_| item.projectile_entity.is_none());
            let parent_class = if let Some(action) = action {
                let base_class = legacy_action_item_class_name(&item.id);
                let source = generate_legacy_action_item_java(
                    package, &base_class, "Item", "Item.Properties properties", "super(properties);",
                    &item.lore, &action.use_routes
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if let Some(projectile_id) = item.projectile_entity.as_deref()
                .filter(|_| !(item.class_name == "CritterCage" && !item.id.ends_with("cageempty")))
                .filter(|projectile_id| projectiles.iter().any(|projectile| projectile.id == *projectile_id))
            {
                let projectile = projectiles.iter().find(|projectile| projectile.id == projectile_id).unwrap();
                let base_class = projectile_launcher_class(&item.id);
                let source = generate_projectile_launcher_java_with_classes(
                    package, &base_class, item, projectile, class_files
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if !item.lore.is_empty() {
                let base_class = lore_class_name(&item.id);
                let source = generate_lore_item_java(
                    package, &base_class, "Item", &["net.minecraft.world.item.Item"],
                    "Item.Properties properties", "super(properties);", &item.lore
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else {
                "net.minecraft.world.item.Item".to_owned()
            };

            if let Some(rule) = native_combat.and_then(|combat| combat.max_health_attack_items.iter()
                .find(|rule| rule.registry_name == item.id))
            {
                let class_name = max_health_attack_item_class_name(&item.id);
                let source = generate_max_health_attack_item_java(
                    package, mod_id, &class_name, &parent_class, rule.divisor, rule.multiplier,
                    rule.hit_return_value, &rule.post_hit_effects, &rule.health_conditions,
                    rule.health_exchange, rule.health_exchange_target_players_only,
                    rule.target_effect_count_multiplier, rule.required_stack_boolean_tag.as_deref()
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }

        for tool in tools.iter().filter(|tool| {
            !tool.lore.is_empty()
                || item_actions.iter().any(|action| action.registry_name == tool.id && !action.use_routes.is_empty())
                || native_combat.is_some_and(|combat| combat.max_health_attack_items.iter()
                    .any(|rule| rule.registry_name == tool.id))
        }) {
            let builtin_parent = generated_tool_item_type(tool);
            let (parameters, super_call) = if matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe") {
                ("Tier tier, Item.Properties properties", "super(tier, properties);")
            } else {
                ("Item.Properties properties", "super(properties);")
            };
            let action = item_actions.iter().find(|action| {
                action.registry_name == tool.id && !action.use_routes.is_empty()
            });
            let parent_class = if let Some(action) = action {
                let base_class = legacy_action_item_class_name(&tool.id);
                let source = generate_legacy_action_item_java(
                    package, &base_class, builtin_parent, parameters, super_call, &tool.lore, &action.use_routes
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if !tool.lore.is_empty() {
                let base_class = lore_class_name(&tool.id);
                let mut imports = vec![format!("net.minecraft.world.item.{builtin_parent}")];
                if parameters.contains("Tier") {
                    imports.push("net.minecraft.world.item.Tier".to_owned());
                }
                imports.push("net.minecraft.world.item.Item".to_owned());
                let import_refs: Vec<&str> = imports.iter().map(String::as_str).collect();
                let source = generate_lore_item_java(
                    package, &base_class, builtin_parent, &import_refs, parameters, super_call, &tool.lore
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else {
                format!("net.minecraft.world.item.{builtin_parent}")
            };

            if let Some(rule) = native_combat.and_then(|combat| combat.max_health_attack_items.iter()
                .find(|rule| rule.registry_name == tool.id))
            {
                let class_name = max_health_attack_item_class_name(&tool.id);
                let source = generate_max_health_attack_tool_java(
                    package, mod_id, &class_name, &parent_class, parameters, super_call,
                    rule.divisor, rule.multiplier, rule.hit_return_value, &rule.post_hit_effects,
                    &rule.health_conditions, rule.health_exchange,
                    rule.health_exchange_target_players_only, rule.target_effect_count_multiplier,
                    rule.required_stack_boolean_tag.as_deref()
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }

        for armor in armors {
            for piece in armor.pieces.iter().filter(|piece| !piece.lore.is_empty()) {
                let class_name = lore_class_name(&piece.id);
                let source = generate_lore_item_java(
                    package,
                    &class_name,
                    "ArmorItem",
                    &[
                        "net.minecraft.core.Holder",
                        "net.minecraft.world.item.ArmorItem",
                        "net.minecraft.world.item.ArmorMaterial",
                        "net.minecraft.world.item.Item",
                    ],
                    "Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties",
                    "super(material, type, properties);",
                    &piece.lore,
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }
    }

    let has_legacy_dimension_events =
        mob_interactions.needs_event_handlers()
            || item_actions.iter().any(|action| {
                action.block_break.is_some() || !action.fluid_contact_routes.is_empty()
            })
            || block_actions.iter().any(|action| {
                !action.use_routes.is_empty()
                    || !action.jump_routes.is_empty()
                    || action.same_dimension_teleport.is_some()
                    || action.random_dimension_grid.is_some()
                    || action.random_same_dimension_grid.is_some()
                    || action.dimensionalizer_puzzle.is_some()
                    || action.security_gate.is_some()
            });
    if has_legacy_dimension_events {
        let event_root = java_base.join("event");
        fs::create_dir_all(&event_root)?;
        fs::write(
            event_root.join("LegacyItemEvents.java"),
            generate_legacy_item_events_java(
                package, mod_id, item_actions, block_actions, mob_interactions, entities
            )
        )?;
        generated.push(format!("src/main/java/{}/event/LegacyItemEvents.java", package.replace('.', "/")));

        let entrypoint = java_base.join("NeoForgeMod.java");
        if entrypoint.is_file() {
            let mut entry_source = fs::read_to_string(&entrypoint)?;
            let import = format!("import {package}.event.LegacyItemEvents;\n");
            if !entry_source.contains(&import) {
                let marker = format!("package {package};\n");
                entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
            }
            if !entry_source.contains("LegacyItemEvents.register();") {
                let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
                if let Some(position) = entry_source.find(constructor) {
                    let insert_at = position + constructor.len();
                    entry_source.insert_str(insert_at, "\n        LegacyItemEvents.register();");
                } else {
                    anyhow::bail!("Could not locate NeoForgeMod constructor to register recovered legacy dimension events");
                }
            }
            fs::write(&entrypoint, entry_source)?;
            generated.push(format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")));
        } else {
            anyhow::bail!("NeoForgeMod.java is missing; cannot register recovered legacy dimension events");
        }
    }

    generated.sort();
    generated.dedup();
    Ok(generated)
}

fn legacy_action_item_class_name(registry_id: &str) -> String {
    format!("LegacyAction{}", java_type_identifier(registry_id))
}

fn java_string_literal(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn dimension_key_expression(dimension: &str) -> String {
    match dimension {
        "minecraft:overworld" => "Level.OVERWORLD".to_owned(),
        "minecraft:the_nether" => "Level.NETHER".to_owned(),
        "minecraft:the_end" => "Level.END".to_owned(),
        _ => {
            let (namespace, path) = dimension.split_once(':').unwrap_or(("minecraft", dimension));
            format!(
                "ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath({}, {}))",
                java_string_literal(namespace),
                java_string_literal(path)
            )
        }
    }
}

fn legacy_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(),
        route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "            if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension),
            matches
        ));
    } else {
        // Own scope so several unconditional routes can each declare `destination`.
        body.push_str("            {\n");
    }
    let indent = "                ";
    if route.requires_not_sneaking {
        body.push_str("            if (serverPlayer.isCrouching()) return InteractionResultHolder.pass(stack);\n");
    }
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "{indent}ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel({key});\n{indent}if (destination != null) {{\n"
    ));
    let inner = format!("{indent}    ");
    let (x, y, z) = if route.preserve_source_position {
        ("serverPlayer.getX()".to_owned(), "serverPlayer.getY()".to_owned(), "serverPlayer.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("serverPlayer.getX()".to_owned(), "serverPlayer.getY()".to_owned(), "serverPlayer.getZ()".to_owned())
    } else {
        body.push_str(&format!(
            "{inner}BlockPos spawn = destination.getSharedSpawnPos();\n"
        ));
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "{inner}serverPlayer.teleportTo(destination, {x}, {y}, {z}, Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());\n{inner}return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());\n"
    ));
    body.push_str(&format!("{indent}}}\n"));
    body.push_str("            }\n");
    body
}

fn generate_legacy_action_item_java(
    package: &str,
    class_name: &str,
    parent_class: &str,
    constructor_parameters: &str,
    super_call: &str,
    lore: &[String],
    routes: &[LegacyTeleportRoute],
) -> String {
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;
"#);
    if constructor_parameters.contains("Tier") {
        source.push_str("import net.minecraft.world.item.Tier;\n");
    }
    source.push_str(&format!(r#"
public class {class_name} extends {parent_class} {{
    private static final List<Component> LEGACY_LORE = List.of(
"#));
    for (index, component) in components.iter().enumerate() {
        source.push_str(&format!(
            "        {component}{}\n",
            if index + 1 == components.len() { "" } else { "," }
        ));
    }
    source.push_str(&format!(r#"    );

    public {class_name}({constructor_parameters}) {{
        {super_call}
    }}

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
        if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {{
            String sourceDimension = serverPlayer.level().dimension().location().toString();
"#));
    for route in routes {
        source.push_str(&legacy_route_body(route));
    }
    source.push_str(r#"        }
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }
}
"#);
    source
}


fn legacy_mob_entity_type_expression(
    class_name: &str,
    entities: &[EntityMetadata],
) -> Option<String> {
    if let Some(entity) = entities.iter().find(|entity| entity.class_name == class_name) {
        return Some(format!(
            "ModEntities.{}.get()",
            java_field_name(&entity.registry_name, "ENTITY")
        ));
    }
    crate::legacy_mob_interactions::vanilla_entity_type_field(class_name)
        .map(|field| format!("EntityType.{field}"))
}

fn legacy_mob_spawn_expression(
    class_name: &str,
    entities: &[EntityMetadata],
) -> Option<String> {
    legacy_mob_entity_type_expression(class_name, entities)
        .map(|entity_type| format!("{entity_type}.create(level)"))
}

fn generate_legacy_mob_interaction_methods_java(
    package: &str,
    interactions: &LegacyMobInteractionReport,
    entities: &[EntityMetadata],
) -> String {
    let mut body = String::new();
    if !interactions.deviant_entity_classes.is_empty() {
        body.push_str(r#"
    private static void setLegacyMutation(LivingEntity entity, int mutation) {
        int value = net.minecraft.util.Mth.clamp(mutation, 0, 3);
        entity.getPersistentData().putInt("modport_legacy_mutation", value);
"#);
        for source_class in &interactions.deviant_entity_classes {
            if let Some(metadata) = entities.iter().find(|candidate| candidate.class_name == *source_class) {
                let converted = generated_entity_class(metadata);
                body.push_str(&format!(
                    "        if (entity instanceof {converted} deviant) deviant.setLegacyMutation(value);\n"
                ));
            }
        }
        body.push_str("    }\n\n");
    }
    if !interactions.deviator_items.is_empty() {
        body.push_str(r#"
    private static void onDeviatorRodAttack(AttackEntityEvent event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        if (!(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack held = player.getMainHandItem();
        ServerLevel level = player.serverLevel();
"#);
        for action in &interactions.deviator_items {
            let item_field = java_field_name(&action.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{}.get())) {{\n            event.setCanceled(true);\n",
                item_field
            ));
            if action.deviates {
                for transform in &action.transforms {
                    let Some(source_type) = legacy_mob_entity_type_expression(&transform.source_entity_class, entities) else { continue };
                    let Some(replacement) = entities.iter().find(|entity| entity.class_name == transform.replacement_entity_class) else { continue };
                    let replacement_field = java_field_name(&replacement.registry_name, "ENTITY");
                    body.push_str(&format!(
                        "            if (target.getType() == {source_type}) {{\n                Entity replacement = ModEntities.{replacement_field}.get().create(level);\n                if (replacement != null) {{\n                    replacement.moveTo(target.getX(), target.getY(), target.getZ(), target.getYRot(), target.getXRot());\n                    target.discard();\n                    level.addFreshEntity(replacement);\n                }}\n                return;\n            }}\n"
                    ));
                }
            }
            if action.supermutates {
                for class_name in &action.supported_deviants {
                    let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
                    body.push_str(&format!(
                        "            if (target.getType() == {entity_type}) {{\n                if (target.getPersistentData().getInt(\"modport_legacy_mutation\") == 0) {{\n                    setLegacyMutation(target, 1);\n                    level.sendParticles(net.minecraft.core.particles.ParticleTypes.LAVA, target.getX(), target.getY() + target.getBbHeight() * 0.5D, target.getZ(), 12, target.getBbWidth() * 0.5D, target.getBbHeight() * 0.5D, target.getBbWidth() * 0.5D, 0.1D);\n                }}\n                return;\n            }}\n"
                    ));
                }
                for class_name in &action.prime_deviants {
                    let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
                    body.push_str(&format!(
                        "            if (target.getType() == {entity_type}) {{\n                player.sendSystemMessage(net.minecraft.network.chat.Component.literal(\"The deviant resists the power from the supermutation rod.\"));\n                return;\n            }}\n"
                    ));
                }
            }
            body.push_str("            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }

    if !interactions.deviant_relocator_items.is_empty() {
        // The original relocator captures EntityDeviantMob / EntityFloatingDeviant,
        // not EntityDeviantPrime. Floating deviants inherit the former base.
        let mut deviant_classes = interactions.deviant_entity_classes.clone();
        deviant_classes.sort();
        deviant_classes.dedup();
        body.push_str(r#"
    private static boolean isLegacyDeviantType(EntityType<?> type) {
"#);
        let checks = deviant_classes.iter()
            .filter_map(|class_name| legacy_mob_entity_type_expression(class_name, entities))
            .map(|entity_type| format!("type == {entity_type}"))
            .collect::<Vec<_>>();
        if checks.is_empty() {
            body.push_str("        return false;\n");
        } else {
            body.push_str(&format!("        return {};\n", checks.join(" || ")));
        }
        body.push_str(r#"    }

    private static void spawnStoredDeviants(ServerPlayer owner, Entity destination, ItemStack stack, boolean supermutate) {
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        net.minecraft.nbt.ListTag stored = data.getList("modport_relocator_deviants", Tag.TAG_STRING);
        if (stored.isEmpty()) {
            owner.sendSystemMessage(net.minecraft.network.chat.Component.literal("No deviants are stored in this relocator."));
            return;
        }
        ServerLevel level = owner.serverLevel();
        for (int i = 0; i < stored.size(); i++) {
            ResourceLocation id = ResourceLocation.tryParse(stored.getString(i));
            if (id == null) continue;
            EntityType<?> type = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null);
            if (type == null) continue;
            Entity spawned = type.create(level);
            if (!(spawned instanceof LivingEntity living)) continue;
            double x = destination.getX() + (level.getRandom().nextDouble() - 0.5D) * 4.0D;
            double z = destination.getZ() + (level.getRandom().nextDouble() - 0.5D) * 4.0D;
            living.moveTo(x, destination.getY(), z, destination.getYRot(), destination.getXRot());
            if (supermutate) setLegacyMutation(living, 3);
            level.addFreshEntity(living);
        }
        data.remove("modport_relocator_deviants");
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
    }

    private static void onDeviantRelocatorUse(PlayerInteractEvent.RightClickItem event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ItemStack held = player.getItemInHand(event.getHand());
        ServerLevel level = player.serverLevel();
"#);
        for item in &interactions.deviant_relocator_items {
            let item_field = java_field_name(&item.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{item_field}.get())) {{\n            if (player.isCrouching()) {{\n                spawnStoredDeviants(player, player, held, false);\n            }} else {{\n                CompoundTag data = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n                net.minecraft.nbt.ListTag stored = new net.minecraft.nbt.ListTag();\n                for (LivingEntity candidate : level.getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate(20.0D))) {{\n                    if (candidate != player && isLegacyDeviantType(candidate.getType())) {{\n                        ResourceLocation id = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(candidate.getType());\n                        stored.add(net.minecraft.nbt.StringTag.valueOf(id.toString()));\n                        candidate.discard();\n                    }}\n                }}\n                data.put(\"modport_relocator_deviants\", stored);\n                held.set(DataComponents.CUSTOM_DATA, CustomData.of(data));\n                player.sendSystemMessage(net.minecraft.network.chat.Component.literal(\"Stored \" + stored.size() + \" deviant(s).\"));\n            }}\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
        body.push_str(r#"
    private static void onDeviantRelocatorEntityUse(PlayerInteractEvent.EntityInteract event) {
        if (!(event.getEntity() instanceof ServerPlayer player) || !player.isCrouching()) return;
        Entity target = event.getTarget();
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for item in &interactions.deviant_relocator_items {
            let item_field = java_field_name(&item.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{item_field}.get())) {{\n            spawnStoredDeviants(player, target, held, target instanceof ServerPlayer);\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
    }

    if !interactions.analyzers.is_empty() {
        body.push_str(r#"
    private static void onMobAnalyzerUse(PlayerInteractEvent.RightClickItem event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ServerLevel level = player.serverLevel();
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for analyzer in &interactions.analyzers {
            let charged_field = java_field_name(&analyzer.charged_item, "ITEM");
            let analyzer_item_field = java_field_name(&analyzer.registry_name, "ITEM");
            let required_types = analyzer.required_entity_classes.iter()
                .filter_map(|class_name| {
                    legacy_mob_entity_type_expression(class_name, entities)
                        .map(|expression| (class_name.clone(), expression))
                })
                .collect::<Vec<_>>();
            if required_types.len() != analyzer.required_entity_classes.len() || required_types.is_empty() {
                continue;
            }
            let index_prefix = java_field_name(&analyzer.registry_name, "ANALYZER").to_ascii_lowercase();
            body.push_str(&format!(
                "        if (held.is(ModItems.{analyzer_item_field}.get())) {{\n            java.util.List<LivingEntity> nearby = level.getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate({:.2}D));\n",
                analyzer.scan_radius
            ));
            for (index, _) in required_types.iter().enumerate() {
                body.push_str(&format!("            boolean {index_prefix}_found_{index} = false;\n"));
            }
            body.push_str("            for (LivingEntity candidate : nearby) {\n");
            for (index, (_, entity_type)) in required_types.iter().enumerate() {
                body.push_str(&format!(
                    "                if (candidate.getType() == {entity_type}) {{\n"
                ));
                if analyzer.requires_max_mutation {
                    body.push_str("                    if (candidate.getPersistentData().getInt(\"modport_legacy_mutation\") < 3) continue;\n");
                }
                body.push_str(&format!("                    {index_prefix}_found_{index} = true;\n                }}\n"));
            }
            let all_found = (0..required_types.len())
                .map(|index| format!("{index_prefix}_found_{index}"))
                .collect::<Vec<_>>()
                .join(" && ");
            body.push_str(&format!(
                "            }}\n            if ({all_found}) {{\n                player.setItemInHand(event.getHand(), new ItemStack(ModItems.{charged_field}.get()));\n                event.setCanceled(true);\n"
            ));
            if analyzer.consumes_required_entities {
                let remove_condition = required_types.iter()
                    .map(|(_, entity_type)| format!("candidate.getType() == {entity_type}"))
                    .collect::<Vec<_>>()
                    .join(" || ");
                body.push_str(&format!(
                    "                for (LivingEntity candidate : nearby) {{\n                    if ({remove_condition}) {{\n"
                ));
                if let Some(replacement_class) = analyzer.replace_each_required_entity_with.as_deref() {
                    if let Some(replacement_expr) = legacy_mob_spawn_expression(replacement_class, entities) {
                        body.push_str(&format!(
                            "                        Entity replacement = {replacement_expr};\n                        if (replacement != null) {{\n                            replacement.moveTo(candidate.getX(), candidate.getY(), candidate.getZ(), candidate.getYRot(), candidate.getXRot());\n                            level.addFreshEntity(replacement);\n                        }}\n"
                        ));
                    }
                }
                body.push_str("                        candidate.discard();\n                    }\n                }\n");
            }
            if let Some(spawn_class) = analyzer.spawn_entity.as_deref() {
                if let Some(spawn_expression) = legacy_mob_spawn_expression(spawn_class, entities) {
                    body.push_str(&format!(
                        "                Entity spawned = {spawn_expression};\n                if (spawned != null) {{\n                    spawned.moveTo(player.getX(), player.getY() + {:.2}D, player.getZ(), player.getYRot(), player.getXRot());\n                    level.addFreshEntity(spawned);\n                }}\n",
                        analyzer.spawn_y_offset
                    ));
                }
            }
            body.push_str("                return;\n            }\n            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }


    let movement_ai = interactions.supermutation_ai.iter()
        .filter_map(|behavior| {
            Some((
                behavior.entity_class.as_str(),
                behavior.movement_speed_base?,
                behavior.movement_speed_per_mutation?,
            ))
        })
        .collect::<Vec<_>>();
    if !movement_ai.is_empty() {
        body.push_str(r#"
    private static void onSupermutationTick(net.neoforged.neoforge.event.tick.EntityTickEvent.Post event) {
        if (!(event.getEntity() instanceof LivingEntity entity)) return;
        if (entity.level().isClientSide()) return;
"#);
        for (class_name, base, per_mutation) in movement_ai {
            let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
            let synchronized_entity = entities.iter()
                .find(|entity| entity.class_name == class_name)
                .map(|entity| format!(
                    "            if (entity instanceof {} deviant) deviant.setLegacyMutation(mutation);\n",
                    generated_entity_class(entity)
                ))
                .unwrap_or_default();
            body.push_str(&format!(
                "        if (entity.getType() == {entity_type}) {{\n            int mutation = Math.max(0, entity.getPersistentData().getInt(\"modport_legacy_mutation\"));\n{synchronized_entity}            var movementSpeed = entity.getAttribute(net.minecraft.world.entity.ai.attributes.Attributes.MOVEMENT_SPEED);\n            if (movementSpeed != null) movementSpeed.setBaseValue({}D + {}D * mutation);\n            return;\n        }}\n",
                base, per_mutation
            ));
        }
        body.push_str("    }\n\n");
    }

    if !interactions.block_interactions.is_empty() {
        body.push_str(r#"
    private static void onSpecificBlockItemUse(PlayerInteractEvent.RightClickBlock event) {
        if (event.getLevel().isClientSide()) return;
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ServerLevel level = player.serverLevel();
        BlockPos pos = event.getPos();
        net.minecraft.world.level.block.state.BlockState state = level.getBlockState(pos);
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for (index, interaction) in interactions.block_interactions.iter().enumerate() {
            let block_field = java_field_name(&interaction.registry_name, "BLOCK");
            body.push_str(&format!(
                "        if (state.is(ModBlocks.{block_field}.get())) {{\n"
            ));
            if interaction.requires_not_sneaking {
                body.push_str("            if (player.isCrouching()) return;\n");
            }
            if let Some(item) = interaction.required_item.as_deref() {
                let item_field = java_field_name(item, "ITEM");
                body.push_str(&format!(
                    "            if (!held.is(ModItems.{item_field}.get())) return;\n"
                ));
            }
            if interaction.consumes_item {
                body.push_str("            held.shrink(1);\n");
            }
            let rewards = if interaction.output_items.is_empty() {
                interaction.output_item.as_deref().map(|item| vec![(
                    item.to_owned(), interaction.output_count
                )]).unwrap_or_default()
            } else {
                interaction.output_items.iter().map(|reward| (reward.item.clone(), reward.count)).collect()
            };
            for (reward_index, (item, count)) in rewards.iter().enumerate() {
                let item_field = java_field_name(item, "ITEM");
                let reward_stack = if *count > 1 {
                    format!("new ItemStack(ModItems.{item_field}.get(), {count})")
                } else {
                    format!("new ItemStack(ModItems.{item_field}.get())")
                };
                body.push_str(&format!(
                    "            ItemStack reward_{index}_{reward_index} = {reward_stack};\n            if (!player.getInventory().add(reward_{index}_{reward_index})) {{\n                level.addFreshEntity(new net.minecraft.world.entity.item.ItemEntity(level, pos.getX() + 0.5D, pos.getY() + 1.0D, pos.getZ() + 0.5D, reward_{index}_{reward_index}));\n            }}\n"
                ));
            }
            if let Some(block) = interaction.replacement_block.as_deref() {
                let replacement_field = java_field_name(block, "BLOCK");
                body.push_str(&format!(
                    "            level.setBlockAndUpdate(pos, ModBlocks.{replacement_field}.get().defaultBlockState());\n"
                ));
            } else if interaction.removes_block {
                body.push_str("            level.removeBlock(pos, false);\n");
            }
            body.push_str("            event.setCanceled(true);\n            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }

    let _ = package;
    body
}

fn legacy_vanilla_block_constant(block: &str) -> String {
    let path = block.rsplit(':').next().unwrap_or(block).to_ascii_lowercase();
    match path.as_str() {
        // Minecraft renamed the legacy 1.12 block registry entry "magma" to "magma_block".
        "magma" => "MAGMA_BLOCK".to_owned(),
        _ => path.to_ascii_uppercase(),
    }
}

fn generate_legacy_item_events_java(
    package: &str,
    mod_id: &str,
    actions: &[LegacyItemActionPlan],
    block_actions: &[LegacyBlockActionPlan],
    mob_interactions: &LegacyMobInteractionReport,
    entities: &[EntityMetadata],
) -> String {
    let tiered_gate_imports = if block_actions.iter().any(|action| action.security_gate.is_some()) {
        format!("import {package}.registry.ModEffects;\nimport net.minecraft.world.effect.MobEffectInstance;")
    } else {
        String::new()
    };
    let mob_imports = if mob_interactions.needs_mob_event_handlers() {
        let mod_entities = if entities.is_empty() {
            String::new()
        } else {
            format!("import {package}.registry.ModEntities;\n")
        };
        let entity_classes = if entities.is_empty() {
            String::new()
        } else {
            format!("import {package}.entity.*;\n")
        };
        format!("{mod_entities}{entity_classes}import net.minecraft.world.entity.Entity;\nimport net.minecraft.world.entity.EntityType;\nimport net.minecraft.world.entity.LivingEntity;\nimport net.neoforged.neoforge.event.entity.player.AttackEntityEvent;")
    } else {
        String::new()
    };
    let projectile_block_drop_imports = if mob_interactions.projectile_block_drops.is_empty() {
        String::new()
    } else {
        format!("import {package}.registry.ModEntities;\nimport net.minecraft.world.entity.item.ItemEntity;\nimport net.minecraft.world.phys.BlockHitResult;\nimport net.neoforged.neoforge.event.entity.ProjectileImpactEvent;")
    };
    let mut projectile_block_drop_groups = BTreeMap::<
        (String, String),
        Vec<&crate::legacy_mob_interactions::LegacyProjectileBlockDrop>,
    >::new();
    for rule in &mob_interactions.projectile_block_drops {
        projectile_block_drop_groups.entry((
            rule.projectile_registry_name.clone(),
            rule.required_block_registry_name.clone(),
        )).or_default().push(rule);
    }
    let mut body = format!(r#"package {package}.event;

import java.util.Set;
import {package}.registry.ModItems;
import {package}.registry.ModBlocks;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.Tag;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.entity.living.LivingEvent;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.BlockEvent;
{tiered_gate_imports}
{mob_imports}
{projectile_block_drop_imports}

public final class LegacyItemEvents {{
    private LegacyItemEvents() {{}}

    public static void register() {{
"#);
    let break_actions = actions.iter().filter_map(|action| action.block_break.as_ref().map(|rule| (action, rule))).collect::<Vec<_>>();
    let lava_actions = actions.iter().flat_map(|action| {
        action.fluid_contact_routes.iter().map(move |route| (action, route))
    }).collect::<Vec<_>>();
    for index in 0..break_actions.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onBlockBreak{index});\n"
        ));
    }
    for index in 0..lava_actions.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onLavaContact{index});\n"
        ));
    }
    for (index, action) in block_actions.iter().enumerate() {
        if !action.use_routes.is_empty()
            || action.same_dimension_teleport.is_some()
            || action.random_dimension_grid.is_some()
            || action.random_same_dimension_grid.is_some()
            || action.dimensionalizer_puzzle.is_some()
        {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onRightClickPortal{index});\n"
            ));
        }
        if action.security_gate.is_some() {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onRightClickSecurityGate{index});\n"
            ));
        }
        if !action.jump_routes.is_empty() {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onPlayerJump{index});\n"
            ));
        }
    }
    if !mob_interactions.deviator_items.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviatorRodAttack);\n");
    }
    if !mob_interactions.deviant_relocator_items.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviantRelocatorUse);\n");
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviantRelocatorEntityUse);\n");
    }
    if mob_interactions.supermutation_ai.iter().any(|behavior| behavior.movement_speed_base.is_some()) {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSupermutationTick);\n");
    }
    if !mob_interactions.analyzers.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onMobAnalyzerUse);\n");
    }
    if !mob_interactions.block_interactions.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecificBlockItemUse);\n");
    }
    if mob_interactions.special_harvests.iter().any(|harvest| harvest.runtime_supported) {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecialHarvest);\n");
    }
    for index in 0..projectile_block_drop_groups.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecialProjectileBlockDrop{index});\n"
        ));
    }
    body.push_str("    }\n\n");
    for (index, (action, rule)) in break_actions.iter().enumerate() {
        body.push_str(&format!(
            "    private static void onBlockBreak{index}(BlockEvent.BreakEvent event) {{\n        if (!(event.getPlayer() instanceof ServerPlayer player)) return;\n"
        ));
        if let Some(dimension) = rule.source_dimension.as_deref() {
            body.push_str(&format!(
                "        if (!player.level().dimension().location().toString().equals({})) return;\n",
                java_string_literal(dimension)
            ));
        }
        if let Some(block) = rule.required_block.as_deref() {
            let constant = legacy_vanilla_block_constant(block);
            body.push_str(&format!(
                "        if (!event.getState().is(Blocks.{constant})) return;\n"
            ));
        }
        let item_field = java_field_name(&action.registry_name, "ITEM");
        body.push_str(&format!(
            "        if (!player.getMainHandItem().is(ModItems.{item_field}.get())) return;\n"
        ));
        let key = dimension_key_expression(&rule.destination_dimension);
        body.push_str(&format!(
            "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null) return;\n"
        ));
        if let Some([x, y, z]) = rule.destination_position {
            body.push_str(&format!(
                "        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n"
            ));
        } else if rule.destination_dimension == "minecraft:overworld" {
            body.push_str(
                "        player.teleportTo(destination, player.getX(), player.getY(), player.getZ(), Set.of(), player.getYRot(), player.getXRot());\n"
            );
        } else {
            body.push_str(
                "        BlockPos spawn = destination.getSharedSpawnPos();\n        player.teleportTo(destination, spawn.getX() + 0.5D, spawn.getY(), spawn.getZ() + 0.5D, Set.of(), player.getYRot(), player.getXRot());\n"
            );
        }
        if rule.cancel_event {
            body.push_str("        event.setCanceled(true);\n");
        }
        body.push_str("    }\n\n");
    }
    for (index, (action, route)) in lava_actions.iter().enumerate() {
        body.push_str(&format!(
            "    private static void onLavaContact{index}(net.neoforged.neoforge.event.tick.EntityTickEvent.Post event) {{\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (player.level().isClientSide() || !player.isInLava()) return;\n        BlockPos lavaFeet = player.blockPosition();\n        for (int lavaDepth = 0; lavaDepth < 3; lavaDepth++) {{\n            if (!player.level().getFluidState(lavaFeet.below(lavaDepth)).is(net.minecraft.tags.FluidTags.LAVA)) return;\n        }}\n"
        ));
        if let Some(dimension) = route.source_dimension.as_deref() {
            body.push_str(&format!(
                "        if (!player.level().dimension().location().toString().equals({})) return;\n",
                java_string_literal(dimension)
            ));
        }
        let item_field = java_field_name(&action.registry_name, "ITEM");
        body.push_str(&format!(
            "        if (!player.getMainHandItem().is(ModItems.{item_field}.get())) return;\n"
        ));
        let key = dimension_key_expression(&route.destination_dimension);
        body.push_str(&format!(
            "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null || player.serverLevel() == destination) return;\n"
        ));
        if let Some([x, y, z]) = route.destination_position {
            body.push_str(&format!(
                "        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n"
            ));
        } else {
            body.push_str(
                "        BlockPos spawn = destination.getSharedSpawnPos();\n        player.teleportTo(destination, spawn.getX() + 0.5D, spawn.getY(), spawn.getZ() + 0.5D, Set.of(), player.getYRot(), player.getXRot());\n"
            );
        }
        body.push_str("    }\n\n");
    }
    for (index, action) in block_actions.iter().enumerate() {
        if action.use_routes.is_empty()
            && action.same_dimension_teleport.is_none()
            && action.random_dimension_grid.is_none()
            && action.random_same_dimension_grid.is_none()
            && action.dimensionalizer_puzzle.is_none()
        { continue; }
        let field = java_field_name(&action.registry_name, "BLOCK");
        let hand_guard = if action.dimensionalizer_puzzle.is_some() {
            "event.getLevel().isClientSide()"
        } else {
            "event.getHand() != InteractionHand.MAIN_HAND || event.getLevel().isClientSide()"
        };
        body.push_str(&format!(
            "    private static void onRightClickPortal{index}(PlayerInteractEvent.RightClickBlock event) {{\n        if ({hand_guard}) return;\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (!event.getLevel().getBlockState(event.getPos()).is(ModBlocks.{field}.get())) return;\n        String sourceDimension = player.level().dimension().location().toString();\n"
        ));
        if action.use_routes.iter().any(|route| route.requires_not_sneaking)
            || action.random_same_dimension_grid.as_ref().is_some_and(|grid| grid.requires_not_sneaking)
        {
            body.push_str("        if (player.isCrouching()) return;\n");
        }
        if let Some(grid) = &action.random_same_dimension_grid {
            body.push_str(&legacy_random_same_dimension_grid_body(grid));
        }
        if let Some(grid) = &action.random_dimension_grid {
            body.push_str(&legacy_random_dimension_grid_body(grid));
        }
        if let Some(puzzle) = &action.dimensionalizer_puzzle {
            body.push_str(&legacy_dimensionalizer_puzzle_body(puzzle));
        }
        if let Some(route) = &action.same_dimension_teleport {
            body.push_str(&legacy_same_dimension_teleport_body(route));
        }
        for route in &action.use_routes {
            body.push_str(&legacy_block_route_body(route));
        }
        body.push_str("    }\n\n");
    }
    for (index, action) in block_actions.iter().enumerate() {
        let Some(gate) = action.security_gate.as_ref() else { continue; };
        let block_field = java_field_name(&action.registry_name, "BLOCK");
        let effect_field = crate::native_combat::legacy_effect_java_field_name(
            &gate.effect_field_name, &gate.effect_registry_name
        );
        let pass_conditions = gate.qualifying_pass_items.iter()
            .map(|item| format!("player.getMainHandItem().is(ModItems.{}.get())", java_field_name(item, "ITEM")))
            .collect::<Vec<_>>()
            .join(" || ");
        body.push_str(&format!(
            "    private static void onRightClickSecurityGate{index}(PlayerInteractEvent.RightClickBlock event) {{\n        if (event.getHand() != InteractionHand.MAIN_HAND || event.getLevel().isClientSide()) return;\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (!event.getLevel().getBlockState(event.getPos()).is(ModBlocks.{block_field}.get())) return;\n        if (!({pass_conditions})) return;\n        player.addEffect(new MobEffectInstance(ModEffects.{effect_field}, {}, {}));\n    }}\n\n",
            gate.effect_duration, gate.effect_amplifier
        ));
    }
    for (index, action) in block_actions.iter().enumerate() {
        if action.jump_routes.is_empty() { continue; }
        let field = java_field_name(&action.registry_name, "BLOCK");
        body.push_str(&format!(
            "    private static void onPlayerJump{index}(LivingEvent.LivingJumpEvent event) {{\n        if (!(event.getEntity() instanceof ServerPlayer player) || player.level().isClientSide()) return;\n        String sourceDimension = player.level().dimension().location().toString();\n"
        ));
        for route in &action.jump_routes {
            let distance = route.block_below_distance;
            let trigger = if distance > 1 {
                format!(
                    "(player.level().getBlockState(player.blockPosition().below(1)).is(ModBlocks.{field}.get()) || player.level().getBlockState(player.blockPosition().below({distance})).is(ModBlocks.{field}.get()))"
                )
            } else {
                format!(
                    "player.level().getBlockState(player.blockPosition().below(1)).is(ModBlocks.{field}.get())"
                )
            };
            body.push_str(&format!("        if ({trigger}) {{\\n"));
            body.push_str(&legacy_jump_route_body(&route.route));
            body.push_str("        }\\n");
        }
        body.push_str("    }\n\n");
    }
    let harvest_rules = mob_interactions.special_harvests.iter()
        .filter(|harvest| harvest.runtime_supported)
        .collect::<Vec<_>>();
    if !harvest_rules.is_empty() {
        body.push_str("    private static void onSpecialHarvest(BlockEvent.BreakEvent event) {\n        if (!(event.getPlayer() instanceof ServerPlayer player) || event.getLevel().isClientSide()) return;\n        Level level = player.level();\n        BlockPos pos = event.getPos();\n        var state = level.getBlockState(pos);\n");
        for harvest in harvest_rules {
            let block_field = java_field_name(&harvest.registry_name, "BLOCK");
            let tool_field = java_field_name(harvest.required_item.as_deref().unwrap(), "ITEM");
            let drop_field = java_field_name(harvest.output_item.as_deref().unwrap(), "ITEM");
            let (tool_expression, tool_slot) = if harvest.required_item_offhand {
                ("player.getOffhandItem()", "OFFHAND")
            } else {
                ("player.getMainHandItem()", "MAINHAND")
            };
            let count_expression = if harvest.output_min_count == harvest.output_max_count {
                harvest.output_min_count.to_string()
            } else {
                format!(
                    "net.minecraft.util.Mth.nextInt(level.getRandom(), {}, {})",
                    harvest.output_min_count, harvest.output_max_count
                )
            };
            body.push_str(&format!(
                "        if (state.is(ModBlocks.{block_field}.get())) {{\n"
            ));
            if let (Some(property), Some(value)) = (
                harvest.required_state_property.as_deref(),
                harvest.required_state_value,
            ) {
                body.push_str(&format!(
                    "            if (!state.getValues().entrySet().stream().anyMatch(entry -> entry.getKey().getName().equals({}) && Boolean.valueOf({}).equals(entry.getValue()))) {{ event.setCanceled(true); return; }}\n",
                    java_string_literal(property), value
                ));
            }
            body.push_str(&format!(
                "            if (!{tool_expression}.is(ModItems.{tool_field}.get())) {{ event.setCanceled(true); return; }}\n            event.setCanceled(true);\n            if (!player.getAbilities().instabuild) {tool_expression}.hurtAndBreak(1, player, net.minecraft.world.entity.EquipmentSlot.{tool_slot});\n"
            ));
            if let Some(replacement) = harvest.replacement_block.as_deref() {
                let replacement_field = java_field_name(replacement, "BLOCK");
                if harvest.replacement_chance_denominator > 1 {
                    body.push_str(&format!(
                        "            if (level.getRandom().nextInt({}) < {}) level.setBlock(pos, ModBlocks.{replacement_field}.get().defaultBlockState(), 3);\n",
                        harvest.replacement_chance_denominator, harvest.replacement_chance_numerator
                    ));
                } else {
                    body.push_str(&format!(
                        "            level.setBlock(pos, ModBlocks.{replacement_field}.get().defaultBlockState(), 3);\n"
                    ));
                }
            } else {
                body.push_str("            level.setBlock(pos, Blocks.AIR.defaultBlockState(), 3);\n");
            }
            body.push_str(&format!(
                "            net.minecraft.world.level.block.Block.popResource(level, pos, new ItemStack(ModItems.{drop_field}.get(), {count_expression}));\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
    }
    for (index, ((_projectile, _block), rules)) in projectile_block_drop_groups.iter().enumerate() {
        let Some(rule) = rules.first() else { continue; };
        let entity_field = java_field_name(&rule.projectile_registry_name, "ENTITY");
        let block_check = if rule.required_block_registry_name.starts_with("minecraft:") {
            let block_constant = legacy_vanilla_block_constant(&rule.required_block_registry_name);
            format!("Blocks.{block_constant}")
        } else {
            let block_path = rule.required_block_registry_name.rsplit_once(':')
                .map(|(_, path)| path).unwrap_or(&rule.required_block_registry_name);
            let block_field = java_field_name(&format!("{mod_id}_{block_path}"), "BLOCK");
            format!("ModBlocks.{block_field}.get()")
        };
        let mut drop_code = String::new();
        for (drop_index, drop_rule) in rules.iter().enumerate() {
            let item_field = java_field_name(&drop_rule.drop_item_registry_name, "ITEM");
            let stack = if drop_rule.drop_count > 1 {
                format!("new ItemStack(ModItems.{item_field}.get(), {})", drop_rule.drop_count)
            } else {
                format!("new ItemStack(ModItems.{item_field}.get())")
            };
            drop_code.push_str(&format!(
                "        ItemEntity reward_{drop_index} = new ItemEntity(level, pos.getX(), pos.getY(), pos.getZ(), {stack});\n        level.addFreshEntity(reward_{drop_index});\n"
            ));
        }
        let remove_block = if rules.iter().any(|drop_rule| drop_rule.removes_block) {
            "        level.removeBlock(pos, false);\n"
        } else {
            ""
        };
        body.push_str(&format!(
            "    private static void onSpecialProjectileBlockDrop{index}(ProjectileImpactEvent event) {{\n        if (event.getProjectile().getType() != ModEntities.{entity_field}.get()) return;\n        if (event.getProjectile().level().isClientSide) return;\n        if (!(event.getRayTraceResult() instanceof BlockHitResult hit)) return;\n        Level level = event.getProjectile().level();\n        BlockPos pos = hit.getBlockPos();\n        if (!level.getBlockState(pos).is({block_check})) return;\n{drop_code}{remove_block}    }}\n\n"
        ));
    }
    body.push_str(&generate_legacy_mob_interaction_methods_java(package, mob_interactions, entities));
    body.push_str("}\n");
    body
}



fn legacy_dimensionalizer_puzzle_body(
    puzzle: &crate::legacy_item_actions::LegacyDimensionalizerPuzzle,
) -> String {
    let mut body = String::new();
    if puzzle.requires_not_sneaking {
        body.push_str("        if (player.isCrouching()) return;\n");
    }
    body.push_str("        ItemStack mapStack = player.getItemInHand(event.getHand());\n        boolean validMap = false;\n");
    for item in &puzzle.map_items {
        let field = java_field_name(item, "ITEM");
        body.push_str(&format!("        validMap |= mapStack.is(ModItems.{field}.get());\n"));
    }
    body.push_str("        if (!validMap) return;\n        CustomData customData = mapStack.get(DataComponents.CUSTOM_DATA);\n        if (customData == null) return;\n        CompoundTag mapData = customData.copyTag();\n");
    body.push_str(&format!(
        "        if (!mapData.contains({}, Tag.TAG_INT) || mapData.getInt({}) != {}) return;\n",
        java_string_literal(&puzzle.map_progress_tag),
        java_string_literal(&puzzle.map_progress_tag),
        puzzle.map_progress_value
    ));
    body.push_str("        int[] requiredGoals = new int[] {");
    for (index, tag) in puzzle.goal_tags.iter().enumerate() {
        if index > 0 { body.push_str(", "); }
        body.push_str(&format!("mapData.getInt({})", java_string_literal(tag)));
    }
    body.push_str("};\n        for (int row = 0; row < 4; row++) {\n            int total = 0;\n            for (int column = 0; column < ");
    body.push_str(&puzzle.row_length.to_string());
    body.push_str("; column++) {\n                BlockPos checkPos = switch (row) {\n");
    body.push_str(&format!(
        "                    case 0 -> event.getPos().offset(-{} + column, 0, {});\n                    case 1 -> event.getPos().offset(-{} + column, 0, -{});\n                    case 2 -> event.getPos().offset({}, 0, -{} + column);\n                    default -> event.getPos().offset(-{}, 0, -{} + column);\n                }};\n",
        puzzle.row_half_span, puzzle.row_distance, puzzle.row_half_span, puzzle.row_distance,
        puzzle.row_distance, puzzle.row_half_span, puzzle.row_distance, puzzle.row_half_span
    ));
    body.push_str("                var coordinatorState = player.level().getBlockState(checkPos);\n                int contribution = Integer.MIN_VALUE;\n");
    for coordinator in &puzzle.coordinators {
        let field = java_field_name(&coordinator.registry_name, "BLOCK");
        body.push_str(&format!(
            "                if (coordinatorState.is(ModBlocks.{field}.get())) contribution = {};\n",
            coordinator.color * coordinator.shape
        ));
    }
    body.push_str("                if (contribution == Integer.MIN_VALUE) return;\n                total += contribution;\n            }\n            if (total != requiredGoals[row]) return;\n        }\n");
    let key = dimension_key_expression(&puzzle.destination_dimension);
    let token = java_field_name(&puzzle.token_item, "ITEM");
    let [x,y,z] = puzzle.destination_position;
    body.push_str(&format!(
        "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null) return;\n        mapStack.shrink(1);\n        player.setItemInHand(event.getHand(), new ItemStack(ModItems.{token}.get()));\n        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n        event.setCancellationResult(InteractionResult.SUCCESS);\n        event.setCanceled(true);\n        return;\n"
    ));
    body
}

fn legacy_same_dimension_teleport_body(
    route: &crate::legacy_item_actions::LegacySameDimensionTeleport,
) -> String {
    format!(
        "        if (sourceDimension.equals({})) {{\n            player.teleportTo(player.serverLevel(), {}.0D, {}.0D, {}.0D, Set.of(), player.getYRot(), player.getXRot());\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n",
        java_string_literal(&route.condition_dimension),
        route.destination_position[0], route.destination_position[1], route.destination_position[2]
    )
}

fn legacy_random_same_dimension_grid_body(
    route: &crate::legacy_item_actions::LegacyRandomSameDimensionGrid,
) -> String {
    format!(
        "        int roomRandX = player.level().getRandom().nextInt({});\n        int roomRandZ = player.level().getRandom().nextInt({});\n        double destinationY = roomRandX == roomRandZ ? {}.0D : {}.0D;\n        player.teleportTo(player.serverLevel(), {}.0D + {}.0D * roomRandX, destinationY, {}.0D + {}.0D * roomRandZ, Set.of(), player.getYRot(), player.getXRot());\n        event.setCancellationResult(InteractionResult.SUCCESS);\n        event.setCanceled(true);\n        return;\n",
        route.random_bound_x, route.random_bound_z,
        route.equal_y, route.unequal_y,
        route.coordinate_base_x, route.coordinate_spacing_x,
        route.coordinate_base_z, route.coordinate_spacing_z
    )
}

fn legacy_random_dimension_grid_body(
    route: &crate::legacy_item_actions::LegacyRandomDimensionGrid,
) -> String {
    format!(
        "        int roomRandX = player.level().getRandom().nextInt({}) - {} / 2;\n        int roomRandZ = player.level().getRandom().nextInt({}) - {} / 2;\n        double destinationY = roomRandX == roomRandZ ? {}.0D : {}.0D;\n        String destinationId = {} == 0 ? {} : {};\n        ResourceKey<Level> destinationKey = ResourceKey.create(Registries.DIMENSION, ResourceLocation.parse(destinationId));\n        ServerLevel destination = player.serverLevel().getServer().getLevel(destinationKey);\n        if (destination != null) {{\n            player.teleportTo(destination, {}.0D + {}.0D * roomRandX, destinationY, {}.0D + {}.0D * roomRandZ, Set.of(), player.getYRot(), player.getXRot());\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n",
        route.random_bound, route.random_bound, route.random_bound, route.random_bound,
        route.equal_y, route.unequal_y, route.portal_location,
        java_string_literal(&route.mid_dimension), java_string_literal(&route.bottom_dimension),
        route.coordinate_base, route.coordinate_spacing, route.coordinate_base, route.coordinate_spacing
    )
}

fn legacy_jump_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(), route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "            if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension), matches
        ));
    } else {
        body.push_str("            {\n");
    }
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "                ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n                if (destination != null) {{\n"
    ));
    let (x, y, z) = if route.preserve_source_position {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else {
        body.push_str("                    BlockPos spawn = destination.getSharedSpawnPos();\n");
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "                    player.teleportTo(destination, {x}, {y}, {z}, Set.of(), player.getYRot(), player.getXRot());\n                    return;\n                }}\n            }}\n"
    ));
    body
}

fn legacy_block_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(),
        route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "        if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension), matches
        ));
    } else {
        body.push_str("        {\n");
    }
    if route.requires_not_sneaking {
        body.push_str("        if (player.isCrouching()) return;\n");
    }
    let indent = "            ";
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "{indent}ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n{indent}if (destination != null) {{\n"
    ));
    let inner = format!("{indent}    ");
    let (x, y, z) = if route.preserve_source_position {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else {
        body.push_str(&format!("{inner}BlockPos spawn = destination.getSharedSpawnPos();\n"));
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "{inner}player.teleportTo(destination, {x}, {y}, {z}, Set.of(), player.getYRot(), player.getXRot());\n{inner}event.setCancellationResult(InteractionResult.SUCCESS);\n{inner}event.setCanceled(true);\n{inner}return;\n"
    ));
    body.push_str(&format!("{indent}}}\n"));
    body.push_str("        }\n");
    body
}

fn lore_class_name(registry_id: &str) -> String {
    format!("Lore{}", java_type_identifier(registry_id))
}

fn generate_lore_item_java(
    package: &str,
    class_name: &str,
    parent_class: &str,
    extra_imports: &[&str],
    constructor_parameters: &str,
    super_call: &str,
    lore: &[String],
) -> String {
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
"#);
    for import in extra_imports {
        source.push_str(&format!("import {import};\n"));
    }
    source.push_str(&format!(r#"
public class {class_name} extends {parent_class} {{
    private static final List<Component> LEGACY_LORE = List.of(
"#));
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    for (index, component) in components.iter().enumerate() {
        source.push_str(&format!(
            "        {component}{}\n",
            if index + 1 == components.len() { "" } else { "," }
        ));
    }
    source.push_str(&format!(r#"    );

    public {class_name}({constructor_parameters}) {{
        {super_call}
    }}

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }}
}}
"#));
    source
}

fn generate_projectile_launcher_java(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
) -> String {
    let profile = projectile_launch_profile(&item.id, &item.source_text);
    generate_projectile_launcher_java_with_profile(
        package, class_name, item, projectile, &profile
    )
}

fn generate_projectile_launcher_java_with_classes(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    class_files: &BTreeMap<String, PathBuf>,
) -> String {
    let has_source_use_hook = Regex::new(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).is_ok_and(|pattern| pattern.is_match(&item.source_text));
    let source_profile = projectile_launch_profile(&item.id, &item.source_text);
    let profile = if has_source_use_hook {
        source_profile
    } else {
        compiled_projectile_launch_profile(&item.class_name, class_files)
            .unwrap_or(source_profile)
    };
    generate_projectile_launcher_java_with_profile(
        package, class_name, item, projectile, &profile
    )
}

fn generate_projectile_launcher_java_with_profile(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    profile: &ProjectileLaunchProfile,
) -> String {
    let projectile_class = generated_projectile_class(projectile);
    let entity_field = projectile_entity_field(projectile);
    let components: Vec<String> = item.lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let has_ammo = profile.ammo_tag.is_some() && profile.maximum_ammo.is_some();
    let selection_type_tag = projectile_selection_type_tag(&item.source_text);
    let has_selection_type = selection_type_tag.is_some();
    let return_behavior = projectile.impact.as_ref().and_then(|impact| impact.return_behavior.as_ref());
    let has_return_state = return_behavior.is_some();
    let ammo_import = if has_ammo || has_return_state || has_selection_type {
        let mut imports = "import net.minecraft.nbt.CompoundTag;\nimport net.minecraft.core.component.DataComponents;\nimport net.minecraft.world.item.component.CustomData;\n".to_owned();
        if has_return_state {
            imports.push_str("import net.minecraft.world.item.component.CustomModelData;\n");
        }
        imports
    } else { String::new() };
    let (return_state_setup, essence_setup) = if let Some(return_profile) = return_behavior {
        let tag = java_string_literal(&return_profile.item_lock_tag);
        let lock = format!(r#"            CompoundTag weaponState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!weaponState.contains({tag})) weaponState.putInt({tag}, 0);
            if (weaponState.getInt({tag}) != 0) return InteractionResultHolder.fail(stack);
            weaponState.putInt({tag}, 1);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(weaponState));
            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(1));
"#);
        let mut projectile_setup = format!("                projectile.setReturnItem({});\n", java_string_literal(&item.id));
        if let Some(key) = return_profile.essence_tag.as_deref() {
            projectile_setup.push_str(&format!("                projectile.setEssence(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));\n", java_string_literal(key)));
        }
        (lock, projectile_setup)
    } else { (String::new(), String::new()) };
    let (ammo_setup, ammo_consume, ammo_hover) = if let (Some(tag), Some(maximum)) =
        (profile.ammo_tag.as_deref(), profile.maximum_ammo) {
        let tag = tag.replace('\\', "\\\\").replace('"', "\\\"");
        (
            format!(r#"            CompoundTag ammoData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!ammoData.contains("{tag}")) ammoData.putInt("{tag}", {maximum});
            int ammoRemaining = ammoData.getInt("{tag}");
            if (ammoRemaining <= 0) {{
                stack.shrink(1);
                return InteractionResultHolder.fail(stack);
            }}
            ammoData.putInt("{tag}", ammoRemaining - 1);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(ammoData));
            boolean consumeExhaustedStack = ammoRemaining <= 1;
"#),
            "            if (consumeExhaustedStack) stack.shrink(1);\n".to_owned(),
            format!(r#"
        CompoundTag ammoTooltipData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        if (ammoTooltipData.contains("{tag}")) {{
            tooltipComponents.add(Component.literal("{tag} Remaining: " + ammoTooltipData.getInt("{tag}"))
                .withStyle(ChatFormatting.RED));
        }}
"#)
        )
    } else {
        (String::new(), String::new(), String::new())
    };
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import {package}.entity.{projectile_class};
import {package}.registry.ModEntities;
{ammo_import}import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public class {class_name} extends Item {{
"#, ammo_import=ammo_import);
    if !components.is_empty() {
        source.push_str("    private static final List<Component> LEGACY_LORE = List.of(\n");
        for (index, component) in components.iter().enumerate() {
            source.push_str(&format!(
                "        {component}{}\n",
                if index + 1 == components.len() { "" } else { "," }
            ));
        }
        source.push_str("    );\n");
    }
    let split_setup = if profile.split_on_launch
        && projectile.impact.as_ref().is_some_and(|impact| impact.split_behavior.is_some()) {
        "projectile.setSplitting();"
    } else {
        ""
    };
    let form_setup = profile.random_weapon_form_bound
        .map(|bound| format!("projectile.setWeaponForm(level.getRandom().nextInt({bound}));"))
        .or_else(|| profile.weapon_form.map(|form| format!("projectile.setWeaponForm({form});")))
        .or_else(|| selection_type_tag.as_deref().map(|tag| format!(
            "projectile.setWeaponForm(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));",
            java_string_literal(tag)
        )))
        .unwrap_or_default();
    source.push_str(&format!(r#"
    public {class_name}(Item.Properties properties) {{
        super(properties);
    }}

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
        if ({cooldown_ticks} > 0 && player.getCooldowns().isOnCooldown(this)) {{
            return InteractionResultHolder.fail(stack);
        }}
        if (!level.isClientSide) {{
{return_state_setup}{ammo_setup}            for (int shot = 0; shot < {shot_count}; shot++) {{
                {projectile_class} projectile = new {projectile_class}(
                    ModEntities.{entity_field}.get(), player, level
                );
                {form_setup}
                {upgrade_setup}
                {split_setup}
                {essence_setup}projectile.shootFromRotation(
                    player, player.getXRot(), player.getYRot(), 0.0F, {velocity}F, {inaccuracy}F
                );
                projectile.setDeltaMovement(projectile.getDeltaMovement().add(player.getDeltaMovement()));
                projectile.hasImpulse = true;
                level.addFreshEntity(projectile);
            }}
{ammo_consume}            if ({cooldown_ticks} > 0) {{
                player.getCooldowns().addCooldown(this, {cooldown_ticks});
            }}
        }}
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }}
"#,
        shot_count=profile.shot_count,
        velocity=profile.velocity,
        inaccuracy=profile.inaccuracy,
        cooldown_ticks=profile.cooldown_ticks,
        return_state_setup=return_state_setup,
        ammo_setup=ammo_setup,
        essence_setup=essence_setup,
        ammo_consume=ammo_consume,
        form_setup=form_setup,
        split_setup=split_setup,
        upgrade_setup=if profile.upgraded { "projectile.setUpgraded();".to_owned() } else { String::new() }
    ));
    if !components.is_empty() || has_ammo {
        source.push_str(r#"
    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
"#);
        if !components.is_empty() {
            source.push_str("        tooltipComponents.addAll(LEGACY_LORE);\n");
        }
        source.push_str(&ammo_hover);
        source.push_str("    }\n");
    }
    source.push_str("}\n");
    source
}

fn generate_tool_tiers_java(package: &str, tools: &[ToolRecord]) -> String {
    let mut body = format!(r#"package {package}.registry;

import net.minecraft.tags.BlockTags;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.crafting.Ingredient;
import net.neoforged.neoforge.common.SimpleTier;

public final class ModToolTiers {{
"#);
    let mut seen = BTreeSet::new();
    for tool in tools {
        if !matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe") {
            continue;
        }
        if !seen.insert(tool.tier_field.clone()) { continue; }
        let block_tag = format!("INCORRECT_FOR_{}_TOOL", tool.tag);
        body.push_str(&format!(
            r#"    public static final Tier {field} = new SimpleTier(
        BlockTags.{block_tag},
        {uses},
        {efficiency}F,
        {damage_bonus}F,
        {enchantability},
        () -> Ingredient.of(Items.IRON_INGOT)
    );
"#,
            field = tool.tier_field,
            uses = tool.uses,
            efficiency = tool.efficiency,
            damage_bonus = tool.damage_bonus,
            enchantability = tool.enchantability
        ));
    }
    body.push_str(r#"
    private ModToolTiers() {}
}
"#);
    body
}

fn generated_tool_item_type(tool: &ToolRecord) -> &'static str {
    match tool.kind.as_str() {
        "Sword" => "SwordItem",
        "Axe" => "AxeItem",
        "Pickaxe" => "PickaxeItem",
        "Shovel" => "ShovelItem",
        "Hoe" => "HoeItem",
        "Bow" if tool.class_name.to_ascii_lowercase().contains("crossbow") => "CrossbowItem",
        "Bow" => "BowItem",
        "Fishing Rod" => "FishingRodItem",
        "Shears" => "ShearsItem",
        _ => "Item",
    }
}

fn max_health_attack_item_class_name(registry_id: &str) -> String {
    format!("MaxHealthAttack{}", java_type_identifier(registry_id))
}

fn generate_max_health_post_hit_effect_java(
    mod_id: &str,
    effects: &[crate::native_combat::NativeMaxHealthAttackPostEffect],
) -> String {
    effects.iter().enumerate().map(|(index, effect)| {
        let id = effect.effect_registry_name.replace('"', "").replace('\\', "");
        let current = if effect.increment_existing {
            format!("currentEffect{index} == null ? 0 : currentEffect{index}.getAmplifier() + 1")
        } else {
            "0".to_owned()
        };
        let cap = effect.maximum_amplifier.map(|maximum| {
            format!("            amplifier{index} = Math.min({maximum}, amplifier{index});\n")
        }).unwrap_or_default();
        format!(
            r#"        var effectHolder{index} = BuiltInRegistries.MOB_EFFECT.getHolder(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "{id}")
        );
        if (effectHolder{index}.isPresent()) {{
            var currentEffect{index} = target.getEffect(effectHolder{index}.get());
            int amplifier{index} = {current};
{cap}            target.addEffect(new MobEffectInstance(effectHolder{index}.get(), {duration}, amplifier{index}));
        }}
"#,
            duration=effect.duration_ticks
        )
    }).collect::<Vec<_>>().join("")
}

fn java_health_fraction(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

fn max_health_attack_condition_java(
    conditions: &crate::native_combat::NativeMaxHealthAttackHealthConditions,
) -> Option<String> {
    let mut predicates = Vec::new();
    if let Some(value) = conditions.attacker_health_min_fraction {
        predicates.push(format!("attacker.getHealth() >= attacker.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.attacker_health_max_fraction {
        predicates.push(format!("attacker.getHealth() <= attacker.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.target_health_min_fraction {
        predicates.push(format!("target.getHealth() >= target.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.target_health_max_fraction {
        predicates.push(format!("target.getHealth() <= target.getMaxHealth() * {}", java_health_fraction(value)));
    }
    (!predicates.is_empty()).then(|| predicates.join(" && "))
}

fn hit_return_value_value_for_fallback(value: &str) -> String {
    match value {
        "true" | "false" => value.to_owned(),
        _ => "false".to_owned(),
    }
}

fn generate_max_health_attack_item_java(
    package: &str,
    mod_id: &str,
    class_name: &str,
    parent_class: &str,
    divisor: u32,
    multiplier: f32,
    hit_return_value: Option<bool>,
    post_hit_effects: &[crate::native_combat::NativeMaxHealthAttackPostEffect],
    health_conditions: &crate::native_combat::NativeMaxHealthAttackHealthConditions,
    health_exchange: bool,
    health_exchange_target_players_only: bool,
    target_effect_count_multiplier: bool,
    required_stack_boolean_tag: Option<&str>,
) -> String {
    let effect_code = generate_max_health_post_hit_effect_java(mod_id, post_hit_effects);
    let multiplier = if multiplier.fract() == 0.0 {
        format!("{multiplier:.1}F")
    } else {
        format!("{multiplier}F")
    };
    let hit_return_value = hit_return_value.map(|value| value.to_string())
        .unwrap_or_else(|| "result.didSuccessfulHit()".to_owned());
    let condition = max_health_attack_condition_java(health_conditions);
    let fallback_return = hit_return_value_value_for_fallback(hit_return_value.as_str());
    let multiplier_expression = if target_effect_count_multiplier {
        "effectCount".to_owned()
    } else {
        multiplier.clone()
    };
    let effect_count_prelude = if target_effect_count_multiplier {
        format!("        int effectCount = target.getActiveEffects().size();\n        if (effectCount <= 0) return {fallback_return};\n")
    } else {
        String::new()
    };
    let mode_tag = required_stack_boolean_tag
        .map(|tag| tag.replace('"', "").replace('\\', ""))
        .unwrap_or_default();
    let mode_prelude = if mode_tag.is_empty() {
        String::new()
    } else {
        format!("        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        if (!stackData.getBoolean(\"{mode_tag}\")) return {fallback_return};\n")
    };
    let method_body = if health_exchange {
        let player_guard = if health_exchange_target_players_only { "target instanceof Player" } else { "true" };
        format!(
            "        if ({player_guard} && !attacker.level().isClientSide()) {{\n            float targetFraction = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F) / 100.0F;\n            float attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F) / 100.0F;\n            target.setHealth(target.getMaxHealth() * attackerFraction);\n            attacker.setHealth(attacker.getMaxHealth() * targetFraction);\n        }}\n        return {hit_return_value};"
        )
    } else if let Some(condition) = condition {
        format!(
            "{mode_prelude}{effect_count_prelude}        if ({condition}) {{\n            var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n            if (result.didSuccessfulHit()) {{\n{effect_code}            }}\n            return {hit_return_value};\n        }}\n        return {fallback_return};"
        )
    } else {
        format!(
            "{mode_prelude}{effect_count_prelude}        var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n        if (result.didSuccessfulHit()) {{\n{effect_code}        }}\n        return {hit_return_value};"
        )
    };
    format!(r#"package {package}.item;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import {package}.combat.CombatDamage;

public class {class_name} extends {parent_class} {{
    public {class_name}(Item.Properties properties) {{
        super(properties);
    }}

    @Override
    public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker) {{
{method_body}
    }}
}}
"#)
}

fn generate_max_health_attack_tool_java(
    package: &str,
    mod_id: &str,
    class_name: &str,
    parent_class: &str,
    parameters: &str,
    super_call: &str,
    divisor: u32,
    multiplier: f32,
    hit_return_value: Option<bool>,
    post_hit_effects: &[crate::native_combat::NativeMaxHealthAttackPostEffect],
    health_conditions: &crate::native_combat::NativeMaxHealthAttackHealthConditions,
    health_exchange: bool,
    health_exchange_target_players_only: bool,
    target_effect_count_multiplier: bool,
    required_stack_boolean_tag: Option<&str>,
) -> String {
    let effect_code = generate_max_health_post_hit_effect_java(mod_id, post_hit_effects);
    let multiplier = if multiplier.fract() == 0.0 {
        format!("{multiplier:.1}F")
    } else {
        format!("{multiplier}F")
    };
    let hit_return_value = hit_return_value.map(|value| value.to_string())
        .unwrap_or_else(|| "result.didSuccessfulHit()".to_owned());
    let condition = max_health_attack_condition_java(health_conditions);
    let fallback_return = hit_return_value_value_for_fallback(hit_return_value.as_str());
    let multiplier_expression = if target_effect_count_multiplier {
        "effectCount".to_owned()
    } else {
        multiplier.clone()
    };
    let effect_count_prelude = if target_effect_count_multiplier {
        format!("        int effectCount = target.getActiveEffects().size();\n        if (effectCount <= 0) return {fallback_return};\n")
    } else {
        String::new()
    };
    let mode_tag = required_stack_boolean_tag
        .map(|tag| tag.replace('"', "").replace('\\', ""))
        .unwrap_or_default();
    let mode_prelude = if mode_tag.is_empty() {
        String::new()
    } else {
        format!("        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        if (!stackData.getBoolean(\"{mode_tag}\")) return {fallback_return};\n")
    };
    let method_body = if health_exchange {
        let player_guard = if health_exchange_target_players_only { "target instanceof Player" } else { "true" };
        format!(
            "        if ({player_guard} && !attacker.level().isClientSide()) {{\n            float targetFraction = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F) / 100.0F;\n            float attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F) / 100.0F;\n            target.setHealth(target.getMaxHealth() * attackerFraction);\n            attacker.setHealth(attacker.getMaxHealth() * targetFraction);\n        }}\n        return {hit_return_value};"
        )
    } else if let Some(condition) = condition {
        format!(
            "{mode_prelude}{effect_count_prelude}        if ({condition}) {{\n            var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n            if (result.didSuccessfulHit()) {{\n{effect_code}            }}\n            return {hit_return_value};\n        }}\n        return {fallback_return};"
        )
    } else {
        format!(
            "{mode_prelude}{effect_count_prelude}        var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n        if (result.didSuccessfulHit()) {{\n{effect_code}        }}\n        return {hit_return_value};"
        )
    };
    format!(r#"package {package}.item;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import {package}.combat.CombatDamage;

public class {class_name} extends {parent_class} {{
    public {class_name}({parameters}) {{
        {super_call}
    }}

    @Override
    public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker) {{
{method_body}
    }}
}}
"#)
}

fn generate_tool_registration(
    tool: &ToolRecord,
    package: &str,
    item_actions: &[LegacyItemActionPlan],
    max_health_attack_items: &[crate::native_combat::NativeMaxHealthAttackItemRule],
) -> String {
    let field = java_field_name(&tool.id, "ITEM");
    let has_max_health_attack = max_health_attack_items.iter()
        .any(|rule| rule.registry_name == tool.id);
    let item_type = if has_max_health_attack {
        format!("{package}.item.{}", max_health_attack_item_class_name(&tool.id))
    } else if item_actions.iter().any(|action| action.registry_name == tool.id && !action.use_routes.is_empty()) {
        format!("{package}.item.{}", legacy_action_item_class_name(&tool.id))
    } else if tool.lore.is_empty() {
        generated_tool_item_type(tool).to_owned()
    } else {
        format!("{package}.item.{}", lore_class_name(&tool.id))
    };
    match tool.kind.as_str() {
        "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" => {
            let attribute_constructor = match tool.kind.as_str() {
                "Sword" => "SwordItem.createAttributes",
                "Axe" => "AxeItem.createAttributes",
                "Pickaxe" => "PickaxeItem.createAttributes",
                "Shovel" => "ShovelItem.createAttributes",
                _ => "HoeItem.createAttributes",
            };
            format!(
                "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(ModToolTiers.{tier}, new Item.Properties().attributes({attribute_constructor}(ModToolTiers.{tier}, {damage}F, {speed}F))));\n",
                id = tool.id,
                tier = tool.tier_field,
                damage = tool.attribute_damage,
                speed = tool.attribute_speed
            )
        }
        "Bow" => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1).durability({durability})));\n",
            id = tool.id, durability = tool.durability
        ),
        "Fishing Rod" | "Shears" => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1).durability({durability})));\n",
            id = tool.id, durability = tool.durability
        ),
        _ if has_max_health_attack => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1)));\n",
            id = tool.id
        ),
        _ => format!(
            "    public static final DeferredItem<Item> {field} = ITEMS.registerSimpleItem(\"{id}\", new Item.Properties().stacksTo(1));\n",
            id = tool.id
        ),
    }
}


fn generate_block_entities_java(package: &str, block_entities: &[&NativeBlockEntityPlan]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.blockentity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModBlockEntities {{
    public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
        DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, NeoForgeMod.MOD_ID);
"#);
    for entity in block_entities {
        let field = java_field_name(&entity.registry_name, "BLOCK_ENTITY");
        let block_fields = entity.associated_blocks.iter()
            .map(|block| format!("ModBlocks.{}.get()", java_field_name(block, "BLOCK")))
            .collect::<Vec<_>>().join(",\n            ");
        body.push_str(&format!(
            r#"    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<{class_name}>> {field} =
        BLOCK_ENTITY_TYPES.register("{id}", () -> BlockEntityType.Builder.of(
            (pos, state) -> new {class_name}(ModBlockEntities.{field}.get(), pos, state),
            {block_fields}
        ).build(null));
"#,
            class_name = entity.generated_class,
            id = entity.registry_name
        ));
    }
    body.push_str(r#"
    private ModBlockEntities() {}

    public static void register(IEventBus modEventBus) {
        BLOCK_ENTITY_TYPES.register(modEventBus);
    }
}
"#);
    body
}

fn generate_block_entity_java(package: &str, mod_id: &str, entity: &NativeBlockEntityPlan) -> String {
    let Some(gui) = entity.gui.as_ref() else {
        return format!(r#"package {package}.blockentity;

import net.minecraft.core.BlockPos;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public final class {class_name} extends BlockEntity {{
    public {class_name}(BlockEntityType<?> type, BlockPos pos, BlockState state) {{
        super(type, pos, state);
    }}
}}
"#, class_name = entity.generated_class);
    };
    let menu_class = generated_gui_menu_class(gui);
    let slot_count = generated_gui_slot_count(gui);
    let sequence_enabled = crate::native_gui::has_selection_sequence_buttons(gui);
    let sequence_implements = if sequence_enabled { ", ModSequenceMenuTarget" } else { "" };
    let sequence_fields = if sequence_enabled {
        r#"    private final int[] guiSequence = new int[9];
    private int guiSequenceSize = 0;
"#.to_owned()
    } else { String::new() };
    let sequence_save = if sequence_enabled {
        r#"        tag.putIntArray("GuiSequence", this.guiSequence);
        tag.putInt("GuiSequenceSize", this.guiSequenceSize);
"#.to_owned()
    } else { String::new() };
    let sequence_load = if sequence_enabled {
        r#"        java.util.Arrays.fill(this.guiSequence, 0);
        int[] savedSequence = tag.getIntArray("GuiSequence");
        System.arraycopy(savedSequence, 0, this.guiSequence, 0, Math.min(savedSequence.length, this.guiSequence.length));
        this.guiSequenceSize = Math.max(0, Math.min(tag.getInt("GuiSequenceSize"), this.guiSequence.length));
"#.to_owned()
    } else { String::new() };
    let sequence_methods = if sequence_enabled {
        r#"
    @Override
    public void addSequenceValue(int value) {
        if (value < 0 || value > 2 || this.guiSequenceSize >= this.guiSequence.length) return;
        this.guiSequence[this.guiSequenceSize++] = value;
        this.setChanged();
    }

    @Override
    public void resetSequence() {
        java.util.Arrays.fill(this.guiSequence, 0);
        this.guiSequenceSize = 0;
        this.setChanged();
    }
"#.to_owned()
    } else { String::new() };
    let sequence_tick = if sequence_enabled {
        r#"
            if (ModMachineRecipes.tickSequence("{machine_id}", this.guiInventory, this.guiSequence, this.guiSequenceSize)) {
                java.util.Arrays.fill(this.guiSequence, 0);
                this.guiSequenceSize = 0;
                this.setChanged();
            }
"#.replace("{machine_id}", &gui.key)
    } else { String::new() };
    format!(r#"package {package}.blockentity;

import {package}.registry.ModMenus;
import {package}.registry.ModMachineRecipes;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public final class {class_name} extends BlockEntity implements MenuProvider{sequence_implements} {{
    private final SimpleContainer guiInventory = new SimpleContainer({slot_count}) {{
        @Override
        public void setChanged() {{
            super.setChanged();
            {class_name}.this.setChanged();
        }}
    }};
{sequence_fields}
    private final int[] machineState = new int[4];

    public {class_name}(BlockEntityType<?> type, BlockPos pos, BlockState state) {{
        super(type, pos, state);
    }}

    @Override
    public Component getDisplayName() {{
        return Component.translatable("container.{mod_id}.{key}");
    }}

    @Override
    public AbstractContainerMenu createMenu(int containerId, Inventory playerInventory, Player player) {{
        ContainerLevelAccess access = this.level == null
            ? ContainerLevelAccess.NULL
            : ContainerLevelAccess.create(this.level, this.worldPosition);
        return new ModMenus.{menu_class}(containerId, playerInventory, this.guiInventory, access);
    }}

    @Override
    protected void saveAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.saveAdditional(tag, registries);
        tag.put("GuiInventory", this.guiInventory.createTag(registries));
        tag.putIntArray("MachineState", this.machineState);
{sequence_save}
    }}

    @Override
    protected void loadAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.loadAdditional(tag, registries);
        this.guiInventory.fromTag(tag.getList("GuiInventory", 10), registries);
        int[] savedMachineState = tag.getIntArray("MachineState");
        System.arraycopy(savedMachineState, 0, this.machineState, 0, Math.min(savedMachineState.length, this.machineState.length));
{sequence_load}
    }}

{sequence_methods}
    public void serverTick() {{
        if (this.level != null && !this.level.isClientSide()) {{
{sequence_tick}
            if (ModMachineRecipes.tick("{machine_id}", this.guiInventory, this.machineState)) this.setChanged();
        }}
    }}
}}
"#, class_name = entity.generated_class, key = gui.key, machine_id = gui.key,
       sequence_implements = sequence_implements, sequence_fields = sequence_fields,
       sequence_save = sequence_save, sequence_load = sequence_load,
       sequence_methods = sequence_methods, sequence_tick = sequence_tick)
}

fn custom_armor_item_class_name(registry_id: &str) -> String {
    format!("CustomArmor{}", java_type_identifier(registry_id))
}

fn generate_custom_armor_item_java(
    package: &str,
    class_name: &str,
    model_class: &str,
    _material_id: &str,
    _part: &str,
    _durability: u32,
    mod_id: &str,
    armor_texture_path: Option<&str>,
    lore: &[String],
) -> String {
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let formatting_import = if components.iter().any(|component| component.contains("ChatFormatting.")) {
        "import net.minecraft.ChatFormatting;\n"
    } else {
        ""
    };
    let armor_texture_method = armor_texture_path.map(|path| format!(
        "\n    @Override\n    public ResourceLocation getArmorTexture(ItemStack stack, Entity entity, EquipmentSlot slot, ArmorMaterial.Layer layer, boolean innerModel) {{\n        return ResourceLocation.fromNamespaceAndPath({}, {});\n    }}\n",
        serde_json::to_string(mod_id).unwrap_or_else(|_| "\"\"".to_owned()), serde_json::to_string(path).unwrap_or_else(|_| "\"\"".to_owned())
    )).unwrap_or_default();
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import java.util.function.Consumer;
import net.minecraft.core.Holder;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
{formatting_import}import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import {package}.client.model.{model_class};
import net.neoforged.neoforge.client.extensions.common.IClientItemExtensions;

public final class {class_name} extends ArmorItem {{
    private static final List<Component> LEGACY_LORE = List.of(
"#);
    for (index, component) in components.iter().enumerate() {
        source.push_str(&format!(
            "        {component}{}\n",
            if index + 1 == components.len() { "" } else { "," }
        ));
    }
    source.push_str(&format!(r#"    );

    public {class_name}(Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties) {{
        super(material, type, properties);
    }}

    @Override
    public void initializeClient(Consumer<IClientItemExtensions> consumer) {{
        consumer.accept(new IClientItemExtensions() {{
            private {model_class}<LivingEntity> animationModel;
            private HumanoidModel<LivingEntity> humanoidModel;

            @Override
            public HumanoidModel<?> getHumanoidArmorModel(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                HumanoidModel<?> original
            ) {{
                if (this.humanoidModel == null) {{
                    ModelPart root = Minecraft.getInstance().getEntityModels().bakeLayer({model_class}.LAYER_LOCATION);
                    this.animationModel = new {model_class}<>(root);
                    this.humanoidModel = new HumanoidModel<>(root);
                }}
                this.animationModel.setArmorSlot(equipmentSlot);
                this.applySlotVisibility(equipmentSlot);
                return this.humanoidModel;
            }}

            // Legacy armor models attach all of a set's geometry to the biped parts and the
            // 1.7/1.12 item decided per slot which parts to show. NeoForge's pose copy does not
            // carry visibility over, so every slot would otherwise draw the whole set.
            private void applySlotVisibility(EquipmentSlot slot) {{
                if (this.humanoidModel == null) {{
                    return;
                }}
                this.humanoidModel.head.visible = slot == EquipmentSlot.HEAD;
                // Legacy custom armor models hid bipedHeadwear (its default box samples
                // an unrelated region of the custom texture), so keep the hat off.
                this.humanoidModel.hat.visible = false;
                this.humanoidModel.body.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.leftArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
                this.humanoidModel.leftLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
            }}

            @Override
            public void setupModelAnimations(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                Model model,
                float limbSwing,
                float limbSwingAmount,
                float partialTick,
                float ageInTicks,
                float netHeadYaw,
                float headPitch
            ) {{
                if (this.humanoidModel != null) {{
                    this.applySlotVisibility(equipmentSlot);
                    this.humanoidModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }}
                if (this.animationModel != null) {{
                    this.animationModel.setArmorSlot(equipmentSlot);
                    this.animationModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }}
            }}
        }});
    }}

    @Override
    public void appendHoverText(ItemStack stack, Item.TooltipContext context, List<Component> tooltipComponents, TooltipFlag tooltipFlag) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }}

    {armor_texture_method}
}}
"#));
    source
}

fn generate_armor_materials_java(package: &str, armors: &[ArmorSetRecord]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import java.util.Map;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.crafting.Ingredient;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModArmorMaterials {{
    public static final DeferredRegister<ArmorMaterial> ARMOR_MATERIALS =
        DeferredRegister.create(Registries.ARMOR_MATERIAL, NeoForgeMod.MOD_ID);
"#);
    for armor in armors {
        let field = java_field_name(&armor.material_id, "ARMOR_MATERIAL");
        let helmet = armor.defense.get("helmet").copied().unwrap_or(2);
        let chest = armor.defense.get("body").copied().unwrap_or(5);
        let leggings = armor.defense.get("leggings").copied().unwrap_or(6);
        let boots = armor.defense.get("boots").copied().unwrap_or(2);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> {field} =
        ARMOR_MATERIALS.register("{id}", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, {boots},
                ArmorItem.Type.LEGGINGS, {leggings},
                ArmorItem.Type.CHESTPLATE, {chest},
                ArmorItem.Type.HELMET, {helmet}
            ),
            {enchantability},
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "{texture_asset}"
            ))),
            {toughness}F,
            {knockback}F
        ));
"#,
            id = armor.material_id,
            enchantability = armor.enchantability,
            texture_asset = armor.texture_asset,
            toughness = armor.toughness,
            knockback = armor.knockback_resistance
        ));
    }
    body.push_str(r#"
    private ModArmorMaterials() {}

    public static void register(IEventBus modEventBus) {
        ARMOR_MATERIALS.register(modEventBus);
    }
}
"#);
    body
}

fn armor_item_type(part: &str) -> &'static str {
    match part {
        "helmet" => "HELMET",
        "body" => "CHESTPLATE",
        "leggings" => "LEGGINGS",
        "boots" => "BOOTS",
        _ => "HELMET",
    }
}


fn compiled_instruction_number(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f64),
        0x09..=0x0a => Some((instruction.opcode - 0x09) as f64),
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f64),
        0x0e..=0x0f => Some((instruction.opcode - 0x0e) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 if instruction.operands.len() >= 2 => Some(
            i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f64
        ),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([
                    *instruction.operands.first()?,
                    *instruction.operands.get(1)?,
                ])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value as f64),
                ConstantValue::Float(value) => Some(value as f64),
                ConstantValue::Long(value) => Some(value as f64),
                ConstantValue::Double(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_instruction_float(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f32),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([
                    *instruction.operands.first()?,
                    *instruction.operands.get(1)?,
                ])
            };
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                ConstantValue::Double(value) => Some(value as f32),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_instruction_string(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    if !matches!(instruction.opcode, 0x12 | 0x13) {
        return None;
    }
    let index = if instruction.opcode == 0x12 {
        *instruction.operands.first()? as u16
    } else {
        u16::from_be_bytes([
            *instruction.operands.first()?,
            *instruction.operands.get(1)?,
        ])
    };
    match class.constant(index)? {
        crate::bytecode::ConstantValue::String(value) => Some(value),
        _ => class.string_constant(index).map(str::to_owned),
    }
}

fn compiled_instruction_member(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !(0xb2..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
        return None;
    }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    class.member_reference(index)
}

fn compiled_class_path<'a>(
    class_files: &'a BTreeMap<String, PathBuf>,
    class_name: &str,
) -> Option<&'a PathBuf> {
    let simple = class_name.rsplit(['/', '.']).next().unwrap_or(class_name);
    class_files.get(simple).or_else(|| {
        class_files.iter()
            .find(|(name, _)| name.rsplit(['/', '.']).next() == Some(simple))
            .map(|(_, path)| path)
    })
}

fn compiled_item_projectile_use_offset(
    item_class_path: &Path,
    projectile_class: &str,
) -> Option<usize> {
    fn search_use_graph(
        class_path: &Path,
        wanted: &str,
        depth: usize,
        visited_classes: &mut BTreeSet<PathBuf>,
    ) -> Option<usize> {
        if depth > 8 || !visited_classes.insert(class_path.to_path_buf()) {
            return None;
        }
        let bytes = fs::read(class_path).ok()?;
        let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
        let this_name = class.this_name()?.to_owned();
        let parent_name = class.super_name().map(str::to_owned);
        let use_methods = ["func_77659_a", "onItemRightClick", "use", "useItem"];
        let mut queue = class.methods.iter().enumerate()
            .filter(|(_, method)| use_methods.contains(&method.name.as_str()))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let mut visited_methods = BTreeSet::<(String, String)>::new();
        let mut parent_call_offsets = Vec::new();

        while let Some(method_index) = queue.pop() {
            let method = &class.methods[method_index];
            if !visited_methods.insert((method.name.clone(), method.descriptor.clone())) {
                continue;
            }
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else {
                continue;
            };
            for instruction in &instructions {
                if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    if class.class_name(index).is_some_and(|name| {
                        name.rsplit('/').next() == Some(wanted)
                    }) {
                        return Some(instruction.offset);
                    }
                }

                let Some((owner, name, descriptor)) =
                    compiled_instruction_member(&class, instruction) else {
                        continue;
                    };
                if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                    continue;
                }
                if owner == this_name {
                    if let Some(index) = class.methods.iter().position(|candidate| {
                        candidate.name == name && candidate.descriptor == descriptor
                    }) {
                        queue.push(index);
                    }
                } else if parent_name.as_deref() == Some(owner.as_str())
                    && use_methods.contains(&name.as_str())
                {
                    // A subclass can launch its upgraded projectile and then call
                    // super.onItemRightClick to launch the inherited base projectile.
                    parent_call_offsets.push(instruction.offset);
                }
            }
        }

        let parent_simple = parent_name.as_deref()
            .and_then(|name| name.rsplit('/').next());
        let parent_path = parent_simple
            .and_then(|name| class_path.parent().map(|parent| parent.join(format!("{name}.class"))));
        if let Some(parent_path) = parent_path {
            if parent_path.is_file()
                && search_use_graph(&parent_path, wanted, depth + 1, visited_classes).is_some()
            {
                parent_call_offsets.sort_unstable();
                return parent_call_offsets.into_iter().next();
            }
        }
        None
    }

    let wanted = projectile_class.rsplit(['/', '.']).next().unwrap_or(projectile_class);
    search_use_graph(item_class_path, wanted, 0, &mut BTreeSet::new())
}

fn compiled_projectile_launch_profile(
    item_class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<ProjectileLaunchProfile> {
    let path = compiled_class_path(class_files, item_class_name)?;
    let bytes = fs::read(path).ok()?;
    let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
    let mut profile = ProjectileLaunchProfile {
        shot_count: 1,
        velocity: 1.5,
        inaccuracy: 1.0,
        cooldown_ticks: 0,
        weapon_form: None,
        random_weapon_form_bound: None,
        upgraded: false,
        split_on_launch: false,
        ammo_tag: None,
        maximum_ammo: None,
    };
    let use_methods = ["func_77659_a", "onItemRightClick", "use", "useItem"];
    let mut found_launch = false;

    for method in class.methods.iter().filter(|method| use_methods.contains(&method.name.as_str())) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_instruction_member(&class, instruction) else { continue; };
            if name == "setSplitting" {
                profile.split_on_launch = true;
            }
            if !matches!(name.as_str(), "func_184538_a" | "shootFromRotation" | "setThrowableHeading") {
                if name == "setUpgraded" {
                    profile.upgraded = true;
                }
                continue;
            }

            // The last two float constants pushed before the launch call are
            // velocity and inaccuracy. Earlier constants are rotation/offset
            // values and are deliberately ignored.
            let launch_floats = instructions[..index].iter().rev().take(24)
                .filter_map(|candidate| compiled_instruction_float(&class, candidate))
                .take(3)
                .collect::<Vec<_>>();
            if launch_floats.len() >= 2 {
                let inaccuracy = launch_floats[0];
                let velocity = launch_floats[1];
                if velocity.is_finite() && (0.05..=16.0).contains(&velocity) {
                    profile.velocity = velocity;
                    profile.inaccuracy = if inaccuracy.is_finite() {
                        inaccuracy.clamp(0.0, 64.0)
                    } else {
                        profile.inaccuracy
                    };
                    found_launch = true;
                }
            }
        }
    }
    if !found_launch {
        return None;
    }

    // ItemCooldown subclasses frequently keep getCooldown on the concrete item;
    // follow the compiled superclass chain when a subclass inherits it.
    let mut current_path = Some(path.to_path_buf());
    let mut visited = BTreeSet::new();
    for _ in 0..12 {
        let Some(path) = current_path.take() else { break; };
        if !visited.insert(path.clone()) { break; }
        let Ok(bytes) = fs::read(&path) else { break; };
        let Ok(current) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        if let Some(cooldown) = current.methods.iter()
            .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
            .and_then(|method| method.code.as_ref())
            .and_then(|code| crate::bytecode::decode_instructions(&code.code).ok())
            .and_then(|instructions| instructions.iter().rev().take(8)
                .find_map(|instruction| compiled_instruction_number(&current, instruction)))
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 600_000.0)
        {
            let milliseconds = cooldown.round() as u32;
            profile.cooldown_ticks = milliseconds.saturating_add(49) / 50;
            break;
        }
        current_path = current.super_name()
            .and_then(|name| compiled_class_path(class_files, name))
            .cloned();
    }
    Some(profile)
}

fn compiled_projectile_return_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileReturnProfile> {
    let field_names = class.fields.iter()
        .map(|field| (field.name.as_str(), field.descriptor.as_str()))
        .collect::<BTreeSet<_>>();
    if !field_names.iter().any(|(name, descriptor)| *name == "speed" && *descriptor == "D") {
        return None;
    }
    if !field_names.iter().any(|(name, descriptor)| *name == "rebound" && *descriptor == "Z")
        || !field_names.iter().any(|(name, descriptor)| *name == "returned" && *descriptor == "Z")
    {
        return None;
    }

    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let tick_code = tick.code.as_ref()?;
    let tick_instructions = crate::bytecode::decode_instructions(&tick_code.code).ok()?;
    let tick_refs = tick_instructions.iter()
        .filter_map(|instruction| compiled_instruction_member(class, instruction))
        .collect::<Vec<_>>();
    let returns_to_owner = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_85052_h" | "getOwner" | "getThrower")
    });
    let restores_inventory = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_70441_a" | "addItemStackToInventory" | "add")
    });
    let writes_stack_data = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_74768_a" | "putInt" | "setInteger")
    });
    let item_lock_tag = tick_instructions.iter()
        .filter_map(|instruction| compiled_instruction_string(class, instruction))
        .find(|value| value == "empty_data")?;
    if !returns_to_owner || !restores_inventory || !writes_stack_data || item_lock_tag != "empty_data" {
        return None;
    }

    let return_distance = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "func_72433_c" | "length") { return None; }
        tick_instructions.iter().skip(index + 1).take(8)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > 0.1 && *value <= 32.0)
            .map(|value| value as f32)
    })?;

    let mut initial_speed = None;
    for constructor in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(code) = constructor.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((owner, name, _)) = compiled_instruction_member(class, instruction) else { continue; };
            if instruction.opcode != 0xb5 || name != "speed"
                || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
            {
                continue;
            }
            initial_speed = instructions[..index].iter().rev().take(6)
                .find_map(|candidate| compiled_instruction_number(class, candidate))
                .map(|value| value as f32)
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0);
            if initial_speed.is_some() { break; }
        }
        if initial_speed.is_some() { break; }
    }
    let initial_speed = initial_speed?;

    let maximum_speed = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (owner, name, _) = compiled_instruction_member(class, instruction)?;
        if instruction.opcode != 0xb4 || name != "speed"
            || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
        {
            return None;
        }
        tick_instructions.iter().skip(index + 1).take(5)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > initial_speed as f64 && *value <= 4.0)
            .map(|value| value as f32)
    })?;

    let speed_increment = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (owner, name, _) = compiled_instruction_member(class, instruction)?;
        if instruction.opcode != 0xb5 || name != "speed"
            || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
        {
            return None;
        }
        let preceding = &tick_instructions[..index];
        if !preceding.iter().rev().take(8).any(|candidate| candidate.opcode == 0x63) {
            return None;
        }
        preceding.iter().rev().take(8)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > 0.0 && *value < initial_speed as f64 * 10.0)
            .map(|value| value as f32)
    })?;

    // The source/decompiled recovery path defaults returning throwables to 40 ticks
    // when a class does not declare its own age cutoff. Keep compiled-only ports
    // consistent: Lost Infinity's MK2 returns to its owner but has no local age
    // field check in its override, so requiring one would discard the entire profile.
    let flight_timeout_ticks = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "field_70173_aa" | "tickCount" | "ticksExisted") {
            return None;
        }
        tick_instructions.iter().skip(index + 1).take(5)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .and_then(|value| u32::try_from(value as i64).ok())
            .filter(|value| (1..=12_000).contains(value))
    }).unwrap_or(40);

    // The legacy trident increments its essence during impact, then serializes
    // that value when it returns the weapon to the owner's inventory. The key
    // therefore lives in the tick/return method, not necessarily the hit hook.
    let essence_tag = if field_names.iter().any(|(name, _)| *name == "essence") {
        tick_instructions.iter()
            .filter_map(|instruction| compiled_instruction_string(class, instruction))
            .find(|value| value == "essence")
    } else {
        None
    };

    Some(ProjectileReturnProfile {
        item_lock_tag,
        return_distance,
        initial_speed,
        maximum_speed,
        speed_increment,
        flight_timeout_ticks,
        essence_tag,
    })
}

fn compiled_instruction_integer(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_local_load_index(instruction: &crate::bytecode::Instruction) -> Option<u8> {
    match instruction.opcode {
        0x19 => instruction.operands.first().copied(),
        0x2a..=0x2d => Some(instruction.opcode - 0x2a),
        _ => None,
    }
}

fn compiled_local_store_index(instruction: &crate::bytecode::Instruction) -> Option<u8> {
    match instruction.opcode {
        0x3a => instruction.operands.first().copied(),
        0x4b..=0x4e => Some(instruction.opcode - 0x4b),
        _ => None,
    }
}

fn compiled_branch_target(instruction: &crate::bytecode::Instruction) -> Option<usize> {
    if !(0x99..=0xa8).contains(&instruction.opcode) || instruction.operands.len() < 2 {
        return None;
    }
    let relative = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i64;
    usize::try_from(instruction.offset as i64 + relative).ok()
}

fn compiled_switch_case_targets(
    instruction: &crate::bytecode::Instruction,
) -> Option<(usize, Vec<(u8, usize)>)> {
    if !matches!(instruction.opcode, 0xaa | 0xab) {
        return None;
    }
    let bytes = &instruction.operands;
    let mut cursor = 0usize;
    while (instruction.offset + 1 + cursor) % 4 != 0 {
        cursor = cursor.checked_add(1)?;
    }
    let read_i32 = |at: &mut usize| -> Option<i32> {
        let end = (*at).checked_add(4)?;
        let chunk = bytes.get(*at..end)?;
        *at = end;
        Some(i32::from_be_bytes(chunk.try_into().ok()?))
    };
    let default_relative = read_i32(&mut cursor)?;
    let default_target = usize::try_from(instruction.offset as i64 + default_relative as i64).ok()?;
    let mut cases = Vec::new();
    if instruction.opcode == 0xaa {
        let low = read_i32(&mut cursor)?;
        let high = read_i32(&mut cursor)?;
        if high < low || high as i64 - low as i64 > 255 {
            return None;
        }
        for form in low..=high {
            let relative = read_i32(&mut cursor)?;
            let target = usize::try_from(instruction.offset as i64 + relative as i64).ok()?;
            if (0..=255).contains(&form) {
                cases.push((form as u8, target));
            }
        }
    } else {
        let count = read_i32(&mut cursor)?;
        if !(0..=256).contains(&count) {
            return None;
        }
        for _ in 0..count {
            let form = read_i32(&mut cursor)?;
            let relative = read_i32(&mut cursor)?;
            let target = usize::try_from(instruction.offset as i64 + relative as i64).ok()?;
            if (0..=255).contains(&form) {
                cases.push((form as u8, target));
            }
        }
    }
    Some((default_target, cases))
}

fn compiled_projectile_attacker_local(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<u8> {
    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, _)) = compiled_instruction_member(class, instruction) else { continue; };
        if !matches!(name.as_str(), "func_85052_h" | "getThrower" | "getOwner") {
            continue;
        }
        if let Some(local) = instructions.iter().skip(index + 1).take(16)
            .find_map(compiled_local_store_index)
        {
            return Some(local);
        }
    }
    None
}

fn compiled_projectile_health_conditions(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    region_start: usize,
    damage_call_index: usize,
    attacker_local: Option<u8>,
) -> ProjectileHealthConditions {
    let mut conditions = ProjectileHealthConditions::default();
    let end = damage_call_index.min(instructions.len());
    if region_start >= end {
        return conditions;
    }
    for index in region_start..end {
        let Some((_, name, _)) = compiled_instruction_member(class, &instructions[index]) else { continue; };
        if !matches!(name.as_str(), "func_110143_aJ" | "getHealth") {
            continue;
        }
        let Some(subject_local) = index.checked_sub(1)
            .and_then(|previous| compiled_local_load_index(&instructions[previous]))
        else { continue; };
        let max_health_index = (index + 1..end.min(index + 12)).find(|candidate| {
            compiled_instruction_member(class, &instructions[*candidate])
                .is_some_and(|(_, method, _)| matches!(method.as_str(), "func_110138_aP" | "getMaxHealth"))
        });
        let Some(max_health_index) = max_health_index else { continue; };
        let compare_index = (max_health_index + 1..end.min(max_health_index + 12))
            .find(|candidate| matches!(instructions[*candidate].opcode, 0x95 | 0x96));
        let Some(compare_index) = compare_index else { continue; };
        let Some(branch) = instructions.iter().skip(compare_index + 1).take(3)
            .find(|candidate| (0x99..=0x9e).contains(&candidate.opcode))
        else { continue; };
        let Some(branch_target) = compiled_branch_target(branch) else { continue; };

        let coefficient = instructions[index + 1..max_health_index].iter().rev()
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .unwrap_or(1.0);
        let after_max = &instructions[max_health_index + 1..compare_index];
        let factor = after_max.iter().rev()
            .find_map(|candidate| compiled_instruction_number(class, candidate));
        let has_divide = after_max.iter().any(|candidate| candidate.opcode == 0x6e);
        let has_multiply = after_max.iter().any(|candidate| candidate.opcode == 0x6a);
        let fraction = match (has_divide, has_multiply, factor) {
            (true, true, Some(value)) if value > 0.0 => Some(coefficient / value),
            (true, false, Some(value)) if value > 0.0 => Some(1.0 / value),
            (false, true, Some(value)) => Some(coefficient * value),
            _ => None,
        }.filter(|value| value.is_finite() && (0.0..=2.0).contains(value));
        let Some(fraction) = fraction else { continue; };

        let branch_skips_damage = branch_target > instructions[damage_call_index].offset;
        let minimum_threshold = match branch.opcode {
            0x9b | 0x9e => branch_skips_damage,
            0x9c | 0x9d => !branch_skips_damage,
            _ => continue,
        };
        if attacker_local == Some(subject_local) {
            if minimum_threshold {
                conditions.attacker_health_min_fraction = Some(fraction as f32);
            } else {
                conditions.attacker_health_max_fraction = Some(fraction as f32);
            }
        } else if minimum_threshold {
            conditions.target_health_min_fraction = Some(fraction as f32);
        } else {
            conditions.target_health_max_fraction = Some(fraction as f32);
        }
    }
    conditions
}

fn compiled_projectile_impact_rule(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    region_start: usize,
    call_index: usize,
    form: u8,
    attacker_local: Option<u8>,
) -> Option<ProjectileImpactRule> {
    let (_, call_name, descriptor) = compiled_instruction_member(class, &instructions[call_index])?;
    let conditions = compiled_projectile_health_conditions(class, instructions, region_start, call_index, attacker_local);
    if call_name == "dealMaxHealth" {
        let arguments = descriptor.split(')').next().unwrap_or("");
        if !arguments.contains('I') {
            return None;
        }
        let integer_constants = instructions[region_start..call_index].iter().enumerate()
            .filter_map(|(offset, instruction)| compiled_instruction_integer(class, instruction)
                .map(|value| (region_start + offset, value)))
            .collect::<Vec<_>>();
        if integer_constants.is_empty() {
            return None;
        }
        let has_integer_multiply = instructions[region_start..call_index]
            .iter().any(|instruction| instruction.opcode == 0x68);
        let (divisor_index, divisor, integer_multiplier) =
            if arguments.contains('F') && has_integer_multiply && integer_constants.len() >= 2 {
                let divisor = integer_constants[integer_constants.len() - 2];
                let multiplier = integer_constants[integer_constants.len() - 1];
                (divisor.0, divisor.1, Some(multiplier.1 as f32))
            } else {
                let divisor = *integer_constants.last()?;
                (divisor.0, divisor.1, None)
            };
        if divisor <= 0 {
            return None;
        }
        let float_multiplier = if arguments.contains('F') && integer_multiplier.is_none() {
            instructions[divisor_index + 1..call_index].iter().rev()
                .find_map(|instruction| compiled_instruction_float(class, instruction))
        } else {
            None
        };
        let multiplier = integer_multiplier.or(float_multiplier).unwrap_or(1.0);
        if !multiplier.is_finite() || multiplier < 0.0 || multiplier > 1000.0 {
            return None;
        }
        let mut damage_classes = Vec::new();
        for instruction in instructions[region_start..call_index].iter().rev().take(12) {
            let Some(value) = compiled_instruction_string(class, instruction) else { continue; };
            if !matches!(value.as_str(), "empty_data" | "essence")
                && !value.trim().is_empty() && !damage_classes.contains(&value)
            {
                damage_classes.push(value);
            }
        }
        damage_classes.reverse();
        return Some(ProjectileImpactRule {
            form, divisor: divisor as u32, multiplier,
            true_damage_multiplier: None, upgraded_true_damage_multiplier: None,
            damage_classes,
            attacker_min_fraction: conditions.attacker_health_min_fraction,
            attacker_max_fraction: conditions.attacker_health_max_fraction,
            target_min_fraction: conditions.target_health_min_fraction,
            target_max_fraction: conditions.target_health_max_fraction,
            target_effect: None, target_effect_required: None,
            consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
    }
    if call_name == "dealTrueDamage" {
        let has_max_health = instructions[region_start..call_index].iter().any(|candidate| {
            compiled_instruction_member(class, candidate).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_110138_aP" | "getMaxHealth")
            })
        });
        if !has_max_health || !descriptor.contains('F') {
            return None;
        }
        let multiplier = instructions[region_start..call_index].iter().rev()
            .find_map(|candidate| compiled_instruction_float(class, candidate))
            .unwrap_or(1.0);
        if !multiplier.is_finite() || multiplier <= 0.0 || multiplier > 10.0 {
            return None;
        }
        let mut damage_classes = Vec::new();
        for candidate in instructions[region_start..call_index].iter().rev().take(10) {
            let Some(value) = compiled_instruction_string(class, candidate) else { continue; };
            if !matches!(value.as_str(), "empty_data" | "essence")
                && !value.trim().is_empty() && !damage_classes.contains(&value)
            {
                damage_classes.push(value);
            }
        }
        damage_classes.reverse();
        return Some(ProjectileImpactRule {
            form, divisor: 1, multiplier: 1.0,
            true_damage_multiplier: Some(multiplier),
            upgraded_true_damage_multiplier: None, damage_classes,
            attacker_min_fraction: conditions.attacker_health_min_fraction,
            attacker_max_fraction: conditions.attacker_health_max_fraction,
            target_min_fraction: conditions.target_health_min_fraction,
            target_max_fraction: conditions.target_health_max_fraction,
            target_effect: None, target_effect_required: None,
            consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
    }
    None
}

fn compiled_projectile_form_impact_rules(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<Vec<ProjectileImpactRule>> {
    let switch_index = instructions.iter().enumerate().find_map(|(index, instruction)| {
        if !matches!(instruction.opcode, 0xaa | 0xab) {
            return None;
        }
        let has_form_getter = instructions[..index].iter().rev().take(4).any(|candidate| {
            compiled_instruction_member(class, candidate)
                .is_some_and(|(_, name, _)| name == "getForm")
        });
        has_form_getter.then_some(index)
    })?;
    let (default_target, cases) = compiled_switch_case_targets(&instructions[switch_index])?;
    if cases.is_empty() {
        return None;
    }
    let attacker_local = compiled_projectile_attacker_local(class, instructions);
    let mut boundaries = cases.iter().map(|(_, target)| *target).collect::<Vec<_>>();
    boundaries.push(default_target);
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut rules = Vec::new();
    for (form, target) in cases {
        let end = boundaries.iter().copied().find(|boundary| *boundary > target)
            .unwrap_or_else(|| instructions.last().map(|instruction| instruction.offset + 1).unwrap_or(target));
        let start_index = instructions.iter().position(|instruction| instruction.offset == target)?;
        let end_index = instructions.iter().position(|instruction| instruction.offset >= end)
            .unwrap_or(instructions.len());
        for call_index in start_index..end_index {
            let Some((_, method, _)) = compiled_instruction_member(class, &instructions[call_index]) else { continue; };
            if !matches!(method.as_str(), "dealMaxHealth" | "dealTrueDamage") {
                continue;
            }
            if let Some(rule) = compiled_projectile_impact_rule(
                class, instructions, start_index, call_index, form, attacker_local
            ) {
                rules.push(rule);
            }
        }
    }
    (!rules.is_empty()).then_some(rules)
}

fn compiled_projectile_split_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileSplitProfile> {
    let split_field = class.fields.iter().any(|field| {
        field.descriptor == "Z" && field.name.to_ascii_lowercase().contains("split")
    });
    if !split_field || !class.methods.iter().any(|method| method.name == "setSplitting") {
        return None;
    }
    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let code = tick.code.as_ref()?;
    let instructions = crate::bytecode::decode_instructions(&code.code).ok()?;
    let refs = instructions.iter()
        .filter_map(|instruction| compiled_instruction_member(class, instruction))
        .collect::<Vec<_>>();
    if !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "setThrower" | "setOwner"))
        || !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "func_70186_c" | "setThrowableHeading" | "shoot"))
        || !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "func_72838_d" | "addFreshEntity" | "spawnEntity"))
    {
        return None;
    }

    let ticks_field = instructions.iter().position(|instruction| {
        instruction.opcode == 0xb4
            && compiled_instruction_member(class, instruction).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount")
            })
    })?;
    let delay_ticks = instructions.iter().skip(ticks_field + 1).take(4)
        .find_map(|instruction| projectile_instruction_integer(class, instruction))
        .filter(|value| (1..=1200).contains(value))?;

    // Match the integer comparison immediately preceding construction of a
    // child of this projectile. Earlier tick loops can be particle loops.
    let mut child_count = None;
    for (new_index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xbb { continue; }
        let Some(bytes) = instruction.operands.get(0..2) else { continue };
        let class_index = u16::from_be_bytes([bytes[0], bytes[1]]);
        if class.class_name(class_index) != class.this_name() { continue; }
        let start = new_index.saturating_sub(8);
        for compare_index in (start..new_index).rev() {
            if !(0x9f..=0xa4).contains(&instructions[compare_index].opcode) { continue; }
            if let Some(count) = compare_index.checked_sub(1)
                .and_then(|index| projectile_instruction_integer(class, &instructions[index]))
            {
                if (1..=256).contains(&count) {
                    child_count = Some(count);
                }
            }
            break;
        }
        if child_count.is_some() { break; }
    }
    let child_count = child_count?;
    let numbers = instructions.iter()
        .filter_map(|instruction| compiled_instruction_number(class, instruction))
        .collect::<Vec<_>>();
    let child_velocity = numbers.iter().copied()
        .find(|value| (0.05..=16.0).contains(value))? as f32;
    let child_inaccuracy = numbers.iter().copied()
        .find(|value| (*value as f32) > child_velocity + 0.01 && *value <= 64.0)? as f32;
    let sound_id = refs.iter()
        .find(|(owner, _, _)| owner.ends_with("/SoundInit") || owner.ends_with(".SoundInit"))
        .and_then(|(_, field, _)| entity_sound_id(field));

    Some(ProjectileSplitProfile {
        delay_ticks: delay_ticks as u32,
        child_count: child_count as u32,
        child_velocity,
        child_inaccuracy,
        sound_id,
        sound_volume: 1.5,
        sound_pitch: 1.0,
    })
}

fn compiled_projectile_impact_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileImpactProfile> {
    let split_behavior = compiled_projectile_split_profile(class);
    let hit = class.methods.iter().find(|method| matches!(method.name.as_str(), "func_70184_a" | "onHit"))?;
    let code = hit.code.as_ref()?;
    let instructions = crate::bytecode::decode_instructions(&code.code).ok()?;
    let area_radius = instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "func_72872_a" | "getEntitiesWithinAABB" | "getEntitiesOfClass") {
            return None;
        }
        instructions[..index].iter().rev().take(10)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > 0.1 && *value <= 128.0)
            .map(|value| value as f32)
    });

    if let Some(rules) = compiled_projectile_form_impact_rules(class, &instructions) {
        return Some(ProjectileImpactProfile {
            area_radius, rules, boost_negative_effects_on_hit: false, return_behavior: None,
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior,
    });
    }

    let attacker_local = compiled_projectile_attacker_local(class, &instructions);
    let mut rules = Vec::new();
    for call_index in instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        matches!(name.as_str(), "dealTrueDamage" | "dealMaxHealth").then_some(index)
    }) {
        if let Some(rule) = compiled_projectile_impact_rule(
            class, &instructions, 0, call_index, 0, attacker_local
        ) {
            rules.push(rule);
        }
    }
    if rules.is_empty() && split_behavior.is_none() {
        return None;
    }
    rules.dedup_by(|left, right| {
        left.form == right.form && left.divisor == right.divisor
            && left.damage_classes == right.damage_classes
            && (left.multiplier - right.multiplier).abs() < 0.0001
            && (left.true_damage_multiplier.unwrap_or(0.0)
                - right.true_damage_multiplier.unwrap_or(0.0)).abs() < 0.0001
    });
    Some(ProjectileImpactProfile {
        area_radius, rules, boost_negative_effects_on_hit: false, return_behavior: None,
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior,
    })
}

fn collect_native_projectiles(
    sources: &[ProjectileSource],
    equipment: &[EquipmentSource],
    launchable_item_ids: &BTreeSet<String>,
    effect_registry_names: &BTreeMap<String, String>,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<ProjectileRecord> {
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    let mut primary_targets = BTreeMap::<String, (usize, String)>::new();
    for item in equipment {
        for source in sources {
            let source_class = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
            let source_offset = if !item.source_text.is_empty() {
                Regex::new(&format!(r"(?s)\bnew\s+{}\s*\(", regex::escape(source_class)))
                    .ok().and_then(|pattern| pattern.find(&item.source_text).map(|found| found.start()))
            } else { None };
            let offset = source_offset.or_else(|| compiled_class_path(class_files, &item.class_name)
                .and_then(|path| compiled_item_projectile_use_offset(path, &source.class_name)));
            if let Some(offset) = offset {
                let item_id = normalized_id(&item.registry_name);
                let entry = primary_targets.entry(item_id)
                    .or_insert((offset, source.class_name.clone()));
                if offset < entry.0 {
                    *entry = (offset, source.class_name.clone());
                }
            }
        }
    }
    for source in sources {
        let superclass = source.superclass.to_ascii_lowercase();
        let projectile_class = source.class_name.to_ascii_lowercase();
        // Arrow ancestry is the strongest signal; retain the class-name fallback for
        // decompiled mods whose intermediate projectile parent is not present.
        let is_arrow = projectile_class.contains("arrow") || [
            "entityarrow", "abstractarrow", "arrowentity", "entitytippedarrow",
            "entityspectralarrow", "tippedarrow", "spectralarrow",
        ].iter().any(|token| superclass.contains(token));
        let is_fireball = [
            "entityfireball", "entitylargefireball", "largefireball", "fireball",
        ].iter().any(|token| superclass.contains(token))
            || projectile_class.contains("fireball");
        let is_throwable = [
            "entitythrowable", "entitybasethrowable", "throwableitemprojectile",
            "throwableprojectile", "entitysnowball", "entityegg", "entityenderpearl",
        ].iter().any(|token| superclass.contains(token));
        if !is_arrow && !is_throwable && !is_fireball {
            continue;
        }
        let id = normalized_id(&source.registry_name);
        if id.is_empty() || !seen.insert(id.clone()) { continue; }

        let source_class = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
        let constructor_pattern = Regex::new(&format!(
            r"(?s)\bnew\s+{}\s*\(",
            regex::escape(source_class)
        )).expect("static projectile constructor regex");
        let mut candidates: Vec<(u8, usize, String)> = equipment.iter()
            .filter_map(|item| {
                let source_use = constructor_pattern.find(&item.source_text)
                    .map(|found| found.start())
                    .or_else(|| compiled_class_path(class_files, &item.class_name)
                        .and_then(|path| compiled_item_projectile_use_offset(path, &source.class_name)))?;
                let item_id = normalized_id(&item.registry_name);
                if item_id.is_empty() || !launchable_item_ids.contains(&item_id) {
                    return None;
                }
                let priority = if item.tool_type.is_some() { 1 } else { 2 };
                Some((priority, source_use, item_id))
            })
            .collect();
        candidates.sort_by(|left, right| {
            right.0.cmp(&left.0).then(left.1.cmp(&right.1)).then(left.2.cmp(&right.2))
        });
        candidates.dedup_by(|left, right| left.2 == right.2);

        let bound_items = candidates.iter()
            .map(|(_, _, item_id)| item_id.clone())
            .collect::<Vec<_>>();
        let primary_bound_items = candidates.iter()
            .filter(|(_, _, item_id)| {
                primary_targets.get(item_id)
                    .is_some_and(|(_, target)| target == &source.class_name)
            })
            .map(|(_, _, item_id)| item_id.clone())
            .collect::<Vec<_>>();

        let compiled_path = compiled_class_path(class_files, &source.class_name);
        let mut impact = if !source.source_text.is_empty() {
            projectile_impact_profile_with_effects(&source.source_text, effect_registry_names)
        } else { None };
        let mut return_behavior = if !source.source_text.is_empty() {
            projectile_return_profile(&source.source_text)
        } else { None };
        if let Some(path) = compiled_path {
            if let Ok(bytes) = fs::read(path) {
                if let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) {
                    if impact.is_none() {
                        impact = compiled_projectile_impact_profile(&class);
                    }
                    if return_behavior.is_none() {
                        return_behavior = compiled_projectile_return_profile(&class);
                    }
                }
            }
        }
        if compact(&source.class_name).contains("energyburst")
            && impact.as_ref().map_or(true, |profile| profile.rules.is_empty())
        {
            // EntityEnergyBurst's source hit hook is simple and stable: targets above
            // one-third health take max-health damage / 3; targets at or below it
            // take 33% true damage. Keep this contract even when decompilers rename
            // or partially omit the hit-hook bytecode/source.
            impact = Some(ProjectileImpactProfile {
                area_radius: None,
                rules: vec![
                    ProjectileImpactRule {
                        form: 0,
                        divisor: 1,
                        multiplier: 1.0,
                        true_damage_multiplier: Some(0.33),
                        upgraded_true_damage_multiplier: None,
                        damage_classes: Vec::new(),
                        attacker_min_fraction: None,
                        attacker_max_fraction: None,
                        target_min_fraction: None,
                        target_max_fraction: Some(1.0 / 3.0),
                        target_effect: None,
                        target_effect_required: None,
                        consume_target_effect: false,
                        apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
                    ProjectileImpactRule {
                        form: 0,
                        divisor: 3,
                        multiplier: 1.0,
                        true_damage_multiplier: None,
                        upgraded_true_damage_multiplier: None,
                        damage_classes: Vec::new(),
                        attacker_min_fraction: None,
                        attacker_max_fraction: None,
                        target_min_fraction: Some(1.0 / 3.0 + 0.000001),
                        target_max_fraction: None,
                        target_effect: None,
                        target_effect_required: None,
                        consume_target_effect: false,
                        apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
                ],
                boost_negative_effects_on_hit: false,
                return_behavior: None,
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior: None,
    });
        }
        if let Some(return_profile) = return_behavior {
            let profile = impact.get_or_insert_with(|| ProjectileImpactProfile {
                area_radius: None,
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior: None,
    });
            profile.return_behavior = Some(return_profile);
        }

        records.push(ProjectileRecord {
            id,
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            bound_item: primary_bound_items.first().cloned()
                .or_else(|| bound_items.first().cloned()),
            bound_items,
            primary_bound_items,
            is_arrow,
            is_fireball,
            impact,
        });
    }
    records.sort_by(|a, b| a.id.cmp(&b.id).then(a.class_name.cmp(&b.class_name)));
    records
}


fn raw_cube_item_registry_ids(
    equipment: &[EquipmentSource],
    items: &[ItemRecord],
) -> Vec<String> {
    let available: BTreeSet<String> = items.iter().map(|item| item.id.clone()).collect();
    let ids: BTreeSet<String> = equipment.iter()
        .filter(|source| {
            let class = compact(&source.class_name);
            source.element_type.eq_ignore_ascii_case("item")
                && class.contains("raw")
                && (class.contains("stone") || class.contains("gem"))
        })
        .map(|source| normalized_id(&source.registry_name))
        .filter(|id| id.starts_with("cube_") && available.contains(id))
        .filter(|id| valid_registry_name_for_cube(id))
        .collect();
    ids.into_iter().collect()
}

fn valid_registry_name_for_cube(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
}

fn entity_has_raw_cube_pickup_shape(
    graph: &crate::mod_graph::ModGraph,
    entity: &EntityMetadata,
) -> bool {
    let source_path = graph.java_files.iter()
        .find(|(name, _)| compact(name) == compact(&entity.class_name))
        .map(|(_, path)| path);
    if let Some(path) = source_path {
        if let Ok(source) = fs::read_to_string(path) {
            let lower = source.to_ascii_lowercase();
            if lower.contains("getstonenum")
                && lower.contains("setstonenum")
                && lower.contains("getstoneitem")
                && lower.contains("itemstack")
            {
                return true;
            }
        }
    }

    let Some(path) = graph.class_files.iter()
        .find(|(name, _)| compact(name) == compact(&entity.class_name))
        .map(|(_, path)| path) else {
            return false;
        };
    let Some(bytes) = read_compiled_source_bytes(&path.to_string_lossy()) else {
        return false;
    };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else {
        return false;
    };
    let methods: BTreeSet<String> = class.methods.iter()
        .map(|method| method.name.to_ascii_lowercase())
        .collect();
    methods.contains("getstonenum")
        && methods.contains("setstonenum")
        && methods.contains("getstoneitem")
}

fn raw_cube_texture_path(
    item_id: &str,
    texture_refs: &[String],
) -> Option<String> {
    let wanted = compact(item_id);
    for reference in texture_refs {
        let mut value = reference.trim().replace('\\', "/");
        if let Some((_, path)) = value.split_once(':') {
            value = path.to_owned();
        }
        let normalized = value.trim_start_matches('/');
        let Some(stem) = Path::new(normalized).file_stem()
            .and_then(|stem| stem.to_str())
            .map(compact) else { continue; };
        if stem != wanted {
            continue;
        }
        let lower = normalized.to_ascii_lowercase();
        let Some(texture_start) = lower.find("textures/") else { continue; };
        return Some(normalized[texture_start..].to_owned());
    }
    None
}

fn collect_native_raw_cube_pickups(
    graph: &crate::mod_graph::ModGraph,
    entities: &[EntityMetadata],
    equipment: &[EquipmentSource],
    items: &[ItemRecord],
) -> Vec<NativeRawCubePickupPlan> {
    let item_ids = raw_cube_item_registry_ids(equipment, items);
    if item_ids.is_empty() {
        return Vec::new();
    }
    let Some(entity) = entities.iter().find(|entity| entity_has_raw_cube_pickup_shape(graph, entity)) else {
        return Vec::new();
    };
    let Some(registration) = graph.registrations.iter().find(|registration| {
        compact(&registration.entity_class) == compact(&entity.class_name)
            && compact(&registration.model_class).contains("cube")
    }) else {
        return Vec::new();
    };

    let mut texture_paths = BTreeMap::new();
    let mut warnings = Vec::new();
    for item_id in &item_ids {
        let path = raw_cube_texture_path(item_id, &registration.texture_refs)
            .unwrap_or_else(|| {
                warnings.push(format!(
                    "The cube renderer did not expose a texture constant for '{}'; the native renderer will use textures/stone/{}.png.",
                    item_id, item_id
                ));
                format!("textures/stone/{item_id}.png")
            });
        texture_paths.insert(item_id.clone(), path);
    }
    vec![NativeRawCubePickupPlan {
        entity_registry_name: normalized_id(&entity.registry_name),
        source_entity_class: entity.class_name.clone(),
        item_ids,
        texture_paths,
        visual_scale: if registration.visual_scale.is_finite() && registration.visual_scale > 0.0 {
            registration.visual_scale.clamp(0.01, 8.0)
        } else {
            0.25
        },
        generated_as: "native variant cube entity spawned by raw gem items; synced and saved item variant; explicit right-click inventory pickup".to_owned(),
        warnings,
    }]
}

fn collect_native_entities(source: &BTreeMap<String, EntityMetadata>) -> Vec<EntityMetadata> {
    let mut entities = Vec::new();
    let mut seen_ids = BTreeSet::new();

    for metadata in source.values() {
        let class_and_parent = format!("{} {}", metadata.class_name, metadata.superclass).to_ascii_lowercase();
        if ["projectile", "arrow", "fireball", "throwable", "trident"]
            .iter().any(|token| class_and_parent.contains(token)) {
            continue;
        }

        let mut entity = metadata.clone();
        let id = normalized_id(&entity.registry_name);
        entity.registry_name = if id.is_empty() {
            slug_from_class_name(&entity.class_name)
        } else {
            id
        };
        if entity.registry_name.is_empty() || !seen_ids.insert(entity.registry_name.clone()) {
            continue;
        }
        entities.push(entity);
    }
    entities.sort_by(|a, b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    entities
}

fn slug_from_class_name(value: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                result.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
        }
    }
    if result.is_empty() { "converted_entity".to_owned() } else { result }
}

fn java_type_identifier(value: &str) -> String {
    let mut result = String::new();
    let mut capitalize = true;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(if capitalize { ch.to_ascii_uppercase() } else { ch });
            capitalize = false;
        } else {
            capitalize = true;
        }
    }
    if result.is_empty() { result = "ConvertedEntity".to_owned(); }
    if result.as_bytes()[0].is_ascii_digit() { result.insert_str(0, "Entity"); }
    result
}

fn generated_entity_class(entity: &EntityMetadata) -> String {
    format!("Converted{}", java_type_identifier(&entity.class_name))
}

fn entity_category(entity: &EntityMetadata) -> &'static str {
    let combined = format!("{} {} {}", entity.class_name, entity.superclass, entity.ai_classes.join(" "))
        .to_ascii_lowercase();
    if entity.water_mob {
        return "WATER_CREATURE";
    }
    if ["animal", "passive", "creature", "ambient", "wateranimal", "fish"]
        .iter().any(|token| combined.contains(token)) {
        if combined.contains("ambient") { "AMBIENT" }
        else if combined.contains("water") || combined.contains("fish") { "WATER_CREATURE" }
        else { "CREATURE" }
    } else {
        "MONSTER"
    }
}

fn generate_entities_java(
    package: &str,
    _mod_id: &str,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    additional_sound_ids: &BTreeSet<String>,
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.entity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.MobCategory;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModEntities {{
    public static final DeferredRegister<EntityType<?>> ENTITY_TYPES = DeferredRegister.create(Registries.ENTITY_TYPE, NeoForgeMod.MOD_ID);
    public static final DeferredRegister<SoundEvent> SOUND_EVENTS = DeferredRegister.create(Registries.SOUND_EVENT, NeoForgeMod.MOD_ID);
"#);
    let mut sound_ids = entity_sound_ids(entities);
    sound_ids.extend(additional_sound_ids.iter().cloned());
    for sound in sound_ids {
        body.push_str(&format!(
            "    public static final DeferredHolder<SoundEvent, SoundEvent> {} = SOUND_EVENTS.register(\"{sound}\", () -> SoundEvent.createVariableRangeEvent(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, \"{sound}\")));\n",
            entity_sound_field(&sound)
        ));
    }
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let category = if raw_cube_pickups.iter().any(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name)) {
            "MISC"
        } else {
            entity_category(entity)
        };
        let width = entity.width.clamp(0.1, 16.0);
        let height = entity.height.clamp(0.1, 32.0);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<EntityType<?>, EntityType<{class_name}>> {field} = ENTITY_TYPES.register("{id}", () -> EntityType.Builder.<{class_name}>of({class_name}::new, MobCategory.{category}).sized({width}F, {height}F).build("{id}"));
"#,
            id = entity.registry_name
        ));
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<EntityType<?>, EntityType<{class_name}>> {field} = ENTITY_TYPES.register("{id}", () -> EntityType.Builder.<{class_name}>of({class_name}::new, MobCategory.MISC).sized(0.25F, 0.25F).clientTrackingRange(4).updateInterval(10).build("{id}"));
"#,
            id = projectile.id
        ));
    }
    body.push_str(r#"
    private ModEntities() {}

    public static void register(IEventBus modEventBus) {
        ENTITY_TYPES.register(modEventBus);
        SOUND_EVENTS.register(modEventBus);
    }
}
"#);
    body
}

fn generate_projectile_return_methods(projectile: &ProjectileRecord) -> String {
    let Some(profile) = projectile.impact.as_ref()
        .and_then(|impact| impact.return_behavior.as_ref()) else { return String::new(); };
    let mut items = projectile.bound_items.clone();
    if items.is_empty() {
        if let Some(item) = projectile.bound_item.as_ref() { items.push(item.clone()); }
    }
    items.sort();
    items.dedup();
    let item_cases = items.iter().map(|id| {
        let field = java_field_name(id, "ITEM");
        format!("            case {} -> ModItems.{}.get();\n",
            java_string_literal(id), field)
    }).collect::<Vec<_>>().join("");
    let default_item = items.first().map(|id| {
        format!("ModItems.{}.get()", java_field_name(id, "ITEM"))
    }).unwrap_or_else(|| if projectile.is_arrow { "Items.ARROW".to_owned() } else { "Items.ENDER_PEARL".to_owned() });

    let tag = java_string_literal(&profile.item_lock_tag);
    let save_essence = profile.essence_tag.as_deref().map(|key| {
        format!("        data.putInt({}, this.getEssence());\n", java_string_literal(key))
    }).unwrap_or_default();
    let essence_methods = if profile.essence_tag.is_some() {
        r#"
    public int getEssence() {
        return this.getPersistentData().getInt("modport_essence");
    }
    public void setEssence(int essence) {
        this.getPersistentData().putInt("modport_essence", Math.max(0, essence));
    }
"#
    } else { "" };

    format!(r#"    private boolean modportReturning = false;
    private float modportReturnSpeed = {initial_speed}F;

    public void setReturnItem(String itemId) {{
        this.getPersistentData().putString("modport_return_item", itemId);
    }}

    private Item getReturnItem() {{
        return switch (this.getPersistentData().getString("modport_return_item")) {{
{item_cases}            default -> {default_item};
        }};
    }}

    private void beginReturning() {{
        this.modportReturning = true;
        this.setNoGravity(true);
        this.noPhysics = true;
        this.setDeltaMovement(0.0D, 0.0D, 0.0D);
    }}

    private void restoreReturnedStack(ItemStack stack) {{
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        data.putInt({tag}, 0);
{save_essence}        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(0));
    }}

    private void finishReturn(Player player) {{
        boolean restored = false;
        for (int slot = 0; slot < player.getInventory().getContainerSize(); slot++) {{
            ItemStack existing = player.getInventory().getItem(slot);
            if (existing.is(getReturnItem())) {{
                restoreReturnedStack(existing);
                restored = true;
                break;
            }}
        }}
        if (!restored) {{
            ItemStack returned = new ItemStack(getReturnItem());
            restoreReturnedStack(returned);
            if (!player.getInventory().add(returned)) player.drop(returned, false);
        }}
        this.discard();
    }}

    private void tickReturning() {{
        if (!(this.getOwner() instanceof Player player) || !player.isAlive()) {{
            this.discard();
            return;
        }}
        Vec3 destination = player.position().add(0.0D, player.getBbHeight() / 1.5D, 0.0D);
        Vec3 difference = destination.subtract(this.position());
        if (difference.length() <= {distance}D) {{
            finishReturn(player);
            return;
        }}
        this.setDeltaMovement(difference.normalize().scale(this.modportReturnSpeed));
        this.setNoGravity(true);
        this.noPhysics = true;
        this.modportReturnSpeed = Math.min({max_speed}F,
            this.modportReturnSpeed + {increment}F);
        this.hasImpulse = true;
    }}

    @Override
    public void tick() {{
        if (!this.level().isClientSide() && this.modportReturning) tickReturning();
        super.tick();
        if (!this.level().isClientSide()) {{
            if (!this.modportReturning && this.tickCount > {timeout}) beginReturning();
            else if (this.modportReturning && this.getOwner() instanceof Player player
                && player.isAlive()
                && player.position().add(0.0D, player.getBbHeight() / 1.5D, 0.0D)
                    .distanceTo(this.position()) <= {distance}D) finishReturn(player);
        }}
    }}
{essence_methods}"#,
        initial_speed=profile.initial_speed, max_speed=profile.maximum_speed,
        increment=profile.speed_increment, distance=profile.return_distance,
        timeout=profile.flight_timeout_ticks, tag=tag, save_essence=save_essence,
        item_cases=item_cases, default_item=default_item, essence_methods=essence_methods
    )
}

fn generate_projectile_impact_methods(projectile: &ProjectileRecord) -> String {
    let Some(profile) = projectile.impact.as_ref() else { return String::new(); };
    let finish = if profile.return_behavior.is_some() { "this.beginReturning();" } else { "this.discard();" };
    let essence_increment = if profile.return_behavior.as_ref().is_some_and(|ret| ret.essence_tag.is_some()) {
        "this.setEssence(this.getEssence() + 1);"
    } else { "" };
    let selection_patterns = profile.selection_patterns.iter()
        .map(|pattern| java_string_literal(pattern))
        .collect::<Vec<_>>().join(", ");
    let rules = profile.rules.iter().map(|rule| {
        let nullable = |value: Option<f32>| value.map(|number| format!("{number}F"))
            .unwrap_or_else(|| "null".to_owned());
        let classes = rule.damage_classes.iter()
            .map(|class| format!("\"{}\"", class.replace('\\', "").replace('"', "")))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new ImpactRule({}, {}, {}F, {}F, {}, {}, java.util.List.of({}), {}, {}, {}, {}, {}, {}, {}, {})",
            rule.form,
            rule.divisor,
            rule.multiplier,
            rule.additional_target_multiplier,
            nullable(rule.true_damage_multiplier),
            nullable(rule.upgraded_true_damage_multiplier),
            classes,
            nullable(rule.attacker_min_fraction),
            nullable(rule.attacker_max_fraction),
            nullable(rule.target_min_fraction),
            nullable(rule.target_max_fraction),
            rule.target_effect.as_ref().map(|value| java_string_literal(value))
                .unwrap_or_else(|| "null".to_owned()),
            rule.target_effect_required.map(|value| value.to_string())
                .unwrap_or_else(|| "null".to_owned()),
            rule.consume_target_effect,
            rule.apply_target_effect_duration.unwrap_or(0)
        )
    }).collect::<Vec<_>>().join(",\n");

    let has_success_actions = profile.boost_negative_effects_on_hit || profile.rules.iter().any(|rule| {
        rule.consume_target_effect || rule.apply_target_effect_duration.is_some()
    });
    let mut success_actions = String::new();
    if profile.rules.iter().any(|rule| rule.consume_target_effect) {
        success_actions.push_str("                    if (rule.consumeTargetEffect() && targetEffect != null) target.removeEffect(targetEffect);\n");
    }
    if profile.rules.iter().any(|rule| rule.apply_target_effect_duration.is_some()) {
        success_actions.push_str("                    if (rule.applyTargetEffectDuration() > 0 && targetEffect != null) target.addEffect(new MobEffectInstance(targetEffect, rule.applyTargetEffectDuration(), 0));\n");
    }
    if profile.boost_negative_effects_on_hit {
        success_actions.push_str("                    boostNegativeEffects(target);\n");
    }
    let true_damage_call = if has_success_actions {
        format!(r#"                var damageResult = CombatDamage.dealTrueDamage(
                    this, target, target.getMaxHealth() * fraction, rule.damageClasses()
                );
                if (damageResult.didSuccessfulHit()) {{
{success_actions}                }}"#)
    } else {
        "                CombatDamage.dealTrueDamage(this, target, target.getMaxHealth() * fraction, rule.damageClasses());".to_owned()
    };
    let max_health_call = if has_success_actions {
        format!(r#"                float scaledMultiplier = (rule.multiplier()
                    + rule.additionalTargetMultiplier() * additionalTargets) * (this.getUpgraded() ? 2.0F : 1.0F);
                var damageResult = rule.damageClasses().isEmpty()
                    ? CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)
                    : CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses());
                if (damageResult.didSuccessfulHit()) {{
{success_actions}                }}"#)
    } else {
        "                float scaledMultiplier = (rule.multiplier() + rule.additionalTargetMultiplier() * additionalTargets) * (this.getUpgraded() ? 2.0F : 1.0F);\n                if (rule.damageClasses().isEmpty()) {\n                    CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier);\n                } else {\n                    CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses());\n                }".to_owned()
    };
    let boost_method = if profile.boost_negative_effects_on_hit {
        r#"
    private static void boostNegativeEffects(LivingEntity target) {
        for (MobEffectInstance effect : new ArrayList<>(target.getActiveEffects())) {
            boolean negative = effect.getEffect().value().getCategory() == MobEffectCategory.HARMFUL;
            if (!negative) {
                try {
                    Object marker = effect.getEffect().value().getClass()
                        .getMethod("negativeLostEffect").invoke(effect.getEffect().value());
                    negative = Boolean.TRUE.equals(marker);
                } catch (ReflectiveOperationException ignored) {
                    // Ordinary effects without the legacy negative marker are unchanged.
                }
            }
            if (!negative) continue;
            target.addEffect(new MobEffectInstance(
                effect.getEffect(), effect.getDuration() + 100,
                Math.min(9, effect.getAmplifier() + 1)
            ));
        }
    }
"#.to_owned()
    } else { String::new() };

    let target_filter = profile.excluded_entity_class.as_ref().map(|class_name| {
        format!("candidate -> candidate != attacker && !(candidate instanceof Converted{})",
            java_type_identifier(class_name))
    }).unwrap_or_else(|| "candidate -> candidate != attacker".to_owned());
    let on_hit = if profile.block_impact_only && profile.accumulate_pierced_targets {
        r#"    private final java.util.Map<java.util.UUID, LivingEntity> modportPiercedTargets =
        new java.util.LinkedHashMap<>();

    @Override
    public void tick() {
        super.tick();
        if (!this.level().isClientSide()) {
            for (LivingEntity target : this.level().getEntitiesOfClass(
                LivingEntity.class, this.getBoundingBox().inflate(0.5D),
                candidate -> candidate != this.getOwner())) {
                this.modportPiercedTargets.putIfAbsent(target.getUUID(), target);
            }
        }
    }

    @Override
    protected void onHit(HitResult result) {
        if (this.level().isClientSide()) return;
        if (result instanceof EntityHitResult entityHit
            && entityHit.getEntity() instanceof LivingEntity target && target != this.getOwner()) {
            this.modportPiercedTargets.putIfAbsent(target.getUUID(), target);
            return;
        }
        if (result instanceof net.minecraft.world.phys.BlockHitResult) {
            if (this.getOwner() instanceof LivingEntity attacker) {
                int additionalTargets = Math.max(0, this.modportPiercedTargets.size() - 1);
                for (LivingEntity target : this.modportPiercedTargets.values()) {
                    applyImpactRules(attacker, target, additionalTargets);
                }
            }
            this.discard();
        }
    }
"#.to_owned()
    } else if let Some(radius) = profile.area_radius {
        format!(r#"    @Override
    protected void onHit(HitResult result) {{
        super.onHit(result);
        if (this.level().isClientSide()) return;
        if (!(this.getOwner() instanceof LivingEntity attacker)) {{
            {finish}
            return;
        }}
        AABB area = this.getBoundingBox().inflate({radius}D);
        java.util.List<LivingEntity> targets = this.level().getEntitiesOfClass(
            LivingEntity.class, area, {target_filter}
        );
        int additionalTargets = Math.max(0, targets.size() - 1);
        for (LivingEntity target : targets) {{
            applyImpactRules(attacker, target, additionalTargets);
            {essence_increment}
        }}
        {finish}
    }}
"#, finish=finish, essence_increment=essence_increment, target_filter=target_filter)
    } else {
        format!(r#"    @Override
    protected void onHit(HitResult result) {{
        super.onHit(result);
        if (this.level().isClientSide()) return;
        if (!(this.getOwner() instanceof LivingEntity attacker)) {{
            {finish}
            return;
        }}
        if (result instanceof EntityHitResult entityHit
            && entityHit.getEntity() instanceof LivingEntity target && target != attacker) {{
            applyImpactRules(attacker, target, 0);
            {essence_increment}
        }}
        {finish}
    }}
"#, finish=finish, essence_increment=essence_increment)
    };
    let on_hit = if projectile.is_fireball {
        on_hit
            .replace(
                "    @Override\n    protected void onHit(HitResult result) {",
                "    private void applyRecoveredImpact(HitResult result) {",
            )
            .replace("        super.onHit(result);\n", "")
    } else {
        on_hit
    };
    format!(r#"    private record ImpactRule(int form, int divisor, float multiplier, float additionalTargetMultiplier,
        Float trueDamageMultiplier, Float upgradedTrueDamageMultiplier, java.util.List<String> damageClasses,
        Float attackerMin, Float attackerMax, Float targetMin, Float targetMax,
        String targetEffect, Boolean targetEffectRequired, boolean consumeTargetEffect,
        int applyTargetEffectDuration) {{}}

    private static final java.util.List<String> SELECTION_PATTERNS = java.util.List.of({selection_patterns});
    private static final java.util.List<ImpactRule> IMPACT_RULES = java.util.List.of(
{rules}
    );

    private void applyImpactRules(LivingEntity attacker, LivingEntity target, int additionalTargets) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F ? 0.0F
            : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F ? 0.0F
            : target.getHealth() / target.getMaxHealth();
        for (ImpactRule rule : IMPACT_RULES) {{
            if (!SELECTION_PATTERNS.isEmpty()) {{
                int selectedGroup = this.getWeaponForm();
                String targetName = target.getName().getString().toLowerCase(java.util.Locale.ROOT);
                if (selectedGroup < 0 || selectedGroup >= SELECTION_PATTERNS.size()
                    || targetName.isEmpty()
                    || !targetName.substring(0, 1).matches(SELECTION_PATTERNS.get(selectedGroup))) continue;
            }}
            if (rule.form() != this.getWeaponForm()) continue;
            if (rule.attackerMin() != null && attackerRatio < rule.attackerMin()) continue;
            if (rule.attackerMax() != null && attackerRatio > rule.attackerMax()) continue;
            if (rule.targetMin() != null && targetRatio < rule.targetMin()) continue;
            if (rule.targetMax() != null && targetRatio > rule.targetMax()) continue;
            net.minecraft.core.Holder<net.minecraft.world.effect.MobEffect> targetEffect = null;
            if (rule.targetEffect() != null) {{
                var effectHolder = net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.getHolder(
                    net.minecraft.resources.ResourceLocation.parse(rule.targetEffect())
                );
                if (effectHolder.isEmpty()) continue;
                targetEffect = effectHolder.get();
            }}
            if (rule.targetEffectRequired() != null
                && (targetEffect == null || target.hasEffect(targetEffect) != rule.targetEffectRequired())) continue;
            if (rule.trueDamageMultiplier() != null) {{
                float fraction = rule.upgradedTrueDamageMultiplier() != null && this.getUpgraded()
                    ? rule.upgradedTrueDamageMultiplier() : rule.trueDamageMultiplier();
                if (rule.upgradedTrueDamageMultiplier() == null && this.getUpgraded()) fraction *= 2.0F;
{true_damage_call}
            }} else {{
{max_health_call}
            }}
        }}
    }}

{boost_method}
{on_hit}"#,
        rules=if rules.is_empty() { "        // No source-backed form rules were recovered.".to_owned() } else { rules },
        true_damage_call=true_damage_call,
        max_health_call=max_health_call,
        boost_method=boost_method,
        on_hit=on_hit
    ) + &generate_projectile_return_methods(projectile)
}

fn generate_projectile_split_methods(
    package: &str,
    projectile: &ProjectileRecord,
) -> String {
    let Some(split) = projectile.impact.as_ref().and_then(|impact| impact.split_behavior.as_ref()) else {
        return String::new();
    };
    let sound = split.sound_id.as_deref().map(|id| format!(
        "        this.level().playSound(null, this.blockPosition(), {package}.registry.ModEntities.{}.get(), net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F);\n",
        entity_sound_field(id), split.sound_volume, split.sound_pitch
    )).unwrap_or_default();
    format!(r#"    public void setSplitting() {{
        this.getPersistentData().putBoolean("modport_splitting", true);
    }}

    @Override
    public void tick() {{
        super.tick();
        if (this.level().isClientSide() || this.isRemoved()
                || !this.getPersistentData().getBoolean("modport_splitting")
                || this.tickCount < {delay} || this.getOwner() == null) return;
        net.minecraft.world.phys.Vec3 motion = this.getDeltaMovement();
        for (int childIndex = 0; childIndex < {children}; childIndex++) {{
            {class_name} child = new {class_name}(ModEntities.{entity_field}.get(), this.level());
            child.setOwner(this.getOwner());
            child.setPos(this.getX(), this.getY(), this.getZ());
            child.shoot(motion.x, motion.y, motion.z, {velocity}F, {inaccuracy}F);
            child.hasImpulse = true;
            this.level().addFreshEntity(child);
        }}
{sound}        this.discard();
    }}

"#,
        delay = split.delay_ticks,
        children = split.child_count,
        class_name = generated_projectile_class(projectile),
        entity_field = projectile_entity_field(projectile),
        velocity = split.child_velocity,
        inaccuracy = split.child_inaccuracy,
        sound = sound,
    )
}

fn generate_projectile_java(package: &str, projectile: &ProjectileRecord) -> String {
    let class_name = generated_projectile_class(projectile);
    // bound_item is the launcher/weapon that creates this entity, not the
    // projectile's rendered payload. Never display the launcher as the flying
    // projectile merely because it was the source of a constructor call.
    let class = compact(&projectile.class_name);
    let default_item = if class.contains("snowball") {
        "Items.SNOWBALL".to_owned()
    } else if class.contains("egg") {
        "Items.EGG".to_owned()
    } else if class.contains("enderpearl") {
        "Items.ENDER_PEARL".to_owned()
    } else if class.contains("experiencebottle") {
        "Items.EXPERIENCE_BOTTLE".to_owned()
    } else if class.contains("lingeringpotion") {
        "Items.LINGERING_POTION".to_owned()
    } else if class.contains("potion") {
        "Items.SPLASH_POTION".to_owned()
    } else if class.contains("fireball") || class.contains("firecharge") {
        "Items.FIRE_CHARGE".to_owned()
    } else {
        "Items.ENDER_PEARL".to_owned()
    };
    let item_import = String::new();
    let has_split_behavior = projectile.impact.as_ref().is_some_and(|impact| impact.split_behavior.is_some());
    let split_imports = if has_split_behavior {
        format!("import {package}.registry.ModEntities;\nimport net.minecraft.sounds.SoundSource;\n")
    } else {
        String::new()
    };
    let projectile_base_imports = if projectile.is_arrow {
        "import net.minecraft.world.entity.projectile.AbstractArrow;\nimport net.minecraft.world.item.ItemStack;\nimport net.minecraft.world.item.Items;\n"
    } else if projectile.is_fireball {
        "import net.minecraft.world.entity.projectile.LargeFireball;\nimport net.minecraft.world.phys.Vec3;\nimport net.minecraft.world.item.Items;\n"
    } else {
        "import net.minecraft.world.entity.projectile.ThrowableItemProjectile;\nimport net.minecraft.world.item.Items;\n"
    };
    let fireball_impact_call = if projectile.impact.is_some() {
        "        this.applyRecoveredImpact(result);\n"
    } else {
        ""
    };
    let projectile_base = if projectile.is_arrow {
        format!(r#"public final class {class_name} extends AbstractArrow {{
    public {class_name}(EntityType<? extends {class_name}> entityType, Level level) {{
        super(entityType, level);
    }}

    public {class_name}(EntityType<? extends {class_name}> entityType, LivingEntity shooter, Level level) {{
        super(entityType, shooter, level, new ItemStack(Items.ARROW), ItemStack.EMPTY);
    }}

    @Override
    protected ItemStack getDefaultPickupItem() {{
        return new ItemStack(Items.ARROW);
    }}
"#)
    } else if projectile.is_fireball {
        format!(r#"public final class {class_name} extends LargeFireball {{
    public {class_name}(EntityType<? extends {class_name}> entityType, Level level) {{
        super(entityType, level);
    }}

    private int legacyDamageDivisor;
    private int legacyExplosionPower = 4;

    public {class_name}(EntityType<? extends {class_name}> entityType, Level level,
            LivingEntity shooter, Vec3 movement, int explosionPower) {{
        this(entityType, level, shooter, movement, explosionPower, 0);
    }}

    public {class_name}(EntityType<? extends {class_name}> entityType, Level level,
            LivingEntity shooter, Vec3 movement, int explosionPower, int legacyDamageDivisor) {{
        super(level, shooter, movement, explosionPower);
        this.legacyExplosionPower = Math.max(0, explosionPower);
        this.legacyDamageDivisor = Math.max(0, legacyDamageDivisor);
    }}

    public int getLegacyDamageDivisor() {{
        return this.legacyDamageDivisor;
    }}

    @Override
    protected void onHit(HitResult result) {{
        if (this.level().isClientSide()) return;
        if (this.legacyDamageDivisor <= 0) {{
            super.onHit(result);
{fireball_impact_call}            return;
        }}
        if (result instanceof EntityHitResult entityHit) {{
            net.minecraft.world.entity.Entity target = entityHit.getEntity();
            if (!target.isRemoved()) {{
                target.hurt(this.damageSources().fireball(this, this.getOwner()), 0.5F);
                if (target instanceof LivingEntity livingTarget) {{
                    {package}.combat.CombatDamage.dealMaxHealthDamage(
                        this, livingTarget, this.legacyDamageDivisor
                    );
                }}
            }}
        }}
{fireball_impact_call}        this.level().explode(
            null, this.getX(), this.getY(), this.getZ(), this.legacyExplosionPower,
            false, net.minecraft.world.level.Level.ExplosionInteraction.NONE
        );
        this.discard();
    }}

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putInt("ModPortLegacyDamageDivisor", this.legacyDamageDivisor);
        tag.putInt("ModPortLegacyExplosionPower", this.legacyExplosionPower);
    }}

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("ModPortLegacyDamageDivisor")) {{
            this.legacyDamageDivisor = Math.max(0, tag.getInt("ModPortLegacyDamageDivisor"));
        }}
        if (tag.contains("ModPortLegacyExplosionPower")) {{
            this.legacyExplosionPower = Math.max(0, tag.getInt("ModPortLegacyExplosionPower"));
        }}
    }}
"#)
    } else {
        format!(r#"public final class {class_name} extends ThrowableItemProjectile {{
    public {class_name}(EntityType<? extends ThrowableItemProjectile> entityType, Level level) {{
        super(entityType, level);
    }}

    public {class_name}(EntityType<? extends ThrowableItemProjectile> entityType, LivingEntity shooter, Level level) {{
        super(entityType, shooter, level);
    }}

    @Override
    protected Item getDefaultItem() {{
        return {default_item};
    }}
"#)
    };
    let gravity_override = if projectile.impact.as_ref().is_some_and(|profile| profile.zero_gravity)
        && !projectile.is_arrow {
        "    @Override\n    protected double getDefaultGravity() { return 0.0D; }\n".to_owned()
    } else {
        String::new()
    };
    let impact_import = if projectile.impact.is_some() {
        let mut imports = format!("import {package}.combat.CombatDamage;\n");
        if projectile.impact.as_ref().is_some_and(|profile| profile.boost_negative_effects_on_hit) {
            imports.push_str("import java.util.ArrayList;\nimport net.minecraft.world.effect.MobEffectCategory;\nimport net.minecraft.world.effect.MobEffectInstance;\n");
        } else if projectile.impact.as_ref().is_some_and(|profile| profile.rules.iter().any(|rule| rule.apply_target_effect_duration.is_some())) {
            imports.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
        }
        if projectile.impact.as_ref().is_some_and(|profile| profile.return_behavior.is_some()) {
            imports.push_str(&format!("import {package}.registry.ModItems;\n"));
            imports.push_str("import net.minecraft.nbt.CompoundTag;\nimport net.minecraft.core.component.DataComponents;\nimport net.minecraft.world.item.component.CustomData;\nimport net.minecraft.world.item.component.CustomModelData;\nimport net.minecraft.world.item.ItemStack;\nimport net.minecraft.world.item.Items;\nimport net.minecraft.world.phys.Vec3;\n");
        }
        imports
    } else {
        String::new()
    };
    format!(r#"package {package}.entity;

{item_import}{impact_import}{split_imports}import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
{projectile_base_imports}import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.Level;

{projectile_base}
{gravity_override}    public void setWeaponForm(int form) {{
        this.getPersistentData().putInt("modport_weapon_form", form);
    }}

    public int getWeaponForm() {{
        return this.getPersistentData().getInt("modport_weapon_form");
    }}

    public void setUpgraded() {{
        this.getPersistentData().putBoolean("modport_upgraded", true);
    }}

    public boolean getUpgraded() {{
        return this.getPersistentData().getBoolean("modport_upgraded");
    }}

{impact_methods}
{split_methods}}}
"#,
        impact_methods=generate_projectile_impact_methods(projectile),
        split_imports=split_imports,
        split_methods=generate_projectile_split_methods(package, projectile),
        projectile_base_imports=projectile_base_imports,
        projectile_base=projectile_base,
        gravity_override=gravity_override
    )
}


/// Normalize a legacy sound string ("orespawn:alo_hurt", "mob.cow.say") into a
/// lowercase 1.21 resource path. Vanilla `mob.*` names are not mod sounds.
fn entity_sound_id(raw: &str) -> Option<String> {
    if crate::legacy_sounds::vanilla_sound_constant(raw).is_some() { return None; }
    let name = raw.rsplit_once(':').map(|(_, n)| n).unwrap_or(raw).trim();
    if name.is_empty() || name.starts_with("mob.") || name.starts_with("random.") || name.starts_with("step.") {
        return None;
    }
    let cleaned: String = name.to_ascii_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/') { c } else { '_' })
        .collect();
    Some(cleaned)
}

fn entity_sound_field(sound: &str) -> String {
    java_field_name(&sound.replace(['.', '/', '-'], "_"), "SND")
}

fn legacy_sound_event_expression(package: &str, raw: &str) -> Option<String> {
    if let Some(constant) = crate::legacy_sounds::vanilla_sound_constant(raw) {
        return Some(format!(
            "{package}.registry.LegacySounds.vanilla({})",
            java_string_literal(&constant)
        ));
    }
    let sound_id = entity_sound_id(raw)?;
    Some(format!(
        "{package}.registry.ModEntities.{}.get()",
        entity_sound_field(&sound_id)
    ))
}

fn entity_sound_ids(entities: &[EntityMetadata]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in entities {
        for s in [&e.behavior.living_sound, &e.behavior.hurt_sound, &e.behavior.death_sound, &e.behavior.step_sound].into_iter().flatten() {
            if let Some(id) = entity_sound_id(s) { out.insert(id); }
        }
        for cue in &e.behavior.sound_cues {
            if let Some(id) = entity_sound_id(&cue.sound) { out.insert(id); }
        }
    }
    out
}

/// Translate explicit vanilla legacy entity class literals into their 1.21.1
/// Mojmap type. Unknown/mod-owned targets deliberately stay LivingEntity.
fn legacy_target_entity_class(name: &str) -> &'static str {
    match name.rsplit(['.', '/', '$']).next().unwrap_or(name) {
        "EntityPlayer" | "EntityPlayerMP" | "ServerPlayer" | "Player" => "net.minecraft.world.entity.player.Player.class",
        "EntityVillager" | "Villager" => "net.minecraft.world.entity.npc.Villager.class",
        "EntityAnimal" | "Animal" => "net.minecraft.world.entity.animal.Animal.class",
        "EntityMob" | "EntityMonster" | "Monster" => "net.minecraft.world.entity.monster.Monster.class",
        "EntityCreeper" | "Creeper" => "net.minecraft.world.entity.monster.Creeper.class",
        "EntityZombie" | "Zombie" => "net.minecraft.world.entity.monster.Zombie.class",
        "EntitySkeleton" | "Skeleton" => "net.minecraft.world.entity.monster.Skeleton.class",
        "EntitySpider" | "Spider" => "net.minecraft.world.entity.monster.Spider.class",
        "EntityEnderman" | "EnderMan" => "net.minecraft.world.entity.monster.EnderMan.class",
        "EntityPigZombie" | "EntityZombiePigman" | "ZombifiedPiglin" => "net.minecraft.world.entity.monster.ZombifiedPiglin.class",
        "EntityGhast" | "Ghast" => "net.minecraft.world.entity.monster.Ghast.class",
        "EntityBlaze" | "Blaze" => "net.minecraft.world.entity.monster.Blaze.class",
        "EntitySlime" | "Slime" => "net.minecraft.world.entity.monster.Slime.class",
        "EntityMagmaCube" | "MagmaCube" => "net.minecraft.world.entity.monster.MagmaCube.class",
        "EntityWitch" | "Witch" => "net.minecraft.world.entity.monster.Witch.class",
        "EntityIronGolem" | "IronGolem" => "net.minecraft.world.entity.animal.IronGolem.class",
        "EntityWolf" | "Wolf" => "net.minecraft.world.entity.animal.Wolf.class",
        "EntityOcelot" | "Ocelot" => "net.minecraft.world.entity.animal.Ocelot.class",
        "EntityHorse" | "Horse" => "net.minecraft.world.entity.animal.horse.Horse.class",
        "EntityBat" | "Bat" => "net.minecraft.world.entity.ambient.Bat.class",
        "EntitySquid" | "Squid" => "net.minecraft.world.entity.animal.Squid.class",
        "EntityCow" | "Cow" => "net.minecraft.world.entity.animal.Cow.class",
        "EntityPig" | "Pig" => "net.minecraft.world.entity.animal.Pig.class",
        "EntitySheep" | "Sheep" => "net.minecraft.world.entity.animal.Sheep.class",
        "EntityChicken" | "Chicken" => "net.minecraft.world.entity.animal.Chicken.class",
        "EntityRabbit" | "Rabbit" => "net.minecraft.world.entity.animal.Rabbit.class",
        "EntityPolarBear" | "PolarBear" => "net.minecraft.world.entity.animal.PolarBear.class",
        "EntityFox" | "Fox" => "net.minecraft.world.entity.animal.Fox.class",
        "EntityTurtle" | "Turtle" => "net.minecraft.world.entity.animal.Turtle.class",
        "EntityDolphin" | "Dolphin" => "net.minecraft.world.entity.animal.Dolphin.class",
        "EntityGuardian" | "Guardian" => "net.minecraft.world.entity.monster.Guardian.class",
        "EntityElderGuardian" | "ElderGuardian" => "net.minecraft.world.entity.monster.ElderGuardian.class",
        _ => "net.minecraft.world.entity.LivingEntity.class",
    }
}

/// Map recovered legacy Forge or Mojmap goal registrations to NeoForge 1.21.1.
/// Returns (Java expression, note); unsupported tasks remain visible as TODO comments and in analysis.
fn map_ai_task(task: &AiTask) -> (Option<String>, String) {
    let numbers: Vec<f64> = task.args.iter().filter_map(|arg| arg.parse::<f64>().ok()).collect();
    let class_arg = task.args.iter().find(|arg| {
        arg.starts_with("Entity")
            || arg.ends_with("Player")
            || arg.ends_with("Villager")
            || legacy_target_entity_class(arg) != "net.minecraft.world.entity.LivingEntity.class"
    });
    let target_class = match class_arg {
        Some(value) => legacy_target_entity_class(value),
        None => "net.minecraft.world.entity.LivingEntity.class",
    };
    let g = "net.minecraft.world.entity.ai.goal";
    let name = task.class_name.as_str();
    let lower = name.to_ascii_lowercase();
    let speed = |index: usize, default: f64| numbers.get(index).copied().unwrap_or(default);

    let expression = if task.target {
        match name {
            "EntityAIHurtByTarget" | "HurtByTargetGoal" =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            "EntityAIOwnerHurtByTarget" | "OwnerHurtByTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtByTargetGoal(this)")),
            "EntityAIOwnerHurtTarget" | "OwnerHurtTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtTargetGoal(this)")),
            // Tamed companions go after rival (untamed) members of their own kind within range.
            "MyEntityAIJealousy" if numbers.len() >= 2 =>
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, {}, true, false, rival -> ((net.minecraft.world.entity.Entity) this) instanceof net.minecraft.world.entity.TamableAnimal self && self.isTame() && !self.isOrderedToSit() && self.getOwner() != null && rival.getClass() == this.getClass() && rival instanceof net.minecraft.world.entity.TamableAnimal other && !other.isTame() && this.distanceToSqr(rival) < {:?}D)",
                    numbers[1] as i32, numbers[0] * numbers[0])),
            // Girlfriend turns on players/Boyfriends on Valentine's Day (Feb 14) unless she has "feelingBetter".
            "MyValentineTarget" => {
                let want_player = task.args.iter().any(|arg| arg.contains("EntityPlayer") || arg.contains("Player"));
                let range = numbers.first().copied().unwrap_or(16.0);
                let check = if want_player { "t instanceof net.minecraft.world.entity.player.Player".to_owned() }
                    else { "net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(t.getType()).getPath().equals(\"boyfriend\")".to_owned() };
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, 0, true, true, t -> java.time.LocalDate.now().getMonthValue() == 2 && java.time.LocalDate.now().getDayOfMonth() == 14 && {check} && this.distanceToSqr(t) < {:?}D)",
                    range * range))
            }
            "EntityAINearestAttackableTarget" | "EntityAINearestAttackableTargetOld" |
            "NearestAttackableTargetGoal" =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ if lower.contains("hurtby") =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            _ if lower.contains("nearestattackabletarget") || lower.contains("targetgoal") =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ => None,
        }
    } else {
        match name {
            "EntityAISwimming" | "FloatGoal" =>
                Some(format!("new {g}.FloatGoal(this)")),
            "EntityAIWander" | "RandomStrollGoal" =>
                Some(format!("new {g}.RandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWanderAvoidWater" | "WaterAvoidingRandomStrollGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "WaterAvoidingRandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIRandomFly" | "RandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWatchClosest" | "EntityAIWatchClosest2" | "LookAtPlayerGoal" =>
                Some(format!("new {g}.LookAtPlayerGoal(this, {target_class}, {:?}F)", speed(0, 8.0))),
            "EntityAILookAround" | "EntityAILookIdle" | "RandomLookAroundGoal" =>
                Some(format!("new {g}.RandomLookAroundGoal(this)")),
            "EntityAIPanic" | "PanicGoal" =>
                Some(format!("new {g}.PanicGoal(this, {:?}D)", speed(0, 1.25))),
            "EntityAIAttackOnCollide" | "EntityAIAttackMelee" | "MeleeAttackGoal" =>
                Some(format!("new {g}.MeleeAttackGoal(this, {:?}D, true)", speed(0, 1.0))),
            "MyEntityAIFollowOwner" | "EntityAIFollowOwner" | "FollowOwnerGoal" =>
                Some(format!("new {g}.FollowOwnerGoal(this, {:?}D, {:?}F, {:?}F)", speed(0, 1.0), speed(1, 10.0), speed(2, 2.0))),
            "EntityAIMate" | "BreedGoal" =>
                Some(format!("new {g}.BreedGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveThroughVillage" | "MoveThroughVillageGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveThroughVillageGoal(this, {:?}D, {}, 4, () -> false) : new {g}.RandomLookAroundGoal(this)",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0)),
            "EntityAIMoveIndoors" | "MoveIndoorsGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveTowardsRestrictionGoal(this, 1.0D) : new {g}.RandomLookAroundGoal(this)")),
            "EntityAITempt" | "TemptGoal" => {
                // Keep the real Items/Blocks field from source or bytecode. An unresolved
                // item is not silently replaced with an unrelated vanilla food.
                let item = task.args.iter().find_map(|arg| {
                    if arg == "Blocks.field_150328_O" || arg == "field_150328_O" {
                        return Some("minecraft:poppy".to_owned());
                    }
                    if arg.starts_with("Items.") || arg.starts_with("Blocks.") {
                        return crate::legacy_recipes::vanilla_item_for_field(arg);
                    }
                    let start = arg.find("field_")?;
                    let field: String = arg[start..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if field == "field_150328_O" { return Some("minecraft:poppy".to_owned()); }
                    crate::legacy_recipes::vanilla_item_for_field(&field)
                });
                item.map(|item| format!(
                    "new {g}.TemptGoal(this, {:?}D, net.minecraft.world.item.crafting.Ingredient.of(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?}))), {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0))
            }
            "EntityAIOpenDoor" | "OpenDoorGoal" =>
                Some(format!("new {g}.OpenDoorGoal(this, true)")),
            "EntityAIMoveTowardsRestriction" | "MoveTowardsRestrictionGoal" =>
                Some(format!("new {g}.MoveTowardsRestrictionGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveTowardsTarget" | "MoveTowardsTargetGoal" =>
                Some(format!("new {g}.MoveTowardsTargetGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(8.0) as i32)),
            "EntityAIFollowParent" | "FollowParentGoal" =>
                Some(format!("new {g}.FollowParentGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAISit" | "SitWhenOrderedToGoal" =>
                Some(format!("new {g}.SitWhenOrderedToGoal(this)")),
            "EntityAIFleeSun" | "FleeSunGoal" =>
                Some(format!("new {g}.FleeSunGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAILeapAtTarget" | "LeapAtTargetGoal" =>
                Some(format!("new {g}.LeapAtTargetGoal(this, {:?}F)", speed(0, 0.4))),
            "EntityAIAvoidEntity" | "MyEntityAIAvoidEntity" | "AvoidEntityGoal" if numbers.len() >= 3 =>
                Some(format!("new {g}.AvoidEntityGoal<>(this, {target_class}, {:?}F, {:?}D, {:?}D)",
                    numbers[0], numbers[1], numbers[2])),
            "EntityAIRandomSwimming" | "RandomSwimmingGoal" =>
                Some(format!("new {g}.RandomSwimmingGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(40.0) as i32)),
            "EatBlockGoal" =>
                Some(format!("new {g}.EatBlockGoal(this)")),
            _ if lower.contains("wander") || lower.contains("stroll") =>
                Some(format!("new {g}.RandomStrollGoal(this, 1.0D)")),
            _ if lower.contains("attack") || lower.contains("melee") =>
                Some(format!("new {g}.MeleeAttackGoal(this, 1.0D, true)")),
            _ if lower.contains("swim") =>
                Some(format!("new {g}.FloatGoal(this)")),
            _ => None,
        }
    };

    let note = match &expression {
        Some(_) if name.starts_with("EntityAI") || name.ends_with("Goal") => String::new(),
        Some(_) => format!(" // approximates custom AI {name}"),
        None => format!(" // TODO: no 1.21 equivalent mapped for {name}"),
    };
    (expression, note)
}



fn generate_raw_cube_entity_java(
    package: &str,
    entity: &EntityMetadata,
    pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let default_item = pickup.item_ids.first().cloned().unwrap_or_default();
    let mut item_cases = String::new();
    for item_id in &pickup.item_ids {
        let field = java_field_name(item_id, "ITEM");
        item_cases.push_str(&format!(
            "            case \"{item_id}\" -> new ItemStack(ModItems.{field}.get(), this.getRawCubeCount());\n"
        ));
    }
    format!(r#"package {package}.entity;

import {package}.registry.ModItems;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

public final class {class_name} extends PathfinderMob {{
    private static final EntityDataAccessor<String> RAW_CUBE_ITEM =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.STRING);
    private static final EntityDataAccessor<Integer> RAW_CUBE_COUNT =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.INT);

    public {class_name}(EntityType<? extends PathfinderMob> entityType, Level level) {{
        super(entityType, level);
        this.setNoAi(true);
        // Keep vanilla gravity so dropped raw cubes fall and settle naturally.
        this.setInvulnerable(true);
    }}

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {{
        super.defineSynchedData(builder);
        builder.define(RAW_CUBE_ITEM, "{default_item}");
        builder.define(RAW_CUBE_COUNT, 1);
    }}

    public void setRawCubeItemId(String itemId) {{
        this.entityData.set(RAW_CUBE_ITEM, itemId == null ? "{default_item}" : itemId);
    }}

    public String getRawCubeItemId() {{
        return this.entityData.get(RAW_CUBE_ITEM);
    }}

    public void setRawCubeCount(int count) {{
        this.entityData.set(RAW_CUBE_COUNT, Math.max(1, Math.min(64, count)));
    }}

    public int getRawCubeCount() {{
        return this.entityData.get(RAW_CUBE_COUNT);
    }}

    private ItemStack createRawCubeStack() {{
        return switch (this.getRawCubeItemId()) {{
{item_cases}            default -> ItemStack.EMPTY;
        }};
    }}

    @Override
    public void addAdditionalSaveData(CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putString("RawCubeItem", this.getRawCubeItemId());
        tag.putInt("RawCubeCount", this.getRawCubeCount());
    }}

    @Override
    public void readAdditionalSaveData(CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("RawCubeItem")) this.setRawCubeItemId(tag.getString("RawCubeItem"));
        if (tag.contains("RawCubeCount")) this.setRawCubeCount(tag.getInt("RawCubeCount"));
    }}

    @Override
    public InteractionResult mobInteract(Player player, InteractionHand hand) {{
        if (this.level().isClientSide) return InteractionResult.SUCCESS;
        ItemStack stack = this.createRawCubeStack();
        if (stack.isEmpty()) {{
            this.discard();
            return InteractionResult.CONSUME;
        }}
        boolean inserted = player.getInventory().add(stack);
        if (inserted || stack.isEmpty()) {{
            this.discard();
        }} else {{
            this.setRawCubeCount(stack.getCount());
        }}
        return InteractionResult.CONSUME;
    }}

    @Override
    public boolean isPickable() {{
        return !this.isRemoved();
    }}

    @Override
    protected void registerGoals() {{
        // The original pickup cube is stationary and has no AI goals.
    }}
}}
"#)
}

fn generate_raw_cube_item_java(
    package: &str,
    entity: &EntityMetadata,
    _pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let entity_field = java_field_name(&entity.registry_name, "ENTITY");
    format!(r#"package {package}.item;

import {package}.entity.{class_name};
import {package}.registry.ModEntities;
import java.util.List;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class RawCubeItem extends Item {{
    private final String rawCubeId;
    private final List<Component> legacyLore;

    public RawCubeItem(Item.Properties properties, String rawCubeId, List<Component> legacyLore) {{
        super(properties);
        this.rawCubeId = rawCubeId;
        this.legacyLore = List.copyOf(legacyLore);
    }}

    @Override
    public boolean hasCustomEntity(ItemStack stack) {{
        return true;
    }}

    @Override
    public Entity createEntity(Level level, Entity location, ItemStack stack) {{
        {class_name} cube = new {class_name}(ModEntities.{entity_field}.get(), level);
        cube.setRawCubeItemId(this.rawCubeId);
        cube.setRawCubeCount(stack.getCount());
        cube.moveTo(location.getX(), location.getY(), location.getZ(), location.getYRot(), 0.0F);
        cube.setDeltaMovement(location.getDeltaMovement());
        cube.hasImpulse = true;
        return cube;
    }}

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(this.legacyLore);
    }}
}}
"#)
}

fn generate_entity_java(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
) -> String {
    generate_entity_java_with_mutation(package, entity, raw_cube_pickup, deviant_input, false, false, false, None, None, None, None)
}

fn generate_entity_java_with_mutation(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
    has_mutation_state: bool,
    is_imax_attack_immune: bool,
    is_conditional_damage_immune: bool,
    max_attack_entity_hooks: Option<&crate::legacy_mob_interactions::LegacyMaxAttackEntityHooks>,
    mutation_attack: Option<&LegacyMutationAttackBehavior>,
    supermutation_ai: Option<&crate::legacy_mob_interactions::LegacySupermutationAiBehavior>,
    ranged_projectile: Option<&ProjectileRecord>,
) -> String {
    if let Some(pickup) = raw_cube_pickup {
        return generate_raw_cube_entity_java(package, entity, pickup);
    }
    let class_name = generated_entity_class(entity);
    let multiversal_ghost = compact(&entity.class_name).contains("multiverseghost");
    let multiversal_ghost_members = if multiversal_ghost {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<String> MODPORT_GHOST_OWNER =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.STRING);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_GHOST_POSE =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);
    private final java.util.Set<java.util.UUID> modportGhostHits = new java.util.HashSet<>();

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(MODPORT_GHOST_OWNER, "");
        builder.define(MODPORT_GHOST_POSE, 0);
    }

    public int getMultiversalPose() {
        return this.entityData.get(MODPORT_GHOST_POSE);
    }

    public String getMultiversalOwner() {
        return this.entityData.get(MODPORT_GHOST_OWNER);
    }

    @Override
    public void initializeMultiversalOwner(String ownerId, int pose) {
        this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
        this.entityData.set(MODPORT_GHOST_POSE, net.minecraft.util.Mth.clamp(pose, 0, 2));
        if (!this.level().isClientSide()) {
            this.getPersistentData().putString("modport_multiversal_owner", ownerId);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide()) return;
        net.minecraft.nbt.CompoundTag data = this.getPersistentData();
        if (this.tickCount >= 30) {
            this.discard();
            return;
        }
        String ownerId = data.getString("modport_multiversal_owner");
        if (!ownerId.isEmpty() && this.entityData.get(MODPORT_GHOST_OWNER).isEmpty()) {
            this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
            this.entityData.set(MODPORT_GHOST_POSE, this.getRandom().nextInt(3));
        }
        net.minecraft.world.phys.Vec3 motion = new net.minecraft.world.phys.Vec3(
            data.getDouble("modport_multiversal_motion_x"),
            data.getDouble("modport_multiversal_motion_y"),
            data.getDouble("modport_multiversal_motion_z")
        );
        this.setDeltaMovement(motion);
        this.hasImpulse = true;
        data.putDouble("modport_multiversal_motion_x", motion.x * 1.15D);
        data.putDouble("modport_multiversal_motion_y", motion.y * 1.15D);
        data.putDouble("modport_multiversal_motion_z", motion.z * 1.15D);
        net.minecraft.world.phys.AABB sweptBounds = this.getBoundingBox().expandTowards(motion).inflate(0.8D);
        if (ownerId.isEmpty()) return;
        java.util.UUID ownerUuid;
        try {
            ownerUuid = java.util.UUID.fromString(ownerId);
        } catch (IllegalArgumentException ignored) {
            return;
        }
        net.minecraft.world.entity.player.Player owner = this.level().getPlayerByUUID(ownerUuid);
        if (owner == null) return;
        net.minecraft.world.phys.Vec3 sweepStart = this.position().add(0.0D, this.getBbHeight() * 0.5D, 0.0D);
        net.minecraft.world.phys.Vec3 sweepEnd = sweepStart.add(motion);
        for (net.minecraft.world.entity.LivingEntity target : this.level().getEntitiesOfClass(
            net.minecraft.world.entity.LivingEntity.class, sweptBounds,
            candidate -> candidate != owner && candidate != this
        )) {
            boolean crossed = target.getBoundingBox().inflate(0.45D).clip(sweepStart, sweepEnd).isPresent();
            if (!crossed || !this.modportGhostHits.add(target.getUUID())) continue;
            PACKAGE_NAME.combat.CombatDamage.dealTrueDamage(
                owner, target, (float)(target.getMaxHealth() * 0.7D)
            );
        }
    }
"#.replace("CLASS_NAME", &class_name).replace("PACKAGE_NAME", package)
    } else {
        String::new()
    };
    let imax_attack_immune_constructor = if is_imax_attack_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_imax_attack_immune\", true);\n"
    } else {
        ""
    };
    let conditional_damage_immune_constructor = if is_conditional_damage_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_immune\", true);\n"
    } else { "" };
    let max_attack_entity_hooks_constructor = max_attack_entity_hooks.map(|hooks| {
        let mut code = String::new();
        if let Some(multiplier) = hooks.hit_effect_multiplier {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_multiplier\", {:.6}F);\n",
                multiplier
            ));
        }
        if let Some(additive) = hooks.hit_effect_additive {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_additive\", {:.6}F);\n",
                additive
            ));
        }
        if let Some(resistance) = hooks.knockback_resistance {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_knockback_resistance\", {:.6}F);\n",
                resistance
            ));
        }
        if let Some(owner_only) = hooks.conditional_damage_owner_only {
            code.push_str(&format!(
                "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_owner_only\", {});\n",
                owner_only
            ));
        }
        code
    }).unwrap_or_default();
    let ghost_interface = if multiversal_ghost {
        format!(" implements {package}.combat.RightClickTrueDamage.MultiversalGhostOwner")
    } else {
        String::new()
    };
    let ghost_constructor = if multiversal_ghost {
        "        this.setNoAi(true);\n        this.setNoGravity(true);\n        this.setInvulnerable(true);\n        this.noPhysics = true;\n".to_owned()
    } else {
        String::new()
    };
    let mutation_state = if has_mutation_state {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> LEGACY_MUTATION =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(LEGACY_MUTATION, 0);
    }

    public int getLegacyMutation() {
        return this.entityData.get(LEGACY_MUTATION);
    }

    public void setLegacyMutation(int mutation) {
        int value = net.minecraft.util.Mth.clamp(mutation, 0, 3);
        this.entityData.set(LEGACY_MUTATION, value);
        if (!this.level().isClientSide()) {
            this.getPersistentData().putInt("modport_legacy_mutation", value);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide() || this.getLegacyMutation() <= 0
                || this.getLegacyMutation() >= 3 || this.getMaxHealth() <= 0.0F) return;
        double healthRatio = this.getHealth() / this.getMaxHealth();
        int nextStage = healthRatio <= 0.33D ? 3 : healthRatio <= 0.66D ? 2 : 1;
        if (nextStage > this.getLegacyMutation()) this.setLegacyMutation(nextStage);
    }

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        tag.putInt("LegacyMutation", this.getLegacyMutation());
    }

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        this.setLegacyMutation(tag.contains("LegacyMutation")
            ? tag.getInt("LegacyMutation") : tag.getInt("modport_legacy_mutation"));
    }
"#.replace("CLASS_NAME", &class_name)
    } else { String::new() };
    let behavior = &entity.behavior;
    let ranged_delay = supermutation_ai.and_then(|ai| {
        Some((
            ai.ranged_attack_delay_base?,
            ai.ranged_attack_delay_per_mutation?,
            ai.ranged_attack_delay_default.unwrap_or(ai.ranged_attack_delay_base?),
        ))
    }).filter(|_| has_mutation_state);
    let ranged_attack_goal_members = if ranged_delay.is_some() {
        r#"
    private static final class LegacyMutableRangedAttackGoal extends net.minecraft.world.entity.ai.goal.Goal {
        private final net.minecraft.world.entity.Mob mob;
        private final java.util.function.IntSupplier attackDelay;
        private final java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack;
        private final Runnable beforeShoot;
        private final double maxDistance;
        private int attackTimer;

        private LegacyMutableRangedAttackGoal(
            net.minecraft.world.entity.Mob mob,
            java.util.function.IntSupplier attackDelay,
            double maxDistance,
            java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack,
            Runnable beforeShoot
        ) {
            this.mob = mob;
            this.attackDelay = attackDelay;
            this.maxDistance = maxDistance;
            this.attack = attack;
            this.beforeShoot = beforeShoot;
            this.setFlags(java.util.EnumSet.noneOf(net.minecraft.world.entity.ai.goal.Goal.Flag.class));
        }

        @Override
        public boolean canUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public boolean canContinueToUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public void start() {
            this.attackTimer = 0;
        }

        @Override
        public void stop() {
            this.mob.setTarget(null);
        }

        @Override
        public void tick() {
            net.minecraft.world.entity.LivingEntity target = this.mob.getTarget();
            if (target == null) return;
            int delay = Math.max(1, this.attackDelay.getAsInt());
            if (Math.sqrt(this.mob.distanceToSqr(target)) < this.maxDistance
                    && this.mob.getSensing().hasLineOfSight(target)) {
                ++this.attackTimer;
                if (this.attackTimer == delay - 10) this.beforeShoot.run();
                if (this.attackTimer == delay) {
                    this.attack.accept(target);
                    this.attackTimer = delay * -2;
                }
            } else if (this.attackTimer > 0) {
                --this.attackTimer;
            }
        }
    }

"#.to_owned()
    } else {
        String::new()
    };
    let ranged_before_shoot_method = supermutation_ai
        .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
        .and_then(|sound| legacy_sound_event_expression(package, sound))
        .map(|sound_expression| format!(
            "    private void playLegacyRangedBeforeShootSound() {{\n        net.minecraft.sounds.SoundEvent beforeSound = {sound_expression};\n        if (beforeSound != null) {{\n            float beforePitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch);\n        }}\n    }}\n",
        ))
        .unwrap_or_default();
    let ranged_attack_projectile_method = if ranged_delay.is_some() {
        let shot_sound = supermutation_ai
            .and_then(|behavior| behavior.ranged_attack_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .map(|sound_expression| format!(
                "        net.minecraft.sounds.SoundEvent shotSound = {sound_expression};\n        if (shotSound != null) {{\n            float shotPitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), shotSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, shotPitch);\n        }}\n",
            ))
            .unwrap_or_default();
        let factory_arguments = supermutation_ai
            .map(|behavior| behavior.ranged_projectile_factory_arguments.as_slice())
            .unwrap_or(&[]);
        let factory_prefix_supported = factory_arguments.len() >= 7
            && (factory_arguments[0].to_ascii_lowercase().contains("world")
                || factory_arguments[0].contains("field_70170_p"))
            && (factory_arguments[1].contains("parent") || factory_arguments[1].contains("owner"))
            && factory_arguments[2].trim() == "x"
            && factory_arguments[3].trim() == "y"
            && factory_arguments[4].trim() == "z";
        let factory_comment = if factory_arguments.is_empty() {
            "// Original projectile factory was unavailable (compiled-only or unsupported); using the generated fallback.\n".to_owned()
        } else {
            format!(
                "// Recovered source projectile factory arguments: {}\n",
                factory_arguments.join(", ").replace("*/", "* /").replace('\r', " ").replace('\n', " ")
            )
        };
        let spawn_expression = ranged_projectile
            .filter(|projectile| projectile.is_fireball && factory_prefix_supported)
            .map(|projectile| {
                let generated_class = generated_projectile_class(projectile);
                let field = projectile_entity_field(projectile);
                let power = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_explosion_power)
                    .unwrap_or(4);
                let divisor = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_damage_divisor)
                    .unwrap_or(0);
                format!(
                    "        {generated_class} projectile = new {generated_class}({package}.registry.ModEntities.{field}.get(), this.level(), this, direction, {power}, {divisor});\n"
                )
            })
            .unwrap_or_else(|| {
                "        net.minecraft.world.entity.projectile.LargeFireball projectile = new net.minecraft.world.entity.projectile.LargeFireball(this.level(), this, direction, 4);\n".to_owned()
            });
        format!(
            r#"
    private void fireLegacyRangedProjectile(net.minecraft.world.entity.LivingEntity target) {{
        if (this.level().isClientSide()) return;
        net.minecraft.world.phys.Vec3 look = this.getLookAngle();
        double spawnX = this.getX() + look.x * 4.0D;
        double spawnY = this.getY() + this.getBbHeight() / 2.0D + 0.5D;
        double spawnZ = this.getZ() + look.z * 4.0D;
        net.minecraft.world.phys.Vec3 direction = new net.minecraft.world.phys.Vec3(
            target.getX() - spawnX,
            target.getY() + target.getBbHeight() / 2.0D - spawnY,
            target.getZ() - spawnZ
        );
{shot_sound}{factory_comment}{spawn_expression}        projectile.setPos(spawnX, spawnY, spawnZ);
        this.level().addFreshEntity(projectile);
    }}
"#,
            spawn_expression = spawn_expression,
            shot_sound = shot_sound,
            factory_comment = factory_comment
        )
    } else {
        String::new()
    };
    let mutation_attack_code = mutation_attack.map(|attack| {
        if attack.deals_true_damage {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * ({base}D + {per}D * this.getLegacyMutation())));\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        } else {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealMaxHealthDamage(this, livingTarget, Math.max(1, (int)Math.round({base}D + {per}D * this.getLegacyMutation())), 1.0F);\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        }
    }).unwrap_or_default();
    let ai = entity.ai_classes.join(" ").to_ascii_lowercase();
    let has_melee = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("melee") || name.contains("attackoncollide") || name.contains("attackmelee")
    }) || ["melee", "attackoncollide", "attackmelee"].iter().any(|t| ai.contains(t));
    let has_ranged = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("ranged") || name.contains("floatattack")
            || name.contains("arrowattack") || name.contains("projectile")
    }) || ["ranged", "floatattack", "arrowattack", "projectile"].iter()
        .any(|marker| ai.contains(marker));
    let has_player_target = behavior.tasks.iter().any(|task| {
        task.target && (
            task.args.iter().any(|argument| argument == "Player" || argument == "EntityPlayer" || argument.ends_with("Player"))
            || (task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
                && !task.args.iter().any(|argument| argument.starts_with("Entity") || argument.ends_with("Player")))
        )
    });
    let has_nearest_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
    }) || ai.contains("nearestattackabletarget");
    let has_hurt_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("hurtby")
    });
    let hostile_mob = entity_category(entity) == "MONSTER";
    // Some legacy monsters inherit their attack and target selectors from
    // EntityMob/EntityDeviantMob. Those parent tasks are not repeated in every
    // concrete class, so recover a conservative melee/player-target fallback.
    let hostile_melee_fallback = hostile_mob && entity.attack_damage > 0.0
        && !has_melee && !has_ranged && ranged_delay.is_none();
    let mut goals = String::new();
    if behavior.tasks.is_empty() {
        let has_target = ["nearestattackabletarget", "hurtbytarget"].iter().any(|t| ai.contains(t))
            || has_melee || has_ranged || hostile_mob;
        let g = "net.minecraft.world.entity.ai.goal";
        goals.push_str(&format!("        this.goalSelector.addGoal(0, new {g}.FloatGoal(this));\n"));
        if has_melee || hostile_melee_fallback {
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        goals.push_str(&format!("        this.goalSelector.addGoal(5, new {g}.RandomStrollGoal(this, 1.0D));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(6, new {g}.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 8.0F));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(7, new {g}.RandomLookAroundGoal(this));\n"));
        if has_target {
            goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
        }
    } else {
        for task in &behavior.tasks {
            let (expr, note) = map_ai_task(task);
            let selector = if task.target { "targetSelector" } else { "goalSelector" };
            let expr = expr.filter(|e| {
                (!e.contains("FollowOwnerGoal") || behavior.tameable)
                    && (!e.contains("SitWhenOrderedToGoal") || behavior.tameable)
                    && (!e.contains("OwnerHurt") || behavior.tameable)
                    && (!e.contains("BreedGoal") || behavior.breedable)
                    && (!e.contains("FollowParentGoal") || behavior.breedable)
            });
            match expr {
                Some(expr) => goals.push_str(&format!("        this.{selector}.addGoal({}, {expr});{note}\n", task.priority)),
                None => goals.push_str(&format!("        //{note} (priority {}, args {:?})\n", task.priority, task.args)),
            }
        }
        if hostile_melee_fallback {
            let g = "net.minecraft.world.entity.ai.goal";
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        if has_melee || has_ranged || hostile_melee_fallback || ranged_delay.is_some() {
            let g = "net.minecraft.world.entity.ai.goal";
            if !has_hurt_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            }
            if !behavior.tameable && !has_nearest_target && !has_player_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
            }
        }
    }
    if let Some((base, per_mutation, default_delay)) = ranged_delay {
        let before_callback = if supermutation_ai
            .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .is_some() {
                "this::playLegacyRangedBeforeShootSound"
            } else {
                "() -> {}"
            };
        goals.push_str(&format!(
            "        this.goalSelector.addGoal(7, new LegacyMutableRangedAttackGoal(this, () -> {{ int mutation = Math.max(0, this.getLegacyMutation()); return mutation == 0 ? {default_delay} : Math.max(1, (int)Math.round({base}D + {per_mutation}D * mutation)); }}, 64.0D, this::fireLegacyRangedProjectile, {before_callback}));\n",
        ));
    }
    let mut sounds = String::new();
    let sound_method = |value: &Option<String>, signature: &str| -> String {
        if let Some(constant) = value.as_deref().and_then(crate::legacy_sounds::vanilla_sound_constant) {
            return format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.LegacySounds.vanilla(\"{constant}\");\n    }}\n"
            );
        }
        match value.as_deref().and_then(entity_sound_id) {
            Some(id) => format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.ModEntities.{}.get();\n    }}\n",
                entity_sound_field(&id)
            ),
            None => String::new(),
        }
    };
    sounds.push_str(&sound_method(&behavior.living_sound, "protected net.minecraft.sounds.SoundEvent getAmbientSound()"));
    sounds.push_str(&sound_method(&behavior.hurt_sound, "protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source)"));
    sounds.push_str(&sound_method(&behavior.death_sound, "protected net.minecraft.sounds.SoundEvent getDeathSound()"));
    let (movement_members, movement_ctor) = if entity.flying_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D)",
        );
        if !goals.contains("WaterAvoidingRandomFlyingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.FlyingPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.FlyingPathNavigation(this, level);
        navigation.setCanOpenDoors(false);
        navigation.setCanFloat(true);
        navigation.setCanPassDoors(true);
        return navigation;
    }

    @Override
    public boolean isNoGravity() {
        return true;
    }

    @Override
    public boolean causeFallDamage(float distance, float multiplier, net.minecraft.world.damagesource.DamageSource source) {
        return false;
    }

    @Override
    protected void checkFallDamage(double y, boolean onGround, net.minecraft.world.level.block.state.BlockState state, net.minecraft.core.BlockPos pos) {
    }
".to_owned(), "        this.moveControl = new net.minecraft.world.entity.ai.control.FlyingMoveControl(this, 20, true);\n".to_owned())
    } else if entity.water_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40)",
        );
        if !goals.contains("RandomSwimmingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation(this, level);
        navigation.setCanFloat(true);
        return navigation;
    }
".to_owned(),
"        this.moveControl = new net.minecraft.world.entity.ai.control.SmoothSwimmingMoveControl(this, 85, 10, 1.0F, 1.0F, false);\n".to_owned())
    } else { (String::new(), String::new()) };

    let supported_path_types = [
        "BLOCKED", "OPEN", "WALKABLE", "WATER", "LAVA", "DANGER_FIRE", "DAMAGE_FIRE",
        "DANGER_OTHER", "DAMAGE_OTHER", "DOOR_WOOD_CLOSED", "DOOR_IRON_CLOSED",
        "FENCE", "RAIL", "UNPASSABLE_RAIL", "POWDER_SNOW"
    ];
    let pathfinding_malus = behavior.pathfinding_malus.iter()
        .filter(|(kind, value)| supported_path_types.contains(&kind.as_str()) && value.is_finite())
        .map(|(kind, value)| format!(
            "        this.setPathfindingMalus(net.minecraft.world.level.pathfinder.PathType.{kind}, {value}F);\n"
        )).collect::<String>();

    let deviant_interaction = if let Some(trade) = deviant_input {
        let input_field = java_field_name(&trade.input_item, "ITEM");
        let output_field = java_field_name(&trade.output_item, "ITEM");
        let source = r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(
        net.minecraft.world.entity.player.Player player,
        net.minecraft.world.InteractionHand hand
    ) {
        net.minecraft.world.item.ItemStack input = player.getItemInHand(hand);
        if (this.getPersistentData().getInt("modport_legacy_mutation") >= 3
                && input.is(__INPUT_ITEM__)) {
            if (!this.level().isClientSide()) {
                this.spawnAtLocation(new net.minecraft.world.item.ItemStack(__OUTPUT_ITEM__));
                this.setLegacyMutation(1);
            }
            input.shrink(1);
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
        }
        return super.mobInteract(player, hand);
    }
"#;
        source
            .replace("__INPUT_ITEM__", &format!("{package}.registry.ModItems.{input_field}.get()"))
            .replace("__OUTPUT_ITEM__", &format!("{package}.registry.ModItems.{output_field}.get()"))
    } else {
        String::new()
    };
    let (base_import, base_class, base_members) = if behavior.tameable {
        ("net.minecraft.world.entity.TamableAnimal", "TamableAnimal", "")
    } else if behavior.breedable {
        ("net.minecraft.world.entity.animal.Animal", "Animal", "")
    } else {
        ("net.minecraft.world.entity.PathfinderMob", "PathfinderMob", "")
    };
    let _ = base_members;
    let breed_offspring = if behavior.tameable || behavior.breedable {
        let breeding_food = if behavior.breeding_items.is_empty() {
            "false".to_owned()
        } else {
            behavior.breeding_items.iter().map(|item| format!(
                "stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?})))"
            )).collect::<Vec<_>>().join(" || ")
        };
        format!(r#"
    @Override
    public boolean isFood(net.minecraft.world.item.ItemStack stack) {{
        return {breeding_food};
    }}

    @Override
    public net.minecraft.world.entity.AgeableMob getBreedOffspring(net.minecraft.server.level.ServerLevel level, net.minecraft.world.entity.AgeableMob partner) {{
        net.minecraft.world.entity.Entity child = this.getType().create(level);
        return child instanceof net.minecraft.world.entity.AgeableMob ageable ? ageable : null;
    }}
"#)
    } else { String::new() };
    let sound_cue_code = {
        let mut attack = String::new();
        let mut ambient = String::new();
        for cue in &behavior.sound_cues {
            let event = if let Some(constant) = crate::legacy_sounds::vanilla_sound_constant(&cue.sound) {
                format!("{package}.registry.LegacySounds.vanilla(\"{constant}\")")
            } else if let Some(id) = entity_sound_id(&cue.sound) {
                format!("{package}.registry.ModEntities.{}.get()", entity_sound_field(&id))
            } else { continue };
            let play = |at: &str| format!(
                "this.level().playSound(null, {at}, {event}, net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F)",
                cue.volume, cue.pitch
            );
            if cue.on_attack {
                attack.push_str(&format!(
                    "            if (this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("target.blockPosition()")
                ));
            } else {
                let guard = if cue.requires_passenger { "this.isVehicle() && " } else { "" };
                ambient.push_str(&format!(
                    "        if ({guard}this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("this.blockPosition()")
                ));
            }
        }
        let mut code = String::new();
        if !attack.is_empty() || !mutation_attack_code.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        boolean hit = super.doHurtTarget(target);
        if (!this.level().isClientSide()) {{
{mutation_attack_code}        }}
        if (hit && !this.level().isClientSide()) {{
{attack}        }}
        return hit;
    }}
"#));
        }
        if !ambient.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public void customServerAiStep() {{
        super.customServerAiStep();
{ambient}    }}
"#));
        }
        code
    };
    let taming_interaction = if behavior.tameable && !behavior.taming.is_empty() && deviant_interaction.is_empty() {
        let mut checks = String::new();
        for (token, chance) in &behavior.taming {
            if let Some(id) = crate::legacy_recipes::vanilla_item_for_field(token) {
                checks.push_str(&format!(
                    "        if (!this.isTame() && stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse(\"{id}\")))) {{\n            return this.legacyTameAttempt(player, stack, {chance});\n        }}\n"
                ));
            }
        }
        if checks.is_empty() { String::new() } else {
            format!(r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(net.minecraft.world.entity.player.Player player, net.minecraft.world.InteractionHand hand) {{
        net.minecraft.world.item.ItemStack stack = player.getItemInHand(hand);
{checks}        return super.mobInteract(player, hand);
    }}

    private net.minecraft.world.InteractionResult legacyTameAttempt(net.minecraft.world.entity.player.Player player, net.minecraft.world.item.ItemStack stack, int oneIn) {{
        if (!this.level().isClientSide()) {{
            if (this.random.nextInt(oneIn) == 0) {{
                this.tame(player);
                this.heal(this.getMaxHealth());
                this.level().broadcastEntityEvent(this, (byte) 7);
            }} else {{
                this.level().broadcastEntityEvent(this, (byte) 6);
            }}
        }}
        if (!player.getAbilities().instabuild) stack.shrink(1);
        return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
    }}
"#)
        }
    } else { String::new() };
    format!(r#"package {package}.entity;

import net.minecraft.world.entity.EntityType;
import {base_import};
import net.minecraft.world.level.Level;

public final class {class_name} extends {base_class}{ghost_interface} {{
{mutation_state}{multiversal_ghost_members}{ranged_attack_goal_members}
    public {class_name}(EntityType<? extends {base_class}> entityType, Level level) {{
        super(entityType, level);
{movement_ctor}{ghost_constructor}{imax_attack_immune_constructor}{conditional_damage_immune_constructor}{max_attack_entity_hooks_constructor}{pathfinding_malus}    }}
{movement_members}{breed_offspring}{taming_interaction}{sound_cue_code}
{deviant_interaction}{ranged_attack_projectile_method}{ranged_before_shoot_method}
    @Override
    protected void registerGoals() {{
        super.registerGoals();
{goals}    }}
{sounds}}}
"#,
        ranged_attack_goal_members = ranged_attack_goal_members,
        ghost_interface = ghost_interface,
        ranged_before_shoot_method = ranged_before_shoot_method,
        max_attack_entity_hooks_constructor = max_attack_entity_hooks_constructor,
        conditional_damage_immune_constructor = conditional_damage_immune_constructor,
    )
}

fn generate_entity_spawn_placements_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.Difficulty;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
public final class ModEntitySpawnPlacements {{
    private ModEntitySpawnPlacements() {{}}

    @SubscribeEvent
    public static void register(RegisterSpawnPlacementsEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let (placement, heightmap) = if entity.flying_mob {
            ("NO_RESTRICTIONS", "WORLD_SURFACE")
        } else if entity.water_mob {
            ("IN_WATER", "OCEAN_FLOOR")
        } else {
            ("ON_GROUND", "MOTION_BLOCKING_NO_LEAVES")
        };
        let mut conditions = vec![
            "Mob.checkMobSpawnRules(type, level, reason, pos, random)".to_owned()
        ];
        let spawn = &entity.behavior.spawn_rules;
        if spawn.reject_peaceful {
            conditions.push("level.getDifficulty() != Difficulty.PEACEFUL".to_owned());
        }
        if spawn.dimension_id == Some(0) {
            conditions.push("level.getLevel().dimension() == Level.OVERWORLD".to_owned());
        }
        if let Some(chance) = spawn.random_chance_one_in.filter(|value| *value > 0) {
            conditions.push(format!("random.nextInt({chance}) == 0"));
        }
        let predicate = conditions.join(" &&\n                ");
        body.push_str(&format!(
            "        event.register(ModEntities.{field}.get(), SpawnPlacementTypes.{placement}, Heightmap.Types.{heightmap},\n            (type, level, reason, pos, random) -> {predicate},\n            RegisterSpawnPlacementsEvent.Operation.REPLACE);\n"
        ));
    }
    body.push_str("    }\n}\n");
    body
}

fn generate_entity_attributes_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.registry.ModEntities;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.neoforged.neoforge.event.entity.EntityAttributeCreationEvent;

public final class ModEntityAttributes {{
    private ModEntityAttributes() {{}}

    public static void createAttributes(EntityAttributeCreationEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let health = entity.health.clamp(1.0, 2048.0);
        let speed = entity.movement_speed.clamp(0.0, 10.0);
        let attack = entity.attack_damage.clamp(0.0, 2048.0);
        let follow = entity.follow_range.clamp(0.0, 2048.0);
        let armor = entity.armor.clamp(0.0, 2048.0);
        body.push_str(&format!(
            r#"        event.put(ModEntities.{field}.get(), Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, {health}D)
                .add(Attributes.MOVEMENT_SPEED, {speed}D)
                .add(Attributes.ATTACK_DAMAGE, {attack}D)
                .add(Attributes.FOLLOW_RANGE, {follow}D)
                .add(Attributes.ARMOR, {armor}D)
{flying}                .build());
"#, flying = if entity.flying_mob { format!("                .add(Attributes.FLYING_SPEED, {}D)\n", speed.max(0.4)) } else { String::new() }));
    }
    body.push_str("    }\n}\n");
    body
}


fn native_projectile_sprite_model(
    class_name: &str,
    width: u32,
    height: u32,
) -> crate::model::ParsedModel {
    let height = height.max(1) as f64;
    let width = width.max(1) as f64;
    let side_y = 16.0;
    let side_x = (16.0 * width / height).clamp(6.0, 32.0);
    let cube = crate::model::Cube {
        x: -side_x / 2.0,
        y: -side_y / 2.0,
        z: -0.35,
        dx: side_x,
        dy: side_y,
        dz: 0.7,
        uv_x: 0,
        uv_y: 0,
        mirror: false,
        inflate: 0.0,
        name: "projectile_sprite".to_owned(),
    };
    let make_part = |name: &str, rotation: [f64; 3], index: usize| crate::model::Part {
        name: name.to_owned(),
        variable: name.to_owned(),
        parent_variable: "root".to_owned(),
        offset: [0.0; 3],
        rotation,
        cubes: vec![cube.clone()],
        parent: None,
        children: Vec::new(),
        source_index: index,
        source_name: name.to_owned(),
        render_instance_index: 0,
        render_instance_spec: Value::Null,
        origin: [0.0; 3],
        group_uuid: String::new(),
    };
    crate::model::ParsedModel::new(
        class_name.to_owned(),
        width as u32,
        height as u32,
        vec![
            make_part("projectile_front_back", [0.0, 0.0, 0.0], 0),
            make_part("projectile_cross_plane", [0.0, std::f64::consts::FRAC_PI_2, 0.0], 1),
        ],
        Vec::new(),
    )
}

fn write_projectile_placeholder_texture(path: &Path) -> Result<()> {
    let width = 16u32;
    let height = 16u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            let value = if (x / 4 + y / 4) % 2 == 0 { 170 } else { 85 };
            pixels[index..index + 4].copy_from_slice(&[value, value, value, 255]);
        }
    }
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    Ok(())
}

fn collect_native_projectile_models(
    graph: &crate::mod_graph::ModGraph,
    projectiles: &[ProjectileRecord],
    roots: &[PathBuf],
    resources_root: &Path,
    source_modid: &str,
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeProjectileModelSource> {
    let texture_index = crate::texture::TextureIndex::new(roots, &graph.source_roots).ok();
    let mut output = Vec::new();
    for projectile in projectiles {
        let registration = graph.registrations.iter()
            .filter(|entry| compact(&entry.entity_class) == compact(&projectile.class_name))
            .max_by_key(|entry| {
                (
                    (!entry.model_class.is_empty()) as u8,
                    (!entry.texture_refs.is_empty()) as u8,
                )
            });
        let Some(registration) = registration else { continue; };
        let mut model_class = registration.model_class.clone();
        if model_class.is_empty() {
            let renderer_path = graph.java_files.iter()
                .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
                .map(|(_, path)| path);
            if let Some(path) = renderer_path {
                if let Ok(source) = fs::read_to_string(path) {
                    let regex = crate::regex_cache::cached_regex(
                        r"(?i)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*Model[A-Za-z0-9_$]*)\s*\("
                    ).expect("static projectile renderer model regex");
                    if let Some(capture) = regex.captures(&source).and_then(|capture| capture.get(1)) {
                        model_class = capture.as_str().rsplit('.').next().unwrap_or(capture.as_str()).to_owned();
                    }
                }
            }
        }
        let source_model = if model_class.is_empty() {
            None
        } else {
            graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&model_class))
                .map(|(_, path)| path.clone())
                .or_else(|| graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&model_class))
                    .map(|(_, path)| path.clone()))
        };

        let explicit_texture = registration.texture_refs.iter().find_map(|reference| {
            let (namespace, raw) = reference.split_once(':')
                .map(|(namespace, value)| (namespace, value))
                .unwrap_or((source_modid, reference.as_str()));
            let mut relative = raw.replace('\\', "/");
            while relative.starts_with("./") { relative = relative[2..].to_owned(); }
            if let Some(rest) = relative.strip_prefix("assets/") {
                relative = rest.split_once('/').map(|(_, tail)| tail).unwrap_or(rest).to_owned();
            }
            if Path::new(&relative).extension().is_none() {
                relative.push_str(".png");
            }
            roots.iter().flat_map(|root| [
                root.join("assets").join(namespace).join(&relative),
                root.join("src/main/resources/assets").join(namespace).join(&relative),
                root.join(&relative),
            ]).find(|candidate| candidate.is_file())
        });
        let resolved_texture = explicit_texture.or_else(|| {
            source_model.as_ref().and_then(|model_path| {
                texture_index.as_ref().and_then(|index| {
                    index.resolve_set(
                        model_path, &model_class, None, 16
                    ).ok().and_then(|textures| textures.primary)
                })
            })
        });

        let generated_class = format!(
            "ConvertedProjectile{}Model", java_type_identifier(&projectile.class_name)
        );
        let parsed = if let Some(source_model) = source_model.as_ref() {
            match crate::mcreator_model::parse_model_source_with_args(
                source_model, &registration.model_args
            ) {
                Ok(model) => model,
                Err(error) => {
                    warnings.push(format!(
                        "Projectile model '{}' for '{}' could not be parsed: {error:#}",
                        model_class, projectile.class_name
                    ));
                    continue;
                }
            }
        } else if resolved_texture.is_some() {
            let (width, height) = resolved_texture.as_ref()
                .and_then(|path| png_dimensions(path))
                .unwrap_or((16, 16));
            native_projectile_sprite_model(&generated_class, width, height)
        } else {
            if !model_class.is_empty() {
                warnings.push(format!(
                    "Projectile renderer model '{}' for '{}' was not found and no texture was resolved.",
                    model_class, projectile.class_name
                ));
            }
            continue;
        };

        let legacy_class = source_model.as_ref().and_then(|source| {
            graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&model_class))
                .and_then(|(_, path)| fs::read(path).ok())
                .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
        });
        let generated = match crate::mcreator_model::generate_neoforge_entity_model_sources_with_motion(
            &parsed, &generated_class, mod_id, package, legacy_class.as_ref()
        ) {
            Ok(generated) => generated,
            Err(error) => {
                warnings.push(format!(
                    "Projectile model '{}' for '{}' could not be emitted for NeoForge: {error:#}",
                    model_class, projectile.class_name
                ));
                continue;
            }
        };

        let file_stem = normalized_id(&projectile.class_name)
            .replace('/', "_").replace('-', "_");
        let texture_relative = format!("textures/entity/projectiles/{file_stem}.png");
        let target_texture = resources_root.join("assets").join(mod_id).join(&texture_relative);
        if let Some(source_texture) = resolved_texture.as_ref() {
            if let Some(parent) = target_texture.parent() {
                if let Err(error) = fs::create_dir_all(parent) {
                    warnings.push(format!("Could not create projectile texture directory for '{}': {error}", projectile.class_name));
                    continue;
                }
            }
            if let Err(error) = fs::copy(source_texture, &target_texture) {
                warnings.push(format!("Could not copy projectile texture for '{}': {error}", projectile.class_name));
                continue;
            }
            let source_meta = PathBuf::from(format!("{}.mcmeta", source_texture.to_string_lossy()));
            if source_meta.is_file() {
                if let Err(error) = fs::copy(
                    &source_meta, PathBuf::from(format!("{}.mcmeta", target_texture.to_string_lossy()))
                ) {
                    warnings.push(format!("Could not copy projectile animation metadata for '{}': {error}", projectile.class_name));
                }
            }
        } else {
            if let Err(error) = write_projectile_placeholder_texture(&target_texture) {
                warnings.push(format!("Could not write a placeholder projectile texture for '{}': {error}", projectile.class_name));
                continue;
            }
            warnings.push(format!(
                "Projectile model '{}' for '{}' has no texture mapping; a checker texture was written so the recovered geometry remains visible.",
                model_class, projectile.class_name
            ));
        }
        output.push(NativeProjectileModelSource {
            registry_name: projectile.id.clone(),
            generated_class: generated.class_name,
            texture_path: texture_relative,
            model_java: generated.source,
            animation_java: generated.animation_source,
        });
    }
    output.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    output
}


fn collect_native_entity_models(
    graph: &crate::mod_graph::ModGraph,
    entities: &[EntityMetadata],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeEntityModelSource> {
    let mut output = Vec::new();
    for entity in entities {
        let registrations: Vec<&crate::mod_graph::RendererRegistration> = graph.registrations.iter()
            .filter(|registration| compact(&registration.entity_class) == compact(&entity.class_name))
            .collect();
        let mut recovered = false;
        for registration in registrations {
            let mut resolved_model_class = registration.model_class.clone();
            if resolved_model_class.is_empty() {
                let renderer_path = graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
                    .map(|(_, path)| path);
                if let Some(renderer_path) = renderer_path {
                    if let Ok(renderer_source) = fs::read_to_string(renderer_path) {
                        let model_reference = crate::regex_cache::cached_regex(r"(?i)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*Model[A-Za-z0-9_$]*)\s*\(")
                            .expect("static renderer model fallback regex");
                        if let Some(found) = model_reference.captures(&renderer_source)
                            .and_then(|capture| capture.get(1)) {
                            resolved_model_class = found.as_str().rsplit('.').next().unwrap_or(found.as_str()).to_owned();
                        }
                    }
                }
            }
            if resolved_model_class.is_empty() {
                // Compiled renderer: its constructor builds the model.
                let compiled_info = graph.class_files.iter()
                    .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
                    .and_then(|(_, path)| fs::read(path).ok())
                    .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
                    .map(|class| crate::mod_graph::renderer_model_info(&class));
                if let Some((Some(model), _)) = compiled_info { resolved_model_class = model; }
            }
            if resolved_model_class.is_empty() {
                warnings.push(format!(
                    "Renderer '{}' was linked to entity '{}', but no model class reference could be recovered.",
                    registration.renderer_class, entity.registry_name
                ));
                continue;
            }
            // Prefer the compiled class: only it yields the keyframe clips and the motion translation, and
            // the decompiled .java supplies identical cubes.
            let source = graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                .map(|(_, path)| path)
                .or_else(|| graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                    .map(|(_, path)| path));
            let Some(source) = source else {
                warnings.push(format!(
                    "Renderer '{}' references model '{}' for entity '{}', but that source/class file was not found.",
                    registration.renderer_class, resolved_model_class, entity.registry_name
                ));
                continue;
            };
            let parsed = match crate::mcreator_model::parse_model_source_with_args(source, &registration.model_args) {
                Ok(model) => model,
                Err(error) => {
                    warnings.push(format!(
                        "Mob model '{}' for entity '{}' was discovered but could not be parsed: {error:#}",
                        resolved_model_class, entity.registry_name
                    ));
                    continue;
                }
            };
            let generated_class = format!("{}Model", generated_entity_class(entity));
            let legacy_class = if source.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("class")) {
                fs::read(source).ok().and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
            } else {
                // A decompiled .java model supplies the cubes, but its motion code is only translated from
                // the compiled class, so look that up as well when both roots were supplied.
                graph.class_files.iter()
                    .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                    .and_then(|(_, path)| fs::read(path).ok())
                    .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
            };
            let is_raw_cube_pickup = raw_cube_pickups.iter().any(|pickup| {
                pickup.entity_registry_name == normalized_id(&entity.registry_name)
            });
            let generated_result = if is_raw_cube_pickup {
                crate::mcreator_model::generate_neoforge_static_entity_model_sources(
                    &parsed, &generated_class, mod_id, package
                )
            } else {
                crate::mcreator_model::generate_neoforge_entity_model_sources_with_motion(
                    &parsed, &generated_class, mod_id, package, legacy_class.as_ref()
                )
            };
            let generated = match generated_result {
                Ok(generated) => generated,
                Err(error) => {
                    warnings.push(format!(
                        "Mob model '{}' for entity '{}' could not be emitted as a NeoForge model: {error:#}",
                        resolved_model_class, entity.registry_name
                    ));
                    continue;
                }
            };
            let mut model_warnings = Vec::new();
            if is_raw_cube_pickup {
                model_warnings.push("Raw-cube pickup renderer is intentionally static; entity motion is gravity-driven and has no model animation.".to_owned());
            } else if generated.animation_records.is_empty() {
                model_warnings.push("No translatable keyframe animation clips were recovered; the generated model retains its recovered bind pose and any procedural root rotations.".to_owned());
            }
            let plan = NativeEntityModelPlan {
                entity_registry_name: normalized_id(&entity.registry_name),
                source_entity_class: registration.entity_class.clone(),
                source_renderer_class: registration.renderer_class.clone(),
                source_model_class: resolved_model_class.clone(),
                source_path: source.to_string_lossy().to_string(),
                generated_class: generated.class_name.clone(),
                animation_count: generated.animation_records.len(),
                part_count: generated.part_count,
                cube_count: generated.cube_count,
                warnings: model_warnings,
            };
            output.push(NativeEntityModelSource {
                plan,
                shadow_size: registration.shadow_size,
                model_java: generated.source,
                animation_java: generated.animation_source,
                mutation_texture_refs: registration.mutation_texture_refs.clone(),
            });
            recovered = true;
            break;
        }
        if !recovered && !graph.registrations.iter()
            .any(|registration| compact(&registration.entity_class) == compact(&entity.class_name)) {
            warnings.push(format!(
                "No renderer registration was found for mob '{}'; generated a generic fallback renderer.",
                entity.registry_name
            ));
        }
    }
    output.sort_by(|a, b| a.plan.entity_registry_name.cmp(&b.plan.entity_registry_name));
    output
}

fn generate_entity_renderers_java(
    package: &str,
    mod_id: &str,
    resources_root: &Path,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    renderer_registrations: &[crate::mod_graph::RendererRegistration],
) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.entity.*;
import {package}.registry.ModEntities;
"#);
    if !models.is_empty() || !projectile_models.is_empty() {
        body.push_str(&format!("import {package}.client.model.*;\n"));
    }
    body.push_str(r#"import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.ThrownItemRenderer;
import net.minecraft.client.renderer.entity.ArrowRenderer;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModEntityRenderers {
    private ModEntityRenderers() {}

    // Legacy ModelBiped textures are 64x32; the vanilla player layer expects a 64x64 skin
    // and would sample empty space for the left limbs. Fallback humanoids bake one
    // of these layers, picked from the texture's real height.
    public static final ModelLayerLocation LEGACY_BIPED_64X32 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x32"), "main");
    public static final ModelLayerLocation LEGACY_BIPED_64X64 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x64"), "main");

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(LEGACY_BIPED_64X32, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 32));
        event.registerLayerDefinition(LEGACY_BIPED_64X64, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 64));
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.plan.generated_class
        ));
    }
    for model in projectile_models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.generated_class
        ));
    }
    body.push_str("    }\n\n    @SubscribeEvent\n    public static void register(EntityRenderersEvent.RegisterRenderers event) {\n");
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let raw_pickup = raw_cube_pickups.iter()
            .find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
        let texture_path = entity_texture_from_hint(resources_root, mod_id, entity)
            .or_else(|| find_entity_texture(resources_root, mod_id, entity));
        // Never borrow the zombie/player skin for an unrelated custom entity.
        // A dedicated checker texture makes missing source skins obvious.
        let texture = texture_path.as_ref()
            .map(|path| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"))
            .unwrap_or_else(|| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"textures/entity/missing.png\")"));
        // `getTexture()` skins: resolve every candidate and pick one per entity (stable by UUID).
        let variant_paths: Vec<String> = if texture_path.is_none() {
            let root = resources_root.join("assets").join(mod_id);
            entity.behavior.texture_variants.iter().filter_map(|raw| {
                let raw = raw.replace('\\', "/");
                let name = raw.rsplit('/').next().unwrap_or(&raw).to_owned();
                let source = find_case_insensitive_file(&root, &name)
                    .or_else(|| find_case_insensitive_file(&root.join("textures/entity"), &name))?;
                stage_loose_entity_texture(&root, &source)
            }).collect::<BTreeSet<_>>().into_iter().collect()
        } else { Vec::new() };
        let texture = if let (None, Some(first)) = (texture_path.as_ref(), variant_paths.first()) {
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{first}\")")
        } else { texture };
        let texture_return = if raw_pickup.is_none() && variant_paths.len() > 1 {
            let list = variant_paths.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(", ");
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", new String[]{{{list}}}[Math.floorMod(entity.getUUID().hashCode(), {})])", variant_paths.len())
        } else if let Some(pickup) = raw_pickup {
            let default_path = pickup.texture_paths.values().next()
                .cloned().unwrap_or_else(|| "textures/stone/cube_duality.png".to_owned());
            let mut arms = String::new();
            for item_id in &pickup.item_ids {
                let path = pickup.texture_paths.get(item_id).unwrap_or(&default_path);
                arms.push_str(&format!(
                    "                    case \"{item_id}\" -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!(
                "switch (entity.getRawCubeItemId()) {{\n{arms}                    default -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{default_path}\");\n                }}"
            )
        } else {
            texture.clone()
        };
        let render_scale = raw_pickup.map(|pickup| pickup.visual_scale)
            .or(entity.behavior.render_scale)
            .filter(|scale| scale.is_finite() && *scale > 0.0)
            .unwrap_or(1.0)
            .clamp(0.01, 8.0);
        let scale_override = if (render_scale - 1.0).abs() > 1e-6 {
            format!(
                r#"
            @Override
            protected void scale({class_name} entity, PoseStack poseStack, float partialTickTime) {{
                poseStack.scale({render_scale}F, {render_scale}F, {render_scale}F);
            }}
"#)
        } else {
            String::new()
        };
        let biped_layer = match texture_path.as_ref() {
            None => "LEGACY_BIPED_64X64",
            Some(path) => match png_dimensions(&resources_root.join("assets").join(mod_id).join(path)) {
                Some((width, height)) if height >= width => "LEGACY_BIPED_64X64",
                _ => "LEGACY_BIPED_64X32",
            },
        };
        let mutation_texture_refs = models.iter()
            .find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name))
            .map(|model| &model.mutation_texture_refs)
            .filter(|references| !references.is_empty())
            .or_else(|| renderer_registrations.iter()
                .find(|registration| {
                    compact(&registration.entity_class) == compact(&entity.class_name)
                        && !registration.mutation_texture_refs.is_empty()
                })
                .map(|registration| &registration.mutation_texture_refs));
        let texture_return = if let Some(references) = mutation_texture_refs {
            let mut cases = String::new();
            for (stage, raw_path) in references {
                let raw_path = raw_path.split_once(':').map(|(_, path)| path).unwrap_or(raw_path);
                let raw_path = raw_path.trim_start_matches('/');
                let path = if raw_path.starts_with("textures/") {
                    raw_path.to_owned()
                } else {
                    format!("textures/entity/{raw_path}")
                };
                cases.push_str(&format!(
                    "                    case {stage} -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!("switch (entity.getLegacyMutation()) {{\n{cases}                    default -> {texture_return};\n                }}")
        } else {
            texture_return
        };
        if compact(&entity.class_name).contains("multiverseghost") {
            body.push_str(&format!(r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> {{
            net.minecraft.client.model.PlayerModel<{class_name}> ghostModel =
                new net.minecraft.client.model.PlayerModel<>(context.bakeLayer(net.minecraft.client.model.geom.ModelLayers.PLAYER), false) {{
                    @Override
                    public void renderToBuffer(com.mojang.blaze3d.vertex.PoseStack poseStack,
                            com.mojang.blaze3d.vertex.VertexConsumer buffer, int packedLight,
                            int packedOverlay, int color) {{
                        super.renderToBuffer(poseStack, buffer, packedLight, packedOverlay, 0x80FFFFFF);
                    }}
                    @Override
                    public void setupAnim({class_name} entity, float limbSwing, float limbSwingAmount,
                            float ageInTicks, float netHeadYaw, float headPitch) {{
                        super.setupAnim(entity, limbSwing, 0.0F, ageInTicks, netHeadYaw, headPitch);
                        switch (entity.getMultiversalPose()) {{
                            case 0 -> {{ this.rightArm.xRot = -1.1F; this.leftArm.xRot = -1.1F; }}
                            case 1 -> {{ this.rightArm.xRot = -2.3F; this.leftArm.xRot = -2.3F; }}
                            default -> {{ this.rightArm.xRot = -1.8F; this.leftArm.xRot = 0.35F; this.body.xRot = 0.12F; }}
                        }}
                    }}
                }};
            return new net.minecraft.client.renderer.entity.MobRenderer<{class_name}, net.minecraft.client.model.PlayerModel<{class_name}>>(context, ghostModel, 0.5F) {{
                {{
                    this.addLayer(new net.minecraft.client.renderer.entity.layers.ItemInHandLayer<>(
                        this, context.getItemInHandRenderer()
                    ));
                }}
                @Override
                public ResourceLocation getTextureLocation({class_name} entity) {{
                    try {{
                        java.util.UUID ownerId = java.util.UUID.fromString(entity.getMultiversalOwner());
                        var connection = net.minecraft.client.Minecraft.getInstance().getConnection();
                        var playerInfo = connection == null ? null : connection.getPlayerInfo(ownerId);
                        if (playerInfo != null) return playerInfo.getSkin().texture();
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(ownerId).texture();
                    }} catch (IllegalArgumentException ignored) {{
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(entity.getUUID()).texture();
                    }}
                }}
                @Override
                protected net.minecraft.client.renderer.RenderType getRenderType({class_name} entity,
                        boolean bodyVisible, boolean translucent, boolean glowing) {{
                    return net.minecraft.client.renderer.RenderType.entityTranslucent(this.getTextureLocation(entity));
                }}
            }};
        }});
"#, field = field, class_name = class_name));
            continue;
        }
        if let Some(model) = models.iter().find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name)) {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, {model_class}<{class_name}>>(context, new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION)), {shadow}F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#,
                model_class = model.plan.generated_class,
                shadow = model.shadow_size.clamp(0.0, 8.0),
                texture_return = texture_return,
            ));
        } else if let Some((vanilla_class, layer)) = match entity.behavior.vanilla_model.as_deref() {
            Some("ModelCow") => Some(("CowModel", "ModelLayers.COW")),
            Some("ModelPig") => Some(("PigModel", "ModelLayers.PIG")),
            Some("ModelChicken") => Some(("ChickenModel", "ModelLayers.CHICKEN")),
            Some("ModelCreeper") => Some(("CreeperModel", "ModelLayers.CREEPER")),
            Some("ModelSpider") => Some(("SpiderModel", "ModelLayers.SPIDER")),
            Some("ModelSlime") => Some(("SlimeModel", "ModelLayers.SLIME")),
            Some("ModelWitch") => Some(("WitchModel", "ModelLayers.WITCH")),
            Some("ModelBlaze") => Some(("BlazeModel", "ModelLayers.BLAZE")),
            Some("ModelGhast") => Some(("GhastModel", "ModelLayers.GHAST")),
            _ => None,
        } {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, net.minecraft.client.model.{vanilla_class}<{class_name}>>(context, new net.minecraft.client.model.{vanilla_class}<>(context.bakeLayer(net.minecraft.client.model.geom.{layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        } else {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, HumanoidModel<{class_name}>>(context, new HumanoidModel<>(context.bakeLayer({biped_layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        }
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        if let Some(model) = projectile_models.iter()
            .find(|model| model.registry_name == projectile.id) {
            let energy_burst_axis_fix = if compact(&projectile.class_name).contains("energyburst") {
                "                poseStack.mulPose(com.mojang.math.Axis.XP.rotationDegrees(90.0F));\n"
            } else {
                ""
            };
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new net.minecraft.client.renderer.entity.EntityRenderer<{class_name}>(context) {{
            private final {model_class}<{class_name}> model = new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION));
            private final ResourceLocation texture = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture_path}");

            @Override
            public void render({class_name} entity, float entityYaw, float partialTicks, PoseStack poseStack, net.minecraft.client.renderer.MultiBufferSource bufferSource, int packedLight) {{
                poseStack.pushPose();
                poseStack.mulPose(com.mojang.math.Axis.YP.rotationDegrees(net.minecraft.util.Mth.rotLerp(partialTicks, entity.yRotO, entity.getYRot()) - 90.0F));
                poseStack.mulPose(com.mojang.math.Axis.ZP.rotationDegrees(net.minecraft.util.Mth.lerp(partialTicks, entity.xRotO, entity.getXRot())));
{energy_burst_axis_fix}                this.model.setupAnim(entity, 0.0F, 0.0F, entity.tickCount + partialTicks, 0.0F, 0.0F);
                this.model.renderToBuffer(poseStack, bufferSource.getBuffer(this.model.renderType(this.texture)), packedLight, net.minecraft.client.renderer.texture.OverlayTexture.NO_OVERLAY, -1);
                poseStack.popPose();
                super.render(entity, entityYaw, partialTicks, poseStack, bufferSource, packedLight);
            }}

            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return this.texture;
            }}
        }});
"#,
                model_class = model.generated_class,
                texture_path = model.texture_path,
                energy_burst_axis_fix = energy_burst_axis_fix,
            ));
        } else if projectile.is_arrow {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new ArrowRenderer<{class_name}>(context) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return ResourceLocation.withDefaultNamespace("textures/entity/projectiles/arrow.png");
            }}
        }});
"#
            ));
        } else {
            body.push_str(&format!(
                "        event.registerEntityRenderer(ModEntities.{field}.get(), ThrownItemRenderer<{class_name}>::new);\n"
            ));
        }
    }
    body.push_str("    }\n}\n");
    body
}


/// Width and height from a PNG's IHDR chunk.
fn png_dimensions(path: &Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut header = [0u8; 24];
    fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
    if &header[..8] != b"\x89PNG\r\n\x1a\n" || &header[12..16] != b"IHDR" { return None; }
    Some((
        u32::from_be_bytes([header[16], header[17], header[18], header[19]]),
        u32::from_be_bytes([header[20], header[21], header[22], header[23]]),
    ))
}

/// Texture named by the mod's own renderer, if that file was copied into assets.
/// Legacy mods often keep mob skins loose in `assets/<modid>/` with mixed-case names, which
/// 1.21 cannot load (paths must be lowercase and normally live under `textures/`). Copy such a
/// skin to `textures/entity/<lowercase>.png` and return the new resource path.
fn stage_loose_entity_texture(namespace_root: &Path, source: &Path) -> Option<String> {
    let file_name = source.file_name()?.to_str()?.to_ascii_lowercase().replace(' ', "_");
    let relative = format!("textures/entity/{file_name}");
    let destination = namespace_root.join(&relative);
    if !destination.is_file() {
        fs::create_dir_all(destination.parent()?).ok()?;
        fs::copy(source, &destination).ok()?;
    }
    Some(relative)
}

fn find_case_insensitive_file(directory: &Path, wanted_name: &str) -> Option<PathBuf> {
    let wanted = wanted_name.to_ascii_lowercase();
    fs::read_dir(directory).ok()?.filter_map(|entry| entry.ok()).map(|entry| entry.path())
        .find(|path| path.is_file() && path.file_name().and_then(|n| n.to_str())
            .is_some_and(|name| name.to_ascii_lowercase() == wanted))
}

fn entity_texture_from_hint(resources_root: &Path, mod_id: &str, entity: &EntityMetadata) -> Option<String> {
    let hint = entity.behavior.texture_hint.as_deref()?.replace('\\', "/");
    let raw = hint.split_once(':').map(|(_, rest)| rest).unwrap_or(&hint).to_owned();
    let path = raw.to_ascii_lowercase();
    let root = resources_root.join("assets").join(mod_id);
    if root.join(&path).is_file() && path.starts_with("textures/") { return Some(path); }
    // Loose or mixed-case skin: look beside the namespace root and in legacy texture folders.
    let trimmed = raw.trim_start_matches("textures/");
    let (directory, name) = match trimmed.rsplit_once('/') {
        Some((dir, name)) => (root.join(dir), name),
        None => (root.clone(), trimmed),
    };
    let source = find_case_insensitive_file(&directory, name)
        .or_else(|| find_case_insensitive_file(&root.join("textures"), name))?;
    stage_loose_entity_texture(&root, &source)
}

fn find_entity_texture(resources_root: &Path, mod_id: &str, entity: &EntityMetadata) -> Option<String> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let texture_root = namespace_root.join("textures/entity");
    let wanted = BTreeSet::from([compact(&entity.registry_name), compact(&entity.class_name)]);
    let loose_wanted: BTreeSet<String> = wanted.iter()
        .flat_map(|stem| [stem.clone(), format!("{stem}texture"), format!("{stem}1")]).collect();
    let loose = fs::read_dir(&namespace_root).ok().and_then(|entries| {
        let mut files: Vec<PathBuf> = entries.filter_map(|entry| entry.ok()).map(|entry| entry.path())
            .filter(|path| path.is_file() && path.extension().and_then(|v| v.to_str())
                .is_some_and(|v| v.eq_ignore_ascii_case("png")))
            .filter(|path| loose_wanted.contains(&compact(path.file_stem().and_then(|v| v.to_str()).unwrap_or(""))))
            .collect();
        files.sort();
        files.into_iter().next()
    });
    if !texture_root.is_dir() {
        return loose.and_then(|path| stage_loose_entity_texture(&namespace_root, &path));
    }
    let mut paths: Vec<PathBuf> = WalkDir::new(&texture_root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("png")))
        .filter(|entry| wanted.contains(&compact(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""))))
        .map(|entry| entry.into_path()).collect();
    paths.sort();
    let Some(path) = paths.first() else {
        return loose.and_then(|path| stage_loose_entity_texture(&namespace_root, &path));
    };
    Some(path.strip_prefix(&namespace_root).ok()?.to_string_lossy().replace('\\', "/"))
}

fn generate_mod_entrypoint(
    package: &str,
    mod_id: &str,
    has_armors: bool,
    has_entities: bool,
    has_entity_registry: bool,
    has_block_entities: bool,
    has_guis: bool,
    has_fluids: bool,
    has_multi_life: bool,
    has_damage_policy_bootstrap: bool,
    has_held_item_hooks: bool,
    has_legacy_particles: bool,
    has_creative_tabs: bool,
) -> String {
    let mut body = format!(r#"package {package};

import {package}.registry.ModBlocks;
import {package}.registry.ModItems;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
"#);
    if has_entity_registry {
        body.push_str(&format!("import {package}.registry.ModEntities;\n"));
    }
    if has_block_entities {
        body.push_str(&format!("import {package}.registry.ModBlockEntities;\n"));
    }
    if has_armors {
        body.push_str(&format!("import {package}.registry.ModArmorMaterials;\n"));
    }
    if has_entities {
        body.push_str(&format!("import {package}.entity.ModEntityAttributes;\n"));
    }
    if has_guis {
        body.push_str(&format!("import {package}.registry.ModMenus;\n"));
    }
    if has_creative_tabs {
        body.push_str(&format!("import {package}.registry.ModCreativeTabs;\n"));
    }
    if has_fluids {
        body.push_str(&format!("import {package}.registry.ModFluids;\n"));
    }
    if has_multi_life {
        body.push_str(&format!("import {package}.combat.MultiLifeEvents;\n"));
    }
    if has_damage_policy_bootstrap {
        body.push_str(&format!("import {package}.combat.DamagePolicyBootstrap;\n"));
    }
    if has_held_item_hooks {
        body.push_str(&format!("import {package}.item.LegacyHeldItemEvents;\n"));
    }
    if has_legacy_particles {
        body.push_str(&format!("import {package}.combat.LegacyParticleRegistry;\n"));
    }
    body.push_str(&format!(r#"
@Mod("{mod_id}")
public final class NeoForgeMod {{
    public static final String MOD_ID = "{mod_id}";

    public NeoForgeMod(IEventBus modEventBus) {{
        ModBlocks.register(modEventBus);
"#));
    if has_fluids {
        body.push_str("        ModFluids.register(modEventBus);\n");
    }
    if has_armors {
        body.push_str("        ModArmorMaterials.register(modEventBus);\n");
    }
    body.push_str("        ModItems.register(modEventBus);\n");
    if has_creative_tabs {
        body.push_str("        ModCreativeTabs.register(modEventBus);\n");
    }
    if has_entity_registry {
        body.push_str("        ModEntities.register(modEventBus);\n");
    }
    if has_block_entities {
        body.push_str("        ModBlockEntities.register(modEventBus);\n");
    }
    if has_entities {
        body.push_str("        modEventBus.addListener(ModEntityAttributes::createAttributes);\n");
    }
    if has_guis {
        body.push_str("        ModMenus.register(modEventBus);\n");
    }
    if has_multi_life {
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(MultiLifeEvents::onLivingDeath);\n");
    }
    if has_damage_policy_bootstrap {
        body.push_str("        DamagePolicyBootstrap.register();\n");
    }
    if has_held_item_hooks {
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(LegacyHeldItemEvents::onPlayerTick);\n");
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(LegacyHeldItemEvents::onEntityTick);\n");
    }
    if has_legacy_particles {
        body.push_str("        LegacyParticleRegistry.register(modEventBus);\n");
    }
    body.push_str("    }\n}\n");
    body
}


fn generate_mod_fluids_java(package: &str, mod_id: &str, fluids: &[NativeFluidSource]) -> String {
    let mut body = format!(r#"package {package}.registry;

import net.minecraft.core.registries.Registries;
import net.minecraft.world.item.BucketItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.fluids.BaseFlowingFluid;
import net.neoforged.neoforge.fluids.FluidType;
import net.neoforged.neoforge.registries.DeferredBlock;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;
import net.neoforged.neoforge.registries.NeoForgeRegistries;

import {package}.NeoForgeMod;

public final class ModFluids {{
    public static final DeferredRegister<FluidType> FLUID_TYPES =
        DeferredRegister.create(NeoForgeRegistries.FLUID_TYPES, NeoForgeMod.MOD_ID);
    public static final DeferredRegister<Fluid> FLUIDS =
        DeferredRegister.create(Registries.FLUID, NeoForgeMod.MOD_ID);
    public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(NeoForgeMod.MOD_ID);
    public static final DeferredRegister.Items ITEMS = DeferredRegister.createItems(NeoForgeMod.MOD_ID);
"#);
    for fluid in fluids {
        let type_field = java_field_name(&fluid.registry_name, "FLUID_TYPE");
        let source_field = java_field_name(&fluid.registry_name, "FLUID");
        let flowing_field = java_field_name(&fluid.registry_name, "FLOWING_FLUID");
        let block_field = java_field_name(&fluid.block_registry_name, "FLUID_BLOCK");
        let bucket_field = java_field_name(&fluid.registry_name, "FLUID_BUCKET");
        let flowing_id = format!("flowing_{}", fluid.registry_name);
        body.push_str(&format!(r#"
    public static final DeferredHolder<FluidType, FluidType> {type_field};
    public static final DeferredHolder<Fluid, BaseFlowingFluid.Source> {source_field};
    public static final DeferredHolder<Fluid, BaseFlowingFluid.Flowing> {flowing_field};
    public static final DeferredBlock<LiquidBlock> {block_field};
    public static final DeferredItem<BucketItem> {bucket_field};
    public static final BaseFlowingFluid.Properties {properties_field};

    static {{
        {type_field} = FLUID_TYPES.register("{fluid_id}", () -> new FluidType(
            FluidType.Properties.create()
                .descriptionId("fluid.{mod_id}.{fluid_id}")
                .canConvertToSource(true)
        ));
        {source_field} = FLUIDS.register("{fluid_id}", ModFluids::{source_factory});
        {flowing_field} = FLUIDS.register("{flowing_id}", ModFluids::{flowing_factory});
        {block_field} = BLOCKS.register("{block_id}", () -> new LiquidBlock(
            ModFluids.{source_field}.get(),
            BlockBehaviour.Properties.of()
                .mapColor(MapColor.WATER)
                .replaceable()
                .noCollission()
                .strength(100.0F)
                .pushReaction(PushReaction.DESTROY)
                .noLootTable()
        ));
        {bucket_field} = ITEMS.register("{bucket_id}", () -> new BucketItem(
            ModFluids.{source_field}.get(),
            new Item.Properties().stacksTo(1).craftRemainder(Items.BUCKET)
        ));
        {properties_field} = new BaseFlowingFluid.Properties(
            ModFluids.{type_field},
            () -> ModFluids.{source_field}.get(),
            () -> ModFluids.{flowing_field}.get()
        ).block(() -> ModFluids.{block_field}.get())
         .bucket(() -> ModFluids.{bucket_field}.get());
    }}

    private static BaseFlowingFluid.Source {source_factory}() {{
        return new BaseFlowingFluid.Source({properties_field});
    }}

    private static BaseFlowingFluid.Flowing {flowing_factory}() {{
        return new BaseFlowingFluid.Flowing({properties_field});
    }}
"#,
            properties_field = format!("{}_PROPERTIES", java_field_name(&fluid.registry_name, "FLUID")),
            source_factory = format!("createSource_{}", java_field_name(&fluid.registry_name, "FLUID")),
            flowing_factory = format!("createFlowing_{}", java_field_name(&fluid.registry_name, "FLUID")),
            fluid_id = fluid.registry_name,
            block_id = fluid.block_registry_name,
            bucket_id = fluid.bucket_registry_name,
        ));
    }
    body.push_str(r#"
    private ModFluids() {}

    public static void register(IEventBus modEventBus) {
        FLUID_TYPES.register(modEventBus);
        FLUIDS.register(modEventBus);
        BLOCKS.register(modEventBus);
        ITEMS.register(modEventBus);
    }
}
"#);
    body
}

fn generate_mod_fluid_client_java(package: &str, fluids: &[NativeFluidSource]) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.registry.ModFluids;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.extensions.common.IClientFluidTypeExtensions;
import net.neoforged.neoforge.client.extensions.common.RegisterClientExtensionsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModFluidClient {{
    private ModFluidClient() {{}}

    @SubscribeEvent
    public static void registerFluidExtensions(RegisterClientExtensionsEvent event) {{
"#);
    for fluid in fluids {
        let type_field = java_field_name(&fluid.registry_name, "FLUID_TYPE");
        body.push_str(&format!(r#"
        event.registerFluidType(new IClientFluidTypeExtensions() {{
            @Override
            public ResourceLocation getStillTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{still}");
            }}

            @Override
            public ResourceLocation getFlowingTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{flowing}");
            }}
"#,
            still = fluid.still_texture,
            flowing = fluid.flowing_texture
        ));
        if let Some(overlay) = fluid.overlay_texture.as_deref() {
            body.push_str(&format!(r#"
            @Override
            public ResourceLocation getOverlayTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{overlay}");
            }}
"#, overlay = overlay));
        }
        body.push_str(&format!(r#"
        }}, ModFluids.{type_field});
"#));
    }
    body.push_str(r#"    }
}
"#);
    body
}

fn generate_blocks_java(
    package: &str,
    mod_id: &str,
    blocks: &[BlockRecord],
    block_entities: &[NativeBlockEntityPlan],
    tool_charge_systems: &[crate::native_tool_charges::NativeToolChargePlan],
) -> String {
    let starforge_replenishment_ore_fields = tool_charge_systems.iter()
        .filter(|plan| plan.depleted_ore_registry_name.is_some())
        .flat_map(|plan| plan.replenishment_ore_registry_names.iter())
        .map(|ore| java_field_name(ore, "BLOCK"))
        .collect::<BTreeSet<_>>();
    let has_starforge_depleted_ore = tool_charge_systems.iter().any(|plan| {
        plan.depleted_ore_registry_name.as_ref().is_some_and(|depleted| {
            blocks.iter().any(|block| normalized_id(&block.id) == normalized_id(depleted))
        }) && !plan.replenishment_ore_registry_names.is_empty()
    });
    let depleted_ore_ids = tool_charge_systems.iter()
        .filter_map(|plan| plan.depleted_ore_registry_name.as_deref())
        .map(normalized_id)
        .collect::<BTreeSet<_>>();
    let starforge_random_tick_imports = if has_starforge_depleted_ore {
        "import net.minecraft.server.level.ServerLevel;\nimport net.minecraft.util.RandomSource;\n"
    } else {
        ""
    };
    let starforge_depleted_class = if has_starforge_depleted_ore && !starforge_replenishment_ore_fields.is_empty() {
        let ore_fields = starforge_replenishment_ore_fields.iter()
            .map(|field| format!("ModBlocks.{field}.get()"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(r#"    public static final class StarforgeDepletedOreBlock extends Block {{
        public StarforgeDepletedOreBlock(BlockBehaviour.Properties properties) {{
            super(properties.randomTicks());
        }}

        @Override
        public void randomTick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {{
            Block[] ores = new Block[] {{ {ore_fields} }};
            if (ores.length == 0) return;
            level.setBlock(pos, ores[random.nextInt(ores.length)].defaultBlockState(), 3);
        }}
    }}

"#, ore_fields=ore_fields)
    } else {
        String::new()
    };
    let gravity_imports = if blocks.iter().any(|block| block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false)) {
        "import net.minecraft.util.ColorRGBA;\nimport net.minecraft.world.level.block.ColoredFallingBlock;\n"
    } else {
        ""
    };
    let integer_state_imports = if blocks.iter().any(|block| block.shape == "integer_property") {
        "import net.minecraft.world.level.block.state.properties.IntegerProperty;\n"
    } else {
        ""
    };

    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.server.level.ServerPlayer;
{starforge_random_tick_imports}
import net.minecraft.world.MenuProvider;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.CropBlock;
import net.minecraft.world.level.block.EntityBlock;
import net.minecraft.world.level.block.FenceBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.WallBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityTicker;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.block.state.properties.BooleanProperty;
import net.minecraft.world.level.block.state.properties.DirectionProperty;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredBlock;
import net.neoforged.neoforge.registries.DeferredRegister;

{gravity_imports}
{integer_state_imports}
public final class ModBlocks {{
    public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(NeoForgeMod.MOD_ID);
"#);
    for block in blocks {
        let field = java_field_name(&block.id, "BLOCK");
        let hardness = block.properties.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).clamp(-1.0, 3600000.0);
        let resistance = block.properties.get("resistance").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 3600000.0);
        let friction = block.properties.get("friction").and_then(Value::as_f64).map(|value| value.clamp(0.0, 1.0));
        let speed_factor = block.properties.get("speed_factor").and_then(Value::as_f64).map(|value| value.clamp(0.0, 100.0));
        let jump_factor = block.properties.get("jump_factor").and_then(Value::as_f64).map(|value| value.clamp(0.0, 100.0));
        let light = block.properties.get("light_level").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 15.0) as u32;
        let requires_tool = block.properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false);
        let is_starforge_depleted_block = depleted_ore_ids.contains(&normalized_id(&block.id))
            && has_starforge_depleted_ore;
        let random_ticks = block.properties.get("random_ticks").and_then(Value::as_bool).unwrap_or(false)
            || is_starforge_depleted_block;
        let light_opacity = block.properties.get("light_opacity").and_then(Value::as_i64)
            .map(|value| value.clamp(0, 15));
        let sound = block.properties.get("step_sound").and_then(Value::as_str)
            .map(java_block_sound_type).unwrap_or("STONE");

        let has_gravity = block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false);
        let non_solid_model = matches!(block.shape.as_str(), "cross" | "crop");
        let no_collision = block.properties.get("no_collision").and_then(Value::as_bool)
            .unwrap_or(block.plant_like || non_solid_model);
        // Cross/crop models are alpha-cutout planes: they must not be treated
        // as an occluding full cube, even when the class name is generic.
        // Light opacity remains independent and is emitted by getLightBlock.
        let no_occlusion = block.properties.get("no_occlusion").and_then(Value::as_bool)
            .unwrap_or(block.plant_like || non_solid_model);
        let light_opacity_override = light_opacity.map(|value| format!(
            r#" {{
        @Override
        protected int getLightBlock(BlockState state, BlockGetter level, BlockPos pos) {{
            return {value};
        }}
    }}"#
        )).unwrap_or_default();
        let mut properties = format!("BlockBehaviour.Properties.of().strength({hardness}F, {resistance}F)");
        if let Some(friction) = friction { properties.push_str(&format!(".friction({friction}F)")); }
        if let Some(speed_factor) = speed_factor { properties.push_str(&format!(".speedFactor({speed_factor}F)")); }
        if let Some(jump_factor) = jump_factor { properties.push_str(&format!(".jumpFactor({jump_factor}F)")); }
        if light > 0 { properties.push_str(&format!(".lightLevel(state -> {light})")); }
        if requires_tool { properties.push_str(".requiresCorrectToolForDrops()"); }
        if random_ticks { properties.push_str(".randomTicks()"); }
        if no_collision { properties.push_str(".noCollission()"); }
        if no_occlusion { properties.push_str(".noOcclusion()"); }
        if block.properties.get("ignited_by_lava").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".ignitedByLava()");
        }
        if block.properties.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".replaceable()");
        }
        if block.properties.get("is_air").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".air()");
        }
        if block.properties.get("force_solid_on").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".forceSolidOn()");
        }
        if block.properties.get("force_solid_off").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".forceSolidOff()");
        }
        if block.properties.get("no_terrain_particles").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".noTerrainParticles()");
        }
        if block.properties.get("dynamic_shape").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".dynamicShape()");
        }
        if block.properties.get("liquid").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".liquid()");
        }
        if block.properties.get("no_loot_table").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".noLootTable()");
        }
        for (key, method) in [
            ("emissive_rendering", "emissiveRendering"),
            ("is_suffocating", "isSuffocating"),
            ("is_view_blocking", "isViewBlocking"),
            ("is_redstone_conductor", "isRedstoneConductor"),
            ("has_post_process", "hasPostProcess"),
        ] {
            if let Some(value) = block.properties.get(key).and_then(Value::as_bool) {
                properties.push_str(&format!(".{method}((state, level, pos) -> {value})"));
            }
        }
        if let Some(value) = block.properties.get("is_valid_spawn").and_then(Value::as_bool) {
            properties.push_str(&format!(".isValidSpawn((state, level, pos, entityType) -> {value})"));
        }
        if let Some(value) = block.properties.get("map_color").and_then(Value::as_str) {
            let value = value.trim();
            let enum_type = value.split('.').rev().nth(1);
            let enum_value = value.rsplit('.').next().unwrap_or(value);
            if !enum_value.is_empty()
                && enum_value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_')
            {
                let target_type = match enum_type {
                    Some("DyeColor") => Some("net.minecraft.world.item.DyeColor"),
                    Some("MapColor") | None => Some("net.minecraft.world.level.material.MapColor"),
                    _ => None,
                };
                if let Some(target_type) = target_type {
                    properties.push_str(&format!(".mapColor({target_type}.{enum_value})"));
                }
            }
        }
        if let Some(value) = block.properties.get("push_reaction").and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_'))
        {
            properties.push_str(&format!(".pushReaction(net.minecraft.world.level.material.PushReaction.{value})"));
        }
        if let Some(value) = block.properties.get("instrument").and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_'))
        {
            properties.push_str(&format!(".instrument(net.minecraft.world.level.block.state.properties.NoteBlockInstrument.{value})"));
        }
        if let Some(value) = block.properties.get("offset_type").and_then(Value::as_str)
            .filter(|value| matches!(*value, "NONE" | "XZ" | "XYZ"))
        {
            properties.push_str(&format!(".offsetType(BlockBehaviour.OffsetType.{value})"));
        }
        properties.push_str(&format!(".sound(SoundType.{sound})"));

        let entity = block_entities.iter()
            .find(|candidate| candidate.associated_blocks.iter().any(|id| id == &block.id));
        let is_facing_block = matches!(block.shape.as_str(), "directional" | "horizontal_directional" | "active")
            || block.shape == "integer_property";
        let facing_class = if entity.is_some() {
            generated_entity_block_class(&block.id)
        } else {
            generated_facing_block_class(&block.id)
        };
        let block_class = if let Some(entity) = entity {
            generated_entity_block_class(&block.id)
        } else {
            facing_class.clone()
        };
        let facing_members = if block.shape == "integer_property" {
            integer_property_block_members(block)
        } else if is_facing_block {
            facing_block_members(&block.shape)
        } else {
            String::new()
        };
        let block_parent = if has_gravity {
            "ColoredFallingBlock"
        } else {
            match block.shape.as_str() {
                "slab" => "SlabBlock",
                "stairs" => "StairBlock",
                "pillar" => "RotatedPillarBlock",
                "fence" => "FenceBlock",
                "wall" => "WallBlock",
                "crop" => "CropBlock",
                _ => "Block",
            }
        };
        let constructor_super = if has_gravity {
            "super(new ColorRGBA(0xFFFFFFFF), properties);"
        } else {
            match block.shape.as_str() {
                "stairs" => "super(Blocks.STONE_STAIRS.defaultBlockState(), properties);",
                _ => "super(properties);",
            }
        };
        let block_constructor = if block.shape == "integer_property" {
            integer_property_block_constructor(&block_class, block)
        } else if is_facing_block {
            facing_block_constructor(&block_class, &block.shape)
        } else {
            format!("        public {block_class}(BlockBehaviour.Properties properties) {{ {constructor_super} }}")
        };
        let block_factory = if is_starforge_depleted_block {
            format!("new StarforgeDepletedOreBlock({properties}){light_opacity_override}")
        } else if has_gravity {
            format!("new ColoredFallingBlock(new ColorRGBA(0xFFFFFFFF), {properties}){light_opacity_override}")
        } else {
            match block.shape.as_str() {
                "slab" => format!("new SlabBlock({properties}){light_opacity_override}"),
                "stairs" => format!("new StairBlock(Blocks.STONE_STAIRS.defaultBlockState(), {properties}){light_opacity_override}"),
                "pillar" => format!("new RotatedPillarBlock({properties}){light_opacity_override}"),
                "fence" => format!("new FenceBlock({properties}){light_opacity_override}"),
                "wall" => format!("new WallBlock({properties}){light_opacity_override}"),
                "crop" => format!("new CropBlock({properties}){light_opacity_override}"),
                _ => format!("new Block({properties}){light_opacity_override}"),
            }
        };
        if let Some(entity) = entity {
            let block_class = generated_entity_block_class(&block.id);
            let be_field = java_field_name(&entity.registry_name, "BLOCK_ENTITY");
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> new {block_class}({properties}));\n",
                id = block.id
            ));
            body.push_str(&format!(
                r#"    public static final class {block_class} extends {block_parent} implements EntityBlock {{
{block_constructor}
{facing_members}
{light_opacity_override}

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {{
            return new {entity_class}(ModBlockEntities.{be_field}.get(), pos, state);
        }}
"#,
                entity_class = format!("{package}.blockentity.{}", entity.generated_class),
                block_constructor = block_constructor,
                facing_members = facing_members,
                light_opacity_override = light_opacity_override
            ));
            if entity.gui.is_some() {
                body.push_str(&format!(r#"
        @Override
        public <T extends BlockEntity> BlockEntityTicker<T> getTicker(Level level, BlockState state, BlockEntityType<T> type) {{
            if (level.isClientSide()) return null;
            return (tickerLevel, tickerPos, tickerState, blockEntity) -> (({entity_class}) blockEntity).serverTick();
        }}
"#, entity_class = format!("{package}.blockentity.{}", entity.generated_class)));
                body.push_str(r#"
        @Override
        public InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }
"#);
            }
            body.push_str("    }\n");
        } else if is_facing_block {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> new {facing_class}({properties}));\n",
                id = block.id,
                facing_class = facing_class
            ));
            body.push_str(&format!(
                r#"    public static final class {class_name} extends Block {{
{block_constructor}
{facing_members}
{light_opacity_override}
    }}
"#,
                class_name = facing_class,
                block_constructor = block_constructor,
                facing_members = facing_members,
                light_opacity_override = light_opacity_override
            ));
        } else {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> {block_factory});\n",
                id = block.id
            ));
        }
        let namespaced_field = java_field_name(&format!("{mod_id}_{}", block.id), "BLOCK");
        if namespaced_field != field {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {namespaced_field} = {field};\n"
            ));
        }
    }
    body.push_str(&starforge_depleted_class);
    body.push_str(r#"
    private ModBlocks() {}

    public static void register(IEventBus modEventBus) {
        BLOCKS.register(modEventBus);
    }
}
"#);
    body
}

fn generated_gui_menu_class(gui: &NativeGuiPlan) -> String {
    format!("Converted{}Menu", java_type_identifier(&gui.key))
}

fn generated_gui_screen_class(gui: &NativeGuiPlan) -> String {
    format!("Converted{}Screen", java_type_identifier(&gui.key))
}

fn generated_gui_menu_field(gui: &NativeGuiPlan) -> String {
    java_field_name(&gui.key, "MENU")
}

fn generated_gui_slot_count(gui: &NativeGuiPlan) -> usize {
    gui.slots.iter().map(|slot| slot.index.saturating_add(1)).max().unwrap_or(0)
}

fn generate_native_brewing_recipes_java(
    package: &str,
    mod_id: &str,
    recipes: &[NativeBrewingRecipe],
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.common.brewing.IBrewingRecipe;
import net.neoforged.neoforge.event.brewing.RegisterBrewingRecipesEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class ModBrewingRecipes {{
    private record Entry(String input, String ingredient, String result) {{}}
    private static final List<Entry> RECIPES = List.of(
"#);
    for (index, recipe) in recipes.iter().enumerate() {
        body.push_str(&format!(
            "        new Entry(\"{}\", \"{}\", \"{}\"){}",
            recipe.input, recipe.ingredient, recipe.result,
            if index + 1 == recipes.len() { "" } else { "," }
        ));
        body.push('\n');
    }
    body.push_str(r#"
    );

    private ModBrewingRecipes() {}

    private static Item item(String id) {
        return BuiltInRegistries.ITEM.get(ResourceLocation.parse(id));
    }

    @SubscribeEvent
    public static void register(RegisterBrewingRecipesEvent event) {
        for (Entry recipe : RECIPES) {
            event.getBuilder().addRecipe(new IBrewingRecipe() {
                @Override
                public boolean isInput(ItemStack input) {
                    return input.is(item(recipe.input()));
                }

                @Override
                public boolean isIngredient(ItemStack ingredient) {
                    return ingredient.is(item(recipe.ingredient()));
                }

                @Override
                public ItemStack getOutput(ItemStack input, ItemStack ingredient) {
                    if (!isInput(input) || !isIngredient(ingredient)) return ItemStack.EMPTY;
                    return new ItemStack(item(recipe.result()));
                }
            });
        }
    }
}
"#);
    let _ = mod_id;
    body
}

fn generate_sequence_menu_target_java(package: &str) -> String {
    format!(r#"package {package}.blockentity;

public interface ModSequenceMenuTarget {{
    void addSequenceValue(int value);
    void resetSequence();
}}
"#)
}

fn generate_menu_registry_java(package: &str, guis: &[NativeGuiPlan]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.blockentity.ModSequenceMenuTarget;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.Container;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.flag.FeatureFlags;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModMenus {{
    public static final DeferredRegister<MenuType<?>> MENUS = DeferredRegister.create(Registries.MENU, NeoForgeMod.MOD_ID);
"#);
    for gui in guis {
        let menu_class = generated_gui_menu_class(gui);
        let field = generated_gui_menu_field(gui);
        let slot_count = generated_gui_slot_count(gui);
        // GUIs no block opens (recovered from the handler alone) stay open for
        // anyone who reaches them through the generated recovery command.
        let still_valid = match gui.associated_blocks.first() {
            Some(block) => format!(
                "AbstractContainerMenu.stillValid(this.access, player, ModBlocks.{}.get())",
                java_field_name(block, "BLOCK")
            ),
            None => "true".to_owned(),
        };
        body.push_str(&format!(r#"
    public static final DeferredHolder<MenuType<?>, MenuType<{menu_class}>> {field} =
        MENUS.register("{key}", () -> new MenuType<>({menu_class}::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class {menu_class} extends AbstractContainerMenu {{
        private final Container backing;
        private final ContainerLevelAccess access;

        public {menu_class}(int containerId, Inventory playerInventory) {{
            this(containerId, playerInventory, new SimpleContainer({slot_count}), ContainerLevelAccess.NULL);
        }}

        public {menu_class}(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {{
            super({field}.get(), containerId);
            this.backing = backing;
            this.access = access;
"#, key = gui.key));
        for slot in &gui.slots {
            body.push_str(&format!(
                "            this.addSlot(new Slot(backing, {}, {}, {}) {{\n                @Override public boolean mayPlace(ItemStack stack) {{ return {} != backing.getContainerSize() - 1; }}\n            }});\n",
                slot.index, slot.x, slot.y, slot.index
            ));
        }
        let player_inventory_slots = r#"            for (int row = 0; row < 3; row++) {
                for (int column = 0; column < 9; column++) {
                    this.addSlot(new Slot(playerInventory, column + row * 9 + 9, 8 + column * 18, 84 + row * 18));
                }
            }
            for (int column = 0; column < 9; column++) {
                this.addSlot(new Slot(playerInventory, column, 8 + column * 18, 142));
            }
        }

        @Override
        public boolean stillValid(Player player) {
            return STILL_VALID_REPLACE;
        }

        @Override
        public ItemStack quickMoveStack(Player player, int index) {
            if (index < 0 || index >= this.slots.size()) return ItemStack.EMPTY;
            Slot slot = this.slots.get(index);
            if (slot == null || !slot.hasItem()) return ItemStack.EMPTY;
            ItemStack stack = slot.getItem();
            ItemStack original = stack.copy();
            int backingSize = this.backing.getContainerSize();
            if (index < backingSize) {
                if (!this.moveItemStackTo(stack, backingSize, this.slots.size(), true)) return ItemStack.EMPTY;
            } else if (!this.moveItemStackTo(stack, 0, Math.max(0, backingSize - 1), false)) {
                return ItemStack.EMPTY;
            }
            if (stack.isEmpty()) slot.set(ItemStack.EMPTY);
            else slot.setChanged();
            return original;
        }
"#.replace("STILL_VALID_REPLACE", &still_valid);
        body.push_str(&player_inventory_slots);
        if crate::native_gui::has_selection_sequence_buttons(gui) {
            body.push_str(r#"
        @Override
        public boolean clickMenuButton(Player player, int id) {
            if (id == 9) {
                final boolean[] handled = {false};
                this.access.execute((level, pos) -> {
                    if (level.getBlockEntity(pos) instanceof ModSequenceMenuTarget target) {
                        target.resetSequence();
                        handled[0] = true;
                    }
                });
                return handled[0];
            }
            if (id < 0 || id > 2) return false;
            final boolean[] handled = {false};
            this.access.execute((level, pos) -> {
                if (level.getBlockEntity(pos) instanceof ModSequenceMenuTarget target) {
                    target.addSequenceValue(id);
                    handled[0] = true;
                }
            });
            return handled[0];
        }
"#);
        }
        body.push_str("    }\n");
    }
    body.push_str(r#"
    private ModMenus() {}

    public static void register(IEventBus modEventBus) {
        MENUS.register(modEventBus);
    }
}
"#);
    body
}

/// `/<modid>_gui <key>` opens every recovered GUI that no block could be tied to,
/// so those screens are reachable in game instead of being dropped.
fn generate_gui_recovery_commands_java(package: &str, mod_id: &str, guis: &[NativeGuiPlan]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import com.mojang.brigadier.CommandDispatcher;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.RegisterCommandsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ModGuiCommands {{
    private ModGuiCommands() {{}}

    @SubscribeEvent
    public static void register(RegisterCommandsEvent event) {{
        CommandDispatcher<CommandSourceStack> dispatcher = event.getDispatcher();
        var root = Commands.literal("{mod_id}_gui").requires(source -> source.hasPermission(2));
"#);
    for gui in guis.iter().filter(|gui| gui.associated_blocks.is_empty()) {
        body.push_str(&format!(
            "        root = root.then(Commands.literal(\"{key}\").executes(context -> {{\n\
            ServerPlayer player = context.getSource().getPlayerOrException();\n\
            player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.{menu}(id, inventory, new SimpleContainer({slots}), ContainerLevelAccess.NULL), Component.translatable(\"container.{mod_id}.{key}\")));\n\
            return 1;\n\
        }}));\n",
            key = gui.key,
            menu = generated_gui_menu_class(gui),
            slots = generated_gui_slot_count(gui),
        ));
    }
    body.push_str("        dispatcher.register(root);\n    }\n}\n");
    body
}

fn generate_screens_java(package: &str, mod_id: &str, guis: &[NativeGuiPlan]) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.registry.ModMenus;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Inventory;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterMenuScreensEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModScreens {{
    private ModScreens() {{}}

    @SubscribeEvent
    public static void register(RegisterMenuScreensEvent event) {{
"#);
    for gui in guis {
        body.push_str(&format!(
            "        event.register(ModMenus.{field}.get(), {screen}::new);\n",
            field = generated_gui_menu_field(gui),
            screen = generated_gui_screen_class(gui),
        ));
    }
    body.push_str("    }\n");
    for gui in guis {
        let menu_class = generated_gui_menu_class(gui);
        let screen_class = generated_gui_screen_class(gui);
        let texture = gui.texture_path.as_ref().map(|path| {
            let (namespace, path) = path.split_once(':').unwrap_or((mod_id, path.as_str()));
            format!("    private static final ResourceLocation TEXTURE_{} = ResourceLocation.fromNamespaceAndPath(\"{}\", \"{}\");\n",
                java_field_name(&gui.key,"GUI"), namespace, path)
        }).unwrap_or_default();
        body.push_str(&format!(r#"
    public static final class {screen_class} extends AbstractContainerScreen<ModMenus.{menu_class}> {{
{texture}        public {screen_class}(ModMenus.{menu_class} menu, Inventory playerInventory, Component title) {{
            super(menu, playerInventory, title);
            this.imageWidth = {width};
            this.imageHeight = {height};
        }}

        @Override
        protected void init() {{
            super.init();
{sequence_buttons}        }}

{sequence_removed}
        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {{
"#,
            width = gui.image_width,
            height = gui.image_height,
            sequence_buttons = if crate::native_gui::has_selection_sequence_buttons(gui) {
                let mut controls = String::new();
                let mut emitted_button_ids = BTreeSet::new();
                for button in gui.buttons.iter().filter(|button| (0..=2).contains(&button.id)) {
                    if !emitted_button_ids.insert(button.id) {
                        continue;
                    }
                    controls.push_str(&format!(
                        r#"            Button sequenceButton{index} = Button.builder(Component.empty(), widget -> this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, {id})).bounds(this.leftPos + {x}, this.topPos + {y}, {width}, {height}).build();
            sequenceButton{index}.setAlpha(0.0F);
            this.addRenderableWidget(sequenceButton{index});
"#,
                        index = button.id, id = button.id, x = button.x, y = button.y, width = button.width, height = button.height
                    ));
                }
                controls
            } else { String::new() },
            sequence_removed = if crate::native_gui::has_selection_sequence_buttons(gui) {
                r#"        @Override
        public void removed() {
            if (this.minecraft != null && this.minecraft.gameMode != null) {
                this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, 9);
            }
            super.removed();
        }
"#
            } else { "" }
        ));
        if gui.texture_path.is_some() {
            body.push_str(&format!(
                "            graphics.blit(TEXTURE_{}, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);\n",
                java_field_name(&gui.key, "GUI")
            ));
        } else {
            body.push_str("            graphics.fill(this.leftPos, this.topPos, this.leftPos + this.imageWidth, this.topPos + this.imageHeight, 0xFF202020);\n");
        }
        body.push_str("        }\n    }\n");
    }
    body.push_str("}\n");
    body
}

fn generated_gui_block_entity_class(block_id: &str) -> String {
    format!("ConvertedGuiBlockEntity{}", java_type_identifier(block_id))
}

fn generated_block_entity_class(source_class: &str) -> String {
    let simple = source_class.rsplit('.').next().unwrap_or(source_class);
    format!("Converted{}", java_type_identifier(simple))
}

fn generated_entity_block_class(block_id: &str) -> String {
    format!("EntityBlock{}", java_type_identifier(block_id))
}

fn generated_facing_block_class(block_id: &str) -> String {
    format!("FacingBlock{}", java_type_identifier(block_id))
}

fn integer_property_block_spec(block: &BlockRecord) -> (String, i32, i32) {
    let property = block.properties.get("native_state_property")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty()
            && value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_'))
        .unwrap_or("amount")
        .to_owned();
    let minimum = block.properties.get("native_state_min")
        .and_then(Value::as_i64).unwrap_or(0).clamp(0, i32::MAX as i64) as i32;
    let maximum = block.properties.get("native_state_max")
        .and_then(Value::as_i64).unwrap_or(15).clamp(minimum as i64, i32::MAX as i64) as i32;
    (property, minimum, maximum)
}

fn integer_property_block_members(block: &BlockRecord) -> String {
    let (property, minimum, maximum) = integer_property_block_spec(block);
    let constant = property.to_ascii_uppercase();
    format!(r#"
        private static final IntegerProperty {constant} = IntegerProperty.create("{property}", {minimum}, {maximum});

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {{
            builder.add({constant});
        }}
"#)
}

fn integer_property_block_constructor(class_name: &str, block: &BlockRecord) -> String {
    let (property, minimum, _) = integer_property_block_spec(block);
    let constant = property.to_ascii_uppercase();
    format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue({constant}, {minimum}));
        }}"#)
}

fn facing_block_members(shape: &str) -> String {
    if shape == "active" {
        return r#"
        private static final BooleanProperty ACTIVE = BooleanProperty.create("active");

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
            builder.add(ACTIVE);
        }
"#.to_owned();
    }
    let property = if shape == "directional" {
        "BlockStateProperties.FACING"
    } else {
        "BlockStateProperties.HORIZONTAL_FACING"
    };
    let placement = if shape == "directional" {
        "context.getClickedFace()"
    } else {
        "context.getHorizontalDirection().getOpposite()"
    };
    format!(r#"
        private static final DirectionProperty FACING = {property};

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {{
            builder.add(FACING);
        }}

        @Override
        public BlockState getStateForPlacement(BlockPlaceContext context) {{
            return this.defaultBlockState().setValue(FACING, {placement});
        }}
"#)
}

fn facing_block_constructor(class_name: &str, shape: &str) -> String {
    if shape == "active" {
        return format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue(ACTIVE, false));
        }}"#);
    }
    let default_direction = if shape == "directional" { "Direction.UP" } else { "Direction.NORTH" };
    format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue(FACING, {default_direction}));
        }}"#)
}

fn java_block_sound_type(value: &str) -> &'static str {
    match value.to_ascii_uppercase().as_str() {
        "WOOD" => "WOOD",
        "GLASS" => "GLASS",
        "GRAVEL" => "GRAVEL",
        "METAL" => "METAL",
        "GRASS" => "GRASS",
        "LEAVES" => "GRASS",
        "SAND" => "SAND",
        "SNOW" | "POWDER_SNOW" => "SNOW",
        "WOOL" => "WOOL",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME" => "SLIME_BLOCK",
        "HONEY" => "HONEY_BLOCK",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE" => "BONE_BLOCK",
        "NETHERITE" => "NETHERITE_BLOCK",
        "BAMBOO" => "BAMBOO",
        "PLANT" => "CROP",
        "GROUND" | "ROOTED_DIRT" => "ROOTED_DIRT",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "PISTON" => "STONE",
        _ => "STONE",
    }
}


fn generate_items_java(
    package: &str,
    _mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    projectiles: &[ProjectileRecord],
    item_actions: &[LegacyItemActionPlan],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    max_health_attack_items: &[crate::native_combat::NativeMaxHealthAttackItemRule],
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.Item;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;
"#);
    if !raw_cube_pickups.is_empty() {
        body.push_str(&format!("import {package}.item.RawCubeItem;\n"));
        body.push_str("import java.util.List;\n");
        body.push_str("import net.minecraft.ChatFormatting;\n");
        body.push_str("import net.minecraft.network.chat.Component;\n");
    }
    if items.iter().any(|item| item.food.is_some()) {
        body.push_str("import net.minecraft.world.food.FoodProperties;\n");
    }
    if items.iter().any(|item| item.food.as_ref().is_some_and(|food| !food.effects.is_empty())) {
        body.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
        body.push_str("import net.minecraft.world.effect.MobEffects;\n");
    }
    if items.iter().any(|item| item.rarity.is_some()) {
        body.push_str("import net.minecraft.world.item.Rarity;\n");
    }
    if items.iter().any(|item| item.craft_remainder.is_some()) {
        body.push_str("import net.minecraft.world.item.Items;\n");
    }
    if !armors.is_empty() {
        body.push_str("import net.minecraft.world.item.ArmorItem;\n");
        body.push_str(&format!("import {package}.registry.ModArmorMaterials;\n"));
    }
    let tiered_tools = tools.iter().any(|tool| matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe"));
    if tiered_tools {
        body.push_str("import net.minecraft.world.item.SwordItem;\n");
        body.push_str("import net.minecraft.world.item.AxeItem;\n");
        body.push_str("import net.minecraft.world.item.PickaxeItem;\n");
        body.push_str("import net.minecraft.world.item.ShovelItem;\n");
        body.push_str("import net.minecraft.world.item.HoeItem;\n");
    }
    if tools.iter().any(|tool| tool.kind == "Bow") {
        body.push_str("import net.minecraft.world.item.BowItem;\n");
        if tools.iter().any(|tool| tool.kind == "Bow" && tool.class_name.to_ascii_lowercase().contains("crossbow")) {
            body.push_str("import net.minecraft.world.item.CrossbowItem;\n");
        }
    }
    if tools.iter().any(|tool| tool.kind == "Fishing Rod") {
        body.push_str("import net.minecraft.world.item.FishingRodItem;\n");
    }
    if tools.iter().any(|tool| tool.kind == "Shears") {
        body.push_str("import net.minecraft.world.item.ShearsItem;\n");
    }
    if tiered_tools {
        body.push_str(&format!("import {package}.registry.ModToolTiers;\n"));
    }
    body.push_str(r#"
public final class ModItems {
    public static final DeferredRegister.Items ITEMS = DeferredRegister.createItems(NeoForgeMod.MOD_ID);
"#);
    for item in items {
        let field = java_field_name(&item.id, "ITEM");
        let properties = item_properties_java(item);
        if raw_cube_pickups.iter().any(|pickup| pickup.item_ids.contains(&item.id)) {
            let components: Vec<String> = item.lore.iter()
                .flat_map(|line| lore_component_expressions(line))
                .collect();
            let lore_expression = if components.is_empty() {
                "List.of()".to_owned()
            } else {
                format!("List.of({})", components.join(", "))
            };
            body.push_str(&format!(
                "    public static final DeferredItem<RawCubeItem> {field} = ITEMS.register(\"{id}\", () -> new RawCubeItem({properties}, \"{id}\", {lore_expression}));\n",
                id = item.id
            ));
            continue;
        }
        if let Some(rule) = max_health_attack_items.iter().find(|rule| rule.registry_name == item.id) {
            let class_name = max_health_attack_item_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id,
                properties = properties
            ));
            continue;
        }
        if item.projectile_entity.is_none()
            && item_actions.iter().any(|action| action.registry_name == item.id && !action.use_routes.is_empty()) {
            let class_name = legacy_action_item_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id
            ));
            continue;
        }
        if let Some(projectile_id) = item.projectile_entity.as_deref() {
            if projectiles.iter().any(|projectile| projectile.id == projectile_id) {
                let class_name = projectile_launcher_class(&item.id);
                body.push_str(&format!(
                    "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                    id = item.id,
                    properties = properties
                ));
                continue;
            }
        }
        if item.lore.is_empty() {
            body.push_str(&format!(
                "    public static final DeferredItem<Item> {field} = ITEMS.registerSimpleItem(\"{id}\", {properties});\n",
                id = item.id,
                properties = properties
            ));
        } else {
            let class_name = lore_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id,
                properties = properties
            ));
        }
    }
    for tool in tools {
        body.push_str(&generate_tool_registration(tool, package, item_actions, max_health_attack_items));
    }
    for block in blocks {
        let field = java_field_name(&block.id, "BLOCK_ITEM");
        let block_field = java_field_name(&block.id, "BLOCK");
        body.push_str(&format!(
            r#"    public static final DeferredItem<BlockItem> {field} = ITEMS.register("{id}", () -> new BlockItem(ModBlocks.{block_field}.get(), new Item.Properties()));
"#,
            id = block.id
        ));
    }
    for armor in armors {
        let material_field = java_field_name(&armor.material_id, "ARMOR_MATERIAL");
        for piece in &armor.pieces {
            let field = java_field_name(&piece.id, "ARMOR");
            let item_type = armor_item_type(&piece.part);
            if piece.generated_model_class.is_some() || !piece.lore.is_empty() {
                let class_name = if piece.generated_model_class.is_some() {
                    custom_armor_item_class_name(&piece.id)
                } else {
                    lore_class_name(&piece.id)
                };
                body.push_str(&format!(
                    "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}(ModArmorMaterials.{material_field}, ArmorItem.Type.{item_type}, new Item.Properties().stacksTo(1).durability({durability})));\n",
                    id = piece.id, durability = piece.durability
                ));
            } else {
                body.push_str(&format!(
                    r#"    public static final DeferredItem<ArmorItem> {field} = ITEMS.register("{id}", () -> new ArmorItem(
        ModArmorMaterials.{material_field},
        ArmorItem.Type.{item_type},
        new Item.Properties().stacksTo(1).durability({durability})
    ));
"#,
                    id = piece.id,
                    durability = piece.durability
                ));
            }
        }
    }
    body.push_str(r#"
    private ModItems() {}

    public static void register(IEventBus modEventBus) {
        ITEMS.register(modEventBus);
    }
}
"#);
    body
}
fn write_missing_entity_texture(resources_root: &Path, mod_id: &str) -> Result<Vec<String>> {
    const PNG: &[u8] = &[
        137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,16,0,0,0,16,8,6,0,0,0,31,243,255,97,
        0,0,0,39,73,68,65,84,120,218,99,248,207,240,255,63,50,22,16,16,64,193,132,228,25,134,129,
        1,164,106,64,151,31,14,6,140,166,131,209,116,0,196,0,0,148,22,31,144,162,242,70,0,0,0,
        0,73,69,78,68,174,66,96,130,
    ];
    let path = resources_root.join("assets").join(mod_id).join("textures/entity/missing.png");
    if !path.is_file() {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, PNG)?;
    }
    Ok(vec![relative_to(resources_root, &path)])
}

fn item_sprite_texture_references(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
) -> Vec<String> {
    if !textures.exists { return Vec::new(); }
    let enriched = source_with_compiled_texture_references(source_path, source_text);
    let mut references = texture_references_from_source(&enriched, false);
    references.extend(compiled_texture_string_constants(source_path));
    let mut resolved = Vec::<String>::new();
    for reference in references {
        let (namespace, raw) = reference.split_once(':').unwrap_or((mod_id, reference.as_str()));
        if namespace.eq_ignore_ascii_case("minecraft") { continue; }
        let mut path = raw.trim().replace('\\', "/").to_ascii_lowercase();
        if let Some(index) = path.rfind("textures/") {
            path = path[index + "textures/".len()..].to_owned();
        }
        if path.ends_with(".png") { path.truncate(path.len() - 4); }
        let mut candidates = vec![path.clone()];
        if let Some(rest) = path.strip_prefix("items/") { candidates.push(format!("item/{rest}")); }
        if let Some(rest) = path.strip_prefix("item/") { candidates.push(format!("items/{rest}")); }
        if !path.contains('/') {
            candidates.push(format!("items/{path}"));
            candidates.push(format!("item/{path}"));
        }
        for candidate in candidates {
            let key = format!("{candidate}.png").to_ascii_lowercase();
            let Some(actual) = textures.by_lower.get(&key) else { continue; };
            let lower = actual.to_ascii_lowercase();
            if !(lower.starts_with("items/") || lower.starts_with("item/")) { continue; }
            let relative = actual.strip_suffix(".png").or_else(|| actual.strip_suffix(".PNG")).unwrap_or(actual);
            let value = format!("{mod_id}:{}", relative.replace('\\', "/"));
            if !resolved.iter().any(|existing| existing.eq_ignore_ascii_case(&value)) {
                resolved.push(value);
            }
            break;
        }
    }
    resolved
}

fn write_one_mode_item_model(
    resources_root: &Path,
    namespace_root: &Path,
    textures: &TextureIndex,
    mod_id: &str,
    id: &str,
    source_path: &str,
    source_text: &str,
    parent: &str,
    mode_count: usize,
    written: &mut Vec<String>,
) -> Result<()> {
    let model_path = namespace_root.join(format!("models/item/{id}.json"));
    if !model_path.is_file() { return Ok(()); }
    let mut model = serde_json::from_slice::<Value>(&fs::read(&model_path)?)?;
    let mut overrides = model.get("overrides").and_then(Value::as_array).cloned().unwrap_or_default();

    // Legacy mods often registered their own item-property names (for example
    // lostinfinity:mode or lostinfinity:cloaking). Those properties do not
    // exist in 1.21.1. Preserve the original override model instead of replacing
    // it with a flat texture-only model, and drive the same override through
    // the modern custom_model_data component written by the recovered ability.
    let mut legacy_predicate_counts = BTreeMap::<String, i64>::new();
    for entry in &mut overrides {
        let Some(predicate) = entry.get_mut("predicate").and_then(Value::as_object_mut) else {
            continue;
        };
        let legacy_keys = predicate.keys()
            .filter(|key| key.contains(':') && !key.starts_with("minecraft:"))
            .cloned().collect::<Vec<_>>();
        let Some(legacy_property) = legacy_keys.first().cloned() else { continue; };
        for key in legacy_keys {
            predicate.remove(&key);
        }
        if !predicate.contains_key("custom_model_data") {
            let value = legacy_predicate_counts.entry(legacy_property).or_default();
            *value += 1;
            predicate.insert("custom_model_data".to_owned(), json!(*value));
        }
    }

    // Keep this fallback for source-backed mode switches that only change a
    // texture and do not ship their own legacy model overrides.
    if legacy_predicate_counts.is_empty() && mode_count >= 2 {
        let references = item_sprite_texture_references(textures, mod_id, source_path, source_text);
        let base_texture = model.get("textures").and_then(|value| value.get("layer0"))
            .and_then(Value::as_str).map(str::to_owned);
        let mut alternate = Vec::<String>::new();
        for reference in references {
            if base_texture.as_deref().is_some_and(|base| base.eq_ignore_ascii_case(&reference)) { continue; }
            if !alternate.iter().any(|existing| existing.eq_ignore_ascii_case(&reference)) {
                alternate.push(reference);
            }
        }
        for (index, texture) in alternate.into_iter().take(mode_count.saturating_sub(1)).enumerate() {
            let custom_model_data = (index + 1) as i64;
            let variant_id = format!("{id}_mode_{custom_model_data}");
            let variant_path = namespace_root.join(format!("models/item/{variant_id}.json"));
            write_json_file(&variant_path, &json!({
                "parent": parent,
                "textures": { "layer0": texture }
            }))?;
            written.push(relative_to(resources_root, &variant_path));
            let exists = overrides.iter().any(|entry| {
                entry.get("predicate").and_then(|value| value.get("custom_model_data"))
                    .and_then(Value::as_i64) == Some(custom_model_data)
            });
            if !exists {
                overrides.push(json!({
                    "predicate": { "custom_model_data": custom_model_data },
                    "model": format!("{mod_id}:item/{variant_id}")
                }));
            }
        }
    }

    if !overrides.is_empty() {
        model["overrides"] = Value::Array(overrides);
        write_json_file(&model_path, &model)?;
        written.push(relative_to(resources_root, &model_path));
    }
    Ok(())
}

fn write_mode_item_model_variants(
    resources_root: &Path,
    mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    mode_variants: &BTreeMap<String, usize>,
) -> Result<Vec<String>> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let textures = TextureIndex::build(&namespace_root.join("textures"));
    let mut written = Vec::new();
    for item in items {
        let count = mode_variants.get(&normalized_id(&item.id)).copied().unwrap_or(1);
        write_one_mode_item_model(resources_root, &namespace_root, &textures, mod_id,
            &item.id, &item.source_path, &item.source_text, "minecraft:item/generated",
            count, &mut written)?;
    }
    for tool in tools {
        let count = mode_variants.get(&normalized_id(&tool.id)).copied().unwrap_or(1);
        let parent = match tool.kind.as_str() {
            "Bow" => "minecraft:item/bow",
            "Fishing Rod" => "minecraft:item/handheld_rod",
            "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Shears" => "minecraft:item/handheld",
            _ => "minecraft:item/generated",
        };
        write_one_mode_item_model(resources_root, &namespace_root, &textures, mod_id,
            &tool.id, &tool.source_path, &tool.source_text, parent, count, &mut written)?;
    }
    written.sort();
    written.dedup();
    Ok(written)
}

/// Armor pieces have no registry display-name entry from bytecode alone; take the
/// `addNameForObject(Field, "en_US", "Name")` text from the sources instead of the
/// texture-derived fallback.
fn apply_source_armor_names(
    roots: &[PathBuf], source_mod_id: &str, resources_root: &Path, mod_id: &str, armors: &[ArmorSetRecord],
) {
    let lang = resources_root.join("assets").join(mod_id).join("lang/en_us.json");
    let Ok(bytes) = fs::read(&lang) else { return; };
    let Some(mut map) = serde_json::from_slice::<Value>(&bytes).ok().and_then(|v| v.as_object().cloned()) else { return; };
    let field_map = crate::recipe_bridge::source_field_registered_names(roots, source_mod_id);
    let catalog = crate::localization::LocalizationCatalog::load(roots, &field_map);
    let mut changed = false;
    for armor in armors {
        for piece in &armor.pieces {
            let Some(name) = catalog.exact_name(&piece.id) else { continue; };
            let key = format!("item.{mod_id}.{}", piece.id);
            if map.get(&key).and_then(Value::as_str) != Some(name.as_str()) {
                map.insert(key, json!(name));
                changed = true;
            }
        }
    }
    if changed {
        if let Ok(text) = serde_json::to_string_pretty(&Value::Object(map)) { let _ = fs::write(&lang, text); }
    }
}

fn write_native_resources(
    resources_root: &Path,
    mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    fluids: &[NativeFluidSource],
) -> Result<Vec<String>> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let textures_root = namespace_root.join("textures");
    let texture_index = TextureIndex::build(&textures_root);
    let mut written = Vec::new();

    let lang = namespace_root.join("lang/en_us.json");
    if let Some(parent) = lang.parent() { fs::create_dir_all(parent)?; }
    let mut localization = if lang.is_file() {
        serde_json::from_slice::<Value>(&fs::read(&lang)?).ok()
            .and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else { Map::new() };

    for item in items {
        let key = format!("item.{mod_id}.{}", item.id);
        localize_generated_entry(&mut localization, key, mod_id, "item", &item.id, &item.source_text);
        let model_path = namespace_root.join(format!("models/item/{}.json", item.id));
        if !model_path.exists() {
            let texture = find_explicit_icon_hint(&texture_index, mod_id, &item.source_text)
                .or_else(|| find_item_sprite_reference_for_source_indexed(
                    &texture_index, mod_id, &item.source_path, &item.source_text, false
                )).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &item.id, &item.class_name))
                .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
            write_json_file(&model_path, &json!({
                "parent": "minecraft:item/generated",
                "textures": {"layer0": texture}
            }))?;
            written.push(relative_to(resources_root, &model_path));
        }
    }

    for tool in tools {
        let key = format!("item.{mod_id}.{}", tool.id);
        localize_generated_entry(&mut localization, key, mod_id, "item", &tool.id, &tool.source_text);
        let model_path = namespace_root.join(format!("models/item/{}.json", tool.id));
        if !model_path.exists() {
            let texture = find_explicit_icon_hint(&texture_index, mod_id, &tool.source_text).or_else(|| find_item_sprite_reference_for_source_indexed(
                &texture_index, mod_id, &tool.source_path, &tool.source_text, false
            )).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &tool.id, &tool.class_name))
                .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
            let parent = match tool.kind.as_str() {
                "Bow" => "minecraft:item/bow",
                "Fishing Rod" => "minecraft:item/handheld_rod",
                "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Shears" => "minecraft:item/handheld",
                _ => "minecraft:item/generated",
            };
            write_json_file(&model_path, &json!({
                "parent": parent,
                "textures": {"layer0": texture}
            }))?;
            written.push(relative_to(resources_root, &model_path));
        }
    }

    for block in blocks {
        let key = format!("block.{mod_id}.{}", block.id);
        localize_generated_entry(&mut localization, key, mod_id, "block", &block.id, &block.source_text);

        let block_model = namespace_root.join(format!("models/block/{}.json", block.id));
        let block_state = namespace_root.join(format!("blockstates/{}.json", block.id));
        // Use the real copied blockstate/model resources for registered blocks.
        // A block's source_path points at Java or bytecode, not at its JSON model.
        // When a blockstate exists but cannot be resolved, preserve an obvious
        // missing-texture marker instead of guessing from unrelated class literals.
        let texture = if block_state.is_file() {
            find_block_texture_from_blockstate(&texture_index, mod_id, &namespace_root, &block.id)
                .unwrap_or_else(|| "minecraft:missingno".to_owned())
        } else {
            find_icon_hint_preferring(&texture_index, mod_id, &block.source_text, "block/").or_else(|| find_item_sprite_reference_for_source_indexed(
                &texture_index, mod_id, &block.source_path, &block.source_text, true
            )).or_else(|| find_texture_reference_indexed(
                &texture_index, mod_id, &block.id, &block.class_name
            )).unwrap_or_else(|| "minecraft:missingno".to_owned())
        };

        match block.shape.as_str() {
            "slab" => {
                if !block_state.exists() {
                    let mut variants = Map::new();
                    variants.insert("type=bottom".to_owned(), json!({"model":format!("{mod_id}:block/{}", block.id)}));
                    variants.insert("type=top".to_owned(), json!({"model":format!("{mod_id}:block/{}_top", block.id)}));
                    variants.insert("type=double".to_owned(), json!({"model":format!("{mod_id}:block/{}_double", block.id)}));
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                let models = [
                    (block_model.clone(), json!({"parent":"minecraft:block/slab","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_top.json", block.id)), json!({"parent":"minecraft:block/slab_top","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_double.json", block.id)), json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}})),
                ];
                for (path, model) in models {
                    if !path.exists() {
                        write_json_file(&path, &model)?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "stairs" => {
                let mut variants = Map::new();
                for facing in ["east", "west", "south", "north"] {
                    let y = match facing { "east" => 0, "south" => 90, "west" => 180, _ => 270 };
                    for half in ["bottom", "top"] {
                        let x = if half == "top" { 180 } else { 0 };
                        for shape in ["straight", "inner_left", "inner_right", "outer_left", "outer_right"] {
                            let suffix = match shape {
                                "inner_left" | "inner_right" => "_inner",
                                "outer_left" | "outer_right" => "_outer",
                                _ => "",
                            };
                            let model = format!("{mod_id}:block/{}{suffix}", block.id);
                            let key = format!("facing={facing},half={half},shape={shape}");
                            variants.insert(key, json!({"model":model,"x":x,"y":y,"uvlock":true}));
                        }
                    }
                }
                if !block_state.exists() {
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                let base_textures = json!({"bottom":texture,"top":texture,"side":texture});
                let models = [
                    (block_model.clone(), json!({"parent":"minecraft:block/stairs","textures":base_textures})),
                    (namespace_root.join(format!("models/block/{}_inner.json", block.id)), json!({"parent":"minecraft:block/inner_stairs","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_outer.json", block.id)), json!({"parent":"minecraft:block/outer_stairs","textures":{"bottom":texture,"top":texture,"side":texture}})),
                ];
                for (path, model) in models {
                    if !path.exists() {
                        write_json_file(&path, &model)?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "pillar" => {
                if !block_state.exists() {
                    let model = format!("{mod_id}:block/{}", block.id);
                    write_json_file(&block_state, &json!({"variants":{
                        "axis=x":{"model":model,"x":90,"y":90},
                        "axis=y":{"model":model},
                        "axis=z":{"model":model,"x":90}
                    }}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    write_json_file(&block_model, &json!({
                        "parent":"minecraft:block/cube_column",
                        "textures":{"side":texture,"end":texture}
                    }))?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            "fence" => {
                if !block_state.exists() {
                    let post = format!("{mod_id}:block/{}_post", block.id);
                    let side = format!("{mod_id}:block/{}_side", block.id);
                    let mut multipart = vec![json!({"apply":{"model":post}})];
                    for (direction, rotation) in [("north",0),("east",90),("south",180),("west",270)] {
                        let mut when = Map::new();
                        when.insert(direction.to_owned(), json!("true"));
                        multipart.push(json!({
                            "when":Value::Object(when),
                            "apply":{"model":side,"y":rotation,"uvlock":true}
                        }));
                    }
                    write_json_file(&block_state, &json!({"multipart":multipart}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                for (suffix,parent) in [("_post","minecraft:block/fence_post"),("_side","minecraft:block/fence_side")] {
                    let path = namespace_root.join(format!("models/block/{}{suffix}.json", block.id));
                    if !path.exists() {
                        write_json_file(&path, &json!({"parent":parent,"textures":{"texture":texture}}))?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "wall" => {
                if !block_state.exists() {
                    let post = format!("{mod_id}:block/{}_post", block.id);
                    let side = format!("{mod_id}:block/{}_side", block.id);
                    let side_tall = format!("{mod_id}:block/{}_side_tall", block.id);
                    let mut multipart = vec![json!({"when":{"up":"true"},"apply":{"model":post}})];
                    for direction in ["north","east","south","west"] {
                        let mut low_when = Map::new();
                        low_when.insert(direction.to_owned(), json!("low"));
                        multipart.push(json!({"when":Value::Object(low_when),"apply":{"model":side}}));
                        let mut tall_when = Map::new();
                        tall_when.insert(direction.to_owned(), json!("tall"));
                        multipart.push(json!({"when":Value::Object(tall_when),"apply":{"model":side_tall}}));
                    }
                    write_json_file(&block_state, &json!({"multipart":multipart}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                for (suffix,parent) in [
                    ("_post","minecraft:block/wall_post"),
                    ("_side","minecraft:block/wall_side"),
                    ("_side_tall","minecraft:block/wall_side_tall")
                ] {
                    let path = namespace_root.join(format!("models/block/{}{suffix}.json", block.id));
                    if !path.exists() {
                        write_json_file(&path, &json!({"parent":parent,"textures":{"wall":texture}}))?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "crop" => {
                if !block_state.exists() {
                    let mut variants = Map::new();
                    for age in 0..=7 {
                        variants.insert(
                            format!("age={age}"),
                            json!({"model":format!("{mod_id}:block/{}", block.id)}),
                        );
                    }
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    write_json_file(&block_model, &json!({
                        "parent":"minecraft:block/crop",
                        "textures":{"crop":texture}
                    }))?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            "directional" | "horizontal_directional" => {
                if !block_state.exists() {
                    let model = format!("{mod_id}:block/{}", block.id);
                    let mut variants = Map::new();
                    let entries: &[(&str,i64,i64)] = if block.shape == "directional" {
                        &[("down",90,0),("up",270,0),("north",0,0),("south",0,180),("west",0,270),("east",0,90)]
                    } else {
                        &[("north",0,0),("south",0,180),("west",0,270),("east",0,90)]
                    };
                    for (facing,x,y) in entries {
                        variants.insert(
                            format!("facing={facing}"),
                            json!({"model":model,"x":x,"y":y,"uvlock":true}),
                        );
                    }
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    let mut model = json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}});
                    if let Some(kind) = block.properties.get("legacy_render_type") { model["render_type"] = kind.clone(); }
                    write_json_file(&block_model, &model)?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            _ => {
                if !block_state.exists() {
                    write_json_file(&block_state, &json!({"variants":{"":{"model":format!("{mod_id}:block/{}", block.id)}}}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    let mut model = if block.plant_like || block.shape == "cross" {
                        json!({"parent":"minecraft:block/cross","textures":{"cross":texture},"render_type":"minecraft:cutout"})
                    } else {
                        json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}})
                    };
                    if let Some(kind) = block.properties.get("legacy_render_type") { model["render_type"] = kind.clone(); }
                    write_json_file(&block_model, &model)?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
        }

        let item_model = namespace_root.join(format!("models/item/{}.json", block.id));
        if !item_model.exists() {
            write_json_file(&item_model, &json!({"parent":format!("{mod_id}:block/{}", block.id)}))?;
            written.push(relative_to(resources_root, &item_model));
        }
    }

    write_native_block_data(resources_root, mod_id, blocks, &mut written)?;

    for armor in armors {
        for piece in &armor.pieces {
            let key = format!("item.{mod_id}.{}", piece.id);
            let source_text = items.iter().find(|item| item.class_name == piece.class_name)
                .map(|item| item.source_text.as_str()).unwrap_or("");
            let key_for_name = key.clone();
            localize_generated_entry(&mut localization, key, mod_id, "item", &piece.id, source_text);
            if localization.get(&key_for_name).and_then(Value::as_str)
                .is_some_and(|name| name.to_ascii_lowercase().starts_with(&mod_id.to_ascii_lowercase()))
            {
                localization.insert(key_for_name, json!(armor_piece_display_name(&piece.class_name)));
            }
            let model_path = namespace_root.join(format!("models/item/{}.json", piece.id));
            if !model_path.exists() {
                let piece_icon_aliases = |class: &str| -> Vec<String> {
                    let (base, part) = [("Body", "Chest"), ("Chestplate", "Chest"), ("Legs", "Leggings"),
                        ("Leggings", "Leggings"), ("Helmet", "Helmet"), ("Boots", "Boots")].iter()
                        .find_map(|(from, to)| class.strip_suffix(from).map(|base| (base.to_owned(), (*to).to_owned())))
                        .unwrap_or((class.to_owned(), String::new()));
                    let mut bases = vec![base.clone()];
                    if let Some(rest) = base.strip_prefix("Crystal") { bases.push(rest.to_owned()); }
                    if let Some(rest) = base.strip_suffix("Feather") { bases.push(rest.to_owned()); }
                    bases.into_iter().map(|b| format!("{b}{part}")).collect()
                };
                let texture = find_item_sprite_reference_for_source_indexed(
                    &texture_index, mod_id, &piece.source_path, "", false
                ).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &piece.id, &piece.class_name))
                    .or_else(|| piece_icon_aliases(&piece.class_name).into_iter().find_map(|alias| {
                        find_texture_reference_indexed(&texture_index, mod_id, &alias.to_ascii_lowercase(), &alias)
                    }))
                    .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
                write_json_file(&model_path, &json!({
                    "parent": "minecraft:item/generated",
                    "textures": {"layer0": texture}
                }))?;
                written.push(relative_to(resources_root, &model_path));
            }
        }
        for layer in [1, 2] {
            let path = namespace_root.join(format!("textures/models/armor/{}_layer_{layer}.png", armor.texture_asset));
            if path.is_file() {
                written.push(relative_to(resources_root, &path));
            }
        }
    }

    for fluid in fluids {
        let display = display_name_from_id(&fluid.registry_name);
        localization.insert(
            format!("fluid.{mod_id}.{}", fluid.registry_name),
            json!(display),
        );
        localization.insert(
            format!("item.{mod_id}.{}", fluid.bucket_registry_name),
            json!(format!("{display} Bucket")),
        );
        let model_path = namespace_root.join(format!("models/item/{}.json", fluid.bucket_registry_name));
        write_json_file(&model_path, &json!({
            "loader": "neoforge:fluid_container",
            "parent": "neoforge:item/bucket",
            "fluid": format!("{mod_id}:{}", fluid.registry_name)
        }))?;
        written.push(relative_to(resources_root, &model_path));
    }

    let wolf_food_items: BTreeSet<String> = items.iter()
        .filter(|item| item.food.as_ref().is_some_and(|food| food.wolf_favorite_meat))
        .map(|item| format!("{mod_id}:{}", item.id))
        .collect();
    if !wolf_food_items.is_empty() {
        let wolf_food_tag = resources_root.join("data/minecraft/tags/item/wolf_food.json");
        merge_tag_values(&wolf_food_tag, &wolf_food_items)?;
        written.push(relative_to(resources_root, &wolf_food_tag));
    }

    write_json_file(&lang, &Value::Object(localization))?;
    written.push(relative_to(resources_root, &lang));
    written.sort();
    written.dedup();
    Ok(written)
}
fn merge_tag_values(path: &Path, new_values: &BTreeSet<String>) -> Result<()> {
    if new_values.is_empty() { return Ok(()); }
    let mut root = if path.is_file() {
        serde_json::from_slice::<Value>(&fs::read(path)?)
            .ok().and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else {
        Map::new()
    };
    let values = root.entry("values".to_owned()).or_insert_with(|| json!([]));
    if !values.is_array() { *values = json!([]); }
    let entries = values.as_array_mut().expect("tag values initialized as array");
    let mut seen: BTreeSet<String> = entries.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    for value in new_values {
        if seen.insert(value.clone()) {
            entries.push(json!(value));
        }
    }
    root.entry("replace".to_owned()).or_insert(json!(false));
    write_json_file(path, &Value::Object(root))
}

fn block_loot_table(block: &BlockRecord, mod_id: &str) -> Value {
    if block.properties.get("custom_drop_empty").and_then(Value::as_bool).unwrap_or(false) {
        return json!({"type":"minecraft:block","pools":[]});
    }
    let drop = block.properties.get("custom_drop_resource")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| block.properties.get("custom_drop")
            .and_then(Value::as_str)
            .map(|value| {
                let value = value.trim().trim_matches('"').trim_matches('\'');
                if let Some(field) = value.strip_prefix("Items.") {
                    format!("minecraft:{}", normalized_id(field))
                } else if value.contains(':') {
                    value.to_owned()
                } else {
                    format!("{mod_id}:{value}")
                }
            }))
        .unwrap_or_else(|| format!("{mod_id}:{}", block.id));
    let amount_value = block.properties.get("drop_amount")
        .and_then(Value::as_f64).unwrap_or(1.0);
    if amount_value <= 0.0 {
        return json!({"type":"minecraft:block","pools":[]});
    }
    // Loot table set_count expects an integer item count. Keep the serialized
    // JSON integer-typed instead of turning source count 2 into the decimal 2.0.
    let amount = amount_value.clamp(1.0, 64.0).round() as i64;
    let mut entry = json!({"type":"minecraft:item","name":drop});
    if amount > 1 {
        entry["functions"] = json!([{
            "function":"minecraft:set_count",
            "count":amount
        }]);
    }
    json!({
        "type":"minecraft:block",
        "pools":[{
            "rolls":1.0,
            "entries":[entry],
            "conditions":[{"condition":"minecraft:survives_explosion"}]
        }]
    })
}

fn write_native_block_data(
    resources_root: &Path,
    mod_id: &str,
    blocks: &[BlockRecord],
    written: &mut Vec<String>,
) -> Result<()> {
    let mut mineable = BTreeMap::<String, BTreeSet<String>>::new();
    let mut needs_stone = BTreeSet::new();
    let mut needs_iron = BTreeSet::new();
    let mut needs_diamond = BTreeSet::new();

    for block in blocks {
        let id = format!("{mod_id}:{}", block.id);
        let requires_tool = block.properties.get("requires_correct_tool")
            .and_then(Value::as_bool).unwrap_or(false);
        let destroy_tool = block.properties.get("destroy_tool")
            .and_then(Value::as_str)
            .map(str::to_ascii_lowercase)
            .or_else(|| requires_tool.then(|| "pickaxe".to_owned()));

        if let Some(tool) = destroy_tool {
            if ["pickaxe", "axe", "shovel", "hoe"].contains(&tool.as_str()) {
                mineable.entry(tool).or_default().insert(id.clone());
            }
        }

        let harvest = block.properties.get("harvest_level").and_then(Value::as_u64).unwrap_or(0);
        if harvest == 1 {
            needs_stone.insert(id.clone());
        } else if harvest == 2 {
            needs_iron.insert(id.clone());
        } else if harvest >= 3 {
            needs_diamond.insert(id.clone());
        }

        let loot_path = resources_root.join("data").join(mod_id)
            .join("loot_table/blocks").join(format!("{}.json", block.id));
        if !loot_path.exists() {
            write_json_file(&loot_path, &block_loot_table(block, mod_id))?;
            written.push(relative_to(resources_root, &loot_path));
        }
    }

    for (tool, values) in mineable {
        let path = resources_root.join("data/minecraft/tags/block/mineable")
            .join(format!("{tool}.json"));
        merge_tag_values(&path, &values)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_stone.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_stone_tool.json");
        merge_tag_values(&path, &needs_stone)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_iron.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_iron_tool.json");
        merge_tag_values(&path, &needs_iron)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_diamond.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_diamond_tool.json");
        merge_tag_values(&path, &needs_diamond)?;
        written.push(relative_to(resources_root, &path));
    }
    written.sort();
    written.dedup();
    Ok(())
}

fn texture_references_from_source(source_text: &str, is_block: bool) -> Vec<String> {
    let mut references = Vec::new();
    let mut push_reference = |value: String| {
        let value = value.trim().replace('\\', "/");
        if !value.is_empty() && !references.iter().any(|existing: &String| existing.eq_ignore_ascii_case(&value)) {
            references.push(value);
        }
    };

    // Prefer calls that explicitly set the registered item's/block's icon.
    // Include MCP and SRG names used by Forge 1.12.2 source and compiled code.
    static CALL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let call_pattern = CALL.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)\b(setTextureName|func_111206_d|setBlockTextureName|func_149658_d|registerIcon|func_94245_a|registerBlockIcons|registerIcons|func_94581_a)\s*\([^)]*?["']([^"']+)["']"#
    ).expect("static legacy texture API regex"));
    for capture in call_pattern.captures_iter(source_text) {
        let method = capture.get(1).map(|value| value.as_str().to_ascii_lowercase()).unwrap_or_default();
        let Some(raw) = capture.get(2).map(|value| value.as_str()) else { continue };
        let mut value = raw.trim().replace('\\', "/");
        if !value.contains('/') && !value.contains(':') {
            if method.contains("block") || method == "func_149658_d" || is_block {
                value = format!("blocks/{value}");
            } else {
                value = format!("items/{value}");
            }
        }
        push_reference(value);
    }

    // Texture and sprite identifiers are often stored in constants/fields
    // rather than passed directly to setTextureName/registerIcon. The preview
    // resolves these too; the native port must use the same source evidence.
    static FIELD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let field_pattern = FIELD.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)\b(?:texture(?:name|location|path|file)?|icon(?:name|path)?|sprite(?:name|location)?|particletexture|guiTexture)\s*(?:=|:)\s*["']([^"']+)["']"#
    ).expect("static texture field regex"));
    for capture in field_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    // Both one- and two-argument ResourceLocation constructors are common in
    // 1.12.2 Forge. Do not match ModelResourceLocation: its variant identifies a
    // baked model (for example "inventory" or blockstate properties), not a texture.
    static RESLOC: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let resource_location_pattern = RESLOC.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)(?:new\s+)?\bResourceLocation\s*\(\s*["']([^"']+)["']\s*(?:,\s*["']([^"']+)["'])?"#
    ).expect("static ResourceLocation texture regex"));
    for capture in resource_location_pattern.captures_iter(source_text) {
        let first = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        let value = if let Some(path) = capture.get(2) {
            if first.contains(':') {
                format!("{}:{}", first.split(':').next().unwrap_or(first), path.as_str())
            } else {
                format!("{first}:{}", path.as_str())
            }
        } else {
            first.to_owned()
        };
        push_reference(value);
    }

    // Some mods use a namespace constant for the first argument, e.g.
    // new ResourceLocation(MOD_ID, "items/ruby"). Recover the literal path.
    static RESLOC_PATH: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let resource_location_path_pattern = RESLOC_PATH.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)(?:new\s+)?\bResourceLocation\s*\(\s*[^,()]+,\s*["']([^"']+)["']"#
    ).expect("static ResourceLocation path regex"));
    for capture in resource_location_path_pattern.captures_iter(source_text) {
        if let Some(path) = capture.get(1) {
            push_reference(path.as_str().to_owned());
        }
    }

    // Literal resource paths are a weaker signal than API calls, but cover
    // helper methods, constants and generated source that inlines a path.
    static LITERAL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let literal_pattern = LITERAL.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)["']/?((?:[a-z0-9_.-]+:)?(?:textures/)?(?:items?|blocks?|item|block|entity|entities|models?|armor|gui|particle|particles|font)/[a-z0-9_./-]{1,200}(?:\.png)?)["']"#
    ).expect("static texture reference regex"));
    for capture in literal_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    static PNG: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let png_pattern = PNG.get_or_init(|| crate::regex_cache::cached_regex(
        r#"(?i)["']([^"\n]{1,240}\.png)["']"#
    ).expect("static PNG texture reference regex"));
    for capture in png_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    // Preserve the source order because earlier API-backed references are
    // stronger than incidental PNG literals found elsewhere in the class.
    drop(push_reference);
    references
}
/// One-time scan of a textures directory so per-item/block lookups don't each
/// re-walk the whole tree.
struct TextureIndex {
    /// lowercase relative path (with `.png`) -> actual relative path
    by_lower: BTreeMap<String, String>,
    /// compact(file stem) -> relative paths (with `.png`) sharing that stem
    by_stem: BTreeMap<String, Vec<String>>,
    exists: bool,
}

impl TextureIndex {
    fn build(textures_root: &Path) -> Self {
        let mut index = TextureIndex { by_lower: BTreeMap::new(), by_stem: BTreeMap::new(), exists: textures_root.is_dir() };
        if !index.exists { return index; }
        for entry in WalkDir::new(textures_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
                continue;
            }
            let Ok(relative) = entry.path().strip_prefix(textures_root) else { continue };
            let actual = relative.to_string_lossy().replace('\\', "/");
            let stem = compact(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""));
            index.by_stem.entry(stem).or_default().push(actual.clone());
            index.by_lower.entry(actual.to_ascii_lowercase()).or_insert(actual);
        }
        index
    }
}

fn read_compiled_source_bytes(source_path: &str) -> Option<Vec<u8>> {
    if let Some((archive_path, entry_name)) = source_path.split_once("!/") {
        let file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut entry = archive.by_name(entry_name).ok()?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes).ok()?;
        return Some(bytes);
    }
    fs::read(source_path).ok()
}

fn read_compiled_parent_class_bytes(
    source_path: &str,
    origin_internal_name: &str,
    parent_internal_name: &str,
) -> Option<Vec<u8>> {
    if let Some((archive_path, source_entry)) = source_path.split_once("!/") {
        let archive_file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(archive_file).ok()?;
        let origin_suffix = format!("{origin_internal_name}.class");
        let prefix = source_entry.strip_suffix(&origin_suffix).unwrap_or("");
        let preferred = format!("{prefix}{parent_internal_name}.class");
        let mut candidates = vec![preferred];
        candidates.push(format!("{parent_internal_name}.class"));
        for candidate in candidates {
            if let Ok(mut entry) = archive.by_name(&candidate) {
                let mut bytes = Vec::new();
                if std::io::Read::read_to_end(&mut entry, &mut bytes).is_ok() {
                    return Some(bytes);
                }
            }
        }
        return None;
    }

    for ancestor in Path::new(source_path).ancestors() {
        let candidate = ancestor.join(format!("{parent_internal_name}.class"));
        if candidate.is_file() {
            if let Ok(bytes) = fs::read(candidate) {
                return Some(bytes);
            }
        }
    }
    None
}

fn append_compiled_texture_constants(enriched: &mut String, class: &crate::bytecode::ClassFile) {
    for index in 1..class.constant_pool.len().min(u16::MAX as usize + 1) {
        let Some(value) = class.string_constant(index as u16) else { continue; };
        let lower = value.to_ascii_lowercase();
        if lower.contains("textures/")
            || lower.starts_with("items/")
            || lower.starts_with("blocks/")
            || lower.starts_with("item/")
            || lower.starts_with("block/")
        {
            enriched.push('"');
            enriched.push_str(value);
            enriched.push('"');
            enriched.push('\n');
        }
    }
}

fn source_with_compiled_texture_references(source_path: &str, source_text: &str) -> String {
    let mut enriched = source_text.to_owned();
    if !Path::new(source_path).extension().and_then(|value| value.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("class")) {
        return enriched;
    }
    let Some(mut bytes) = read_compiled_source_bytes(source_path) else { return enriched; };
    let mut visited = BTreeSet::new();
    let mut origin_internal_name = None::<String>;
    for _ in 0..12 {
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        let internal_name = class.this_name().unwrap_or("").to_owned();
        if internal_name.is_empty() || !visited.insert(internal_name.clone()) {
            break;
        }
        let origin = origin_internal_name.get_or_insert_with(|| internal_name.clone()).clone();
        append_compiled_texture_constants(&mut enriched, &class);
        let Some(parent_internal_name) = class.super_name().map(str::to_owned) else { break; };
        if parent_internal_name.is_empty() {
            break;
        }
        let Some(parent_bytes) = read_compiled_parent_class_bytes(
            source_path, &origin, &parent_internal_name
        ) else {
            break;
        };
        bytes = parent_bytes;
    }
    enriched
}

fn compiled_texture_string_constants(source_path: &str) -> Vec<String> {
    let Some(mut bytes) = read_compiled_source_bytes(source_path) else { return Vec::new(); };
    let mut visited = BTreeSet::new();
    let mut output = Vec::new();
    let mut origin_internal_name = None::<String>;
    for _ in 0..12 {
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        let internal_name = class.this_name().unwrap_or("").to_owned();
        if internal_name.is_empty() || !visited.insert(internal_name.clone()) { break; }
        let origin = origin_internal_name.get_or_insert_with(|| internal_name.clone()).clone();
        for index in 1..class.constant_pool.len().min(u16::MAX as usize + 1) {
            if let Some(value) = class.string_constant(index as u16) {
                let value = value.to_owned();
                if !value.trim().is_empty() && !output.contains(&value) {
                    output.push(value);
                }
            }
        }
        let Some(parent_internal_name) = class.super_name().map(str::to_owned) else { break; };
        let Some(parent_bytes) = read_compiled_parent_class_bytes(
            source_path, &origin, &parent_internal_name
        ) else { break; };
        bytes = parent_bytes;
    }
    output
}

/// Texture folders that are loaded by direct path (entity skins, armor layers,
/// GUIs, particles) rather than as block/item sprites. A block or item icon must
/// never be linked to one of these just because a name or string literal in its
/// class collides with the file's name (a spawner block mentioning the mob it
/// spawns, a gauntlet item named after a boss entity, ...).
fn is_non_sprite_texture_folder(lower_path: &str) -> bool {
    let first = lower_path.trim_start_matches('/').split('/').next().unwrap_or("");
    matches!(first, "entity" | "entities" | "armor" | "models" | "gui" | "particle" | "particles" | "environment")
}

fn find_texture_reference_from_compiled_literals(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_compiled_literals_with_policy(
        textures, mod_id, literals, is_block, false
    )
}

fn find_item_sprite_reference_from_compiled_literals(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_compiled_literals_with_policy(
        textures, mod_id, literals, is_block, true
    )
}

fn find_texture_reference_from_compiled_literals_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    if !textures.exists { return None; }
    let mut matches = Vec::<(i32, String)>::new();
    for literal in literals {
        let value = literal.trim().replace('\\', "/");
        if value.is_empty() || value.len() > 256 || value.chars().any(char::is_whitespace) {
            continue;
        }
        let lower = value.to_ascii_lowercase();
        if !(lower.contains('/') || lower.contains(':') || lower.ends_with(".png")
            || value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')) {
            continue;
        }
        let basename = value.rsplit('/').next().unwrap_or(&value);
        let basename = basename.rsplit(':').next().unwrap_or(basename);
        let stem = basename.strip_suffix(".png").or_else(|| basename.strip_suffix(".PNG")).unwrap_or(basename);
        let key = compact(stem);
        if key.len() < 3 { continue; }
        let Some(paths) = textures.by_stem.get(&key) else { continue; };
        for path in paths {
            let lower_path = path.to_ascii_lowercase();
            if sprite_only && is_non_sprite_texture_folder(&lower_path) {
                continue;
            }
            let folder_score = if is_block {
                if lower_path.contains("/blocks/") || lower_path.starts_with("blocks/")
                    || lower_path.contains("/block/") || lower_path.starts_with("block/") { 120 }
                else if lower_path.contains("/items/") || lower_path.starts_with("items/")
                    || lower_path.contains("/item/") || lower_path.starts_with("item/") { -40 }
                else if is_non_sprite_texture_folder(&lower_path) { -60 }
                else { 35 }
            } else if lower_path.contains("/items/") || lower_path.starts_with("items/")
                || lower_path.contains("/item/") || lower_path.starts_with("item/") {
                120
            } else if lower_path.contains("/armor/") || lower_path.starts_with("armor/") {
                // General resource resolution must retain the UV-mapped armor
                // material path. Item model generation uses the sprite-only path.
                90
            } else if lower_path.contains("/entity/") || lower_path.contains("/entities/")
                || lower_path.contains("/blocks/") || lower_path.contains("/block/") {
                -60
            } else {
                30
            };
            let reference_filename = basename.to_ascii_lowercase();
            let reference_hint = if lower.contains('/') && lower_path.ends_with(reference_filename.as_str()) { 20 } else { 0 };
            matches.push((folder_score + reference_hint, path.clone()));
        }
    }
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())));
    let (_, path) = matches.into_iter().find(|(score, _)| *score > 0)?;
    let relative = Path::new(&path).with_extension("");
    Some(format!("{mod_id}:{}", relative.to_string_lossy().replace('\\', "/")))
}

fn find_block_texture_from_blockstate(
    textures: &TextureIndex,
    mod_id: &str,
    namespace_root: &Path,
    block_id: &str,
) -> Option<String> {
    if !textures.exists {
        return None;
    }
    let state_path = namespace_root.join("blockstates").join(format!("{block_id}.json"));
    let state: Value = serde_json::from_slice(&fs::read(&state_path).ok()?).ok()?;
    let models_root = namespace_root.join("models");
    let mut model_ids = BTreeSet::new();

    fn collect_models(value: &Value, output: &mut BTreeSet<String>) {
        match value {
            Value::Object(map) => {
                if let Some(model) = map.get("model").and_then(Value::as_str) {
                    output.insert(model.to_owned());
                }
                for child in map.values() {
                    collect_models(child, output);
                }
            }
            Value::Array(values) => {
                for child in values {
                    collect_models(child, output);
                }
            }
            _ => {}
        }
    }
    collect_models(&state, &mut model_ids);

    fn model_candidates(models_root: &Path, model_id: &str) -> Vec<PathBuf> {
        let model_path = model_id.split_once(':').map(|(_, path)| path).unwrap_or(model_id);
        let path = Path::new(model_path);
        let mut candidates = Vec::new();
        candidates.push(models_root.join(path).with_extension("json"));
        if path.components().next().and_then(|part| part.as_os_str().to_str()) != Some("block") {
            candidates.push(models_root.join("block").join(path).with_extension("json"));
        }
        candidates.dedup();
        candidates
    }

    fn texture_file(textures: &TextureIndex, value: &str, mod_id: &str) -> Option<String> {
        let (namespace, raw_path) = value.split_once(':').unwrap_or((mod_id, value));
        if !namespace.eq_ignore_ascii_case(mod_id) {
            return None;
        }
        let mut path = raw_path.trim_start_matches('/').to_owned();
        if let Some(rest) = path.strip_prefix("textures/") {
            path = rest.to_owned();
        }
        if !path.to_ascii_lowercase().ends_with(".png") {
            path.push_str(".png");
        }
        textures.by_lower.get(&path.to_ascii_lowercase()).cloned()
    }

    fn resolve_texture_alias<'a>(
        key: &'a str,
        map: &'a serde_json::Map<String, Value>,
        visited: &mut BTreeSet<String>,
    ) -> Option<&'a str> {
        if !visited.insert(key.to_owned()) {
            return None;
        }
        let value = map.get(key)?.as_str()?;
        if let Some(alias) = value.strip_prefix('#') {
            resolve_texture_alias(alias, map, visited)
        } else {
            Some(value)
        }
    }

    fn collect_model_textures(
        textures: &TextureIndex,
        models_root: &Path,
        mod_id: &str,
        model_id: &str,
        visited_models: &mut BTreeSet<String>,
        output: &mut Vec<(i32, String)>,
        depth: usize,
    ) {
        if depth > 12 || !visited_models.insert(model_id.to_owned()) {
            return;
        }
        if model_id.split_once(':')
            .is_some_and(|(namespace, _)| !namespace.eq_ignore_ascii_case(mod_id)) {
            return;
        }
        for model_path in model_candidates(models_root, model_id) {
            let Ok(bytes) = fs::read(&model_path) else { continue; };
            let Ok(model) = serde_json::from_slice::<Value>(&bytes) else { continue; };
            if let Some(texture_map) = model.get("textures").and_then(Value::as_object) {
                for (name, score) in [
                    ("all", 120), ("front", 115), ("side", 110), ("texture", 105),
                    ("top", 100), ("particle", 70), ("bottom", 60),
                ] {
                    let Some(value) = resolve_texture_alias(name, texture_map, &mut BTreeSet::new()) else {
                        continue;
                    };
                    if let Some(path) = texture_file(textures, value, mod_id) {
                        output.push((score, path));
                    }
                }
            }
            if let Some(parent) = model.get("parent").and_then(Value::as_str) {
                if !parent.starts_with("block/") {
                    collect_model_textures(
                        textures, models_root, mod_id, parent, visited_models, output, depth + 1
                    );
                }
            }
            return;
        }
    }

    let mut matches = Vec::<(i32, String)>::new();
    for model_id in model_ids {
        collect_model_textures(
            textures, &models_root, mod_id, &model_id, &mut BTreeSet::new(), &mut matches, 0
        );
    }
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let (_, path) = matches.into_iter().next()?;
    let relative = path.strip_suffix(".png").unwrap_or(&path);
    Some(format!("{mod_id}:{relative}"))
}

fn find_texture_reference_for_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_for_source_indexed_with_policy(
        textures, mod_id, source_path, source_text, is_block, false
    )
}

fn find_item_sprite_reference_for_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_for_source_indexed_with_policy(
        textures, mod_id, source_path, source_text, is_block, true
    )
}

fn find_texture_reference_for_source_indexed_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    let enriched = source_with_compiled_texture_references(source_path, source_text);
    if sprite_only {
        find_item_sprite_reference_from_source_indexed(textures, mod_id, &enriched, is_block)
            .or_else(|| find_item_sprite_reference_from_compiled_literals(
                textures, mod_id, &compiled_texture_string_constants(source_path), is_block
            ))
    } else {
        find_texture_reference_from_source_indexed(textures, mod_id, &enriched, is_block)
            .or_else(|| find_texture_reference_from_compiled_literals(
                textures, mod_id, &compiled_texture_string_constants(source_path), is_block
            ))
    }
}

fn find_texture_reference_from_source(
    textures_root: &Path,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed(&TextureIndex::build(textures_root), mod_id, source_text, is_block)
}

fn find_texture_reference_from_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed_with_policy(
        textures, mod_id, source_text, is_block, false
    )
}

fn find_item_sprite_reference_from_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed_with_policy(
        textures, mod_id, source_text, is_block, true
    )
}

fn find_texture_reference_from_source_indexed_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    if !textures.exists { return None; }
    let files = &textures.by_lower;

    let mut candidates = Vec::<String>::new();
    for reference in texture_references_from_source(source_text, is_block) {
        let (namespace, raw_path) = reference.split_once(':').unwrap_or((mod_id, reference.as_str()));
        // Source namespaces have already been remapped into this target
        // texture directory; resolve the copied path independently of the
        // original ResourceLocation namespace.
        if namespace.eq_ignore_ascii_case("minecraft") { continue; }
        let mut path = raw_path.trim_start_matches('/').to_ascii_lowercase();
        if let Some(index) = path.rfind("textures/") {
            path = path[index + "textures/".len()..].to_owned();
        }
        if path.ends_with(".png") { path.truncate(path.len() - 4); }
        if candidates.iter().any(|candidate| candidate == &path) { continue; }
        if sprite_only && is_non_sprite_texture_folder(&path) {
            let basename = Path::new(&path).file_name().and_then(|value| value.to_str()).unwrap_or("");
            if !basename.is_empty() {
                if is_block {
                    candidates.push(format!("blocks/{basename}"));
                    candidates.push(format!("block/{basename}"));
                } else {
                    candidates.push(format!("items/{basename}"));
                    candidates.push(format!("item/{basename}"));
                }
            }
        } else {
            candidates.push(path.clone());
        }
        if let Some(rest) = path.strip_prefix("items/") { candidates.push(format!("item/{rest}")); }
        if let Some(rest) = path.strip_prefix("item/") { candidates.push(format!("items/{rest}")); }
        if let Some(rest) = path.strip_prefix("blocks/") { candidates.push(format!("block/{rest}")); }
        if let Some(rest) = path.strip_prefix("block/") { candidates.push(format!("blocks/{rest}")); }
        if !path.contains('/') {
            candidates.push(format!("{}s/{path}", if is_block { "block" } else { "item" }));
            candidates.push(format!("{}/{path}", if is_block { "block" } else { "item" }));
        }
    }
    for candidate in candidates {
        if sprite_only && is_non_sprite_texture_folder(&candidate.to_ascii_lowercase()) {
            continue;
        }
        let key = format!("{}.png", candidate.to_ascii_lowercase());
        if let Some(actual) = files.get(&key) {
            let without_extension = actual.strip_suffix(".png").or_else(|| actual.strip_suffix(".PNG")).unwrap_or(actual);
            return Some(format!("{mod_id}:{}", without_extension.to_ascii_lowercase()));
        }
    }
    None
}

fn find_texture_reference(textures_root: &Path, mod_id: &str, registry_id: &str, class_name: &str) -> Option<String> {
    find_texture_reference_indexed(&TextureIndex::build(textures_root), mod_id, registry_id, class_name)
}

fn texture_lookup_stems(registry_id: &str, class_name: &str) -> BTreeSet<String> {
    let mut wanted = BTreeSet::new();
    let registry_name = registry_id
        .split_once(':')
        .map(|(_, name)| name)
        .unwrap_or(registry_id);
    let registry_stem = compact(registry_name);
    if !registry_stem.is_empty() {
        wanted.insert(registry_stem);
    }

    let normalized_class = class_name.replace('\\', "/");
    let without_extension = normalized_class
        .strip_suffix(".class")
        .unwrap_or(&normalized_class);
    let path_simple = without_extension
        .rsplit('/')
        .next()
        .unwrap_or(without_extension);
    let class_simple = path_simple.rsplit('.').next().unwrap_or(path_simple);
    let class_simple = class_simple
        .rsplit(|ch: char| ch as u32 == 36)
        .next()
        .unwrap_or(class_simple);
    let compact_class = compact(class_simple);
    if !compact_class.is_empty() {
        wanted.insert(compact_class);
    }

    // Legacy Java classes commonly add Item/Block prefixes that are absent
    // from both registry IDs and texture basenames.
    let lower = class_simple.to_ascii_lowercase();
    for prefix in ["itemblock", "blockentity", "tileentity", "item", "block"] {
        if let Some(remainder) = lower.strip_prefix(prefix).filter(|value| !value.is_empty()) {
            let stem = compact(remainder);
            if !stem.is_empty() {
                wanted.insert(stem);
            }
        }
    }
    wanted
}

/// Per-registration icon name captured from `setUnlocalizedName("x")` chains.
fn find_explicit_icon_hint(textures: &TextureIndex, mod_id: &str, source_text: &str) -> Option<String> {
    find_icon_hint_preferring(textures, mod_id, source_text, "item/")
}

fn find_icon_hint_preferring(textures: &TextureIndex, mod_id: &str, source_text: &str, folder: &str) -> Option<String> {
    let start = source_text.rfind("// @icon:")? + "// @icon:".len();
    let name = source_text[start..].lines().next()?.trim();
    let name = name.strip_prefix("item.").or_else(|| name.strip_prefix("tile.")).unwrap_or(name);
    if name.is_empty() { return None; }
    let paths = textures.by_stem.get(&compact(name))?;
    let path = paths.iter().filter(|p| !is_non_sprite_texture_folder(&p.to_ascii_lowercase()))
        .min_by_key(|p| (!p.to_ascii_lowercase().starts_with(folder), p.len()))?;
    let reference = path.strip_suffix(".png").unwrap_or(path);
    Some(format!("{mod_id}:{reference}"))
}

/// "AmethystBody" -> "Amethyst Chestplate", "MothScaleLegs" -> "Moth Scale Leggings".
fn armor_piece_display_name(class_name: &str) -> String {
    let mut words = Vec::<String>::new();
    let mut current = String::new();
    for ch in class_name.chars() {
        if ch.is_ascii_uppercase() && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() { words.push(current); }
    for word in &mut words {
        match word.as_str() {
            "Body" | "Chest" => *word = "Chestplate".to_owned(),
            "Legs" => *word = "Leggings".to_owned(),
            _ => {}
        }
    }
    words.join(" ")
}

fn find_texture_reference_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    registry_id: &str,
    class_name: &str,
) -> Option<String> {
    if !textures.exists {
        return None;
    }

    let wanted = texture_lookup_stems(registry_id, class_name);
    let registry_name = registry_id
        .split_once(':')
        .map(|(_, name)| name)
        .unwrap_or(registry_id);
    let registry_stem = compact(registry_name);
    let mut candidates = Vec::<(i32, &String)>::new();

    // Exact registry/class matches always beat heuristic variants.
    for stem in &wanted {
        if let Some(paths) = textures.by_stem.get(stem) {
            for path in paths {
                let lower_path = path.to_ascii_lowercase();
                // Do not fall back to direct-path resources when generating atlas sprites.
                if is_non_sprite_texture_folder(&lower_path) {
                    continue;
                }
                let candidate_stem = compact(
                    Path::new(path.as_str())
                        .file_stem()
                        .and_then(|value| value.to_str())
                        .unwrap_or(""),
                );
                let exact_score = if candidate_stem == registry_stem { 1200 } else { 1100 };
                candidates.push((exact_score, path));
            }
        }
    }

    // Legacy block assets often name a single face rather than the registry
    // itself (for example, <block>_front.png). Recover only recognizable face
    // and state suffixes to avoid linking unrelated similarly-prefixed files.
    const TEXTURE_VARIANT_SUFFIXES: &[&str] = &[
        "front", "back", "side", "top", "bottom", "topbottom",
        "north", "south", "east", "west", "active", "inactive",
        "on", "off", "lit", "unlit",
    ];
    for (texture_stem, paths) in &textures.by_stem {
        let Some(base) = wanted.iter().filter(|base| base.len() >= 6)
            .filter(|base| texture_stem.starts_with(base.as_str()))
            .max_by_key(|base| base.len()) else { continue; };
        let suffix = &texture_stem[base.len()..];
        let Some(variant_rank) = TEXTURE_VARIANT_SUFFIXES.iter()
            .position(|variant| suffix.starts_with(variant)) else { continue; };
        for path in paths {
            let lower_path = path.to_ascii_lowercase();
            if is_non_sprite_texture_folder(&lower_path) {
                continue;
            }
            let block_folder = lower_path.contains("/blocks/") || lower_path.starts_with("blocks/")
                || lower_path.contains("/block/") || lower_path.starts_with("block/");
            let item_folder = lower_path.contains("/items/") || lower_path.starts_with("items/")
                || lower_path.contains("/item/") || lower_path.starts_with("item/");
            let folder_score = if block_folder { 25 } else if item_folder { -10 }
                else if is_non_sprite_texture_folder(&lower_path) { -300 } else { 0 };
            let score = 600 - variant_rank as i32 + folder_score + base.len().min(20) as i32;
            candidates.push((score, path));
        }
    }

    candidates.sort_by(|(score_a, path_a), (score_b, path_b)| {
        score_b.cmp(score_a).then_with(|| path_a.to_ascii_lowercase().cmp(&path_b.to_ascii_lowercase()))
    });
    let path = candidates.first()?.1;
    let relative = Path::new(path.as_str()).with_extension("");
    Some(format!(
        "{mod_id}:{}",
        relative.to_string_lossy().replace('\\', "/")
    ))
}

fn write_json_file(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))
        .with_context(|| format!("writing resource JSON {}", path.display()))
}

fn relative_to(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn detect_domains(
    roots: &[PathBuf],
    scan: &crate::scan::ProjectScan,
    graph: &crate::mod_graph::ModGraph,
    items: &[EquipmentSource],
    blocks: &[BlockSource],
    armor: &[ArmorSetSource],
    projectiles: &[ProjectileSource],
) -> Vec<String> {
    let mut domains = BTreeSet::from(["project_setup".to_owned(), "registries".to_owned()]);
    if !items.is_empty() { domains.insert("items".to_owned()); }
    if !blocks.is_empty() { domains.insert("blocks".to_owned()); }
    if !armor.is_empty() { domains.insert("items".to_owned()); domains.insert("enchantments".to_owned()); }
    if !graph.entities.is_empty() || !projectiles.is_empty() { domains.insert("entities".to_owned()); }
    if !graph.registrations.is_empty() || !scan.merged_model_roots.is_empty() {
        domains.insert("models".to_owned());
        domains.insert("rendering".to_owned());
    }
    if !scan.merged_resource_roots.is_empty() { domains.insert("resources".to_owned()); }
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase();
            if path.contains("/recipes/") { domains.insert("recipes".to_owned()); }
            if path.contains("/loot_tables/") || path.contains("/loottables/") { domains.insert("loot_tables".to_owned()); }
            if path.contains("/worldgen/") || path.contains("/biomes/") || path.contains("/dimensions/") {
                domains.insert("worldgen".to_owned());
            }
            if path.contains("/network/") || path.contains("/packets/") || path.contains("/payloads/") {
                domains.insert("networking".to_owned());
            }
            if path.contains("/blockentities/") || path.contains("/block_entities/") {
                domains.insert("blockentities".to_owned());
            }
        }
    }
    domains.into_iter().collect()
}

fn normalized_id_field(id: &str) -> String {
    java_field_name(id, "FIELD")
}

fn write_dummy_keep() {}

fn display_name(_metadata: &ModMetadata) -> String { String::new() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_lore_restores_missing_styles_without_importing_other_variants() {
        let mut selected = vec![
            "Shared description".to_owned(),
            "Targets below half health".to_owned(),
        ];
        let compiled = vec![
            "§6Shared description".to_owned(),
            "§dTargets below half health".to_owned(),
            "§aTargets above half health".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec![
            "§6Shared description",
            "§dTargets below half health",
        ]);
    }

    #[test]
    fn selected_source_lore_keeps_its_own_style_over_compiled_variants() {
        let mut selected = vec![
            "§dTargets below half health".to_owned(),
            "§aTargets above half health".to_owned(),
        ];
        let compiled = vec![
            "§cTargets below half health".to_owned(),
            "§eTargets above half health".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec![
            "§dTargets below half health",
            "§aTargets above half health",
        ]);
    }

    #[test]
    fn ambiguous_compiled_variant_colors_do_not_override_source_lore() {
        let mut selected = vec!["Shared warning".to_owned()];
        let compiled = vec![
            "§cShared warning".to_owned(),
            "§6Shared warning".to_owned(),
        ];
        merge_compiled_lore_styles(&mut selected, &compiled);
        assert_eq!(selected, vec!["Shared warning"]);
    }

    #[test]
    fn real_lost_infinity_compiled_lore_is_emitted_as_styled_native_components() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemAbyssalCurse.class");
        let lore = collect_source_lore(
            fixture.to_string_lossy().as_ref(),
            "",
            &LegacyLanguageLoreIndex::load(&[], "lostinfinity"),
            "abyssal_curse",
        );
        assert!(lore.iter().any(|line| line.contains("Deals 100% Max Health Damage") && line.starts_with("§c")));
        assert!(lore.iter().any(|line| line.contains("Applies Blood Toxin.") && line.starts_with("§2")));
        assert!(lore.iter().any(|line| line.contains("If Blood Toxin is already applied") && line.starts_with("§6")));

        let java = generate_lore_item_java(
            "com.example", "LoreAbyssalCurse", "Item",
            &["net.minecraft.world.item.Item"],
            "Item.Properties properties", "super(properties);", &lore,
        );
        assert!(java.contains("ChatFormatting.RED"));
        assert!(java.contains("ChatFormatting.DARK_GREEN"));
        assert!(java.contains("ChatFormatting.GOLD"));
    }

    #[test]
    fn armor_group_material_and_atlas_names_are_not_emitted_as_extra_items() {
        let armor = ArmorSetSource {
            prefix: "BionicVeggitron".to_owned(),
            registry_name: "bionic_veggitron_armor".to_owned(),
            fields: BTreeMap::from([
                ("helmet".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("body".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("leggings".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
                ("boots".to_owned(), "ItemBionicVeggitronArmor".to_owned()),
            ]),
            registered_piece_ids: BTreeMap::new(),
            source_paths: Vec::new(),
            source_text: String::new(),
        };
        let armor_sources = vec![armor];

        assert!(is_armor_group_registry_alias(
            "lostinfinity:bionic_veggitron_armor", &armor_sources
        ));
        assert!(is_armor_group_registry_alias(
            "lostinfinity:textures/armor/bionic_veggitron_armor.png", &armor_sources
        ));
        assert!(!is_armor_group_registry_alias(
            "lostinfinity:bionic_veggitron_chestplate", &armor_sources
        ));
    }

    #[test]
    fn recovers_parent_only_delayed_projectile_split_profile() {
        let source = r#"
            public class EntitySplitBomb {
                private boolean splitting = false;
                public void setSplitting() { this.splitting = true; }
                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (world.isRemote) {
                        for (int i = 0; i < 2; ++i) { spawnFlameParticle(); }
                    } else if (!this.isDead && this.splitting && this.ticksExisted >= 15
                            && this.getThrower() != null) {
                        for (int i = 0; i < 12; ++i) {
                            EntitySplitBomb child = new EntitySplitBomb(world, posX, posY, posZ);
                            child.setThrower(this.getThrower());
                            child.func_70186_c(this.motionX, this.motionY, this.motionZ, 1.5F, 20.0F);
                            world.spawnEntity(child);
                        }
                        this.playSound(SoundInit.GENERIC_POP, 1.5F, 1.0F);
                        this.setDead();
                    }
                }
            }
        "#;
        let profile = source_projectile_split_profile(source).expect("split profile");
        assert_eq!(profile.delay_ticks, 15);
        assert_eq!(profile.child_count, 12);
        assert_eq!(profile.child_velocity, 1.5);
        assert_eq!(profile.child_inaccuracy, 20.0);
        assert_eq!(profile.sound_id.as_deref(), Some("generic_pop"));
        assert_eq!(profile.sound_volume, 1.5);
        assert_eq!(profile.sound_pitch, 1.0);
    }

    #[test]
    fn split_launcher_is_opt_in_and_runtime_does_not_rearm_children() {
        let source = r#"
            public class ItemSplitLauncher {
                public void func_77659_a() {
                    EntitySplitBomb shot = new EntitySplitBomb(world, player);
                    shot.setSplitting();
                    world.spawnEntity(shot);
                }
            }
        "#;
        assert!(projectile_launch_profile("split_launcher", source).split_on_launch);
        let ordinary = r#"
            public class ItemOrdinaryLauncher {
                public void func_77659_a() {
                    EntitySplitBomb shot = new EntitySplitBomb(world, player);
                    world.spawnEntity(shot);
                }
            }
        "#;
        assert!(!projectile_launch_profile("ordinary_launcher", ordinary).split_on_launch);

        let projectile = ProjectileRecord {
            id: "split_bomb".into(),
            class_name: "EntitySplitBomb".into(),
            source_path: "EntitySplitBomb.java".into(),
            bound_item: Some("split_launcher".into()),
            bound_items: vec!["split_launcher".into()],
            primary_bound_items: vec!["split_launcher".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                split_behavior: Some(ProjectileSplitProfile {
                    delay_ticks: 15,
                    child_count: 12,
                    child_velocity: 1.5,
                    child_inaccuracy: 20.0,
                    sound_id: Some("generic_pop".into()),
                    sound_volume: 1.5,
                    sound_pitch: 1.0,
                }),
            }),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("public void setSplitting()"));
        assert!(java.contains("this.tickCount < 15"));
        assert!(java.contains("this.isRemoved()"));
        assert!(java.contains("childIndex < 12"));
        assert!(java.contains("child.setOwner(this.getOwner())"));
        assert!(java.contains("child.shoot(motion.x, motion.y, motion.z, 1.5F, 20F)"));
        assert!(java.contains("this.discard()"));
        assert!(java.contains("GENERIC_POP"));
        assert!(!java.contains("child.setSplitting()"));
    }

    #[test]
    fn energy_burst_keeps_its_two_source_damage_branches_when_hit_code_is_unavailable() {
        let source = crate::mcreator_projectile::ProjectileSource {
            class_name: "EntityEnergyBurst".into(),
            superclass: "EntityBaseThrowable".into(),
            registry_name: "lostinfinity:energyburst".into(),
            source_path: "EntityEnergyBurst.java".into(),
            source_text: "class EntityEnergyBurst {}".into(),
        };
        let records = collect_native_projectiles(
            &[source],
            &[],
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        );
        assert_eq!(records.len(), 1);
        let impact = records[0].impact.as_ref().expect("Energy Burst impact profile");
        assert_eq!(impact.rules.len(), 2);
        assert_eq!(impact.rules[0].true_damage_multiplier, Some(0.33));
        assert_eq!(impact.rules[0].target_max_fraction, Some(1.0 / 3.0));
        assert_eq!(impact.rules[1].divisor, 3);
        assert_eq!(impact.rules[1].target_min_fraction, Some(1.0 / 3.0 + 0.000001));
    }

    #[test]
    fn generated_fluid_block_receives_a_flowing_fluid_instance() {
        let fluid = NativeFluidSource {
            registry_name: "acid".into(),
            block_registry_name: "acid".into(),
            bucket_registry_name: "acid_bucket".into(),
            source_class: "AcidFluidBlock".into(),
            source_path: "src/AcidFluidBlock.java".into(),
            still_texture: "block/acid_still".into(),
            flowing_texture: "block/acid_flow".into(),
            overlay_texture: None,
            warnings: Vec::new(),
        };

        let generated = generate_mod_fluids_java("com.example", "example", &[fluid]);
        assert!(generated.contains(
            "new LiquidBlock(\n            ModFluids.FLUID_ACID.get(),"
        ));
        assert!(!generated.contains(
            "new LiquidBlock(\n            () -> ModFluids.FLUID_ACID.get(),"
        ));
        assert!(generated.contains(
            "FLUIDS.register(\"acid\", ModFluids::createSource_FLUID_ACID)"
        ));
        assert!(generated.contains(
            "FLUIDS.register(\"flowing_acid\", ModFluids::createFlowing_FLUID_ACID)"
        ));
        assert!(generated.contains(
            "private static BaseFlowingFluid.Source createSource_FLUID_ACID()"
        ));
        assert!(generated.contains(
            "private static BaseFlowingFluid.Flowing createFlowing_FLUID_ACID()"
        ));
    }

    #[test]
    fn generated_dimension_toggle_uses_the_player_starting_dimension() {
        let routes = vec![
            LegacyTeleportRoute {
                destination_dimension: "demo:nonexistence".into(),
                destination_position: Some([776, 41, 348]),
                condition_dimension: Some("demo:nonexistence".into()),
                condition_matches_dimension: Some(false),
                preserve_source_position: false,
                requires_not_sneaking: false,
            },
            LegacyTeleportRoute {
                destination_dimension: "minecraft:overworld".into(),
                destination_position: None,
                condition_dimension: Some("demo:nonexistence".into()),
                condition_matches_dimension: Some(true),
                preserve_source_position: false,
                requires_not_sneaking: false,
            },
        ];
        let source = generate_legacy_action_item_java(
            "com.example.demo",
            "LegacyActionGalaxyBeacon",
            "Item",
            "Item.Properties properties",
            "super(properties);",
            &[],
            &routes,
        );

        assert!(source.contains(
            "String sourceDimension = serverPlayer.level().dimension().location().toString();"
        ));
        assert!(source.contains(
            "if (sourceDimension.equals(\"demo:nonexistence\") == false)"
        ));
        assert!(source.contains(
            "if (sourceDimension.equals(\"demo:nonexistence\") == true)"
        ));
        assert!(!source.contains(
            "if (serverPlayer.level().dimension().location().toString().equals("
        ));
    }

    #[test]
    fn maps_recovered_legacy_ai_tasks_and_normalizes_sound_ids() {
        let task = |target: bool, priority: i32, class: &str, args: &[&str]| AiTask {
            target, priority, class_name: class.into(), args: args.iter().map(|a| a.to_string()).collect(),
        };
        let (expr, _) = map_ai_task(&task(false, 1, "EntityAIWander", &["?", "1.5"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.5D)");
        let (expr, note) = map_ai_task(&task(false, 2, "MyEntityAIWanderALot", &["?", "16"]));
        assert!(expr.is_some() && note.contains("approximates"));
        let (expr, _) = map_ai_task(&task(true, 1, "EntityAIHurtByTarget", &["?", "1"]));
        assert!(expr.unwrap().contains("HurtByTargetGoal"));
        let (expr, note) = map_ai_task(&task(false, 3, "WeirdThing", &[]));
        assert!(expr.is_none() && note.contains("TODO"));
        let (expr, _) = map_ai_task(&task(false, 4, "WaterAvoidingRandomStrollGoal", &["?", "0.8"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomStrollGoal(this, 0.8D)");
        let (expr, _) = map_ai_task(&task(false, 5, "LeapAtTargetGoal", &["?", "0.6"]));
        assert!(expr.unwrap().contains("LeapAtTargetGoal(this, 0.6F)"));
        let (expr, _) = map_ai_task(&task(false, 6, "EntityAIMoveIndoors", &[]));
        assert_eq!(expr.unwrap(), "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new net.minecraft.world.entity.ai.goal.MoveTowardsRestrictionGoal(this, 1.0D) : new net.minecraft.world.entity.ai.goal.RandomLookAroundGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 2, "NearestAttackableTargetGoal", &["?", "EntityVillager"]));
        assert!(expr.unwrap().contains("Villager.class"));
        let (expr, _) = map_ai_task(&task(true, 2, "EntityAINearestAttackableTarget", &["?", "EntityCreeper", "false"]));
        assert!(expr.unwrap().contains("Creeper.class"));
        let (expr, _) = map_ai_task(&task(false, 2, "EntityAIAvoidEntity", &["?", "EntityWolf", "8.0", "0.8", "1.2"]));
        assert!(expr.unwrap().contains("Wolf.class"));
        assert!(legacy_target_entity_class("EntityNotInVanilla").ends_with("LivingEntity.class"));
        let (expr, _) = map_ai_task(&task(false, 7, "EntityAIFollowParent", &["?", "1.4"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.FollowParentGoal(this, 1.4D)");
        let (expr, _) = map_ai_task(&task(false, 8, "EntityAISit", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.SitWhenOrderedToGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 3, "EntityAIOwnerHurtByTarget", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.target.OwnerHurtByTargetGoal(this)");
        let (expr, _) = map_ai_task(&task(true, 4, "EntityAIOwnerHurtTarget", &[]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.target.OwnerHurtTargetGoal(this)");
        let (expr, _) = map_ai_task(&task(false, 9, "EntityAIMoveTowardsTarget", &["?", "1.1", "12"]));
        assert_eq!(expr.unwrap(), "new net.minecraft.world.entity.ai.goal.MoveTowardsTargetGoal(this, 1.1D, 12)");
        let (expr, _) = map_ai_task(&task(false, 10, "EntityAITempt", &["?", "1.2", "Items.wheat", "false"]));
        assert!(expr.unwrap().contains("minecraft:wheat"));
        let (expr, _) = map_ai_task(&task(false, 10, "EntityAITempt", &["?", "1.2", "?", "false"]));
        assert!(expr.is_none(), "an unknown food must remain unsupported instead of becoming poppy");
        assert_eq!(entity_sound_id("orespawn:Alo_Hurt").as_deref(), Some("alo_hurt"));
        assert_eq!(entity_sound_id("mob.cow.say"), None);
    }
    #[test]
    fn emits_recovered_vanilla_breeding_items_in_the_generated_animal() {
        let mut entity = EntityMetadata {
            class_name: "EntityWheatBeast".into(),
            display_name: "Wheat Beast".into(),
            registry_name: "wheat_beast".into(),
            superclass: "EntityAnimal".into(),
            width: 0.9,
            height: 1.2,
            health: 24.0,
            movement_speed: 0.28,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: vec!["EntityAIMate".into()],
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        entity.behavior.breedable = true;
        entity.behavior.breeding_items = vec!["minecraft:wheat".into(), "minecraft:carrot".into()];
        let generated = generate_entity_java("com.example", &entity, None, None);
        assert!(generated.contains("minecraft:wheat"));
        assert!(generated.contains("minecraft:carrot"));
    }

    use tempfile::tempdir;
    use std::io::Write;

    #[test]
    fn ordinary_items_can_register_max_health_hit_hook_wrappers() {
        let item = ItemRecord {
            id: "echo_blade".to_owned(),
            class_name: "EchoBlade".to_owned(),
            source_path: "EchoBlade.java".to_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let rules = [crate::native_combat::NativeMaxHealthAttackItemRule {
            registry_name: "echo_blade".to_owned(),
            divisor: 4,
            multiplier: 1.0,
            hit_return_value: Some(true),
            post_hit_effects: Vec::new(),
            health_conditions: crate::native_combat::NativeMaxHealthAttackHealthConditions::default(),
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            mode_toggle_tag: None,
            lifesteal_on_hit: false,
            cooldown_true_damage: None,
        }];
        let registry = generate_items_java(
            "com.example", "example", &[item], &[], &[], &[], &[], &[], &[], &rules
        );
        assert!(registry.contains("DeferredItem<com.example.item.MaxHealthAttackEchoBlade>"));
        assert!(registry.contains("new com.example.item.MaxHealthAttackEchoBlade("));
        assert!(!registry.contains("\\n"), "generated registry must not contain escaped newline text");
        assert!(registry.contains(
            "ITEMS.register(\"echo_blade\", () -> new com.example.item.MaxHealthAttackEchoBlade(new Item.Properties().stacksTo(1)));"
        ));

        let generated = generate_max_health_attack_item_java(
            "com.example", "example", "MaxHealthAttackEchoBlade",
            "net.minecraft.world.item.Item", 4, 1.0, Some(true), &[],
            &crate::native_combat::NativeMaxHealthAttackHealthConditions {
                target_health_max_fraction: Some(0.5),
                ..Default::default()
            },
            false, false, false, None
        );
        assert!(generated.contains("public class MaxHealthAttackEchoBlade extends net.minecraft.world.item.Item"));
        assert!(generated.contains("import net.minecraft.world.item.Item;"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(attacker, target, 4, 1.0F)"));
        assert!(generated.contains("target.getHealth() <= target.getMaxHealth() * 0.5F"));
        assert!(generated.contains("return true;"));
        assert!(generated.contains("public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker)"));

        let effect_scaled = generate_max_health_attack_item_java(
            "com.example", "example", "EffectScaledVenomBlade",
            "net.minecraft.world.item.Item", 5, 1.0, Some(true), &[],
            &crate::native_combat::NativeMaxHealthAttackHealthConditions::default(),
            false, false, true, Some("bane_mode")
        );
        assert!(effect_scaled.contains("DataComponents.CUSTOM_DATA"));
        assert!(effect_scaled.contains("stackData.getBoolean(\"bane_mode\")"));
        assert!(effect_scaled.contains("target.getActiveEffects().size()"));
        assert!(effect_scaled.contains("CombatDamage.dealMaxHealthDamage(attacker, target, 5, effectCount)"));
        assert!(effect_scaled.contains("if (effectCount <= 0) return true;"));

        let exchanged = generate_max_health_attack_item_java(
            "com.example", "example", "HealthExchangeBlade",
            "net.minecraft.world.item.Item", 1, 0.0, Some(true), &[],
            &crate::native_combat::NativeMaxHealthAttackHealthConditions::default(),
            true, true, false, None
        );
        assert!(exchanged.contains("target instanceof Player"));
        assert!(exchanged.contains("targetFraction = Math.round(target.getHealth() / target.getMaxHealth()"));
        assert!(exchanged.contains("attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth()"));
        assert!(exchanged.contains("target.setHealth(target.getMaxHealth() * attackerFraction)"));
        assert!(exchanged.contains("attacker.setHealth(attacker.getMaxHealth() * targetFraction)"));
        assert!(!exchanged.contains("CombatDamage.dealMaxHealthDamage"));
    }

    #[test]
    fn custom_armor_adapter_uses_the_neo_forge_humanoid_pose_copy_contract() {
        let source = generate_custom_armor_item_java(
            "demo", "RubyHelmet", "ConvertedRubyArmorModel", "ruby_armor", "helmet", 165,
            "demo_mod", Some("textures/armor/ruby_armor.png"), &[]
        );
        assert!(source.contains("public HumanoidModel<?> getHumanoidArmorModel("));
        assert!(source.contains("HumanoidModel<?> original"));
        assert!(source.contains("return this.humanoidModel;"));
        // Keep NeoForge's default getGenericArmorModel implementation: it copies the
        // original humanoid pose into the replacement returned by getHumanoidArmorModel.
        assert!(!source.contains("getGenericArmorModel("));
        assert!(source.contains("this.humanoidModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);"));
        assert!(source.contains("this.animationModel.setArmorSlot(equipmentSlot);"));
        assert!(source.contains("this.humanoidModel.body.visible = slot == EquipmentSlot.CHEST;"));
        assert!(source.contains("getArmorTexture(ItemStack stack, Entity entity, EquipmentSlot slot, ArmorMaterial.Layer layer, boolean innerModel)"));
        assert!(source.contains("ResourceLocation.fromNamespaceAndPath(\"demo_mod\", \"textures/armor/ruby_armor.png\")"));
    }

    #[test]
    fn resolves_direct_get_armor_texture_paths_from_java_source_literals() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let texture = resources.join("assets/lostinfinity/textures/armor/vampyreon_armor.png");
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&texture, b"armor texture").unwrap();
        let source = ArmorSetSource {
            prefix: "vampyreon".into(),
            registry_name: "vampyreon_armor".into(),
            fields: BTreeMap::new(),
            registered_piece_ids: BTreeMap::new(),
            source_paths: Vec::new(),
            source_text: r#"return "lostinfinity:textures/armor/vampyreon_armor.png";"#.into(),
        };
        assert_eq!(find_compiled_armor_texture_file(&resources, "lostinfinity", &source), Some(texture));
    }

    #[test]
    fn resolves_registered_block_textures_from_generated_resources() {
        let temp = tempdir().unwrap();
        let namespace = temp.path().join("assets/examplemod");
        let textures_root = namespace.join("textures");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::create_dir_all(namespace.join("models/block")).unwrap();
        fs::create_dir_all(textures_root.join("blocks")).unwrap();
        fs::create_dir_all(textures_root.join("entity/cthulhu")).unwrap();

        // Mirror packaged output resources. No repo fixture or installed mod is required.
        fs::write(
            namespace.join("blockstates/cthulhu_spawner.json"),
            r#"{ "variants": { "facing=north": { "model": "examplemod:cthulhu_spawner" } } }"#,
        ).unwrap();
        fs::write(
            namespace.join("models/block/cthulhu_spawner.json"),
            r#"{ "parent": "block/orientable", "textures": {
                "top": "examplemod:blocks/cthulhu_spawner_top",
                "front": "examplemod:blocks/cthulhu_spawner_front",
                "side": "examplemod:blocks/cthulhu_spawner_side"
            } }"#,
        ).unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_front.png"), b"front").unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_side.png"), b"side").unwrap();
        fs::write(textures_root.join("blocks/cthulhu_spawner_top.png"), b"top").unwrap();
        fs::write(textures_root.join("entity/cthulhu/cthulhu.png"), b"unrelated entity skin").unwrap();

        let textures = TextureIndex::build(&textures_root);
        let resolved = find_block_texture_from_blockstate(
            &textures, "examplemod", &namespace, "cthulhu_spawner"
        );
        assert_eq!(
            resolved.as_deref(),
            Some("examplemod:blocks/cthulhu_spawner_front"),
            "registered blocks must use the referenced model texture, not an unrelated entity skin"
        );
    }

    #[test]
    fn finds_legacy_namespaced_armor_texture_paths_with_leading_slash() {
        let references = texture_references_from_source(
            r#"return "/lostinfinity:textures/armor/filtration_mask.png";"#,
            false,
        );
        assert!(references.iter().any(|value| value == "lostinfinity:textures/armor/filtration_mask.png"));
    }

    #[test]
    fn resource_location_textures_are_linked_but_model_variants_are_not() {
        let references = texture_references_from_source(
            r#"
                new ResourceLocation("targetmod:items/direct_icon");
                new ResourceLocation(MOD_ID, "items/namespace_constant_icon");
                new ModelResourceLocation("targetmod:ruby", "inventory");
            "#,
            false,
        );
        assert!(references.iter().any(|value| value == "targetmod:items/direct_icon"));
        assert!(references.iter().any(|value| value == "items/namespace_constant_icon"));
        assert!(!references.iter().any(|value| value == "inventory"));
        assert!(!references.iter().any(|value| value == "targetmod:ruby"));
    }

    #[test]
    fn resolves_lost_infinity_item_textures_from_legacy_class_names() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let textures = TextureIndex::build(&fixture.join("assets/lostinfinity/textures"));
        let texture = find_texture_reference_indexed(
            &textures,
            "lostinfinity",
            "ItemAbyssalCurse",
            "xol.lostinfinity.item.weapon.ItemAbyssalCurse",
        );
        assert_eq!(
            texture.as_deref(),
            Some("lostinfinity:items/abyssal_curse"),
            "a legacy Item-prefixed class should match its lowercase texture basename"
        );
    }

    #[test]
    fn emits_flying_and_swimming_navigation_goals_and_path_malus() {
        let mut flyer = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: vec!["EntityAIRandomFly".to_owned()], warnings: Vec::new(),
            behavior: Default::default(),
        };
        flyer.behavior.pathfinding_malus.insert("WATER".to_owned(), -1.0);
        let generated_flyer = generate_entity_java("com.example", &flyer, None, None);
        assert!(generated_flyer.contains("FlyingPathNavigation"));
        assert!(generated_flyer.contains("FlyingMoveControl"));
        assert!(generated_flyer.contains("isNoGravity"));
        assert!(generated_flyer.contains("WaterAvoidingRandomFlyingGoal"));
        assert!(generated_flyer.contains("PathType.WATER"));

        let mut swimmer = flyer.clone();
        swimmer.class_name = "EntityDeepFish".to_owned();
        swimmer.registry_name = "deep_fish".to_owned();
        swimmer.superclass = "EntityWaterAnimal".to_owned();
        swimmer.flying_mob = false;
        swimmer.water_mob = true;
        swimmer.behavior.pathfinding_malus.clear();
        let generated_swimmer = generate_entity_java("com.example", &swimmer, None, None);
        assert!(generated_swimmer.contains("WaterBoundPathNavigation"));
        assert!(generated_swimmer.contains("SmoothSwimmingMoveControl"));
        assert!(generated_swimmer.contains("RandomSwimmingGoal"));
        assert!(!generated_swimmer.contains("FlyingPathNavigation"));
    }

    #[test]
    fn emits_spawn_placement_and_source_specific_dimension_difficulty_and_chance_rules() {
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: Default::default(),
        };
        entity.behavior.spawn_rules = crate::mod_graph::SpawnBehavior {
            has_spawn_predicate: false, dimension_id: Some(0), reject_peaceful: true, random_chance_one_in: Some(5),
        };
        let generated = generate_entity_spawn_placements_java("com.example", &[entity]);
        assert!(generated.contains("SpawnPlacementTypes.NO_RESTRICTIONS"));
        assert!(generated.contains("Heightmap.Types.WORLD_SURFACE"));
        assert!(generated.contains("level.getLevel().dimension() == Level.OVERWORLD"));
        assert!(generated.contains("level.getDifficulty() != Difficulty.PEACEFUL"));
        assert!(generated.contains("random.nextInt(5) == 0"));
        assert!(generated.contains("RegisterSpawnPlacementsEvent.Operation.REPLACE"));
    }

    #[test]
    fn applies_renderer_scale_to_regular_mob_models_without_resizing_hitbox() {
        let temp = tempdir().unwrap();
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantSkyworm".to_owned(),
            display_name: "Deviant Skyworm".to_owned(),
            registry_name: "deviant_skyworm".to_owned(),
            superclass: "EntityFloatingDeviant".to_owned(),
            width: 2.5, height: 2.8, health: 200.0, movement_speed: 0.25,
            attack_damage: 0.0, armor: 0.0, follow_range: 64.0, xp: 0,
            fire_immune: false, water_mob: false, flying_mob: true,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: Default::default(),
        };
        entity.behavior.render_scale = Some(3.0);
        let generated = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity], &[], &[], &[], &[], &[]
        );
        assert!(generated.contains("poseStack.scale(3F, 3F, 3F)"));
    }

    #[test]
    fn entity_registry_uses_mob_category_enum_constants() {
        let entity = EntityMetadata {
            class_name: "EntityRubyBeast".to_owned(),
            display_name: "Ruby Beast".to_owned(),
            registry_name: "ruby_beast".to_owned(),
            superclass: "EntityMob".to_owned(),
            width: 0.8,
            height: 1.9,
            health: 30.0,
            movement_speed: 0.25,
            attack_damage: 5.0,
            armor: 2.0,
            follow_range: 24.0,
            xp: 7,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
         behavior: Default::default(), };
        let generated = generate_entities_java(
            "com.example.converted", "converted", &[entity], &[], &[], &BTreeSet::new()
        );
        assert!(generated.contains("MobCategory.MONSTER"));
        assert!(!generated.contains("MobCategory::MONSTER"));
    }

    #[test]
    fn entity_renderer_imports_generated_entity_classes_from_entity_package() {
        let temp = tempdir().unwrap();
        let entities = vec![EntityMetadata {
            class_name: "EntityRubyBeast".to_owned(),
            display_name: "Ruby Beast".to_owned(),
            registry_name: "ruby_beast".to_owned(),
            superclass: "EntityMob".to_owned(),
            width: 0.8,
            height: 1.9,
            health: 30.0,
            movement_speed: 0.25,
            attack_damage: 5.0,
            armor: 2.0,
            follow_range: 24.0,
            xp: 7,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
         behavior: Default::default(), }];

        let generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &entities, &[], &[], &[], &[], &[]
        );

        assert!(generated.contains("package com.example.converted.client;"));
        assert!(generated.contains("import com.example.converted.entity.*;"));
        assert!(!generated.contains("import com.example.converted.client.model.*;"));
        assert!(generated.contains("MobRenderer<ConvertedEntityRubyBeast"));
        assert!(generated.contains("getTextureLocation(ConvertedEntityRubyBeast entity)"));

        let mut cow_entity = entities[0].clone();
        cow_entity.behavior.vanilla_model = Some("ModelCow".to_owned());
        let cow_generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &[cow_entity], &[], &[], &[], &[], &[]
        );
        assert!(cow_generated.contains(
            "new MobRenderer<ConvertedEntityRubyBeast, net.minecraft.client.model.CowModel<ConvertedEntityRubyBeast>>(context"
        ));
        assert!(cow_generated.contains("getTextureLocation(ConvertedEntityRubyBeast entity)"));

        let mut spider_entity = entities[0].clone();
        spider_entity.behavior.vanilla_model = Some("ModelSpider".to_owned());
        let spider_generated = generate_entity_renderers_java(
            "com.example.converted", "converted", temp.path(), &[spider_entity], &[], &[], &[], &[], &[]
        );
        assert!(spider_generated.contains(
            "new MobRenderer<ConvertedEntityRubyBeast, net.minecraft.client.model.SpiderModel<ConvertedEntityRubyBeast>>(context"
        ));
    }

    #[test]
    fn deviant_texture_stages_are_used_by_vanilla_and_fallback_renderers() {
        let temp = tempdir().unwrap();
        let mut entity = EntityMetadata {
            class_name: "EntityDeviantPiglin".to_owned(),
            display_name: "Deviant Piglin".to_owned(),
            registry_name: "deviant_piglin".to_owned(),
            superclass: "EntityDeviantMob".to_owned(),
            width: 0.6,
            height: 1.95,
            health: 80.0,
            movement_speed: 0.3,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        entity.behavior.vanilla_model = Some("ModelPig".to_owned());
        let registration = crate::mod_graph::RendererRegistration {
            entity_class: "EntityDeviantPiglin".to_owned(),
            renderer_class: "RenderDeviantPiglin".to_owned(),
            model_class: "ModelDeviantPiglin".to_owned(),
            model_args: Vec::new(),
            renderer_args: Vec::new(),
            shadow_size: 0.5,
            visual_scale: 1.0,
            texture_refs: Vec::new(),
            mutation_texture_refs: BTreeMap::from([
                (1, "textures/entity/deviant/super_deviantpiglin_1.png".to_owned()),
                (2, "textures/entity/deviant/super_deviantpiglin_2.png".to_owned()),
                (3, "textures/entity/deviant/super_deviantpiglin_3.png".to_owned()),
            ]),
            source_class: "RenderDeviantPiglin.java".to_owned(),
            source_offset: 0,
        };
        let generated = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity.clone()], &[], &[], &[], &[],
            &[registration.clone()]
        );
        assert!(generated.contains("case 1 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_1.png\")"));
        assert!(generated.contains("case 2 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_2.png\")"));
        assert!(generated.contains("case 3 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_3.png\")"));
        assert!(generated.contains("switch (entity.getLegacyMutation())"));
        assert!(generated.contains("net.minecraft.client.model.PigModel<ConvertedEntityDeviantPiglin>"));

        entity.behavior.vanilla_model = None;
        let fallback = generate_entity_renderers_java(
            "com.example", "example", temp.path(), &[entity], &[], &[], &[], &[],
            &[registration]
        );
        assert!(fallback.contains("switch (entity.getLegacyMutation())"));
        assert!(fallback.contains(
            "case 3 -> ResourceLocation.fromNamespaceAndPath(\"example\", \"textures/entity/deviant/super_deviantpiglin_3.png\")"
        ));
    }

    #[test]
    fn uses_legacy_unlocalized_name_translation_for_registry_display_name() {
        let mut localization = Map::new();
        localization.insert("item.demo.rubyBlade".to_owned(), json!("Ruby Blade"));
        localize_generated_entry(
            &mut localization,
            "item.demo.ruby_sword".to_owned(),
            "demo",
            "item",
            "ruby_sword",
            r#"class RubySword extends Item { RubySword() { setUnlocalizedName("rubyBlade"); } }"#,
        );
        assert_eq!(localization["item.demo.ruby_sword"], "Ruby Blade");
    }

    #[test]
    fn writes_item_and_block_models_with_matching_copied_textures() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let resources = tempdir().unwrap();
        let source_textures = fixture.join("assets/lostinfinity/textures");
        let target_textures = resources.path().join("assets/lostinfinity/textures");
        for entry in WalkDir::new(&source_textures).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let relative = entry.path().strip_prefix(&source_textures).unwrap();
            let destination = target_textures.join(relative);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::copy(entry.path(), destination).unwrap();
        }

        let items = vec![ItemRecord {
            id: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_path: fixture.join("xol/lostinfinity/item/weapon/ItemAbyssalCurse.class").to_string_lossy().into_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        }];
        let blocks = vec![BlockRecord {
            id: "cthulhu_spawner".to_owned(),
            class_name: "BlockCthulhuSpawner".to_owned(),
            source_path: fixture.join("xol/lostinfinity/block/misc/BlockCthulhuSpawner.class").to_string_lossy().into_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        }];

        write_native_resources(resources.path(), "lostinfinity", &items, &[], &blocks, &[], &[]).unwrap();

        let item_model: Value = serde_json::from_slice(&fs::read(
            resources.path().join("assets/lostinfinity/models/item/abyssal_curse.json")
        ).unwrap()).unwrap();
        assert_eq!(item_model["textures"]["layer0"], "lostinfinity:items/abyssal_curse");

        let block_model: Value = serde_json::from_slice(&fs::read(
            resources.path().join("assets/lostinfinity/models/block/cthulhu_spawner.json")
        ).unwrap()).unwrap();
        assert_eq!(
            block_model["textures"]["all"].as_str(),
            Some("lostinfinity:blocks/cthulhu_spawner_front"),
            "the class has no texture literal, so its named front-face asset must be recovered generically: {block_model}"
        );
    }

    #[test]
    fn resolves_compiled_armor_texture_paths_and_bare_item_texture_identifiers() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let textures = TextureIndex::build(&fixture.join("assets/lostinfinity/textures"));
        let class_path = fixture.join("xol/lostinfinity/item/armor/ItemFiltrationMask.class");
        let resolved = find_texture_reference_for_source_indexed(
            &textures,
            "lostinfinity",
            &class_path.to_string_lossy(),
            "",
            false,
        );
        assert_eq!(resolved.as_deref(), Some("lostinfinity:armor/filtration_mask"));

        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path().join("textures/items")).unwrap();
        fs::write(temp.path().join("textures/items/ruby_icon.png"), b"png").unwrap();
        let texture_index = TextureIndex::build(&temp.path().join("textures"));
        let bare_name = find_texture_reference_from_compiled_literals(
            &texture_index,
            "converted",
            &["ruby_icon".to_owned()],
            false,
        );
        assert_eq!(bare_name.as_deref(), Some("converted:items/ruby_icon"));
    }

    #[test]
    fn links_forge_112_item_and_block_texture_apis_to_native_121_models() {
        let temp = tempdir().unwrap();
        let textures = temp.path().join("assets/targetmod/textures");
        for relative in [
            "items/custom_item_icon.png",
            "items/obfuscated_item_icon.png",
            "blocks/custom_block_icon.png",
            "blocks/obfuscated_block_icon.png",
        ] {
            let path = textures.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"png").unwrap();
        }

        let items = vec![
            ItemRecord {
                id: "registered_item".to_owned(),
                class_name: "RegisteredItem".to_owned(),
                source_path: "RegisteredItem.java".to_owned(),
                source_text: r#"
                    public class RegisteredItem extends Item {
                        private static final String iconName = "targetmod:items/custom_item_icon";
                    }
                "#.to_owned(),
                stack_size: 64, kind: "item".to_owned(), lore: Vec::new(),
                projectile_entity: None, food: None, durability: None, rarity: None,
                fire_resistant: false, craft_remainder: None, no_repair: false,
                warnings: Vec::new(),
            },
            ItemRecord {
                id: "obfuscated_item".to_owned(),
                class_name: "ObfuscatedItem".to_owned(),
                source_path: "ObfuscatedItem.java".to_owned(),
                source_text: r#"
                    public class ObfuscatedItem extends Item {
                        public ObfuscatedItem() { func_111206_d("targetmod:items/obfuscated_item_icon"); }
                    }
                "#.to_owned(),
                stack_size: 64, kind: "item".to_owned(), lore: Vec::new(),
                projectile_entity: None, food: None, durability: None, rarity: None,
                fire_resistant: false, craft_remainder: None, no_repair: false,
                warnings: Vec::new(),
            },
        ];
        let blocks = vec![
            BlockRecord {
                id: "registered_block".to_owned(),
                class_name: "RegisteredBlock".to_owned(),
                source_path: "RegisteredBlock.java".to_owned(),
                properties: Map::new(), plant_like: false, shape: "cube".to_owned(),
                source_text: r#"
                    public class RegisteredBlock extends Block {
                        private static final ResourceLocation TEXTURE =
                            new ResourceLocation("targetmod:blocks/custom_block_icon");
                    }
                "#.to_owned(),
                warnings: Vec::new(),
            },
            BlockRecord {
                id: "obfuscated_block".to_owned(),
                class_name: "ObfuscatedBlock".to_owned(),
                source_path: "ObfuscatedBlock.java".to_owned(),
                properties: Map::new(), plant_like: false, shape: "cube".to_owned(),
                source_text: r#"
                    public class ObfuscatedBlock extends Block {
                        public ObfuscatedBlock() { func_149658_d("targetmod:blocks/obfuscated_block_icon"); }
                    }
                "#.to_owned(),
                warnings: Vec::new(),
            },
        ];

        write_native_resources(temp.path(), "targetmod", &items, &[], &blocks, &[], &[]).unwrap();

        for (id, expected) in [
            ("registered_item", "targetmod:items/custom_item_icon"),
            ("obfuscated_item", "targetmod:items/obfuscated_item_icon"),
        ] {
            let model: Value = serde_json::from_slice(&fs::read(
                temp.path().join(format!("assets/targetmod/models/item/{id}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["layer0"], expected, "{id} model: {model}");
        }
        for (id, expected) in [
            ("registered_block", "targetmod:blocks/custom_block_icon"),
            ("obfuscated_block", "targetmod:blocks/obfuscated_block_icon"),
        ] {
            let model: Value = serde_json::from_slice(&fs::read(
                temp.path().join(format!("assets/targetmod/models/block/{id}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["all"], expected, "{id} model: {model}");
        }
    }

    #[test]
    fn resolves_legacy_item_texture_names_to_imported_target_assets() {
        let temp = tempdir().unwrap();
        let textures = temp.path().join("textures");
        fs::create_dir_all(textures.join("items")).unwrap();
        fs::write(textures.join("items/ruby_icon.png"), b"png").unwrap();

        let resolved = find_texture_reference_from_source(
            &textures,
            "targetmod",
            r#"class RubyItem extends Item { RubyItem() { setTextureName("oldmod:items/Ruby_Icon"); } }"#,
            false,
        );
        assert_eq!(resolved.as_deref(), Some("targetmod:items/ruby_icon"));
    }

    #[test]
    fn links_compiled_filtration_mask_texture_and_custom_armor_model() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let armor_sources = crate::mcreator_armor::discover_armor_sources(&[fixture.clone()]).unwrap();
        let resources = tempdir().unwrap();
        let source_texture = fixture.join("assets/lostinfinity/textures/armor/filtration_mask.png");
        let target_texture = resources.path()
            .join("assets/lostinfinity/textures/armor/filtration_mask.png");
        fs::create_dir_all(target_texture.parent().unwrap()).unwrap();
        fs::copy(&source_texture, &target_texture).unwrap();

        let armors = collect_native_armors(
            &armor_sources,
            &[],
            &LegacyLanguageLoreIndex::default(),
            &BTreeMap::new(),
            &[],
            resources.path(),
            "lostinfinity",
        ).unwrap();
        let mask = armors.iter()
            .find(|armor| armor.source_prefix.eq_ignore_ascii_case("FiltrationMask"))
            .expect("Filtration Mask should become a native armor set/material");
        assert_eq!(mask.pieces.len(), 1);
        let piece = &mask.pieces[0];
        assert_eq!(piece.part, "helmet");
        assert_eq!(piece.id, "filtration_mask");
        assert_eq!(
            mask.armor_texture_path.as_deref(),
            Some("textures/armor/filtration_mask.png"),
            "NeoForge's item texture override must resolve to the copied legacy texture path without a duplicated textures/ segment"
        );
        assert!(piece.generated_model_class.as_deref().is_some_and(|name| name.contains("ModelArmorFiltrationMask")));
        assert!(piece.model_source_path.as_deref().is_some_and(|path| {
            Path::new(path).file_name().and_then(|name| name.to_str())
                == Some("ModelArmorFiltrationMask.class")
        }));
        assert!(resources.path().join("assets/lostinfinity/textures/models/armor/filtration_mask_layer_1.png").is_file());
        assert!(resources.path().join("assets/lostinfinity/textures/models/armor/filtration_mask_layer_2.png").is_file());

        let mut model_warnings = Vec::new();
        let models = collect_native_armor_models(&armors, "lostinfinity", "com.example.converted", &mut model_warnings);
        // The fixture has several armor sets with compiled geometry (Filtration Mask,
        // Bionic Veggitron, ...); every distinct geometry class must be emitted once.
        let expected_models: BTreeSet<&str> = armors.iter()
            .flat_map(|armor| armor.pieces.iter())
            .filter_map(|piece| piece.model_source_path.as_deref())
            .collect();
        assert_eq!(
            models.len(), expected_models.len(),
            "each discovered compiled armor geometry should be emitted exactly once: {model_warnings:?}"
        );
        let mask_model = models.iter()
            .find(|model| model.generated_class == "ConvertedModelArmorFiltrationMask")
            .unwrap_or_else(|| panic!("the Filtration Mask geometry should be emitted: {model_warnings:?}"));
        assert!(mask_model.model_java.contains("class ConvertedModelArmorFiltrationMask"));
        assert!(
            mask_model.model_java.contains("PartDefinition field_78116_c = bridgeHeadAnchor.addOrReplaceChild")
                || mask_model.model_java.contains("PartDefinition head = bridgeHeadAnchor.addOrReplaceChild"),
            "the legacy biped head bone must remain nested below the HumanoidModel head anchor"
        );
        assert!(
            mask_model.model_java.contains("root.getChild(\"head\").getChild(\"head\")"),
            "the animated legacy head node must be a child of the rendered head anchor"
        );
    }

    #[test]
    fn generated_armor_sources_import_their_model_types_and_lore_formatting() {
        let model = NativeArmorModelSource {
            source_path: "ModelArmorWing.class".to_owned(),
            generated_class: "ConvertedModelArmorWing".to_owned(),
            model_java: String::new(),
            animation_java: None,
        };
        let second_model = NativeArmorModelSource {
            source_path: "ModelArmorMask.class".to_owned(),
            generated_class: "ConvertedModelArmorMask".to_owned(),
            model_java: String::new(),
            animation_java: None,
        };
        let event_java = generate_armor_models_event_java(
            "com.example.converted",
            &[model, second_model],
        );
        assert!(event_java.contains(
            "import com.example.converted.client.model.ConvertedModelArmorMask;\nimport com.example.converted.client.model.ConvertedModelArmorWing;\nimport com.example.converted.NeoForgeMod;"
        ));
        assert!(event_java.contains(
            "event.registerLayerDefinition(ConvertedModelArmorWing.LAYER_LOCATION, ConvertedModelArmorWing::createBodyLayer);"
        ));
        assert!(event_java.contains(
            "event.registerLayerDefinition(ConvertedModelArmorMask.LAYER_LOCATION, ConvertedModelArmorMask::createBodyLayer);"
        ));

        let item_java = generate_custom_armor_item_java(
            "com.example.converted",
            "CustomArmorWing",
            "ConvertedModelArmorWing",
            "wing_armor",
            "helmet",
            100,
            "com.example.converted",
            Some("textures/armor/wing_armor.png"),
            &["§6Golden legacy lore".to_owned()],
        );
        assert!(item_java.contains("ResourceLocation.fromNamespaceAndPath(\"com.example.converted\", \"textures/armor/wing_armor.png\")"));
        assert!(item_java.contains("import net.minecraft.ChatFormatting;"));
        assert!(item_java.contains("ChatFormatting.GOLD"));
    }

    #[test]
    fn assigns_generated_items_and_block_items_to_recovered_creative_tabs() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("BaseBlade.java"), r#"
            class BaseBlade extends Item {
                BaseBlade() { setCreativeTab(CreativeTabs.tabCombat); }
            }
            class RubyBlade extends BaseBlade { }
        "#).unwrap();
        fs::write(temp.path().join("CustomTabs.java"), r#"
            class CustomTabs {
                public static final CreativeTabs RUBY_TAB = new CreativeTabs("ruby_gems");
                public static final Supplier<CreativeModeTab> MODERN_RUBY_TAB =
                    CREATIVE_TABS.register("modern_ruby", () -> CreativeModeTab.builder()
                        .title(Component.literal("The Ruby Arsenal"))
                        .displayItems((params, output) -> {
                            output.accept(ModItems.RUBY_GEM.get());
                            output.accept(ModItems.RUBY_BLADE.get());
                        })
                        .build());
            }
            class RubyGem extends Item {
                RubyGem() { setCreativeTab(CustomTabs.RUBY_TAB); }
            }
        "#).unwrap();
        let catalog = CreativeTabCatalog::load(&[temp.path().to_path_buf()]);
        let mut items = vec![ItemRecord {
            id: "ruby_blade".to_owned(),
            class_name: "RubyBlade".to_owned(),
            source_path: "RubyBlade.java".to_owned(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        }];
        items.push(ItemRecord {
            id: "ruby_gem".to_owned(),
            class_name: "RubyGem".to_owned(),
            source_path: "CustomTabs.java".to_owned(),
            source_text: String::new(),
            stack_size: 64,
            kind: "item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        });
        let blocks = vec![BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "RubyOre".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        }];
        let block_sources = vec![BlockSource {
            class_name: "RubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "ruby_ore".to_owned(),
            source_path: "RubyOre.java".to_owned(),
            source_text: "setCreativeTab(CreativeTabs.tabBlock);".to_owned(),
        }];

        let assignments = native_creative_tab_assignments(
            &catalog, &items, &[], &blocks, &[], &[], &block_sources,
            &BTreeMap::from([
                ("RUBY_GEM".to_owned(), BTreeSet::from(["ruby_gem".to_owned()])),
                ("RUBY_BLADE".to_owned(), BTreeSet::from(["ruby_blade".to_owned()])),
            ]),
        );
        assert!(assignments["BUILDING_BLOCKS"].contains("BLOCK_ITEM_RUBY_ORE"));
        assert!(assignments["CUSTOM::ruby_gems"].contains("ITEM_RUBY_GEM"));
        assert!(assignments["CUSTOM::modern_ruby"].contains("ITEM_RUBY_GEM"));
        assert!(assignments["CUSTOM::modern_ruby"].contains("ITEM_RUBY_BLADE"));
        assert!(!assignments.get("COMBAT").is_some_and(|fields| fields.contains("ITEM_RUBY_BLADE")));

        let generated = generate_creative_tabs_java("com.example", "example", &assignments, &[], &catalog.custom_tabs);
        assert!(generated.contains("BuildCreativeModeTabContentsEvent"));
        assert!(generated.contains("modEventBus.addListener(ModCreativeTabs::addConvertedItems)"));
        assert!(generated.contains("CreativeModeTabs.BUILDING_BLOCKS"));
        assert!(generated.contains("ModItems.ITEM_RUBY_BLADE.get()"));
        assert!(generated.contains("ModItems.BLOCK_ITEM_RUBY_ORE.get()"));
        assert!(generated.contains("DeferredRegister.create(Registries.CREATIVE_MODE_TAB, NeoForgeMod.MOD_ID)"));
        assert!(generated.contains("CREATIVE_TABS.register(\"ruby_gems\""));
        assert!(generated.contains("CREATIVE_TABS.register(\"modern_ruby\""));
        assert!(generated.contains(".title(Component.translatable(\"itemGroup.example.modern_ruby\"))"));
        assert!(generated.contains(".title(Component.translatable(\"itemGroup.example.ruby_gems\"))"));
        assert!(generated.contains("output.accept(ModItems.ITEM_RUBY_GEM.get())"));
        assert!(generated.contains("ITEM_RUBY_GEM.get()"));
        assert!(generated.find("CREATIVE_TABS.register(\"ruby_gems\"").unwrap()
            < generated.find("addConvertedItems(BuildCreativeModeTabContentsEvent").unwrap());

        // The final @Mod entrypoint, not an earlier intermediate write, must
        // attach both the custom tab DeferredRegister and the vanilla-tab listener.
        let entrypoint = generate_mod_entrypoint(
            "com.example", "example",
            false, false, false, false, false, false,
            false, false, false, false, true,
        );
        assert!(entrypoint.contains("import com.example.registry.ModCreativeTabs;"));
        assert!(entrypoint.contains("ModCreativeTabs.register(modEventBus);"));
        assert!(entrypoint.find("ModItems.register(modEventBus);").unwrap()
            < entrypoint.find("ModCreativeTabs.register(modEventBus);").unwrap());
    }

    #[test]
    fn infers_minimal_blocks_from_matching_blockstate_namespace_only() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("assets/demo/blockstates")).unwrap();
        fs::create_dir_all(root.join("assets/dependency/blockstates")).unwrap();
        fs::write(root.join("mcmod.info"), r#"{"modid":"demo","name":"Demo Mod"}"#).unwrap();
        fs::write(root.join("assets/demo/blockstates/ruby_ore.json"), r#"{"variants":{"":{"model":"demo:block/ruby_ore"}}}"#).unwrap();
        fs::write(root.join("assets/dependency/blockstates/other_ore.json"), r#"{"variants":{"":{"model":"dependency:block/other_ore"}}}"#).unwrap();

        let mut warnings = Vec::new();
        let found = discover_blockstate_fallbacks(&[root.to_path_buf()], "demo", &mut warnings);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].registry_name, "ruby_ore");
        assert_eq!(found[0].class_name, "ResourceBlockstateFallback");
        assert!(warnings.iter().any(|warning| warning.contains("inferred from the mod's blockstate JSON")));
    }

    #[test]
    fn detects_versioned_api_overrides_and_typed_calls_for_port_report() {
        let temp = tempdir().unwrap();
        fs::write(
            temp.path().join("ExampleItem.java"),
            r#"
                class ExampleItem extends Item {
                    public ItemStack onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem();
                        stack.getItem();
                        GameRegistry.registerItem(this, "example_item");
                        return stack;
                    }
                }
            "#,
        ).unwrap();

        let found = detect_legacy_api_methods(&[temp.path().to_path_buf()], None);
        assert!(found.iter().any(|entry| entry.source_owner == "Item" && entry.source_method == "onItemRightClick"));
        assert!(found.iter().any(|entry| entry.source_owner == "ItemStack" && entry.source_method == "getItem"));
        assert!(found.iter().any(|entry| entry.source_owner == "GameRegistry" && entry.source_method == "registerItem"));
    }

    #[test]
    fn java_registry_field_names_keep_registry_word_boundaries() {
        assert_eq!(java_field_name("ruby_beast", "ENTITY"), "ENTITY_RUBY_BEAST");
        assert_eq!(java_field_name("iron-ore", "BLOCK"), "BLOCK_IRON_ORE");
        assert_eq!(java_field_name("1st_item", "ITEM"), "ITEM_N_1ST_ITEM");
    }

    #[test]
    fn generated_facing_blocks_register_the_facing_property_used_by_blockstates() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("spawner", "horizontal_directional"),
            make_block("six_way_rod", "directional"),
        ];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        assert!(generated.contains("BlockStateProperties.HORIZONTAL_FACING"));
        assert!(generated.contains("BlockStateProperties.FACING"));
        assert!(generated.contains("createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder)"));
        assert!(generated.contains("context.getHorizontalDirection().getOpposite()"));
        assert!(generated.contains("context.getClickedFace()"));
        assert!(generated.contains("() -> new FacingBlockSpawner("));
    }

    #[test]
    fn cross_and_crop_model_families_default_to_non_solid_non_occluding() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: "GenericBlock".to_owned(),
            source_path: "GenericBlock.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![make_block("field_grass", "cross"), make_block("field_crop", "crop")];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        assert_eq!(generated.matches(".noCollission()").count(), 2);
        assert_eq!(generated.matches(".noOcclusion()").count(), 2);
    }

    #[test]
    fn generated_integer_variant_blocks_register_their_blockstate_property() {
        let block = BlockRecord {
            id: "rough_coral".to_owned(),
            class_name: "BlockRoughCoral".to_owned(),
            source_path: "BlockRoughCoral.class".to_owned(),
            properties: serde_json::from_value(json!({
                "native_state_property": "amount",
                "native_state_min": 0,
                "native_state_max": 15
            })).unwrap(),
            plant_like: false,
            shape: "integer_property".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        assert!(generated.contains("import net.minecraft.world.level.block.state.properties.IntegerProperty;"));
        assert!(generated.contains("IntegerProperty.create(\"amount\", 0, 15)"));
        assert!(generated.contains("builder.add(AMOUNT);"));
        assert!(generated.contains("this.stateDefinition.any().setValue(AMOUNT, 0)"));
        assert!(generated.contains("FacingBlockRoughCoral extends Block"));
        assert!(generated.contains("BLOCKS.register(\"rough_coral\""));
    }

    #[test]
    fn generated_blocks_use_state_aware_native_classes_for_world_models() {
        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like: matches!(shape, "cross" | "crop"),
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("wood_log", "pillar"),
            make_block("oak_fence", "fence"),
            make_block("stone_wall", "wall"),
            make_block("wheat_crop", "crop"),
            make_block("glass_slab", "slab"),
            make_block("brick_stairs", "stairs"),
        ];
        let generated = generate_blocks_java("com.example", "example", &blocks, &[], &[]);
        for (id, expected) in [
            ("wood_log", "new RotatedPillarBlock("),
            ("oak_fence", "new FenceBlock("),
            ("stone_wall", "new WallBlock("),
            ("wheat_crop", "new CropBlock("),
            ("glass_slab", "new SlabBlock("),
            ("brick_stairs", "new StairBlock("),
        ] {
            assert!(
                generated.contains(&format!("BLOCKS.register(\"{id}\"")),
                "missing block registration for {id}"
            );
            assert!(generated.contains(expected), "missing {expected} for {id}: {generated}");
        }
    }

    #[test]
    fn generated_blocks_apply_legacy_light_opacity_without_disabling_face_occlusion() {
        let block = BlockRecord {
            id: "filtered_glass".to_owned(),
            class_name: "FilteredGlass".to_owned(),
            source_path: "FilteredGlass.class".to_owned(),
            properties: serde_json::from_value(json!({
                "hardness": 0.3,
                "resistance": 1.5,
                "light_opacity": 4,
                "light_level": 7
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        assert!(generated.contains("protected int getLightBlock(BlockState state, BlockGetter level, BlockPos pos)"));
        assert!(generated.contains("return 4;"));
        assert!(generated.contains(".lightLevel(state -> 7)"));
        assert!(!generated.contains(".noOcclusion()"));
    }

    #[test]
    fn generates_missing_native_blockstates_for_logs_fences_walls_crops_and_facing() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let make_block = |id: &str, shape: &str, plant_like: bool| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Converted{}", java_type_identifier(id)),
            source_path: format!("{id}.class"),
            properties: Map::new(),
            plant_like,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("axis_log", "pillar", false),
            make_block("fence", "fence", false),
            make_block("wall", "wall", false),
            make_block("crop", "crop", true),
            make_block("cross", "cross", false),
            make_block("machine", "horizontal_directional", false),
            make_block("six_way", "directional", false),
        ];
        write_native_resources(&resources, "shapes", &[], &[], &blocks, &[], &[]).unwrap();
        let root = resources.join("assets/shapes/blockstates");
        let log: Value = serde_json::from_slice(&fs::read(root.join("axis_log.json")).unwrap()).unwrap();
        assert!(log["variants"].get("axis=x").is_some());
        assert!(log["variants"].get("axis=y").is_some());
        assert!(log["variants"].get("axis=z").is_some());

        let fence: Value = serde_json::from_slice(&fs::read(root.join("fence.json")).unwrap()).unwrap();
        assert!(fence["multipart"].as_array().unwrap().len() >= 5);
        let wall: Value = serde_json::from_slice(&fs::read(root.join("wall.json")).unwrap()).unwrap();
        assert!(wall["multipart"].as_array().unwrap().len() >= 9);
        let crop: Value = serde_json::from_slice(&fs::read(root.join("crop.json")).unwrap()).unwrap();
        assert_eq!(crop["variants"].as_object().unwrap().len(), 8);
        let cross: Value = serde_json::from_slice(&fs::read(root.join("cross.json")).unwrap()).unwrap();
        assert!(cross["variants"].get("").is_some());
        let horizontal: Value = serde_json::from_slice(&fs::read(root.join("machine.json")).unwrap()).unwrap();
        assert!(horizontal["variants"].get("facing=north").is_some());
        assert!(horizontal["variants"].get("facing=west").is_some());
        let directional: Value = serde_json::from_slice(&fs::read(root.join("six_way.json")).unwrap()).unwrap();
        assert_eq!(directional["variants"].as_object().unwrap().len(), 6);
        assert!(resources.join("assets/shapes/models/block/axis_log.json").is_file());
        assert!(resources.join("assets/shapes/models/block/fence_post.json").is_file());
        assert!(resources.join("assets/shapes/models/block/wall_side_tall.json").is_file());
        assert!(resources.join("assets/shapes/models/block/crop.json").is_file());
    }

    #[test]
    fn generated_blocks_keep_light_and_extended_behaviour_properties() {
        let block = BlockRecord {
            id: "glowing_special".to_owned(),
            class_name: "GlowingSpecial".to_owned(),
            source_path: "GlowingSpecial.java".to_owned(),
            properties: serde_json::from_value(json!({
                "hardness": 4.0,
                "resistance": 18.0,
                "friction": 0.91,
                "speed_factor": 0.7,
                "jump_factor": 1.2,
                "light_level": 13,
                "no_collision": true,
                "no_occlusion": true,
                "ignited_by_lava": true,
                "replaceable": true,
                "force_solid_off": true,
                "no_terrain_particles": true,
                "dynamic_shape": true,
                "liquid": true,
                "no_loot_table": true,
                "is_valid_spawn": false,
                "map_color": "DyeColor.ORANGE",
                "push_reaction": "DESTROY",
                "instrument": "BELL",
                "offset_type": "XYZ",
                "emissive_rendering": true,
                "is_suffocating": false,
                "is_view_blocking": false,
                "is_redstone_conductor": true,
                "has_post_process": true
            })).unwrap(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let generated = generate_blocks_java("com.example", "example", &[block], &[], &[]);
        for expected in [
            ".lightLevel(state -> 13)",
            ".friction(0.91F)",
            ".speedFactor(0.7F)",
            ".jumpFactor(1.2F)",
            ".noCollission()",
            ".noOcclusion()",
            ".ignitedByLava()",
            ".replaceable()",
            ".forceSolidOff()",
            ".noTerrainParticles()",
            ".dynamicShape()",
            ".liquid()",
            ".noLootTable()",
            ".isValidSpawn((state, level, pos, entityType) -> false)",
            ".mapColor(net.minecraft.world.item.DyeColor.ORANGE)",
            ".pushReaction(net.minecraft.world.level.material.PushReaction.DESTROY)",
            ".instrument(net.minecraft.world.level.block.state.properties.NoteBlockInstrument.BELL)",
            ".offsetType(BlockBehaviour.OffsetType.XYZ)",
            ".emissiveRendering((state, level, pos) -> true)",
            ".isSuffocating((state, level, pos) -> false)",
            ".isViewBlocking((state, level, pos) -> false)",
            ".isRedstoneConductor((state, level, pos) -> true)",
            ".hasPostProcess((state, level, pos) -> true)",
        ] {
            assert!(generated.contains(expected), "missing generated property {expected}: {generated}");
        }
    }

    #[test]
    fn block_registry_uses_qualified_block_entity_classes_without_package_imports() {
        let make_block = || BlockRecord {
            id: "ruby_machine".to_owned(),
            class_name: "RubyMachine".to_owned(),
            source_path: "RubyMachine.java".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };

        let without_entity = generate_blocks_java(
            "com.example.machine", "machine", &[make_block()], &[]
        , &[]);
        assert!(!without_entity.contains("blockentity"));

        let entity = NativeBlockEntityPlan {
            registry_name: "ruby_machine".to_owned(),
            source_class: "RubyMachineBlockEntity".to_owned(),
            source_path: "RubyMachineBlockEntity.java".to_owned(),
            associated_blocks: vec!["ruby_machine".to_owned()],
            generated_class: "ConvertedRubyMachineBlockEntity".to_owned(),
            generated_as: "native BlockEntity placeholder".to_owned(),
            gui: None,
            warnings: Vec::new(),
        };
        let with_entity = generate_blocks_java(
            "com.example.machine", "machine", &[make_block()], &[entity]
        , &[]);
        assert!(!with_entity.contains("import com.example.machine.blockentity.*;"));
        assert!(with_entity.contains(
            "new com.example.machine.blockentity.ConvertedRubyMachineBlockEntity"
        ));
    }

    #[test]
    fn normalizes_legacy_block_registry_names_to_resource_paths() {
        assert_eq!(normalized_block_id("demo:RubyOre"), "ruby_ore");
        assert_eq!(normalized_block_id("demo:deep/AncientOre"), "deep/ancient_ore");
        assert_eq!(normalized_block_id("demo:ruby_ore"), "ruby_ore");
    }

    #[test]
    fn armor_model_slot_names_distinguish_each_piece_without_mod_specific_checks() {
        assert!(armor_model_name_slot_score("ModelHeadgear.class", "helmet") > 0);
        assert!(armor_model_name_slot_score("ChestplateGeometry.class", "body") > 0);
        assert!(armor_model_name_slot_score("LegGeometry.class", "leggings") > 0);
        assert!(armor_model_name_slot_score("FootwearGeometry.class", "boots") > 0);
        assert_eq!(armor_model_name_slot_score("ModelHeadgear.class", "body"), 0);
    }

    #[test]
    fn one_model_fallback_is_not_reused_across_distinct_armor_piece_classes() {
        let models = vec!["src/ModelArmorChestplate.class".to_owned()];
        let shared = BTreeMap::from([
            ("helmet".to_owned(), "ItemRubyArmor".to_owned()),
            ("body".to_owned(), "ItemRubyArmor".to_owned()),
            ("leggings".to_owned(), "ItemRubyArmor".to_owned()),
            ("boots".to_owned(), "ItemRubyArmor".to_owned()),
        ]);
        assert_eq!(
            shared_armor_class_model_fallback(&shared, "ItemRubyArmor", &models).as_deref(),
            Some("src/ModelArmorChestplate.class")
        );
        let separate = BTreeMap::from([
            ("helmet".to_owned(), "ItemRubyHelmet".to_owned()),
            ("body".to_owned(), "ItemRubyChestplate".to_owned()),
            ("leggings".to_owned(), "ItemRubyLeggings".to_owned()),
            ("boots".to_owned(), "ItemRubyBoots".to_owned()),
        ]);
        assert_eq!(
            shared_armor_class_model_fallback(&separate, "ItemRubyChestplate", &models),
            None,
            "a chestplate-only model must not be bound to every distinct armor class"
        );
    }

    #[test]
    fn generates_native_slab_and_stair_models_and_blockstate_variants() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let texture_root = resources.join("assets/shapes/textures/block");
        fs::create_dir_all(&texture_root).unwrap();
        fs::write(texture_root.join("ruby_slab.png"), b"slab texture").unwrap();
        fs::write(texture_root.join("ruby_stairs.png"), b"stairs texture").unwrap();

        let make_block = |id: &str, class_name: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: class_name.to_owned(),
            source_path: format!("src/{class_name}.java"),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let blocks = vec![
            make_block("ruby_slab", "RubySlab", "slab"),
            make_block("ruby_stairs", "RubyStairs", "stairs"),
        ];
        let generated = write_native_resources(&resources, "shapes", &[], &[], &blocks, &[], &[]).unwrap();
        let block_java = generate_blocks_java("com.example.shapes", "shapes", &blocks, &[], &[]);
        assert!(block_java.contains("new SlabBlock("));
        assert!(block_java.contains("new StairBlock(Blocks.STONE_STAIRS.defaultBlockState(),"));

        let slab_states: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/blockstates/ruby_slab.json")).unwrap()
        ).unwrap();
        assert_eq!(slab_states["variants"]["type=bottom"]["model"], "shapes:block/ruby_slab");
        assert_eq!(slab_states["variants"]["type=top"]["model"], "shapes:block/ruby_slab_top");
        assert_eq!(slab_states["variants"]["type=double"]["model"], "shapes:block/ruby_slab_double");

        let slab: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab.json")).unwrap()
        ).unwrap();
        let slab_top: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab_top.json")).unwrap()
        ).unwrap();
        let slab_double: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_slab_double.json")).unwrap()
        ).unwrap();
        assert_eq!(slab["parent"], "minecraft:block/slab");
        assert_eq!(slab_top["parent"], "minecraft:block/slab_top");
        assert_eq!(slab_double["parent"], "minecraft:block/cube_all");

        let stairs_states: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/blockstates/ruby_stairs.json")).unwrap()
        ).unwrap();
        let variants = stairs_states["variants"].as_object().unwrap();
        assert_eq!(variants.len(), 40);
        assert_eq!(variants["facing=east,half=bottom,shape=straight"]["model"], "shapes:block/ruby_stairs");
        assert_eq!(variants["facing=north,half=top,shape=inner_left"]["model"], "shapes:block/ruby_stairs_inner");
        assert_eq!(variants["facing=south,half=bottom,shape=outer_right"]["model"], "shapes:block/ruby_stairs_outer");

        let stairs: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs.json")).unwrap()
        ).unwrap();
        let inner: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs_inner.json")).unwrap()
        ).unwrap();
        let outer: Value = serde_json::from_slice(
            &fs::read(resources.join("assets/shapes/models/block/ruby_stairs_outer.json")).unwrap()
        ).unwrap();
        assert_eq!(stairs["parent"], "minecraft:block/stairs");
        assert_eq!(inner["parent"], "minecraft:block/inner_stairs");
        assert_eq!(outer["parent"], "minecraft:block/outer_stairs");
        assert!(generated.iter().any(|path| path.ends_with("blockstates/ruby_stairs.json")));
        assert!(resources.join("assets/shapes/models/item/ruby_stairs.json").is_file());
    }


    #[test]
    fn common_legacy_item_setters_resolve_to_native_item_properties() {
        for version in ["1.7.10", "1.8.9", "1.12.2"] {
            let mappings = crate::legacy_api_dictionary::legacy_api_dictionary_for_version(version);
            for (source_method, target_method) in [
                ("setMaxStackSize", "stacksTo"),
                ("setMaxDamage", "durability"),
                ("setContainerItem", "craftRemainder"),
            ] {
                let mapping = mappings.iter()
                    .find(|entry| entry.source_owner == "Item" && entry.source_method == source_method)
                    .unwrap_or_else(|| panic!("missing {version} Item#{source_method}"));
                assert!(mapping.target_api_methods.iter().any(|target|
                    target.owner == "Item.Properties" && target.method == target_method
                ), "{version} Item#{source_method} did not resolve to Item.Properties#{target_method}");
            }
        }

        for version in ["1.8.9", "1.12.2"] {
            let mappings = crate::legacy_api_dictionary::legacy_api_dictionary_for_version(version);
            let no_repair = mappings.iter()
                .find(|entry| entry.source_owner == "Item" && entry.source_method == "setNoRepair")
                .unwrap_or_else(|| panic!("missing {version} Item#setNoRepair"));
            assert!(no_repair.target_api_methods.iter().any(|target|
                target.owner == "Item.Properties" && target.method == "setNoRepair"
            ), "{version} Item#setNoRepair did not resolve to Item.Properties#setNoRepair");
        }
    }

    #[test]
    fn common_legacy_block_setters_resolve_to_native_properties_across_releases() {
        for version in ["1.7.10", "1.8.9", "1.12.2"] {
            let mappings = crate::legacy_api_dictionary::legacy_api_dictionary_for_version(version);
            for (source_method, target_method) in [
                ("setBlockUnbreakable", "strength"),
                ("setHardness", "strength"),
                ("setResistance", "strength"),
                ("setTickRandomly", "randomTicks"),
                ("setLightLevel", "lightLevel"),
            ] {
                let mapping = mappings.iter()
                    .find(|entry| entry.source_owner == "Block" && entry.source_method == source_method)
                    .unwrap_or_else(|| panic!("missing {version} Block#{source_method}"));
                assert!(mapping.target_api_methods.iter().any(|target|
                    target.owner == "BlockBehaviour.Properties" && target.method == target_method
                ), "{version} Block#{source_method} did not resolve to BlockBehaviour.Properties#{target_method}");
            }
        }

        for version in ["1.7.10", "1.8.9"] {
            let mappings = crate::legacy_api_dictionary::legacy_api_dictionary_for_version(version);
            let step_sound = mappings.iter()
                .find(|entry| entry.source_owner == "Block" && entry.source_method == "setStepSound")
                .unwrap_or_else(|| panic!("missing {version} Block#setStepSound"));
            assert!(step_sound.target_api_methods.iter().any(|target|
                target.owner == "BlockBehaviour.Properties" && target.method == "sound"
            ), "{version} Block#setStepSound did not resolve to BlockBehaviour.Properties#sound");
        }

        let v112 = crate::legacy_api_dictionary::legacy_api_dictionary_for_version("1.12.2");
        let sound_type = v112.iter()
            .find(|entry| entry.source_owner == "Block" && entry.source_method == "setSoundType")
            .expect("missing 1.12.2 Block#setSoundType");
        assert!(sound_type.target_api_methods.iter().any(|target|
            target.owner == "BlockBehaviour.Properties" && target.method == "sound"
        ), "1.12.2 Block#setSoundType did not resolve to BlockBehaviour.Properties#sound");

        let slipperiness = v112.iter()
            .find(|entry| entry.source_owner == "Block" && entry.source_method == "getSlipperiness")
            .expect("missing 1.12.2 Block#getSlipperiness");
        assert!(slipperiness.target_api_methods.iter().any(|target|
            target.owner == "BlockBehaviour.Properties" && target.method == "friction"
        ), "1.12.2 Block#getSlipperiness did not resolve to BlockBehaviour.Properties#friction");
    }

    #[test]
    fn ports_registered_items_blocks_and_resources_from_java_source() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("old_mod");
        let output = temp.path().join("converted");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/item")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/block")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/lang")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/data/oldmod/recipes")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"oldmod","name":"Old Mod","version":"1.2"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModItems.java"), r#"
            public class ModItems {
                public static final Item RUBY = new RubyItem();
                public static final Item RUBY_ORB = new RubyOrbItem();
                public static void register() {
                    GameRegistry.registerItem(RUBY, "ruby");
                    GameRegistry.registerItem(RUBY_ORB, "ruby_orb");
                }
            }
            public class RubyItem extends Item {
                public RubyItem() { setMaxStackSize(16); }
                public void addInformation(List<String> tooltip) {
                    tooltip.add(TextFormatting.GOLD + "Ruby ");
                    tooltip.add(EnumChatFormatting.BOLD + "Power");
                    tooltip.add(ChatFormatting.ITALIC + "Rare");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyOrbItem.java"), r#"
            public class RubyOrbItem extends Item {
                public void use(Level level, Player player) {
                    RubyOrbProjectile projectile = new RubyOrbProjectile();
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyOrbProjectile.java"), r#"
            public class RubyOrbProjectile extends EntityThrowable {
                public RubyOrbProjectile() {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlocks.java"), r#"
            public class ModBlocks {
                public static final Block RUBY_ORE = new RubyOre();
                public static final Block RUBY_FLOWER = new RubyFlower();
                public static final Block BEDROCK_COPY = new UnbreakableBlock();
                public static final Block ICE_COPY = new SlipperyIce();
                public static final Block STONE_ORE = new StoneOre();
                public static final Block NO_DROP = new NoDropBlock();
                public static void register() {
                    GameRegistry.registerBlock(RUBY_ORE, "ruby_ore");
                    GameRegistry.registerBlock(RUBY_FLOWER, "ruby_flower");
                    GameRegistry.registerBlock(BEDROCK_COPY, "bedrock_copy");
                    GameRegistry.registerBlock(ICE_COPY, "ice_copy");
                    GameRegistry.registerBlock(STONE_ORE, "stone_ore");
                    GameRegistry.registerBlock(NO_DROP, "no_drop");
                }
            }
            public class RubyOre extends Block {
                public RubyOre() {
                    setHardness(3.0F);
                    setResistance(5.0F);
                    setHarvestLevel("pickaxe", 2);
                    setStepSound(Block.soundTypeMetal);
                    randomTicks();
                }
                public List<ItemStack> getDrops(World world, BlockPos pos, IBlockState state, int fortune) {
                    return Collections.singletonList(new ItemStack(ModItems.RUBY, 2));
                }
            }
            public class SlipperyIce extends Block {
                public SlipperyIce() {
                    this.slipperiness = 0.98F;
                }
            }
            public class StoneOre extends Block {
                public StoneOre() {
                    setHardness(2.0F);
                    setHarvestLevel("pickaxe", 1);
                    setStepSound(Block.soundTypeGravel);
                }
                public Item getItemDropped(IBlockState state, Random random, int fortune) {
                    return Item.getItemFromBlock(Blocks.DIAMOND_BLOCK);
                }
                public int quantityDropped(Random random) { return 3; }
            }
            public class NoDropBlock extends BlockFalling {
                public NoDropBlock() { setHardness(1.0F); }
                public List<ItemStack> getDrops(World world, BlockPos pos, IBlockState state, int fortune) {
                    return Collections.emptyList();
                }
            }
            public class UnbreakableBlock extends Block {
                public UnbreakableBlock() {
                    setBlockUnbreakable();
                    setTickRandomly(true);
                    setLightLevel(0.8F);
                    setSoundType(SoundType.METAL);
                }
            }
            public class RubyFlower extends BlockFlower { }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/item/ruby.png"), b"item png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/block/ruby_ore.png"), b"block png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/block/ruby_flower.png"), b"flower png").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/lang/en_US.lang"),
            "item.ruby.desc=Translated tooltip from language file\\n").unwrap();
        fs::write(source.join("src/main/resources/data/oldmod/recipes/ruby.json"),
            br#"{"type":"minecraft:crafting_shaped","result":{"item":"oldmod:ruby"}}"#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.source_mod_id, "oldmod");
        assert_eq!(report.target_mod_id, "oldmod");
        assert_eq!(report.items.iter().map(|entry| entry.registry_name.as_str()).collect::<Vec<_>>(), vec!["ruby", "ruby_orb"]);
        assert_eq!(report.native_projectiles.len(), 1, "unexpected generated projectile sources: {:?}", report.native_projectiles.iter().map(|entry| entry.source_class.as_str()).collect::<Vec<_>>());
        assert_eq!(report.native_projectiles[0].registry_name, "ruby_orb_projectile");
        assert_eq!(report.native_projectiles[0].bound_item.as_deref(), Some("ruby_orb"));
        assert_eq!(report.blocks.iter().map(|entry| entry.registry_name.as_str()).collect::<Vec<_>>(), vec!["bedrock_copy", "ice_copy", "no_drop", "ruby_flower", "ruby_ore", "stone_ore"]);
        let bedrock_copy = report.blocks.iter().find(|entry| entry.registry_name == "bedrock_copy").unwrap();
        assert_eq!(bedrock_copy.hardness, -1.0);
        let ruby_ore = report.blocks.iter().find(|entry| entry.registry_name == "ruby_ore").unwrap();
        assert_eq!(ruby_ore.resistance, 15.0);
        assert!(bedrock_copy.random_ticks);
        assert_eq!(bedrock_copy.light_level, 12);
        let ice_copy = report.blocks.iter().find(|entry| entry.registry_name == "ice_copy").unwrap();
        assert_eq!(ice_copy.recovered_properties["friction"], 0.98);
        let stone_ore = report.blocks.iter().find(|entry| entry.registry_name == "stone_ore").unwrap();
        assert_eq!(stone_ore.harvest_level, 1);
        assert_eq!(stone_ore.destroy_tool.as_deref(), Some("Pickaxe"));
        assert!(report.blocks.iter().find(|block| block.registry_name == "ruby_flower").unwrap().plant_like);
        let flower_model: Value = serde_json::from_slice(&fs::read(output.join("src/main/resources/assets/oldmod/models/block/ruby_flower.json")).unwrap()).unwrap();
        assert_eq!(flower_model["parent"], "minecraft:block/cross");
        assert_eq!(flower_model["textures"]["cross"], "oldmod:block/ruby_flower");
        assert_eq!(report.items[0].lore, vec!["§6Ruby ", "§lPower", "§oRare", "Translated tooltip from language file"]);
        assert!(report.resource_files_copied >= 3);
        assert!(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/models/item/ruby.json").is_file());
        let projectile_entity = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/entity/ConvertedProjectileRubyOrbProjectile.java")).unwrap();
        assert!(projectile_entity.contains("extends ThrowableItemProjectile"));
        // The bound item is the launcher, not a visual payload. An unclassified
        // custom throwable uses a neutral vanilla fallback instead of rendering the gun.
        assert!(projectile_entity.contains("return Items.ENDER_PEARL;"));
        assert!(!projectile_entity.contains("ModItems.ITEM_RUBY_ORB.get()"));
        let projectile_registry = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModEntities.java")).unwrap();
        assert!(projectile_registry.contains("PROJECTILE_RUBY_ORB_PROJECTILE"));
        let projectile_renderer = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/client/ModEntityRenderers.java")).unwrap();
        assert!(projectile_renderer.contains("ThrownItemRenderer<ConvertedProjectileRubyOrbProjectile>::new"));
        let projectile_launcher = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/item/ProjectileLauncherRubyOrb.java")).unwrap();
        assert!(projectile_launcher.contains("InteractionResultHolder.sidedSuccess"));
        assert!(projectile_launcher.contains("shootFromRotation"));
        assert!(projectile_launcher.contains(
            "import com.modport.oldmod.entity.ConvertedProjectileRubyOrbProjectile;"
        ), "launcher must import its generated projectile entity from the sibling package");
        assert!(projectile_launcher.contains(
            "import net.minecraft.world.InteractionHand;"
        ), "launcher must import the NeoForge/Minecraft hand enum used by Item#use");
        let items_with_projectile = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_with_projectile.contains("new com.modport.oldmod.item.ProjectileLauncherRubyOrb"));
        assert!(output.join("src/main/resources/assets/oldmod/blockstates/ruby_ore.json").is_file());
        let lore_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/item/LoreRuby.java")).unwrap();
        assert!(lore_java.contains("ChatFormatting.GOLD"));
        assert!(lore_java.contains("withBold(true)"));
        assert!(lore_java.contains("withItalic(true)"));
        let items_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_java.contains("new com.modport.oldmod.item.LoreRuby"));
        let blocks_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModBlocks.java")).unwrap();
        assert!(blocks_java.contains(".requiresCorrectToolForDrops()"));
        assert!(blocks_java.contains(".randomTicks()"));
        assert!(blocks_java.contains(".sound(SoundType.METAL)"));
        assert!(blocks_java.contains(".sound(SoundType.GRAVEL)"));
        assert!(blocks_java.contains(".friction(0.98F)"));
        assert!(blocks_java.contains(".strength(-1F, 1F)"));
        assert!(blocks_java.contains(".strength(3F, 15F)"));
        assert!(blocks_java.contains(".randomTicks()"));
        assert!(blocks_java.contains(".lightLevel(state -> 12)"));
        let mineable: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/mineable/pickaxe.json")
        ).unwrap()).unwrap();
        assert!(mineable["values"].as_array().unwrap().contains(&json!("oldmod:ruby_ore")));
        let stone_required: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/needs_stone_tool.json")
        ).unwrap()).unwrap();
        assert!(stone_required["values"].as_array().unwrap().contains(&json!("oldmod:stone_ore")));
        let iron_required: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/block/needs_iron_tool.json")
        ).unwrap()).unwrap();
        assert!(iron_required["values"].as_array().unwrap().contains(&json!("oldmod:ruby_ore")));
        let loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/ruby_ore.json")
        ).unwrap()).unwrap();
        assert_eq!(loot["pools"][0]["entries"][0]["name"], "oldmod:ruby");
        assert_eq!(loot["pools"][0]["entries"][0]["functions"][0]["count"], 2);
        assert_eq!(loot["pools"][0]["entries"][0]["functions"][0]["count"].as_i64(), Some(2));
        let vanilla_loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/stone_ore.json")
        ).unwrap()).unwrap();
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["name"], "minecraft:diamond_block");
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["functions"][0]["count"], 3);
        assert_eq!(vanilla_loot["pools"][0]["entries"][0]["functions"][0]["count"].as_i64(), Some(3));
        let no_drop_loot: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/oldmod/loot_table/blocks/no_drop.json")
        ).unwrap()).unwrap();
        assert_eq!(no_drop_loot["pools"].as_array().unwrap().len(), 0);
        let no_drop = report.blocks.iter().find(|entry| entry.registry_name == "no_drop").unwrap();
        assert_eq!(no_drop.has_gravity, true);
        assert!(no_drop.generated_as.contains("FallingBlock"));
        let class_declaration = blocks_java.find("public final class ModBlocks").unwrap();
        let color_import = blocks_java.find("import net.minecraft.util.ColorRGBA;").unwrap();
        let falling_import = blocks_java.find("import net.minecraft.world.level.block.ColoredFallingBlock;").unwrap();
        assert!(color_import < class_declaration, "ColorRGBA import must remain in the Java import section");
        assert!(falling_import < class_declaration, "ColoredFallingBlock import must remain in the Java import section");
        assert!(blocks_java[class_declaration..].find("import net.minecraft.util.ColorRGBA;").is_none());
        assert!(blocks_java[class_declaration..].find("import net.minecraft.world.level.block.ColoredFallingBlock;").is_none());
        assert!(blocks_java.contains("new ColoredFallingBlock(new ColorRGBA(0xFFFFFFFF), BlockBehaviour.Properties.of()"));
        assert!(!blocks_java.contains("import net.minecraft.world.level.block.FallingBlock;"));
        assert!(!blocks_java.contains("new FallingBlock("));
        let items_java = fs::read_to_string(output.join("src/main/java/com/modport/oldmod/registry/ModItems.java")).unwrap();
        assert!(items_java.contains("ITEMS.register(\"ruby\""));
        assert!(items_java.contains("new BlockItem"));
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["behavior_fully_reconstructed"], false);
        assert_eq!(status["converted"]["items"], 2);
        assert_eq!(status["converted"]["throwable_projectiles"], 1);
        assert_eq!(status["converted"]["blocks"], 6);
    }

    #[test]
    fn ports_legacy_tools_as_native_simple_tier_and_tiered_item_classes() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("tool_mod");
        let output = temp.path().join("tool_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/toolmod/textures/items")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"toolmod","name":"Tool Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModTools.java"), r#"
            public class ModTools {
                public static final ToolMaterial RUBY_TIER =
                    EnumHelper.addToolMaterial("RUBY", 3, 550, 8.0F, 4.0F, 14);
                public static final ItemPickaxe RUBY_PICKAXE = new ItemPickaxe(RUBY_TIER);
                public static final ItemSword RUBY_SWORD = new ItemSword(RUBY_TIER);
                public static void register() {
                    GameRegistry.registerItem(RUBY_PICKAXE, "ruby_pickaxe");
                    GameRegistry.registerItem(RUBY_SWORD, "ruby_sword");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ItemPickaxe.java"), r#"
            public class ItemPickaxe extends Item {
                public ItemPickaxe(ToolMaterial material) {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ItemSword.java"), r#"
            public class ItemSword extends Item {
                public ItemSword(ToolMaterial material) {}
            }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/toolmod/textures/items/ruby_pickaxe.png"), b"pickaxe").unwrap();
        fs::write(source.join("src/main/resources/assets/toolmod/textures/items/ruby_sword.png"), b"sword").unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        let pickaxe = report.items.iter().find(|item| item.registry_name == "ruby_pickaxe").unwrap();
        assert_eq!(pickaxe.kind, "Pickaxe");
        assert!(pickaxe.generated_as.contains("PickaxeItem"));
        let sword = report.items.iter().find(|item| item.registry_name == "ruby_sword").unwrap();
        assert_eq!(sword.kind, "Sword");
        assert!(sword.generated_as.contains("SwordItem"));

        let java_root = output.join("src/main/java/com/modport/toolmod/registry");
        let tiers = fs::read_to_string(java_root.join("ModToolTiers.java")).unwrap();
        assert!(tiers.contains("BlockTags.INCORRECT_FOR_DIAMOND_TOOL"));
        assert!(tiers.contains("550"));
        assert!(tiers.contains("8F"));
        assert!(tiers.contains("4F"));
        assert!(tiers.contains("14"));

        let items = fs::read_to_string(java_root.join("ModItems.java")).unwrap();
        assert!(items.contains("new PickaxeItem(ModToolTiers.TIER_RUBY_PICKAXE"));
        assert!(items.contains("PickaxeItem.createAttributes(ModToolTiers.TIER_RUBY_PICKAXE, 1F, -2.8F)"));
        assert!(items.contains("new SwordItem(ModToolTiers.TIER_RUBY_SWORD"));
        assert!(items.contains("SwordItem.createAttributes(ModToolTiers.TIER_RUBY_SWORD, 3F, -2.4F)"));

        assert!(output.join("src/main/resources/assets/toolmod/models/item/ruby_pickaxe.json").is_file());
        assert!(output.join("src/main/resources/assets/toolmod/models/item/ruby_sword.json").is_file());
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["tools_and_weapons"], 2);
    }

    #[test]
    fn ports_legacy_item_durability_rarity_fire_resistance_and_container_remainder() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("property_mod");
        let output = temp.path().join("property_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"propertymod","name":"Property Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModItems.java"), r#"
            public class ModItems {
                public static final Item RUBY_TOOL = new RubyTool();
                public static void register() {
                    GameRegistry.registerItem(RUBY_TOOL, "ruby_tool");
                }
            }
            public class RubyTool extends Item {
                public RubyTool() {
                    setNoRepair();
                    setMaxDamage(47);
                    setRarity(EnumRarity.RARE);
                    setFireResistant();
                    setContainerItem(Items.BUCKET);
                }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let item = report.items.iter().find(|item| item.registry_name == "ruby_tool").unwrap();
        assert_eq!(item.durability, Some(47));
        assert_eq!(item.rarity.as_deref(), Some("RARE"));
        assert!(item.fire_resistant);
        assert_eq!(item.craft_remainder.as_deref(), Some("BUCKET"));
        assert!(item.no_repair);
        assert!(report.detected_item_methods.iter().any(|mapping| mapping.source_method == "setNoRepair"));

        let items = fs::read_to_string(output.join("src/main/java/com/modport/propertymod/registry/ModItems.java")).unwrap();
        assert!(items.contains(".durability(47)"));
        assert!(items.contains(".rarity(Rarity.RARE)"));
        assert!(items.contains(".fireResistant()"));
        assert!(items.contains(".craftRemainder(Items.BUCKET)"));
        assert!(items.contains(".setNoRepair()"));
        assert!(items.contains("import net.minecraft.world.item.Rarity;\n"));
        assert!(items.contains("import net.minecraft.world.item.Items;\n"));
    }

    #[test]
    fn ports_constant_max_damage_getters_for_items_bows_and_tiered_tools() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("getter_durability_mod");
        let output = temp.path().join("getter_durability_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"getterdurability","name":"Getter Durability"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModItems.java"), r#"
            public class ModItems {
                public static final DurableItem DURABLE_ITEM = new DurableItem();
                public static final DurableBow DURABLE_BOW = new DurableBow();
                public static final DurableSword DURABLE_SWORD = new DurableSword();
                public static void register() {
                    GameRegistry.registerItem(DURABLE_ITEM, "durable_item");
                    GameRegistry.registerItem(DURABLE_BOW, "durable_bow");
                    GameRegistry.registerItem(DURABLE_SWORD, "durable_sword");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/DurableItem.java"), r#"
            public class DurableItem extends Item {
                public int getMaxDamage() { return 181; }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/DurableBow.java"), r#"
            public class DurableBow extends ItemBow {
                public int getMaxDamage() { return 700; }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/DurableSword.java"), r#"
            public class DurableSword extends ItemSword {
                public int getMaxDamage() { return 999; }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        let item = report.items.iter().find(|item| item.registry_name == "durable_item").unwrap();
        assert_eq!(item.durability, Some(181));

        let generated_items = fs::read_to_string(
            output.join("src/main/java/com/modport/getterdurability/registry/ModItems.java")
        ).unwrap();
        assert!(generated_items.contains("durability(181)"));
        assert!(generated_items.contains("durability(700)"));

        let generated_tiers = fs::read_to_string(
            output.join("src/main/java/com/modport/getterdurability/registry/ModToolTiers.java")
        ).unwrap();
        assert!(generated_tiers.contains("        999,"));
    }

    #[test]
    fn ports_registered_block_entities_with_entity_block_owners() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("machine_mod");
        let output = temp.path().join("machine_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"machinemod","name":"Machine Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyMachineBlock.java"), r#"
            public class RubyMachineBlock extends Block {
                public RubyMachineBlock() { super(BlockBehaviour.Properties.of().strength(3.0F, 5.0F)); }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/RubyMachineBlockEntity.java"), r#"
            public class RubyMachineBlockEntity extends BlockEntity {
                public RubyMachineBlockEntity(BlockEntityType<?> type, BlockPos pos, BlockState state) {
                    super(type, pos, state);
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlocks.java"), r#"
            public class ModBlocks {
                public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(MOD_ID);
                public static final DeferredBlock<Block> RUBY_MACHINE =
                    BLOCKS.register("ruby_machine", () -> new RubyMachineBlock());
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/ModBlockEntities.java"), r#"
            public class ModBlockEntities {
                public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
                    DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, MOD_ID);
                public static final Supplier<BlockEntityType<RubyMachineBlockEntity>> RUBY_MACHINE =
                    BLOCK_ENTITY_TYPES.register("ruby_machine", () -> BlockEntityType.Builder.of(
                        RubyMachineBlockEntity::new, ModBlocks.RUBY_MACHINE.get()
                    ).build(null));
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.blocks.len(), 1);
        assert_eq!(report.block_entities.len(), 1);
        let entity = &report.block_entities[0];
        assert_eq!(entity.registry_name, "ruby_machine");
        assert_eq!(entity.associated_blocks, vec!["ruby_machine"]);
        assert!(entity.generated_as.contains("EntityBlock"));

        let java_root = output.join("src/main/java/com/modport/machinemod");
        let blocks = fs::read_to_string(java_root.join("registry/ModBlocks.java")).unwrap();
        assert!(blocks.contains("implements EntityBlock"));
        assert!(blocks.contains("new com.modport.machinemod.blockentity.ConvertedRubyMachineBlockEntity"));
        let registry = fs::read_to_string(java_root.join("registry/ModBlockEntities.java")).unwrap();
        assert!(registry.contains("BlockEntityType.Builder.of"));
        assert!(registry.contains("ModBlocks.BLOCK_RUBY_MACHINE.get()"));
        let generated = fs::read_to_string(java_root.join("blockentity/ConvertedRubyMachineBlockEntity.java")).unwrap();
        assert!(generated.contains("extends BlockEntity"));
        assert!(generated.contains("super(type, pos, state)"));
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["block_entity_placeholders"], 1);
    }

    #[test]
    fn food_properties_java_uses_neoforge_1211_builder_method_names() {
        let food = FoodRecord {
            nutrition: 8,
            saturation: 0.9,
            always_edible: true,
            fast: false,
            wolf_favorite_meat: true,
            effects: vec![FoodEffectRecord {
                effect: "REGENERATION".to_owned(),
                duration_ticks: 120,
                amplifier: 1,
                probability: 0.25,
            }],
        };
        let generated = food_properties_java(&food);
        assert!(generated.contains(".nutrition(8).saturationModifier(0.9F)"));
        assert!(generated.contains(".alwaysEdible().effect("));
        assert!(!generated.contains(".meat()"));
        assert!(!generated.contains(".saturationMod("));
    }

    #[test]
    fn ports_legacy_numeric_food_potion_effects_with_seconds_to_ticks_conversion() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("numeric_food_mod");
        let output = temp.path().join("numeric_food_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(
            source.join("mcmod.info"),
            r#"{"modid":"numericfood","name":"Numeric Food","mcversion":"1.7.10"}"#,
        ).unwrap();
        fs::write(source.join("src/main/java/demo/ModFoods.java"), r#"
            public class ModFoods {
                public static final Item MEAT = new ItemFoodMeat();
                public static void register() { GameRegistry.registerItem(MEAT, "meat"); }
            }
            public class ItemFoodMeat extends ItemFood {
                public ItemFoodMeat() {
                    super(1001, 4, 0.6F, true);
                    setPotionEffect(Potion.hunger.id, 30, 0, 0.3F);
                }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let food = report.items.iter().find(|item| item.registry_name == "meat").unwrap();
        let food_properties = food.food.as_ref().unwrap();
        assert_eq!(food_properties.nutrition, 4);
        assert!((food_properties.saturation - 0.6).abs() < 0.001);
        let effect = &food_properties.effects[0];
        assert_eq!(effect.effect, "HUNGER");
        assert!(food.food.as_ref().unwrap().wolf_favorite_meat);
        assert_eq!(effect.duration_ticks, 600);
        assert_eq!(effect.amplifier, 0);
        assert!((effect.probability - 0.3).abs() < 0.001);

        let items = fs::read_to_string(output.join("src/main/java/com/modport/numericfood/registry/ModItems.java")).unwrap();
        assert!(items.contains(".effect(() -> new MobEffectInstance(MobEffects.HUNGER, 600, 0), 0.3F)"));
    }

    #[test]
    fn ports_legacy_food_nutrition_and_saturation_into_food_properties() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("food_mod");
        let output = temp.path().join("food_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"foodmod","name":"Food Mod","mcversion":"1.12.2"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ModFoods.java"), r#"
            public class ModFoods {
                public static final Item ROAST = new ItemFoodRoast();
                public static void register() { GameRegistry.registerItem(ROAST, "roast"); }
            }
            public class ItemFoodRoast extends ItemFood {
                public ItemFoodRoast() {
                    super(6, 0.8F, false);
                    setAlwaysEdible();
                    setPotionEffect(new PotionEffect(Potion.getPotionById(10), 120, 1), 0.25F);
                }
                public boolean isWolfsFavoriteMeat() { return true; }
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        let food = report.items.iter().find(|item| item.registry_name == "roast").unwrap();
        let food_props = food.food.as_ref().expect("food properties should be recovered");
        assert_eq!(food_props.nutrition, 6);
        assert!((food_props.saturation - 0.8).abs() < 0.001);
        assert!(food_props.always_edible);
        assert!(food_props.wolf_favorite_meat);
        assert_eq!(food_props.effects.len(), 1);
        assert_eq!(food_props.effects[0].effect, "REGENERATION");
        assert_eq!(food_props.effects[0].duration_ticks, 120);
        assert_eq!(food_props.effects[0].amplifier, 1);
        assert!((food_props.effects[0].probability - 0.25).abs() < 0.001);

        let items = fs::read_to_string(output.join("src/main/java/com/modport/foodmod/registry/ModItems.java")).unwrap();
        assert!(items.contains("FoodProperties.Builder().nutrition(6).saturationModifier(0.8F).alwaysEdible().effect(() -> new MobEffectInstance(MobEffects.REGENERATION, 120, 1), 0.25F).build()"));
        assert!(items.contains("import net.minecraft.world.effect.MobEffectInstance;"));
        assert!(items.contains("import net.minecraft.world.effect.MobEffects;"));
        assert!(items.contains(".alwaysEdible().effect("));
        assert!(!items.contains(".meat()"));
        let wolf_food: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/data/minecraft/tags/item/wolf_food.json")
        ).unwrap()).unwrap();
        assert!(wolf_food["values"].as_array().unwrap().contains(&json!("foodmod:roast")));
    }

    #[test]
    fn recovers_explicit_per_piece_armor_durability_before_set_multiplier_fallback() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let armor_textures = resources.join("assets/demo/textures/models/armor");
        fs::create_dir_all(&armor_textures).unwrap();
        fs::write(armor_textures.join("ruby_layer_1.png"), b"layer one").unwrap();
        fs::write(armor_textures.join("ruby_layer_2.png"), b"layer two").unwrap();

        let fields = BTreeMap::from([
            ("helmet".to_owned(), "RubyHelmetArmor".to_owned()),
            ("body".to_owned(), "RubyChestplateArmor".to_owned()),
            ("leggings".to_owned(), "RubyLeggingsArmor".to_owned()),
            ("boots".to_owned(), "RubyBootsArmor".to_owned()),
        ]);
        let registered_piece_ids = BTreeMap::from([
            ("RubyHelmetArmor::helmet".to_owned(), "ruby_helmet".to_owned()),
            ("RubyChestplateArmor::body".to_owned(), "ruby_chestplate".to_owned()),
            ("RubyLeggingsArmor::leggings".to_owned(), "ruby_leggings".to_owned()),
            ("RubyBootsArmor::boots".to_owned(), "ruby_boots".to_owned()),
        ]);
        let armor_source = ArmorSetSource {
            prefix: "Ruby".to_owned(),
            registry_name: "ruby_armor".to_owned(),
            fields,
            registered_piece_ids,
            source_paths: Vec::new(),
            source_text: String::new(),
        };
        let make_equipment = |class_name: &str, registry_name: &str, source_text: &str| EquipmentSource {
            class_name: class_name.to_owned(),
            superclass: "ItemArmor".to_owned(),
            registry_name: registry_name.to_owned(),
            element_type: "armor".to_owned(),
            tool_type: None,
            source_path: format!("{class_name}.java"),
            source_text: source_text.to_owned(),
        };
        let equipment = vec![
            make_equipment("RubyHelmetArmor", "ruby_helmet",
                "public int getMaxDamage() { return 401; }"),
            make_equipment("RubyChestplateArmor", "ruby_chestplate",
                "public int getMaxDamage() { return this.baseDamage * 16; }"),
            make_equipment("RubyLeggingsArmor", "ruby_leggings",
                "public RubyLeggingsArmor() { this.maxDamage = 510; }"),
            make_equipment("RubyBootsArmor", "ruby_boots",
                "public int getMaxDamage() { return this.dynamicDurability; }"),
        ];

        let armors = collect_native_armors(
            &[armor_source],
            &equipment,
            &LegacyLanguageLoreIndex::default(),
            &BTreeMap::new(),
            &[],
            resources,
            "demo",
        ).unwrap();
        assert_eq!(armors.len(), 1);
        let armor = &armors[0];
        assert_eq!(armor.durability_multiplier, 15);

        let durability_by_part: BTreeMap<&str, u32> = armor.pieces.iter()
            .map(|piece| (piece.part.as_str(), piece.durability))
            .collect();
        assert_eq!(durability_by_part["helmet"], 401);
        assert_eq!(durability_by_part["body"], 240);
        assert_eq!(durability_by_part["leggings"], 510);
        assert_eq!(durability_by_part["boots"], 195);

        let generated = generate_items_java(
            "com.example", "demo", &[], &[], &[], &armors, &[], &[], &[], &[]
        );
        assert!(generated.contains("stacksTo(1).durability(401)"));
        assert!(generated.contains("stacksTo(1).durability(240)"));
        assert!(generated.contains("stacksTo(1).durability(510)"));
        assert!(generated.contains("stacksTo(1).durability(195)"));
    }

    #[test]
    fn ports_legacy_armor_as_registered_wearable_material_and_pieces() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("armor_mod");
        let output = temp.path().join("armor_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::create_dir_all(source.join("src/main/resources/assets/oldmod/textures/models/armor")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"oldmod","name":"Armor Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/ArmorRegistry.java"), r#"
            public class ArmorRegistry {
                ItemArmor ruby_helmet;
                ItemArmor ruby_chestplate;
                ItemArmor ruby_leggings;
                ItemArmor ruby_boots;
                int ruby_armorstats = get_armorstats("ruby", 15, 3, 8, 6, 2, 12);
                void register() {
                    GameRegistry.registerItem(ruby_helmet, "ruby_helmet");
                    GameRegistry.registerItem(ruby_chestplate, "ruby_chestplate");
                    GameRegistry.registerItem(ruby_leggings, "ruby_leggings");
                    GameRegistry.registerItem(ruby_boots, "ruby_boots");
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_1.png"), b"layer one").unwrap();
        fs::write(source.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_2.png"), b"layer two").unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.armor_sets.len(), 1);
        let armor = &report.armor_sets[0];
        assert_eq!(armor.material_id, "ruby_armor");
        assert_eq!(armor.registry_names.len(), 4);
        assert_eq!(armor.durability_multiplier, 15);
        assert_eq!(armor.enchantability, 12);
        assert_eq!(armor.defense["helmet"], 3);
        assert_eq!(armor.defense["body"], 8);
        assert_eq!(armor.defense["leggings"], 6);
        assert_eq!(armor.defense["boots"], 2);
        assert!(armor.generated_as.contains("wearable ArmorItem"));

        let java_root = output.join("src/main/java/com/modport/oldmod");
        let materials = fs::read_to_string(java_root.join("registry/ModArmorMaterials.java")).unwrap();
        assert!(materials.contains("DeferredRegister<ArmorMaterial>"));
        assert!(materials.contains("ARMOR_MATERIAL_RUBY_ARMOR"));
        assert!(materials.contains("ArmorItem.Type.CHESTPLATE, 8"));
        assert!(materials.contains("ruby"));
        let items = fs::read_to_string(java_root.join("registry/ModItems.java")).unwrap();
        assert!(items.contains("new ArmorItem("));
        assert!(items.contains("ArmorItem.Type.HELMET"));
        assert!(items.contains("ArmorItem.Type.LEGGINGS"));
        assert!(items.contains("stacksTo(1).durability(165)"));
        let entrypoint = fs::read_to_string(java_root.join("NeoForgeMod.java")).unwrap();
        assert!(entrypoint.contains("ModArmorMaterials.register(modEventBus)"));
        assert!(output.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_1.png").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/textures/models/armor/ruby_layer_2.png").is_file());
        assert!(output.join("src/main/resources/assets/oldmod/models/item/ruby_helmet.json").is_file());
        let status: Value = serde_json::from_slice(&fs::read(output.join("modport/port-status.json")).unwrap()).unwrap();
        assert_eq!(status["converted"]["armor_sets"], 1);
        assert_eq!(status["converted"]["armor_pieces"], 4);
    }

    #[test]
    fn generates_registered_entity_classes_attributes_and_client_renderer() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("entity_mod");
        let output = temp.path().join("entity_out");
        fs::create_dir_all(source.join("src/main/java/demo")).unwrap();
        fs::write(source.join("mcmod.info"), r#"{"modid":"entitymod","name":"Entity Mod"}"#).unwrap();
        fs::write(source.join("src/main/java/demo/EntityRubyBeast.java"), r#"
            public class EntityRubyBeast extends EntityMob {
                public EntityRubyBeast() {
                    setSize(1.2F, 1.8F);
                    getEntityAttribute(SharedMonsterAttributes.maxHealth).setBaseValue(42.0D);
                    getEntityAttribute(SharedMonsterAttributes.movementSpeed).setBaseValue(0.28D);
                    getEntityAttribute(SharedMonsterAttributes.attackDamage).setBaseValue(7.0D);
                    tasks.addTask(1, new EntityAIAttackMelee(this, 1.0D, true));
                }
            }
        "#).unwrap();
        fs::write(source.join("src/main/java/demo/EntityRegistry.java"), r#"
            public class EntityRegistry {
                RegistryObject<EntityType<EntityRubyBeast>> RUBY_BEAST =
                    ENTITY_TYPES.register("ruby_beast", () -> EntityType.Builder.of(
                        EntityRubyBeast::new, MobCategory.MONSTER).build("ruby_beast"));
            }
        "#).unwrap();

        let report = port_to_neoforge(
            &[source], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();

        assert_eq!(report.entities.len(), 1);
        assert_eq!(report.entities[0].registry_name, "ruby_beast");
        assert!(report.entities[0].generated_as.contains("PathfinderMob"));
        assert_eq!(report.entities[0].ai_tasks.len(), 1);
        assert_eq!(report.entities[0].ai_tasks[0].priority, 1);
        assert_eq!(report.entities[0].ai_tasks[0].class_name, "EntityAIAttackMelee");
        let java = output.join("src/main/java/com/modport/entitymod");
        let entity = fs::read_to_string(java.join("entity/ConvertedEntityRubyBeast.java")).unwrap();
        assert!(entity.contains("extends PathfinderMob"));
        assert!(entity.contains("goalSelector.addGoal(1, new net.minecraft.world.entity.ai.goal.MeleeAttackGoal(this, 1.0D, true))"));
        assert!(entity.contains("targetSelector.addGoal(2, new net.minecraft.world.entity.ai.goal.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true))"));
        let registry = fs::read_to_string(java.join("registry/ModEntities.java")).unwrap();
        assert!(registry.contains("ENTITY_RUBY_BEAST"));
        assert!(registry.contains("EntityType.Builder.<ConvertedEntityRubyBeast>of(ConvertedEntityRubyBeast::new"));
        let attributes = fs::read_to_string(java.join("entity/ModEntityAttributes.java")).unwrap();
        assert!(attributes.contains("Attributes.MAX_HEALTH, 42D"));
        let renderers = fs::read_to_string(java.join("client/ModEntityRenderers.java")).unwrap();
        assert!(renderers.contains("registerEntityRenderer"));
        assert!(renderers.contains("context.bakeLayer(LEGACY_BIPED_64X") && !renderers.contains("ModelLayers.PLAYER"));
        let main = fs::read_to_string(java.join("NeoForgeMod.java")).unwrap();
        assert!(main.contains("ModEntityAttributes::createAttributes"));
    }

    #[test]
    fn recovers_inherited_hostile_attack_and_player_target_goals() {
        use crate::mod_graph::{EntityBehavior, EntityMetadata};
        let entity = EntityMetadata {
            class_name: "EntityInheritedDeviant".into(),
            display_name: "Inherited Deviant".into(),
            registry_name: "inherited_deviant".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.8, health: 100.0,
            movement_speed: 0.3, attack_damage: 8.0, armor: 2.0,
            follow_range: 32.0, xp: 25, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let java = generate_entity_java("com.example", &entity, None, None);
        assert!(java.contains("MeleeAttackGoal(this, 1.0D, true)"));
        assert!(java.contains("NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true)"));
        assert!(java.contains("HurtByTargetGoal(this)"));
    }

    #[test]
    fn initializes_multiversal_ghost_owner_and_pose_in_synched_entity_data() {
        use crate::mod_graph::{EntityBehavior, EntityMetadata};
        let ghost = EntityMetadata {
            class_name: "EntityMultiverseGhost".into(),
            display_name: "Multiverse Ghost".into(),
            registry_name: "multiverse_ghost".into(),
            superclass: "EntityMob".into(),
            width: 0.6, height: 1.8, health: 10.0,
            movement_speed: 0.3, attack_damage: 0.0, armor: 0.0,
            follow_range: 16.0, xp: 0, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let java = generate_entity_java("com.example", &ghost, None, None);
        assert!(java.contains("implements com.example.combat.RightClickTrueDamage.MultiversalGhostOwner"));
        assert!(java.contains("initializeMultiversalOwner(String ownerId, int pose)"));
        assert!(java.contains("entityData.set(MODPORT_GHOST_OWNER, ownerId)"));
        assert!(java.contains("entityData.set(MODPORT_GHOST_POSE"));
    }

    #[test]
    fn extracts_a_jar_then_imports_its_assets() {
        let temp = tempdir().unwrap();
        let jar = temp.path().join("source.jar");
        {
            let file = fs::File::create(&jar).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer.start_file("mcmod.info", zip::write::FileOptions::default()).unwrap();
            writer.write_all(br#"{"modid":"jar_mod","name":"Jar Mod"}"#).unwrap();
            writer.start_file("assets/jar_mod/textures/item/gem.png", zip::write::FileOptions::default()).unwrap();
            writer.write_all(b"png").unwrap();
            writer.finish().unwrap();
        }
        let output = temp.path().join("out");
        let report = port_to_neoforge(
            &[jar], &output, None, None, None, DEFAULT_NEOFORGE_VERSION, None, false
        ).unwrap();
        assert_eq!(report.source_mod_id, "jar_mod");
        assert!(output.join("src/main/resources/assets/jar_mod/textures/item/gem.png").is_file());
    }

    #[test]
    fn refuses_invalid_ids_without_creating_a_project() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir_all(&source).unwrap();
        let output = temp.path().join("out");
        assert!(port_to_neoforge(
            &[source], &output, Some("Bad-ID"), None, None,
            DEFAULT_NEOFORGE_VERSION, None, false
        ).is_err());
        assert!(!output.exists());
    }
    #[test]
    fn recovers_compiled_item_getter_constants_into_native_properties() {
        let food_source = EquipmentSource {
            class_name: "CompiledFoodItem".to_owned(),
            superclass: "ItemFood".to_owned(),
            registry_name: "compiled_food".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "CompiledFoodItem.class".to_owned(),
            source_text: "public double getHealAmount() { return 12.0; }\\npublic double getSaturationModifier() { return 0.8; }".to_owned(),
        };
        let food = recover_food_properties(&food_source, "").unwrap();
        assert_eq!(food.nutrition, 12);
        assert!((food.saturation - 0.8).abs() < 0.001);

        let item_source = EquipmentSource {
            class_name: "CompiledDurableItem".to_owned(),
            superclass: "Item".to_owned(),
            registry_name: "compiled_durable".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: "CompiledDurableItem.class".to_owned(),
            source_text: "public double getMaxDamage() { return 321.0; }\\npublic double getItemStackLimit() { return 16.0; }".to_owned(),
        };
        assert_eq!(recover_item_properties(&item_source).durability, Some(321));
        assert_eq!(recover_constant_getter(&item_source.source_text, "getItemStackLimit"), Some(16.0));
    }

    #[test]
    fn shared_armor_geometry_is_not_locked_to_the_first_equipment_slot() {
        let single_slot = BTreeSet::from(["body".to_owned()]);
        assert_eq!(armor_model_fallback_piece(&single_slot), Some("body"));

        let shared_slots = BTreeSet::from([
            "body".to_owned(),
            "helmet".to_owned(),
            "leggings".to_owned(),
            "boots".to_owned(),
        ]);
        assert_eq!(
            armor_model_fallback_piece(&shared_slots),
            None,
            "generic bones in a shared four-piece model must not all become chest-only"
        );
    }

    #[test]
    fn armor_item_icon_lookup_never_uses_the_uv_mapped_armor_atlas() {
        let temp = tempdir().unwrap();
        let textures_root = temp.path().join("assets/demo/textures");
        fs::create_dir_all(textures_root.join("items")).unwrap();
        fs::create_dir_all(textures_root.join("armor")).unwrap();
        fs::write(textures_root.join("items/filtration_mask.png"), b"inventory-icon").unwrap();
        fs::write(textures_root.join("armor/filtration_mask.png"), b"uv-atlas").unwrap();

        let index = TextureIndex::build(&textures_root);
        let compiled_literals = vec![
            "demo:armor/filtration_mask.png".to_owned(),
            "demo:items/filtration_mask.png".to_owned(),
        ];
        assert_eq!(
            find_texture_reference_from_compiled_literals(&index, "demo", &compiled_literals, false)
                .as_deref(),
            Some("demo:items/filtration_mask"),
            "the explicit item sprite must outrank the armor UV atlas"
        );

        let armor_only = r#"
            class FiltrationMask {
                ResourceLocation armorLayer = new ResourceLocation("demo:armor/filtration_mask");
            }
        "#;
        assert_eq!(
            find_texture_reference_from_source_indexed(&index, "demo", armor_only, false)
                .as_deref(),
            Some("demo:armor/filtration_mask"),
            "the general resource resolver must retain the armor material UV atlas"
        );
        assert_eq!(
            find_item_sprite_reference_from_source_indexed(&index, "demo", armor_only, false)
                .as_deref(),
            Some("demo:items/filtration_mask"),
            "item model generation must resolve the separate inventory sprite by basename"
        );

        let armor_only_root = temp.path().join("armor-only/textures");
        fs::create_dir_all(armor_only_root.join("armor")).unwrap();
        fs::write(armor_only_root.join("armor/filtration_mask.png"), b"uv-atlas").unwrap();
        let armor_only_index = TextureIndex::build(&armor_only_root);
        assert_eq!(
            find_texture_reference_indexed(&armor_only_index, "demo", "filtration_mask", "ItemFiltrationMask"),
            None,
            "registry-name fallback must not select a UV atlas when the inventory sprite is absent"
        );
    }



    #[test]
    fn raw_infinity_stones_generate_custom_right_click_cube_pickups() {
        let equipment = vec![
            EquipmentSource {
                class_name: "ItemRawInfinityStone".to_owned(),
                superclass: "Item".to_owned(),
                registry_name: "cube_duality".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: "ItemInit.java".to_owned(),
                source_text: String::new(),
            },
            EquipmentSource {
                class_name: "ItemRawInfinityStone".to_owned(),
                superclass: "Item".to_owned(),
                registry_name: "cube_aspiration".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: "ItemInit.java".to_owned(),
                source_text: String::new(),
            },
        ];
        let make_item = |id: &str| ItemRecord {
            id: id.to_owned(),
            class_name: "ItemRawInfinityStone".to_owned(),
            source_path: "ItemInit.java".to_owned(),
            source_text: String::new(),
            stack_size: 64,
            kind: "Item".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let items = vec![
            make_item("cube_duality"),
            make_item("cube_aspiration"),
            make_item("gem_duality"),
        ];
        let ids = raw_cube_item_registry_ids(&equipment, &items);
        assert_eq!(ids, vec!["cube_aspiration".to_owned(), "cube_duality".to_owned()]);

        let entity = EntityMetadata {
            class_name: "EntityInfinityStone".to_owned(),
            display_name: "Infinity Stone".to_owned(),
            registry_name: "infinitystone".to_owned(),
            superclass: "EntityImmaterial".to_owned(),
            width: 0.5,
            height: 0.5,
            health: 100.0,
            movement_speed: 0.0,
            attack_damage: 0.0,
            armor: 0.0,
            follow_range: 0.0,
            xp: 0,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        let pickup = NativeRawCubePickupPlan {
            entity_registry_name: "infinitystone".to_owned(),
            source_entity_class: "EntityInfinityStone".to_owned(),
            item_ids: ids,
            texture_paths: BTreeMap::from([
                ("cube_aspiration".to_owned(), "textures/stone/cube_aspiration.png".to_owned()),
                ("cube_duality".to_owned(), "textures/stone/cube_duality.png".to_owned()),
            ]),
            visual_scale: 0.25,
            generated_as: "right-click cube pickup".to_owned(),
            warnings: Vec::new(),
        };

        let item_java = generate_raw_cube_item_java("com.example", &entity, &pickup);
        assert!(item_java.contains("hasCustomEntity(ItemStack stack)"));
        assert!(item_java.contains("createEntity(Level level, Entity location, ItemStack stack)"));
        assert!(item_java.contains("setRawCubeItemId(this.rawCubeId)"));
        assert!(item_java.contains("setRawCubeCount(stack.getCount())"));
        assert!(item_java.contains("cube.setDeltaMovement(location.getDeltaMovement())"));
        assert!(item_java.contains("cube.hasImpulse = true"));

        let entity_java = generate_raw_cube_entity_java("com.example", &entity, &pickup);
        assert!(entity_java.contains("mobInteract(Player player, InteractionHand hand)"));
        assert!(entity_java.contains("this.setNoAi(true)"));
        assert!(!entity_java.contains("setNoGravity(true)"));
        assert!(entity_java.contains("player.getInventory().add(stack)"));
        assert!(entity_java.contains("case \"cube_duality\""));
        assert!(entity_java.contains("case \"cube_aspiration\""));
        assert!(entity_java.contains("public void addAdditionalSaveData(CompoundTag tag)"));
        assert!(entity_java.contains("public void readAdditionalSaveData(CompoundTag tag)"));
        assert!(!entity_java.contains("protected void addAdditionalSaveData(CompoundTag tag)"));
        assert!(!entity_java.contains("protected void readAdditionalSaveData(CompoundTag tag)"));
        assert!(entity_java.contains("tag.putString(\"RawCubeItem\""));

        let items_java = generate_items_java(
            "com.example", "example", &items, &[], &[], &[], &[], &[], &[pickup.clone()], &[]
        );
        assert!(items_java.contains("RawCubeItem"));
        assert!(items_java.contains("cube_duality"));
        assert!(items_java.contains("cube_aspiration"));
        assert!(items_java.contains("gem_duality"));
        assert!(items_java.contains("ITEM_GEM_DUALITY = ITEMS.registerSimpleItem"));
        assert!(!items_java.contains("ITEM_GEM_DUALITY = ITEMS.register("));

        let entities_java = generate_entities_java("com.example", "example", &[entity], &[], &[pickup], &BTreeSet::new());
        assert!(entities_java.contains("MobCategory.MISC"));
    }

}

#[cfg(test)]
mod native_brewing_generator_tests {
    use super::*;

    #[test]
    fn generates_runtime_brewing_recipe_registration() {
        let recipes = vec![NativeBrewingRecipe {
            name: "brewing_explosive_sack_to_fireblood_solution".into(),
            input: "minecraft:potion".into(),
            ingredient: "lostinfinity:explosive_sack".into(),
            result: "lostinfinity:fireblood_solution".into(),
        }];
        let java = generate_native_brewing_recipes_java("com.example", "example", &recipes);
        assert!(java.contains("RegisterBrewingRecipesEvent"));
        assert!(java.contains("new Entry("));
        assert!(!java.contains("new Entry(\\\""));
        assert!(java.contains("event.getBuilder().addRecipe(new IBrewingRecipe()"));
        assert!(java.contains("input.is(item(recipe.input()))"));
        assert!(java.contains("new ItemStack(item(recipe.result()))"));
        assert!(java.contains("lostinfinity:fireblood_solution"));
    }
}

#[cfg(test)]
mod sequence_gui_tests {
    use super::*;
    use crate::native_gui::{NativeGuiButton, NativeGuiPlan, NativeGuiSlot};

    #[test]
    fn sequence_gui_block_entity_and_screen_generate_button_bridge() {
        let gui = NativeGuiPlan {
            key: "chemistry_table_chemistry_table".into(),
            source_gui_id: "chemistry_table".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiChemistryTable".into(),
            source_menu_class: "ContainerChemistryTable".into(),
            source_path: "GuiChemistryTable.java".into(),
            texture_path: Some("textures/gui/chemistry_table.png".into()),
            image_width: 176,
            image_height: 166,
            slots: vec![
                NativeGuiSlot { index: 0, x: 18, y: 12 },
                NativeGuiSlot { index: 1, x: 18, y: 34 },
                NativeGuiSlot { index: 2, x: 18, y: 56 },
                NativeGuiSlot { index: 3, x: 142, y: 35 },
            ],
            buttons: vec![
                NativeGuiButton { id: 0, x: 43, y: 11, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
                NativeGuiButton { id: 1, x: 43, y: 33, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
                NativeGuiButton { id: 2, x: 43, y: 55, width: 14, height: 17, packet_class: "PacketChemistryTable".into() },
            ],
            associated_blocks: vec!["chemistry_table".into()],
            warnings: Vec::new(),
        };
        assert!(crate::native_gui::has_selection_sequence_buttons(&gui));
        let menu = generate_menu_registry_java("com.example", &[gui.clone()]);
        assert!(menu.contains("target.addSequenceValue(id)"));
        let button_method = menu.find("public boolean clickMenuButton").unwrap();
        let menu_class_end = menu[button_method..].find("\n    }").unwrap() + button_method;
        assert!(menu.find("this.addSlot(new Slot(playerInventory").unwrap() < button_method);
        assert!(button_method < menu_class_end);
        assert!(menu.contains("target.resetSequence()"));
        let screen = generate_screens_java("com.example", "example", &[gui.clone()]);
        assert!(screen.contains("handleInventoryButtonClick(this.menu.containerId, 0)"));
        assert!(screen.contains("this.leftPos + 43"));
        assert!(screen.contains("handleInventoryButtonClick(this.menu.containerId, 9)"));

        let mut duplicate_button_gui = gui;
        duplicate_button_gui.buttons.push(NativeGuiButton {
            id: 0, x: 43, y: 11, width: 14, height: 17,
            packet_class: "PacketChemistryTable".into(),
        });
        let deduplicated_screen = generate_screens_java("com.example", "example", &[duplicate_button_gui]);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton0 =").count(), 1);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton1 =").count(), 1);
        assert_eq!(deduplicated_screen.matches("Button sequenceButton2 =").count(), 1);
    }
}


#[cfg(test)]
mod projectile_impact_tests {
    use super::*;

    #[test]
    fn recovers_four_color_projectile_impact_conditions_and_damage() {
        let knife = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit != null) {
                    EntityLivingBase attacker = this.getThrower();
                    EntityLivingBase target = (EntityLivingBase) result.entityHit;
                    switch (this.getForm()) {
                        case 0:
                            if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                IMaxAttack.dealMaxHealth(this, target, 5, (float)multi);
                            }
                            break;
                        case 1:
                            if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            }
                            break;
                        case 2:
                            if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            }
                            break;
                        case 3:
                            if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                IMaxAttack.dealMaxHealth(this, target, 4, (float)multi);
                            }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(knife).unwrap();
        assert_eq!(profile.area_radius, None);
        assert_eq!(profile.rules.len(), 4);
        assert_eq!(profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!(profile.rules[0].multiplier, 1.0);
        assert_eq!(profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!(profile.rules[1].multiplier, 3.0);
        assert_eq!(profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!(profile.rules[3].attacker_max_fraction, Some(0.2));
    }


    #[test]
    fn recovers_four_color_area_bomb_impact_and_radius() {
        let bomb = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (this.getThrower() != null) {
                    EntityLivingBase attacker = this.getThrower();
                    this.world.func_72876_a(null, this.posX, this.posY, this.posZ, 4.0F, false);
                    for (EntityLivingBase target : this.world.func_72872_a(
                        EntityLivingBase.class, this.func_174813_aQ().func_72314_b(
                            (double)4.0F, (double)4.0F, (double)4.0F))) {
                        switch (this.getForm()) {
                            case 0:
                                if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                    IMaxAttack.dealMaxHealth(this, target, 20, 3.0F);
                                }
                                break;
                            case 1:
                                if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 10);
                                }
                                break;
                            case 2:
                                if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 10);
                                }
                                break;
                            case 3:
                                if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                    IMaxAttack.dealMaxHealth(this, target, 5);
                                }
                        }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(bomb).unwrap();
        assert_eq!(profile.area_radius, Some(4.0));
        assert_eq!(profile.rules.len(), 4);
        assert_eq!(profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!(profile.rules[0].divisor, 20);
        assert_eq!(profile.rules[0].multiplier, 3.0);
        assert_eq!(profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!(profile.rules[1].divisor, 10);
        assert_eq!(profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!(profile.rules[3].attacker_max_fraction, Some(0.2));
    }

    #[test]
    fn recovers_compiled_four_color_lost_infinity_bomb_and_knife_impacts() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/projectile/entity");
        let bomb_bytes = fs::read(fixture_root.join("EntityGalaxyBomb.class")).unwrap();
        let bomb = crate::bytecode::ClassFile::parse(&bomb_bytes).unwrap();
        let bomb_profile = compiled_projectile_impact_profile(&bomb).unwrap();
        assert_eq!(bomb_profile.area_radius, Some(4.0));
        assert_eq!(bomb_profile.rules.len(), 4);
        assert_eq!((bomb_profile.rules[0].form, bomb_profile.rules[0].divisor), (0, 20));
        assert!((bomb_profile.rules[0].multiplier - 3.0).abs() < 0.001);
        assert_eq!(bomb_profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!((bomb_profile.rules[1].form, bomb_profile.rules[1].divisor), (1, 10));
        assert_eq!(bomb_profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!((bomb_profile.rules[2].form, bomb_profile.rules[2].divisor), (2, 10));
        assert_eq!(bomb_profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!((bomb_profile.rules[3].form, bomb_profile.rules[3].divisor), (3, 5));
        assert_eq!(bomb_profile.rules[3].attacker_max_fraction, Some(0.2));

        let knife_bytes = fs::read(fixture_root.join("EntityGalaxyKnife.class")).unwrap();
        let knife = crate::bytecode::ClassFile::parse(&knife_bytes).unwrap();
        let knife_profile = compiled_projectile_impact_profile(&knife).unwrap();
        assert_eq!(knife_profile.area_radius, None);
        assert_eq!(knife_profile.rules.len(), 4);
        assert_eq!((knife_profile.rules[0].form, knife_profile.rules[0].divisor), (0, 5));
        assert!((knife_profile.rules[0].multiplier - 1.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[0].attacker_min_fraction, Some(0.8));
        assert_eq!((knife_profile.rules[1].form, knife_profile.rules[1].divisor), (1, 20));
        assert!((knife_profile.rules[1].multiplier - 3.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[1].target_max_fraction, Some(0.5));
        assert_eq!((knife_profile.rules[2].form, knife_profile.rules[2].divisor), (2, 20));
        assert!((knife_profile.rules[2].multiplier - 3.0).abs() < 0.001);
        assert_eq!(knife_profile.rules[2].target_min_fraction, Some(0.5));
        assert_eq!((knife_profile.rules[3].form, knife_profile.rules[3].divisor), (3, 4));
        assert_eq!(knife_profile.rules[3].attacker_max_fraction, Some(0.2));
    }

    #[test]
    fn recovers_single_form_max_health_projectile_and_successful_hit_potion_upgrade() {
        let knife = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit != null && result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase hit = (EntityLivingBase)result.entityHit;
                    if (!hit.equals(this.func_85052_h())
                        && IMaxAttack.dealMaxHealth(this, hit, 5, 2.0F).didSuccessfulHit()) {
                        for (Potion potion : (List<Potion>)hit.func_70651_bq().stream()
                            .map(PotionEffect::func_188419_a).collect(Collectors.toList())) {
                            boolean flag = false;
                            if (potion instanceof PotionBasic) {
                                flag = ((PotionBasic)potion).negativeLostEffect();
                            } else if (potion.func_76398_f()) {
                                flag = true;
                            }
                            if (flag) {
                                int amplifier = Math.min(9, hit.func_70660_b(potion).func_76458_c() + 1);
                                int duration = hit.func_70660_b(potion).func_76459_b();
                                hit.func_70690_d(new PotionEffect(potion, duration + 100, amplifier));
                            }
                        }
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(knife).unwrap();
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 5);
        assert_eq!(profile.rules[0].multiplier, 2.0);
        assert!(profile.boost_negative_effects_on_hit);
        let projectile = ProjectileRecord {
            id: "launched_knife".into(),
            class_name: "EntityLaunchedKnife".into(),
            source_path: "EntityLaunchedKnife.java".into(),
            bound_item: Some("knife_gun".into()),
            bound_items: vec!["knife_gun".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("damageResult.didSuccessfulHit()"));
        assert!(java.contains("boostNegativeEffects(target)"));
        assert!(java.contains("Math.min(9, effect.getAmplifier() + 1)"));
        assert!(java.contains("effect.getDuration() + 100"));
        assert!(java.contains("negativeLostEffect"));
    }

    #[test]
    fn recovers_effect_consumption_and_application_for_projectile_damage_branches() {
        let source = r#"
            class EntityConditionalShockProjectile {
                protected void func_70184_a(RayTraceResult result) {
                    EntityLivingBase hit = (EntityLivingBase) result.field_72308_g;
                    if (hit.func_70644_a(PotionInit.SHOCKED)) {
                        if (IMaxAttack.dealMaxHealth(this, hit, 4, 5.0F).didSuccessfulHit()) {
                            hit.func_184589_d(PotionInit.SHOCKED);
                        }
                    } else if (IMaxAttack.dealMaxHealth(this, hit, 4, 3.0F).didSuccessfulHit()) {
                        hit.func_70690_d(new PotionEffect(PotionInit.SHOCKED, 100));
                    }
                }
            }
        "#;
        let effects = BTreeMap::from([
            ("SHOCKED".to_owned(), "lis:shocked".to_owned()),
        ]);
        let impact = projectile_impact_profile_with_effects(source, &effects).unwrap();
        assert_eq!(impact.rules.len(), 2);
        let consumed = impact.rules.iter().find(|rule| rule.target_effect_required == Some(true)).unwrap();
        assert_eq!(consumed.divisor, 4);
        assert_eq!(consumed.multiplier, 5.0);
        assert!(consumed.consume_target_effect);
        let applied = impact.rules.iter().find(|rule| rule.target_effect_required == Some(false)).unwrap();
        assert_eq!(applied.divisor, 4);
        assert_eq!(applied.multiplier, 3.0);
        assert_eq!(applied.apply_target_effect_duration, Some(100));

        let projectile = ProjectileRecord {
            id: "conditional_shock".into(),
            class_name: "EntityConditionalShockProjectile".into(),
            source_path: "EntityConditionalShockProjectile.java".into(),
            bound_item: Some("conditional_shock".into()),
            bound_items: vec!["conditional_shock".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(impact),
        };
        let java = generate_projectile_impact_methods(&projectile);
        assert!(java.contains("target.hasEffect(targetEffect)"));
        assert!(java.contains("target.removeEffect(targetEffect)"));
        assert!(java.contains("new MobEffectInstance(targetEffect, rule.applyTargetEffectDuration(), 0)"));
        assert!(java.contains("damageResult.didSuccessfulHit()"));
        assert!(java.contains("lis:shocked"));
    }

    #[test]
    fn recovers_conditional_true_and_max_health_projectile_damage() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase target = (EntityLivingBase)result.entityHit;
                    if (target.func_110143_aJ() <= target.func_110138_aP() * 0.25F) {
                        IMaxAttack.dealTrueDamage(this, target,
                            target.func_110138_aP() * 0.5F, Arrays.asList("Darkborn"));
                    } else {
                        IMaxAttack.dealMaxHealth(this, target, 2, Arrays.asList("Darkborn"));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.rules.len(), 2);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.5));
        assert_eq!(profile.rules[0].target_max_fraction, Some(0.25));
        assert_eq!(profile.rules[0].damage_classes, vec!["Darkborn".to_owned()]);
        assert_eq!(profile.rules[1].divisor, 2);
        assert_eq!(profile.rules[1].target_min_fraction, Some(0.250001));
        assert_eq!(profile.rules[1].damage_classes, vec!["Darkborn".to_owned()]);
        let projectile = ProjectileRecord {
            id: "wormhole_shot".into(),
            class_name: "EntityWormholeShot".into(),
            source_path: "EntityWormholeShot.java".into(),
            bound_item: Some("wormhole_rifle".into()),
            bound_items: vec!["wormhole_rifle".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile.clone()),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("rule.damageClasses()"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses())"));
    }

    #[test]
    fn recovers_ray_of_selection_groups_and_zero_gravity_projectile_behavior() {
        let source = r#"
            import java.util.regex.Pattern;
            class EntitySelectionLaser extends EntityBaseThrowable {
                static Pattern pattern_ah = Pattern.compile("[a-h]");
                static Pattern pattern_io = Pattern.compile("[i-o]");
                static Pattern pattern_pz = Pattern.compile("[p-z]");
                static Pattern pattern_09 = Pattern.compile("[0-9]");
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null && result.entityHit instanceof EntityLivingBase) {
                        EntityLivingBase target = (EntityLivingBase) result.entityHit;
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty() && this.regexMatch(this.selectionType, hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(this, target, 2, 3.0F);
                        }
                    }
                }
                private boolean regexMatch(int selection, String ch) {
                    switch (selection) {
                        case 0: return pattern_ah.matcher(ch).matches();
                        case 1: return pattern_io.matcher(ch).matches();
                        case 2: return pattern_pz.matcher(ch).matches();
                        case 3: return pattern_09.matcher(ch).matches();
                        default: return false;
                    }
                }
                protected float func_70185_h() { return 0.0F; }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.selection_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);
        assert!(profile.zero_gravity);
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 2);
        assert!((profile.rules[0].multiplier - 3.0).abs() < 0.0001);

        let projectile = ProjectileRecord {
            id: "selection_laser".into(),
            class_name: "EntitySelectionLaser".into(),
            source_path: "EntitySelectionLaser.java".into(),
            bound_item: Some("ray_of_selection".into()),
            bound_items: vec!["ray_of_selection".into()],
            primary_bound_items: vec!["ray_of_selection".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("protected double getDefaultGravity() { return 0.0D; }"));
        assert!(generated.contains(r#"java.util.List.of("[a-h]", "[i-o]", "[p-z]", "[0-9]")"#));
        assert!(generated.contains("targetName.substring(0, 1).matches(SELECTION_PATTERNS.get(selectedGroup))"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn extracts_projectile_selection_type_tag_from_launcher_source() {
        let source = r#"
            void use() {
                EntitySelectionLaser shot = new EntitySelectionLaser(world, player);
                shot.setSelectionType(stack.func_77978_p().func_74762_e("characters_data"));
            }
        "#;
        assert_eq!(projectile_selection_type_tag(source).as_deref(), Some("characters_data"));
    }

    #[test]
    fn recovers_energy_burst_health_threshold_for_local_hit_variable() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                EntityLivingBase hit = (EntityLivingBase) result.entityHit;
                if (hit.func_110143_aJ() <= hit.func_110138_aP() / 3.0F) {
                    IMaxAttack.dealTrueDamage(this, hit, hit.func_110138_aP() * 0.33F);
                } else {
                    IMaxAttack.dealMaxHealth(this, hit, 3);
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.rules.len(), 2);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.33));
        assert_eq!(profile.rules[0].target_max_fraction, Some(1.0 / 3.0));
        assert_eq!(profile.rules[1].divisor, 3);
        assert_eq!(profile.rules[1].target_min_fraction, Some(1.0 / 3.0 + 0.000001));
    }

    #[test]
    fn generates_area_bomb_impact_runtime_without_block_explosion_damage() {
        let projectile = ProjectileRecord {
            id: "galaxy_bomb".into(),
            class_name: "EntityGalaxyBomb".into(),
            source_path: "EntityGalaxyBomb.java".into(),
            bound_item: Some("moonglow_galaxy_bomb".into()),
            bound_items: vec!["moonglow_galaxy_bomb".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(4.0),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                rules: vec![ProjectileImpactRule {
                    form: 0, divisor: 20, multiplier: 3.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: Some(0.8), attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: None,
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                }],
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior: None,
    }),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("protected void onHit(HitResult result)"));
        assert!(java.contains("this.getBoundingBox().inflate(4D)"));
        assert!(java.contains("getEntitiesOfClass("));
        assert!(java.contains("candidate != attacker"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn fireball_impact_profiles_share_the_single_fireball_on_hit_override() {
        let projectile = ProjectileRecord {
            id: "galaxy_dragon_fireball".into(),
            class_name: "EntityGalaxyDragonFireball".into(),
            source_path: "EntityGalaxyDragonFireball.class".into(),
            bound_item: Some("galaxy_dragon".into()),
            bound_items: vec!["galaxy_dragon".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: true,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(4.0),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                rules: vec![ProjectileImpactRule {
                    form: 0,
                    divisor: 10,
                    multiplier: 2.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: None,
                    attacker_max_fraction: None,
                    target_min_fraction: None,
                    target_max_fraction: None,
                    target_effect: None,
                    target_effect_required: None,
                    consume_target_effect: false,
                    apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                }],
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                split_behavior: None,
            }),
        };

        let generated = generate_projectile_java("com.example", &projectile);
        assert_eq!(
            generated.matches("protected void onHit(HitResult result)").count(),
            1,
            "fireball entity must only declare its fireball collision override once"
        );
        assert!(generated.contains("private void applyRecoveredImpact(HitResult result)"));
        assert!(generated.contains("this.applyRecoveredImpact(result);"));
        assert!(generated.contains("super.onHit(result);"));
        assert!(generated.contains("this.legacyExplosionPower"));
        assert!(generated.contains("this.getBoundingBox().inflate(4D)"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }

    #[test]
    fn generates_projectile_impact_runtime_for_color_forms() {
        let profile = ProjectileImpactProfile {
            area_radius: None,
            boost_negative_effects_on_hit: false,
                return_behavior: None,
            rules: vec![
                ProjectileImpactRule {
                    form: 0, divisor: 5, multiplier: 2.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: Some(0.8), attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: None,
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
                ProjectileImpactRule {
                    form: 1, divisor: 20, multiplier: 6.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: None, attacker_max_fraction: None,
                    target_min_fraction: None, target_max_fraction: Some(0.5),
                    target_effect: None, target_effect_required: None,
                    consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                },
            ],
        block_impact_only: false,
        accumulate_pierced_targets: false,
        excluded_entity_class: None,
        selection_patterns: Vec::new(),
        zero_gravity: false,
        split_behavior: None,
    };
        let projectile = ProjectileRecord {
            id: "galaxy_knife".into(),
            class_name: "EntityGalaxyKnife".into(),
            source_path: "EntityGalaxyKnife.java".into(),
            bound_item: Some("moonglow_throwingknife".into()),
            bound_items: vec!["moonglow_throwingknife".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("protected void onHit(HitResult result)"));
        assert!(java.contains("rule.form() != this.getWeaponForm()"));
        assert!(java.contains("attackerRatio < rule.attackerMin()"));
        assert!(java.contains("targetRatio > rule.targetMax()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
    }
}

#[cfg(test)]
mod projectile_launcher_profile_tests {
    use super::*;

    #[test]
    fn resolves_color_variant_projectile_forms_from_registration_switches() {
        let source = r#"
            public class ItemGalaxyKnife {
                private String wep;
                public ItemGalaxyKnife(String regName) { this.wep = regName; }
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityGalaxyKnife shot = new EntityGalaxyKnife(worldIn, playerIn);
                    shot.func_184538_a(playerIn, 0, 0, 0.0F, 2.0F, 0.0F);
                    switch (this.wep) {
                        case "moonglow_throwingknife": shot.setForm((byte)0); break;
                        case "novacron_throwingknife": shot.setForm((byte)1); break;
                        case "aurorus_throwingknife": shot.setForm((byte)2); break;
                        case "starfire_throwingknife": shot.setForm((byte)3);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#;
        assert_eq!(projectile_launch_profile("moonglow_throwingknife", source).weapon_form, Some(0));
        assert_eq!(projectile_launch_profile("novacron_throwingknife", source).weapon_form, Some(1));
        assert_eq!(projectile_launch_profile("aurorus_throwingknife", source).weapon_form, Some(2));
        assert_eq!(projectile_launch_profile("starfire_throwingknife", source).weapon_form, Some(3));
    }

    #[test]
    fn extracts_single_and_multishot_projectile_profiles() {
        let ink_gun = r#"
            public class ItemInkGun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                    shot.func_184538_a(playerIn, playerIn.field_70125_A,
                        playerIn.field_70177_z, 0.0F, 1.0F, 0.0F);
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 800; }
            }
        "#;
        let shotgun = r#"
            public class ItemInkShotgun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 5; ++i) {
                        EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                        shot.func_184538_a(playerIn, playerIn.field_70125_A,
                            playerIn.field_70177_z, 0.0F, 1.0F, 15.0F);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let knives = r#"
            public class ItemKnifeGun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 8; ++i) {
                        EntityLaunchedKnife shot = new EntityLaunchedKnife(worldIn, playerIn);
                        shot.func_184538_a(playerIn, playerIn.field_70125_A,
                            playerIn.field_70177_z, 0.0F, 2.5F, 10.0F);
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let gun = projectile_launch_profile("ink_gun", ink_gun);
        assert_eq!(gun.shot_count, 1);
        assert_eq!(gun.velocity, 1.0);
        assert_eq!(gun.inaccuracy, 0.0);
        assert_eq!(gun.cooldown_ticks, 16);
        let trident = projectile_launch_profile("infinity_trident", r#"
            public class ItemInfinityTrident {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    EntityInfinityTrident shot = new EntityInfinityTrident(worldIn, playerIn);
                    shot.func_184538_a(playerIn, 0, 0, 0.0F, 2.0F, 0.0F);
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#);
        assert_eq!(trident.velocity, 2.0);
        assert_eq!(trident.inaccuracy, 0.0);
        assert_eq!(trident.cooldown_ticks, 0);
        let spread = projectile_launch_profile("ink_shotgun", shotgun);
        assert_eq!(spread.shot_count, 5);
        assert_eq!(spread.inaccuracy, 15.0);
        assert_eq!(spread.cooldown_ticks, 20);
        let knife = projectile_launch_profile("knife_gun", knives);
        assert_eq!(knife.shot_count, 8);
        assert_eq!(knife.velocity, 2.5);
        assert_eq!(knife.inaccuracy, 10.0);
        assert_eq!(knife.cooldown_ticks, 20);
    }

    #[test]
    fn recovers_finite_projectile_ammo_and_emits_remaining_count_tooltip() {
        let source = r#"
            public class ItemCountedLauncher extends ItemCooldown {
                public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.func_184586_b(hand);
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74768_a("Bombs", 400);
                    }
                    EntityGalaxyBomb bomb = new EntityGalaxyBomb(world, player);
                    bomb.func_184538_a(player, 0, 0, 0.0F, 1.5F, 0.0F);
                    stack.func_77978_p().func_74768_a("Bombs",
                        stack.func_77978_p().func_74762_e("Bombs") - 1);
                    if (stack.func_77978_p().func_74762_e("Bombs") == 0) {
                        stack.func_190918_g(1);
                    }
                    return super.func_77659_a(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let profile = projectile_launch_profile("galaxy_bomb", source);
        assert_eq!(profile.ammo_tag.as_deref(), Some("Bombs"));
        assert_eq!(profile.maximum_ammo, Some(400));
        assert_eq!(profile.cooldown_ticks, 10);

        let item = ItemRecord {
            id: "galaxy_bomb".into(),
            class_name: "ItemCountedLauncher".into(),
            source_path: "ItemCountedLauncher.java".into(),
            source_text: source.into(),
            stack_size: 1,
            kind: "item".into(),
            lore: vec![],
            projectile_entity: Some("galaxy_bomb".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: vec![],
        };
        let projectile = ProjectileRecord {
            id: "galaxy_bomb".into(),
            class_name: "EntityGalaxyBomb".into(),
            source_path: "EntityGalaxyBomb.java".into(),
            bound_item: Some("galaxy_bomb".into()),
            bound_items: vec!["galaxy_bomb".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_launcher_java(
            "com.example", "ProjectileLauncherGalaxyBomb", &item, &projectile
        );
        assert!(java.contains("ammoData.putInt(\"Bombs\", 400)"));
        assert!(java.contains("ammoData.putInt(\"Bombs\", ammoRemaining - 1)"));
        assert!(java.contains("if (consumeExhaustedStack) stack.shrink(1)"));
        assert!(java.contains("Bombs Remaining: "));
        assert!(java.contains("isOnCooldown(this)"));
        assert!(java.contains("import net.minecraft.world.item.TooltipFlag;"));
        assert!(java.contains("TooltipFlag tooltipFlag"));
        assert!(!java.contains("Item.TooltipFlag"));
    }

    #[test]
    fn generated_launcher_uses_source_recovered_multishot_and_cooldown() {
        let source = r#"
            public class ItemInkShotgun extends ItemCooldown {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    for (int i = 0; i < 5; ++i) {
                        EntityInkShot shot = new EntityInkShot(worldIn, playerIn);
                        shot.func_184538_a(playerIn, 0, 0, 0, 1.0F, 15.0F);
                        switch (this.wep) {
                            case "ink_shotgun": shot.setForm((byte)1);
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let item = ItemRecord {
            id: "ink_shotgun".into(),
            class_name: "ItemInkShotgun".into(),
            source_path: "ItemInkShotgun.java".into(),
            source_text: source.into(),
            stack_size: 1,
            kind: "item".into(),
            lore: vec![],
            projectile_entity: Some("ink_shot".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: vec![],
        };
        let projectile = ProjectileRecord {
            id: "ink_shot".into(),
            class_name: "EntityInkShot".into(),
            source_path: "EntityInkShot.java".into(),
            bound_item: Some("ink_gun".into()),
            bound_items: vec!["ink_gun".into(), "ink_shotgun".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_launcher_java(
            "com.example", "ProjectileLauncherInkShotgun", &item, &projectile
        );
        assert!(java.contains("shot < 5"));
        assert!(java.contains("1F, 15F"));
        assert!(java.contains("addCooldown(this, 20)"));
        assert!(java.contains("isOnCooldown(this)"));
        assert!(java.contains("setWeaponForm(1)"));
    }

    #[test]
    fn discovers_generic_returning_projectile_state_and_essence_transfer() {
        let source = r#"
            class EntityReturningWeapon {
                private boolean rebound = false;
                private double speed = 0.1;
                private int essence = 0;
                protected void func_70184_a(RayTraceResult result) {
                    IMaxAttack.dealTrueDamage(this, target, target.getMaxHealth() * 0.9F);
                    ++this.essence;
                    this.rebound = true;
                }
                public void tick() {
                    if (this.rebound) {
                        EntityLivingBase thrower = this.func_85052_h();
                        Vec3d dir = thrower.getPositionVector().subtract(this.getPositionVector());
                        if (dir.length() < (double)3.5F) {
                            player.inventory.addItemStackToInventory(new ItemStack(ItemInit.returning_weapon));
                            stack.getTagCompound().setInteger("empty_data", 0);
                            stack.getTagCompound().setInteger("essence", this.essence);
                        }
                        if (this.speed < (double)1.5F) this.speed += 0.1;
                    } else if (this.field_70173_aa > 40) {
                        this.rebound = true;
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).expect("source-backed projectile behavior");
        let returning = profile.return_behavior.as_ref().expect("return profile");
        assert_eq!(returning.item_lock_tag, "empty_data");
        assert_eq!(returning.return_distance, 3.5);
        assert_eq!(returning.initial_speed, 0.1);
        assert_eq!(returning.maximum_speed, 1.5);
        assert_eq!(returning.speed_increment, 0.1);
        assert_eq!(returning.flight_timeout_ticks, 40);
        assert_eq!(returning.essence_tag.as_deref(), Some("essence"));

        let projectile = ProjectileRecord {
            id: "returning_weapon".into(),
            class_name: "EntityReturningWeapon".into(),
            source_path: "EntityReturningWeapon.java".into(),
            bound_item: Some("returning_weapon".into()),
            bound_items: vec!["returning_weapon".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("beginReturning()"));
        assert!(java.contains("import com.example.registry.ModItems;"));
        assert!(java.contains("this.tickCount > 40"));
        assert!(java.contains("data.putInt(\"empty_data\", 0)"));
        assert!(java.contains("data.putInt(\"essence\", this.getEssence())"));
        assert!(java.contains("public void setEssence(int essence)"));
        assert!(java.contains("setReturnItem(String itemId)"));
        assert!(java.contains("getPersistentData().getString(\"modport_return_item\")"));
        assert!(java.contains("if (existing.is(getReturnItem()))"));
    }

    #[test]
    fn recovers_compiled_lost_infinity_infinity_trident_projectiles() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let trident_path = fixture_root.join(
            "xol/lostinfinity/projectile/entity/EntityInfinityTrident.class"
        );
        let trident_mk2_path = fixture_root.join(
            "xol/lostinfinity/projectile/entity/EntityInfinityTridentMK2.class"
        );
        let trident_bytes = fs::read(&trident_path).unwrap();
        let trident = crate::bytecode::ClassFile::parse(&trident_bytes).unwrap();
        let trident_impact = compiled_projectile_impact_profile(&trident).unwrap();
        assert_eq!(trident_impact.rules.len(), 1);
        assert!((trident_impact.rules[0].true_damage_multiplier.unwrap() - 0.9).abs() < 0.001);
        assert!(trident_impact.rules[0].damage_classes.is_empty());

        let trident_return = compiled_projectile_return_profile(&trident).unwrap();
        assert_eq!(trident_return.item_lock_tag, "empty_data");
        assert_eq!(trident_return.essence_tag.as_deref(), Some("essence"));
        assert!((trident_return.return_distance - 3.5).abs() < 0.001);
        assert!((trident_return.initial_speed - 0.1).abs() < 0.001);
        assert!((trident_return.maximum_speed - 1.5).abs() < 0.001);
        assert!((trident_return.speed_increment - 0.1).abs() < 0.001);
        assert_eq!(trident_return.flight_timeout_ticks, 40);

        let trident_mk2_bytes = fs::read(&trident_mk2_path).unwrap();
        let trident_mk2 = crate::bytecode::ClassFile::parse(&trident_mk2_bytes).unwrap();
        let mk2_impact = compiled_projectile_impact_profile(&trident_mk2).unwrap();
        assert_eq!(mk2_impact.rules.len(), 1);
        assert!((mk2_impact.rules[0].true_damage_multiplier.unwrap() - 1.0).abs() < 0.001);
        assert_eq!(mk2_impact.rules[0].damage_classes, vec!["Aquatic"]);
        assert!((mk2_impact.area_radius.unwrap() - 15.0).abs() < 0.001);

        let mk2_return = compiled_projectile_return_profile(&trident_mk2).unwrap();
        assert_eq!(mk2_return.item_lock_tag, "empty_data");
        assert_eq!(mk2_return.essence_tag, None);
        assert!((mk2_return.return_distance - 3.5).abs() < 0.001);
        assert!((mk2_return.initial_speed - 0.1).abs() < 0.001);
        assert!((mk2_return.maximum_speed - 1.5).abs() < 0.001);
        assert!((mk2_return.speed_increment - 0.1).abs() < 0.001);
        assert_eq!(mk2_return.flight_timeout_ticks, 40);

        let item_root = fixture_root.join("xol/lostinfinity/item/weapon");
        let item_trident = item_root.join("ItemInfinityTrident.class");
        let item_trident_mk2 = item_root.join("ItemInfinityTridentMK2.class");
        assert!(compiled_item_projectile_use_offset(
            &item_trident, "EntityInfinityTrident"
        ).is_some());
        let primary_mk2 = compiled_item_projectile_use_offset(
            &item_trident_mk2, "EntityInfinityTridentMK2"
        ).unwrap();
        let secondary_base = compiled_item_projectile_use_offset(
            &item_trident_mk2, "EntityInfinityTrident"
        ).unwrap();
        assert!(primary_mk2 < secondary_base);

        // Verify the MK1 item class as well as its projectile: a correct
        // returning projectile is not useful if the launcher falls back to the
        // generic speed/inaccuracy defaults or omits the item lock.
        let trident_item_classes = BTreeMap::from([
            ("ItemInfinityTrident".to_owned(), item_trident.clone()),
        ]);
        let trident_launch = compiled_projectile_launch_profile(
            "ItemInfinityTrident", &trident_item_classes
        ).expect("compiled MK1 launcher profile");
        assert!((trident_launch.velocity - 2.0).abs() < 0.001);
        assert!((trident_launch.inaccuracy - 0.0).abs() < 0.001);

        let item = ItemRecord {
            id: "infinity_trident".into(),
            class_name: "ItemInfinityTrident".into(),
            source_path: "ItemInfinityTrident.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: Some("infinity_trident".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let mut impact = trident_impact;
        impact.return_behavior = Some(trident_return);
        let projectile = ProjectileRecord {
            id: "infinity_trident".into(),
            class_name: "EntityInfinityTrident".into(),
            source_path: "EntityInfinityTrident.class".into(),
            bound_item: Some("infinity_trident".into()),
            bound_items: vec!["infinity_trident".into()],
            primary_bound_items: vec!["infinity_trident".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(impact),
        };
        let launcher = generate_projectile_launcher_java_with_classes(
            "com.example", "ProjectileLauncherInfinityTrident",
            &item, &projectile, &trident_item_classes
        );
        assert!(launcher.contains("0.0F, 2F, 0F"));
        assert!(launcher.contains("weaponState.getInt(\"empty_data\") != 0"));
        assert!(launcher.contains("projectile.setReturnItem(\"infinity_trident\")"));
        assert!(launcher.contains("getInt(\"essence\")"));
        let generated_projectile = generate_projectile_java("com.example", &projectile);
        assert!(generated_projectile.contains("data.putInt(\"empty_data\", 0)"));
        assert!(generated_projectile.contains("data.putInt(\"essence\", this.getEssence())"));
    }

    #[test]
    fn recovers_compiled_astral_bow_launch_parameters_and_generated_cooldown() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let bow_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemAstralBow.class"
        );
        assert!(bow_path.is_file(), "compiled Lost Infinity Astral Bow fixture must exist");
        let class_files = BTreeMap::from([
            ("ItemAstralBow".to_owned(), bow_path),
        ]);
        let profile = compiled_projectile_launch_profile("ItemAstralBow", &class_files)
            .expect("compiled launcher profile");
        assert_eq!(profile.shot_count, 1);
        assert!((profile.velocity - 1.0).abs() < 0.001);
        assert!((profile.inaccuracy - 0.0).abs() < 0.001);
        assert_eq!(profile.cooldown_ticks, 15);

        let item = ItemRecord {
            id: "astral_bow".into(),
            class_name: "ItemAstralBow".into(),
            source_path: "ItemAstralBow.class".into(),
            source_text: String::new(),
            stack_size: 1,
            kind: "item".into(),
            lore: Vec::new(),
            projectile_entity: Some("astral_shot".into()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectile = ProjectileRecord {
            id: "astral_shot".into(),
            class_name: "EntityAstralShot".into(),
            source_path: "EntityAstralShot.class".into(),
            bound_item: Some("astral_bow".into()),
            bound_items: vec!["astral_bow".into()],
            primary_bound_items: vec!["astral_bow".into()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let generated = generate_projectile_launcher_java_with_classes(
            "com.example", "ProjectileLauncherAstralBow", &item, &projectile, &class_files
        );
        assert!(generated.contains("0.0F, 1F, 0F"));
        assert!(generated.contains("addCooldown(this, 15)"));
    }

    #[test]
    fn discovers_true_damage_projectile_impacts_and_upgrade_scaling() {
        let mk1 = r#"
            class EntityInfinityTrident {
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null) {
                        IMaxAttack.dealTrueDamage(this, (EntityLivingBase)result.entityHit,
                            ((EntityLivingBase)result.entityHit).getMaxHealth()
                                * (this.getUpgraded() ? 1.0F : 0.9F));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(mk1).unwrap();
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(0.9));
        assert_eq!(profile.rules[0].upgraded_true_damage_multiplier, Some(1.0));
        let mk2 = r#"
            class EntityInfinityTridentMK2 {
                protected void func_70184_a(RayTraceResult result) {
                    if (result.entityHit != null) {
                        IMaxAttack.dealTrueDamage(this, (EntityLivingBase)result.entityHit,
                            ((EntityLivingBase)result.entityHit).getMaxHealth() * 1.0F,
                            Arrays.asList("Aquatic"));
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(mk2).unwrap();
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(1.0));
        assert_eq!(profile.rules[0].damage_classes, vec!["Aquatic"]);
        let upgraded_source = r#"
            class ItemInfinityTridentMK2 {
                void use() {
                    EntityInfinityTrident shot = new EntityInfinityTrident(world, player);
                    shot.setUpgraded();
                }
            }
        "#;
        assert!(projectile_launch_profile("infinity_trident_mk2", upgraded_source).upgraded);
        let projectile = ProjectileRecord {
            id: "infinity_trident".into(),
            class_name: "EntityInfinityTrident".into(),
            source_path: "EntityInfinityTrident.java".into(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("CombatDamage.dealTrueDamage(this, target, target.getMaxHealth() * fraction, rule.damageClasses())"));
        assert!(java.contains("public void setUpgraded()"));
        assert!(java.contains("public boolean getUpgraded()"));
    }

}
#[cfg(test)]
mod legacy_mob_attack_event_regression_tests {
    use super::*;
    use crate::legacy_mob_interactions::{LegacyDeviatorItemAction, LegacyMobInteractionReport};

    #[test]
    fn supermutation_writes_persistent_state_particles_and_recovered_ai_speed() {
        use crate::legacy_mob_interactions::LegacySupermutationAiBehavior;
        use crate::mod_graph::{EntityBehavior, EntityMetadata};

        let interactions = LegacyMobInteractionReport {
            deviant_entity_classes: vec!["EntityDeviantBear".into()],
            deviator_items: vec![LegacyDeviatorItemAction {
                registry_name: "supermutationrod".into(),
                item_class: "ItemSupermutationRod".into(),
                source_path: "ItemSupermutationRod.java".into(),
                deviates: false,
                supermutates: true,
                supported_deviants: vec!["EntityDeviantBear".into()],
                prime_deviants: vec!["EntityAzross".into()],
                transforms: Vec::new(),
            }],
            supermutation_ai: vec![LegacySupermutationAiBehavior {
                entity_class: "EntityDeviantBear".into(),
                movement_speed_base: Some(0.54),
                movement_speed_per_mutation: Some(0.3),
                ranged_attack_delay_base: None,
                ranged_attack_delay_per_mutation: None,
                ranged_attack_delay_default: None,
                ranged_projectile_class: None,
                ranged_projectile_explosion_power: None,
                ranged_projectile_damage_divisor: None,
                ranged_projectile_factory_arguments: Vec::new(),
                ranged_attack_sound: None,
                ranged_before_shoot_sound: Some("SoundEvents.field_187559_bL".into()),
            }],
            ..Default::default()
        };
        let entity = EntityMetadata {
            class_name: "EntityDeviantBear".into(),
            display_name: "Deviant Bear".into(),
            registry_name: "deviant_bear".into(),
            superclass: "EntityDeviantMob".into(),
            width: 1.0, height: 1.6, health: 1200.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[entity]
        );
        assert!(java.contains("import com.example.entity.*;"));
        assert!(java.contains("entity instanceof ConvertedEntityDeviantBear deviant"));
        assert!(java.contains("setLegacyMutation(target, 1);"));
        assert!(java.contains(r#"entity.getPersistentData().putInt("modport_legacy_mutation", value)"#));
        assert_eq!(legacy_vanilla_block_constant("minecraft:magma"), "MAGMA_BLOCK");
        assert_eq!(legacy_vanilla_block_constant("minecraft:stone"), "STONE");
        assert!(java.contains("ParticleTypes.LAVA"));
        assert!(java.contains("EntityTickEvent.Post"));
        assert!(java.contains("NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSupermutationTick)"));
        assert!(java.contains("int mutation = Math.max(0, entity.getPersistentData().getInt(\"modport_legacy_mutation\"))"));
        assert!(java.contains("setLegacyMutation(mutation)"));
        assert!(java.contains("setBaseValue(0.54D + 0.3D * mutation)"));
        assert!(!java.contains("if (mutation <= 0) return;"));
        assert!(java.contains("player.sendSystemMessage"));
    }

    #[test]
    fn mutation_scaled_true_damage_uses_target_max_health_fraction() {
        use crate::legacy_mob_interactions::LegacyMutationAttackBehavior;
        use crate::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantHusk".into(),
            display_name: "Deviant Husk".into(),
            registry_name: "deviant_husk".into(),
            superclass: "EntityDeviantMob".into(),
            width: 0.6, height: 1.95, health: 80.0,
            movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
            follow_range: 16.0, xp: 5, fire_immune: false,
            water_mob: false, flying_mob: false, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let attack = LegacyMutationAttackBehavior {
            entity_class: "EntityDeviantHusk".into(),
            divisor_base: 0.5,
            divisor_per_mutation: 0.2,
            deals_true_damage: true,
        };
        let hooks = crate::legacy_mob_interactions::LegacyMaxAttackEntityHooks {
            entity_class: "EntityDeviantHusk".into(),
            hit_effect_multiplier: Some(0.65),
            hit_effect_additive: Some(0.2),
            knockback_resistance: Some(0.4),
            conditional_damage_owner_only: None,
        };
        let java = generate_entity_java_with_mutation(
            "com.example", &entity, None, None, true, false, true, Some(&hooks), Some(&attack), None, None
        );
        assert!(java.contains(
            "CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * (0.5D + 0.2D * this.getLegacyMutation())))"
        ));
        assert!(!java.contains("dealMaxHealthDamage(this, livingTarget"));
        assert!(java.contains("putBoolean(\"modport_legacy_conditional_damage_immune\", true)"));
        assert!(java.contains("putFloat(\"modport_legacy_hit_effect_multiplier\", 0.650000F)"));
        assert!(java.contains("putFloat(\"modport_legacy_hit_effect_additive\", 0.200000F)"));
        assert!(java.contains("putFloat(\"modport_legacy_knockback_resistance\", 0.400000F)"));
    }

    #[test]
    fn generated_mutable_ranged_goal_tracks_supermutation_delay_without_vanilla_fixed_interval() {
        use crate::legacy_mob_interactions::LegacySupermutationAiBehavior;
        use crate::mod_graph::{EntityBehavior, EntityMetadata};

        let entity = EntityMetadata {
            class_name: "EntityDeviantGhast".into(),
            display_name: "Deviant Ghast".into(),
            registry_name: "deviant_ghast".into(),
            superclass: "EntityDeviantMob".into(),
            width: 4.0, height: 4.0, health: 300.0,
            movement_speed: 0.3, attack_damage: 5.0, armor: 0.0,
            follow_range: 64.0, xp: 5, fire_immune: true,
            water_mob: false, flying_mob: true, ai_classes: Vec::new(),
            warnings: Vec::new(), behavior: EntityBehavior::default(),
        };
        let ranged = LegacySupermutationAiBehavior {
            entity_class: "EntityDeviantGhast".into(),
            movement_speed_base: None,
            movement_speed_per_mutation: None,
            ranged_attack_delay_base: Some(10.0),
            ranged_attack_delay_per_mutation: Some(-2.0),
            ranged_attack_delay_default: Some(8.0),
            ranged_projectile_class: Some("EntityDeviantFireball".into()),
            ranged_projectile_explosion_power: Some(4),
            ranged_projectile_damage_divisor: Some(8),
            ranged_projectile_factory_arguments: vec![
                "this.field_70170_p".into(), "parent".into(), "x".into(), "y".into(),
                "z".into(), "8".into(), "4.0F".into()
            ],
            ranged_attack_sound: Some("SoundEvents.field_187606_E".into()),
            ranged_before_shoot_sound: Some("SoundEvents.field_187559_bL".into()),
        };

        let projectile = ProjectileRecord {
            id: "deviant_fireball".into(),
            class_name: "EntityDeviantFireball".into(),
            source_path: "EntityDeviantFireball.java".into(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: true,
            impact: None,
        };
        let java = generate_entity_java_with_mutation(
            "com.example", &entity, None, None, true, false, false, None, None, Some(&ranged), Some(&projectile)
        );
        let projectile_java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("new LegacyMutableRangedAttackGoal(this"));
        assert!(java.contains("mutation == 0 ? 8"));
        assert!(java.contains("10D + -2D * mutation"));
        assert!(java.contains("this.mob.getSensing().hasLineOfSight(target)"));
        assert!(java.contains("this.attackTimer = delay * -2"));
        assert!(java.contains("new ConvertedProjectileEntityDeviantFireball(com.example.registry.ModEntities.PROJECTILE_DEVIANT_FIREBALL.get(), this.level(), this, direction, 4, 8)"));
        assert!(java.contains("Recovered source projectile factory arguments: this.field_70170_p, parent, x, y, z, 8, 4.0F"));
        assert!(java.contains("this::playLegacyRangedBeforeShootSound"));
        assert!(java.contains("this::fireLegacyRangedProjectile, this::playLegacyRangedBeforeShootSound));\n    }"));
        assert!(!java.contains("this::playLegacyRangedBeforeShootSound));\\n"));
        assert!(java.contains("delay - 10) this.beforeShoot.run()"));
        assert!(java.contains("ENTITY_GHAST_WARN"));
        assert!(java.contains("beforePitch"));
        assert!(java.contains("this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch)"));
        assert!(!java.contains("new net.minecraft.world.entity.projectile.LargeFireball"));
        assert!(projectile_java.contains("extends LargeFireball"));
        assert!(projectile_java.contains("super(level, shooter, movement, explosionPower)"));
        assert!(projectile_java.contains("this.legacyDamageDivisor = Math.max(0, legacyDamageDivisor)"));
        assert!(projectile_java.contains("getLegacyDamageDivisor()"));
        assert!(projectile_java.contains("CombatDamage.dealMaxHealthDamage("));
        assert!(projectile_java.contains("this.damageSources().fireball(this, this.getOwner()), 0.5F"));
        assert!(projectile_java.contains("Level.ExplosionInteraction.NONE"));
        assert!(projectile_java.contains("ModPortLegacyDamageDivisor"));
        assert!(!java.contains("new net.minecraft.world.entity.ai.goal.RangedAttackGoal"));
        assert_eq!(java.matches("private static final class LegacyMutableRangedAttackGoal").count(), 1);
    }

    #[test]
    fn special_harvest_runtime_uses_offhand_tool_random_count_and_weighted_replacement() {
        use crate::legacy_mob_interactions::{LegacyMobInteractionReport, LegacySpecialHarvest};
        let interactions = LegacyMobInteractionReport {
            special_harvests: vec![LegacySpecialHarvest {
                registry_name: "atomite_ore".into(),
                block_class: "BlockAtomiteOre".into(),
                source_path: "BlockAtomiteOre.java".into(),
                required_item: Some("nightmare_pickaxe".into()),
                required_item_offhand: true,
                output_item: Some("atomite_fragments".into()),
                output_min_count: 2,
                output_max_count: 4,
                replacement_block: Some("murkstone".into()),
                always_harvestable: false,
                required_metadata: Some(1),
                required_state_property: Some("active".into()),
                required_state_value: Some(true),
                replacement_chance_denominator: 10,
                replacement_chance_numerator: 3,
                runtime_supported: true,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[]
        );
        assert!(java.contains("player.getOffhandItem().is(ModItems.ITEM_NIGHTMARE_PICKAXE.get())"));
        assert!(java.contains("EquipmentSlot.OFFHAND"));
        assert!(java.contains("net.minecraft.util.Mth.nextInt(level.getRandom(), 2, 4)"));
        assert!(java.contains("level.getRandom().nextInt(10) < 3"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_ATOMITE_FRAGMENTS.get(), net.minecraft.util.Mth.nextInt(level.getRandom(), 2, 4))"));
    }

    #[test]
    fn specific_block_use_emits_all_item_rewards_before_block_replacement() {
        use crate::legacy_mob_interactions::{
            LegacyBlockInteractionReward, LegacyMobInteractionReport, LegacySpecificBlockInteraction
        };
        let interactions = LegacyMobInteractionReport {
            block_interactions: vec![LegacySpecificBlockInteraction {
                registry_name: "present".into(),
                block_class: "BlockPresent".into(),
                source_path: "BlockPresent.java".into(),
                required_item: None,
                output_item: Some("dark_gift".into()),
                output_count: 4,
                output_items: vec![
                    LegacyBlockInteractionReward { item: "dark_gift".into(), count: 4 },
                    LegacyBlockInteractionReward { item: "bonus_dust".into(), count: 2 },
                ],
                replacement_block: Some("void_vacuum".into()),
                removes_block: false,
                consumes_item: false,
                requires_not_sneaking: false,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[]
        );
        assert!(java.contains("ItemStack reward_0_0 = new ItemStack(ModItems.ITEM_DARK_GIFT.get(), 4);"));
        assert!(java.contains("ItemStack reward_0_1 = new ItemStack(ModItems.ITEM_BONUS_DUST.get(), 2);"));
        let first = java.find("reward_0_0 =").unwrap();
        let second = java.find("reward_0_1 =").unwrap();
        let replacement = java.find("level.setBlockAndUpdate(pos, ModBlocks.BLOCK_VOID_VACUUM.get().defaultBlockState());").unwrap();
        assert!(first < second && second < replacement);
    }

    #[test]
    fn specific_block_use_events_preserve_output_stack_size() {
        use crate::legacy_mob_interactions::{LegacyMobInteractionReport, LegacySpecificBlockInteraction};
        let interactions = LegacyMobInteractionReport {
            block_interactions: vec![LegacySpecificBlockInteraction {
                registry_name: "present".into(),
                block_class: "BlockPresent".into(),
                source_path: "BlockPresent.java".into(),
                required_item: None,
                output_item: Some("dark_gift".into()),
                output_count: 4,
                output_items: vec![crate::legacy_mob_interactions::LegacyBlockInteractionReward {
                    item: "dark_gift".into(),
                    count: 4,
                }],
                replacement_block: None,
                removes_block: true,
                consumes_item: false,
                requires_not_sneaking: false,
            }],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &[]
        );
        assert!(java.contains("ItemStack reward_0_0 = new ItemStack(ModItems.ITEM_DARK_GIFT.get(), 4);"));
        assert!(java.contains("level.removeBlock(pos, false);"));
        assert!(java.contains("NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecificBlockItemUse);"));
    }

    #[test]
    fn projectile_block_drop_events_support_custom_blocks_multiple_rewards_and_counts() {
        use crate::legacy_mob_interactions::{LegacyMobInteractionReport, LegacyProjectileBlockDrop};
        let interactions = LegacyMobInteractionReport {
            projectile_block_drops: vec![
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "minecraft:iron_ore".into(),
                    drop_item_registry_name: "superheated_ingot".into(),
                    drop_count: 3,
                    removes_block: true,
                },
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "lostinfinity:factory_platform".into(),
                    drop_item_registry_name: "factory_scrap".into(),
                    drop_count: 1,
                    removes_block: false,
                },
                LegacyProjectileBlockDrop {
                    projectile_class: "EntityDeviantFireball".into(),
                    projectile_registry_name: "deviant_fireball".into(),
                    required_block_registry_name: "minecraft:iron_ore".into(),
                    drop_item_registry_name: "bonus_dust".into(),
                    drop_count: 2,
                    removes_block: true,
                },
            ],
            ..Default::default()
        };
        let java = generate_legacy_item_events_java(
            "com.example", "lostinfinity", &[], &[], &interactions, &[]
        );
        assert_eq!(java.matches("onSpecialProjectileBlockDrop").count(), 4);
        assert!(java.contains("level.getBlockState(pos).is(Blocks.IRON_ORE)"));
        assert!(java.contains("level.getBlockState(pos).is(ModBlocks.BLOCK_LOSTINFINITY_FACTORY_PLATFORM.get())"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_SUPERHEATED_INGOT.get(), 3)"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_BONUS_DUST.get(), 2)"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_FACTORY_SCRAP.get())"));
        assert_eq!(java.matches("new ItemEntity(level, pos.getX(), pos.getY(), pos.getZ()").count(), 3);
        let iron_handler = java.split("private static void onSpecialProjectileBlockDrop1").nth(1).unwrap();
        let iron_handler = iron_handler.split("\n    }").next().unwrap();
        let first_reward = iron_handler.find("reward_0").unwrap();
        let second_reward = iron_handler.find("reward_1").unwrap();
        let removal = iron_handler.find("level.removeBlock(pos, false);").unwrap();
        assert!(first_reward < second_reward && second_reward < removal);
        assert!(java.contains("level.removeBlock(pos, false);"));
        assert_eq!(java.matches("level.removeBlock(pos, false);").count(), 1);
        let block = BlockRecord {
            id: "factory_platform".to_owned(),
            class_name: "FactoryPlatform".to_owned(),
            source_path: "FactoryPlatform.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let registry = generate_blocks_java("com.example", "lostinfinity", &[block], &[], &[]);
        assert!(registry.contains(
            "public static final DeferredBlock<Block> BLOCK_LOSTINFINITY_FACTORY_PLATFORM = BLOCK_FACTORY_PLATFORM;"
        ));
    }

    #[test]
    fn relocator_captures_and_deploys_stack_stored_deviants_with_player_hit_mutation() {
        use crate::legacy_mob_interactions::LegacyDeviantRelocatorItem;
        use crate::mod_graph::{EntityBehavior, EntityMetadata};

        let interactions = LegacyMobInteractionReport {
            deviant_relocator_items: vec![LegacyDeviantRelocatorItem {
                registry_name: "deviant_relocator".into(),
                item_class: "ItemDeviantRelocator".into(),
                source_path: "ItemDeviantRelocator.java".into(),
            }],
            deviant_entity_classes: vec!["EntityDeviantCow".into()],
            prime_entity_classes: vec!["EntityAzross".into()],
            ..Default::default()
        };
        let entities = vec![
            EntityMetadata {
                class_name: "EntityDeviantCow".into(),
                display_name: "Deviant Cow".into(),
                registry_name: "deviant_cow".into(),
                superclass: "EntityDeviantMob".into(),
                width: 0.9, height: 1.4, health: 30.0,
                movement_speed: 0.3, attack_damage: 1.0, armor: 0.0,
                follow_range: 16.0, xp: 5, fire_immune: false,
                water_mob: false, flying_mob: false, ai_classes: Vec::new(),
                warnings: Vec::new(), behavior: EntityBehavior::default(),
            },
            EntityMetadata {
                class_name: "EntityAzross".into(),
                display_name: "Azross".into(),
                registry_name: "azross".into(),
                superclass: "EntityDeviantPrime".into(),
                width: 1.0, height: 2.0, health: 1000.0,
                movement_speed: 0.3, attack_damage: 10.0, armor: 0.0,
                follow_range: 32.0, xp: 50, fire_immune: false,
                water_mob: false, flying_mob: false, ai_classes: Vec::new(),
                warnings: Vec::new(), behavior: EntityBehavior::default(),
            },
        ];
        let java = generate_legacy_item_events_java(
            "com.example", "example", &[], &[], &interactions, &entities
        );
        assert!(java.contains("onDeviantRelocatorUse"));
        assert!(java.contains("onDeviantRelocatorEntityUse"));
        assert!(java.contains("modport_relocator_deviants"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null)"));
        assert!(java.contains("if (supermutate) setLegacyMutation(living, 3);"));
        assert!(java.contains(r#"entity.getPersistentData().putInt("modport_legacy_mutation", value)"#));
        assert!(java.contains("target instanceof ServerPlayer"));
        assert!(java.contains("new net.minecraft.nbt.ListTag()"));
    }

    #[test]
    fn attack_event_uses_main_hand_without_nonexistent_event_hand() {
        let interactions = LegacyMobInteractionReport {
            deviator_items: vec![LegacyDeviatorItemAction {
                registry_name: "deviator_rod".into(),
                item_class: "ItemDeviatorRod".into(),
                source_path: "ItemDeviatorRod.java".into(),
                deviates: false,
                supermutates: false,
                supported_deviants: Vec::new(),
                prime_deviants: Vec::new(),
                transforms: Vec::new(),
            }],
            ..Default::default()
        };
        let java = generate_legacy_mob_interaction_methods_java("com.example", &interactions, &[]);
        assert!(java.contains("ItemStack held = player.getMainHandItem();"));
        assert!(!java.contains("event.getHand()"));
    }
}



#[cfg(test)]
mod native_projectile_visual_tests {
    use super::*;

    fn fixture_projectile(class_name: &str, is_arrow: bool) -> ProjectileRecord {
        ProjectileRecord {
            id: "visual_test_projectile".to_owned(),
            class_name: class_name.to_owned(),
            source_path: format!("{class_name}.java"),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow,
            is_fireball: false,
            impact: None,
        }
    }

    #[test]
    fn collect_native_projectiles_accepts_registered_legacy_fireball_subclasses() {
        let source = ProjectileSource {
            class_name: "EntityDeviantFireball".into(),
            superclass: "EntityFireball".into(),
            registry_name: "deviant_fireball".into(),
            source_path: "projectile/entity/EntityDeviantFireball.java".into(),
            source_text: String::new(),
        };
        let projectiles = collect_native_projectiles(
            &[source],
            &[],
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        );
        assert_eq!(projectiles.len(), 1);
        assert!(projectiles[0].is_fireball);
        assert!(!projectiles[0].is_arrow);
    }

    #[test]
    fn arrow_projectiles_use_abstract_arrow_and_vanilla_arrow_renderer() {
        let projectile = fixture_projectile("EntityCustomArrow", true);
        let entity = generate_projectile_java("com.example", &projectile);
        assert!(entity.contains("extends AbstractArrow"));
        assert!(entity.contains("new ItemStack(Items.ARROW), ItemStack.EMPTY"));
        assert!(!entity.contains("getDefaultItem()"));

        let renderers = generate_entity_renderers_java(
            "com.example",
            "example",
            Path::new("."),
            &[],
            &[projectile],
            &[],
            &[],
            &[],
            &[],
        );
        assert!(renderers.contains("new ArrowRenderer<ConvertedProjectileEntityCustomArrow>"));
        assert!(renderers.contains("textures/entity/projectiles/arrow.png"));
        assert!(!renderers.contains("ThrownItemRenderer<ConvertedProjectileEntityCustomArrow>"));
    }

    #[test]
    fn generic_unlinked_throwables_do_not_silently_look_like_snowballs() {
        let projectile = fixture_projectile("EntityMysteryProjectile", false);
        let entity = generate_projectile_java("com.example", &projectile);
        assert!(entity.contains("return Items.ENDER_PEARL;"));
        assert!(!entity.contains("return Items.SNOWBALL;"));
        assert!(!entity.contains("ModItems."));
        assert!(!entity.contains("return ModItems.INK_GUN.get();"));
    }

    #[test]
    fn renderer_backed_custom_projectiles_use_their_mesh_and_texture() {
        let projectile = fixture_projectile("EntityCustomBolt", false);
        let model = NativeProjectileModelSource {
            registry_name: projectile.id.clone(),
            generated_class: "ConvertedProjectileEntityCustomBoltModel".to_owned(),
            texture_path: "textures/entity/projectiles/custom_bolt.png".to_owned(),
            model_java: String::new(),
            animation_java: None,
        };
        let renderers = generate_entity_renderers_java(
            "com.example",
            "example",
            Path::new("."),
            &[],
            &[projectile],
            &[],
            &[model],
            &[],
            &[],
        );
        assert!(renderers.contains("ConvertedProjectileEntityCustomBoltModel.LAYER_LOCATION"));
        assert!(renderers.contains("this.model.renderToBuffer"));
        assert!(renderers.contains("custom_bolt.png"));
        assert!(!renderers.contains("ThrownItemRenderer<ConvertedProjectileEntityCustomBolt>"));
    }

    #[test]
    fn projectile_sprite_fallback_builds_crossed_three_dimensional_planes() {
        let model = native_projectile_sprite_model("ProjectileSprite", 32, 16);
        assert_eq!(model.parts.len(), 2);
        assert_eq!(model.texture_width, 32);
        assert_eq!(model.texture_height, 16);
        assert!(model.cube_count() >= 2);
    }
}


#[cfg(test)]
mod legacy_item_override_predicate_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn remaps_custom_legacy_predicates_without_replacing_variant_models() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/demo");
        let model_path = namespace.join("models/item/selection_blade.json");
        fs::create_dir_all(model_path.parent().unwrap()).unwrap();
        fs::create_dir_all(namespace.join("textures")).unwrap();
        let original = json!({
            "parent": "minecraft:item/handheld",
            "display": { "thirdperson": { "rotation": [0, 90, 0] } },
            "overrides": [
                {
                    "predicate": { "lostinfinity:mode": 1 },
                    "model": "lostinfinity:item/bladesofduality_flipped"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.33 },
                    "model": "lostinfinity:item/sword_of_selection_io"
                },
                {
                    "predicate": { "lostinfinity:characters": 0.66 },
                    "model": "lostinfinity:item/sword_of_selection_pz"
                },
                {
                    "predicate": { "minecraft:pull": 1.0 },
                    "model": "minecraft:item/bow_pulling_0"
                }
            ]
        });
        fs::write(&model_path, serde_json::to_vec_pretty(&original).unwrap()).unwrap();
        let textures = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();

        write_one_mode_item_model(
            &resources, &namespace, &textures, "demo", "selection_blade",
            "", "", "minecraft:item/handheld", 1, &mut written
        ).unwrap();

        let generated: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
        let overrides = generated["overrides"].as_array().unwrap();
        assert_eq!(overrides[0]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(overrides[1]["predicate"]["custom_model_data"], json!(1));
        assert_eq!(overrides[2]["predicate"]["custom_model_data"], json!(2));
        assert_eq!(overrides[0]["model"], "lostinfinity:item/bladesofduality_flipped");
        assert_eq!(overrides[1]["model"], "lostinfinity:item/sword_of_selection_io");
        assert_eq!(overrides[2]["model"], "lostinfinity:item/sword_of_selection_pz");
        assert_eq!(overrides[3]["predicate"]["minecraft:pull"], json!(1.0));
        assert_eq!(generated["display"]["thirdperson"]["rotation"], json!([0, 90, 0]));
        assert!(written.iter().any(|path| path.ends_with("selection_blade.json")));
        assert_eq!(written.iter().filter(|path| path.contains("_mode_")).count(), 0);
    }
    #[test]
    fn recovers_full_health_true_damage_for_razor_of_infinity() {
        let source = r#"
            class EntityRecursor {
                private boolean rebound = false;
                private double speed = 0.1;
                protected void func_70184_a(RayTraceResult result) {
                    if (result.field_72308_g != null && this.func_85052_h() != null) {
                        EntityLivingBase thrower = this.func_85052_h();
                        if (!result.field_72308_g.equals(thrower)
                            && result.field_72308_g instanceof EntityLivingBase) {
                            IMaxAttack.dealTrueDamage(this,
                                (EntityLivingBase)result.field_72308_g,
                                ((EntityLivingBase)result.field_72308_g).func_110138_aP(),
                                Arrays.asList("Darkborn"));
                        }
                        this.rebound = true;
                    }
                }
                public void tick() {
                    if (this.rebound) {
                        EntityLivingBase thrower = this.func_85052_h();
                        if (thrower != null) {
                            Vec3d dir = thrower.getPositionVector().subtract(this.getPositionVector());
                            if (dir.length() < 3.5D) {
                                player.inventory.addItemStackToInventory(new ItemStack(ItemInit.razorOfInfinity));
                                stack.getTagCompound().setInteger("empty_data", 0);
                            }
                            if (this.speed < 1.5D) this.speed += 0.1D;
                        }
                    } else if (this.ticksExisted > 40) {
                        this.rebound = true;
                    }
                }
            }
        "#;
        let profile = projectile_impact_profile(source).expect("full-health throw impact");
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].true_damage_multiplier, Some(1.0));
        let returning = profile.return_behavior.expect("return profile");
        assert_eq!(returning.item_lock_tag, "empty_data");
        assert_eq!(returning.return_distance, 3.5);
        assert_eq!(returning.initial_speed, 0.1);
        assert_eq!(returning.maximum_speed, 1.5);
        assert_eq!(returning.speed_increment, 0.1);
        assert_eq!(returning.flight_timeout_ticks, 40);
    }

    #[test]
    fn recovers_fury_of_feared_area_damage_bonus_per_target() {
        let source = r#"
            protected void func_70184_a(RayTraceResult result) {
                List<EntityLivingBase> caughtCreatures = this.world.func_72872_a(
                    EntityLivingBase.class, this.getBoundingBox().func_72314_b(4.0F, 4.0F, 4.0F));
                List<EntityLivingBase> damageableCreatures = new ArrayList();
                for (EntityLivingBase creature : caughtCreatures) {
                    if (!(creature instanceof EntityParticleTrojan)
                        && !creature.equals(this.func_85052_h())) damageableCreatures.add(creature);
                }
                for (EntityLivingBase target : damageableCreatures) {
                    IMaxAttack.dealMaxHealth(this, target, 10,
                        (float)(4 + 3 * (damageableCreatures.size() - 1)));
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert_eq!(profile.area_radius, Some(4.0));
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].divisor, 10);
        assert_eq!(profile.rules[0].multiplier, 4.0);
        assert_eq!(profile.rules[0].additional_target_multiplier, 3.0);
        assert_eq!(profile.excluded_entity_class.as_deref(), Some("EntityParticleTrojan"));
        let projectile = ProjectileRecord {
            id: "fear_bomb".into(),
            class_name: "EntityFearBomb".into(),
            source_path: "EntityFearBomb.java".into(),
            bound_item: Some("fury_of_feared".into()),
            bound_items: vec!["fury_of_feared".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("additionalTargetMultiplier() * additionalTargets"));
        assert!(java.contains("targets.size() - 1"));
        assert!(java.contains("rule.divisor(), scaledMultiplier"));
    }

    #[test]
    fn recovers_apex_piercing_targets_and_delayed_block_impact() {
        let source = r#"
            private List<EntityLivingBase> hitCreatures = new ArrayList();
            protected void func_70184_a(RayTraceResult result) {
                if (!this.world.isRemote && result.typeOfHit == RayTraceResult.Type.BLOCK) {
                    for (EntityLivingBase hit : this.hitCreatures) {
                        IMaxAttack.dealMaxHealth(this, hit, 10,
                            (float)(6 + 3 * (this.hitCreatures.size() - 1)));
                    }
                    this.setDead();
                }
            }
            public void tick() {
                for (EntityLivingBase near : this.world.func_72872_a(
                    EntityLivingBase.class, this.getBoundingBox().func_186662_g(0.5F))) {
                    if (!this.hitCreatures.contains(near)) this.hitCreatures.add(near);
                }
            }
        "#;
        let profile = projectile_impact_profile(source).unwrap();
        assert!(profile.block_impact_only);
        assert!(profile.accumulate_pierced_targets);
        assert_eq!(profile.rules.len(), 1);
        assert_eq!(profile.rules[0].multiplier, 6.0);
        assert_eq!(profile.rules[0].additional_target_multiplier, 3.0);
        let projectile = ProjectileRecord {
            id: "piercing_shot".into(),
            class_name: "EntityPiercingShot".into(),
            source_path: "EntityPiercingShot.java".into(),
            bound_item: Some("the_apex".into()),
            bound_items: vec!["the_apex".into()],
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(profile),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("modportPiercedTargets"));
        assert!(java.contains("net.minecraft.world.phys.BlockHitResult"));
        assert!(java.contains("this.modportPiercedTargets.size() - 1"));
    }

    #[test]
    fn recovers_cluster_knives_randomized_form_and_double_damage_volley() {
        let source = r#"
            public ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                for (int i = 0; i < 6; ++i) {
                    EntityGalaxyKnife knife = new EntityGalaxyKnife(world, player);
                    knife.setForm((byte)this.rand.nextInt(4));
                    if (player.isSneaking()) knife.setDouble();
                    knife.func_184538_a(player, 0, 0, 0.0F, 2.5F, 0.0F);
                    world.spawnEntity(knife);
                }
                return super.func_77659_a(world, player, hand);
            }
            protected int getCooldown() { return 500; }
        "#;
        let profile = projectile_launch_profile("cluster_knives", source);
        assert_eq!(profile.shot_count, 6);
        assert_eq!(profile.random_weapon_form_bound, Some(4));
        assert!(profile.upgraded);
        assert_eq!(profile.velocity, 2.5);
        assert_eq!(profile.cooldown_ticks, 10);
        assert_eq!(profile.random_weapon_form_bound, Some(4));
        let impact = r#"
            protected void func_70184_a(RayTraceResult result) {
                if (result.entityHit instanceof EntityLivingBase) {
                    EntityLivingBase target = (EntityLivingBase)result.entityHit;
                    boolean doubleDamage = this.getDouble();
                    int multi = doubleDamage ? 2 : 1;
                    switch (this.getForm()) {
                        case 0:
                            if (attacker.getHealth() >= 0.8F * attacker.getMaxHealth())
                                IMaxAttack.dealMaxHealth(this, target, 5, (float)multi);
                            break;
                        case 1:
                            if (target.getHealth() <= target.getMaxHealth() / 2.0F)
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            break;
                        case 2:
                            if (target.getHealth() >= target.getMaxHealth() / 2.0F)
                                IMaxAttack.dealMaxHealth(this, target, 20, (float)(3 * multi));
                            break;
                        case 3:
                            if (attacker.getHealth() <= attacker.getMaxHealth() / 5.0F)
                                IMaxAttack.dealMaxHealth(this, target, 4, (float)multi);
                    }
                }
            }
        "#;
        let impact_profile = projectile_impact_profile(impact).unwrap();
        assert_eq!(impact_profile.rules.len(), 4);
    }


}

#[cfg(test)]
mod projectile_trail_tests {
    use super::*;

    #[test]
    fn discovers_ray_of_selection_laser_fizzle_trail_from_source() {
        let source = r#"
            class EntitySelectionLaser extends EntityBaseThrowable {
                @SideOnly(Side.CLIENT)
                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (this.field_70170_p.field_72995_K) {
                        for (int k = 0; k < 4; ++k) {
                            this.field_70170_p.func_175688_a(ParticleInit.LASER_FIZZLE,
                                this.field_70165_t + (this.field_70146_Z.nextDouble() - 0.5D) * this.field_70130_N,
                                this.field_70163_u + this.field_70146_Z.nextDouble() * this.field_70131_O - 0.25D,
                                this.field_70161_v + (this.field_70146_Z.nextDouble() - 0.5D) * this.field_70130_N,
                                (this.field_70146_Z.nextDouble() - 0.5D) * 2.0D,
                                -this.field_70146_Z.nextDouble(),
                                (this.field_70146_Z.nextDouble() - 0.5D) * 2.0D, new int[0]);
                        }
                    }
                }
            }
        "#;
        assert_eq!(
            source_projectile_trail_profile(source),
            Some(("laser_fizzle".to_owned(), 4))
        );
    }

    #[test]
    fn discovers_ray_of_selection_laser_fizzle_trail_from_compiled_fixture() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/projectile/entity/EntitySelectionLaser.class");
        let bytes = fs::read(fixture).expect("compiled EntitySelectionLaser fixture");
        let class = crate::bytecode::ClassFile::parse(&bytes).expect("parse EntitySelectionLaser");
        assert_eq!(
            compiled_projectile_trail_profile(&class),
            Some(("laser_fizzle".to_owned(), 4))
        );
    }
}

