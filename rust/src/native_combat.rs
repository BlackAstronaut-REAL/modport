//! Behavior-based recovery and runtime support for custom legacy health damage.
//!
//! The generated API separates max-health-scaled damage from fixed-amount true
//! damage. Discovery is based on observed health arithmetic, not source names.
use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};

#[derive(Debug, Clone, Default, Serialize)]
pub struct NativeCombatPlan {
    pub source_class: String,
    pub source_path: String,
    pub max_health_fraction: bool,
    pub fixed_true_damage: bool,
    pub result_tracking: bool,
    pub damage_types: Vec<NativeDamageTypePlan>,
    pub biome_damage_classes: Vec<NativeBiomeDamageClassPlan>,
    #[serde(default)]
    pub equipment_reduction: Option<NativeEquipmentReductionPlan>,
    #[serde(default)]
    pub effect_damage_rules: Vec<NativePotionDamageRule>,
    #[serde(default)]
    pub max_health_attack_items: Vec<NativeMaxHealthAttackItemRule>,
    #[serde(default)]
    pub melee_true_damage_items: Vec<NativeMeleeTrueDamageRule>,
    #[serde(default)]
    pub hotbar_death_save_items: Vec<NativeHotbarDeathSaveRule>,
    #[serde(default)]
    pub hotbar_damage_charge_items: Vec<NativeHotbarDamageChargeRule>,
    #[serde(default)]
    pub right_click_true_damage_items: Vec<NativeRightClickTrueDamageRule>,
    #[serde(default)]
    pub hyper_knuckle_execute_items: Vec<NativeHyperKnuckleExecuteRule>,
    #[serde(default)]
    pub right_click_max_health_items: Vec<NativeRightClickMaxHealthRule>,
    #[serde(default)]
    pub mode_switch_melee_items: Vec<NativeModeSwitchMeleeRule>,
    #[serde(default)]
    pub forbidden_blade_area_items: Vec<NativeForbiddenBladeAreaRule>,
    #[serde(default)]
    pub name_selection_items: Vec<NativeNameSelectionRule>,
    #[serde(default)]
    pub projectile_trails: Vec<NativeProjectileTrailRule>,
    #[serde(default)]
    pub phantom_blade_items: Vec<NativePhantomBladeRule>,
    #[serde(default)]
    pub mining_bonus_drops: Vec<NativeMiningBonusDropRule>,
    #[serde(default)]
    pub melee_potion_effect_items: Vec<NativeMeleePotionEffectRule>,
    #[serde(default)]
    pub projectile_ward_hit_reactions: Vec<NativeProjectileWardHitReactionRule>,
    #[serde(default)]
    pub cooldown_acceleration_hit_reactions: Vec<NativeCooldownAccelerationHitReactionRule>,
    #[serde(default)]
    pub owner_reactive_minions: Vec<NativeOwnerReactiveMinionRule>,
    #[serde(default)]
    pub minion_summon_rules: Vec<NativeMinionSummonRule>,
    #[serde(default)]
    pub hotbar_minion_target_reactions: Vec<NativeHotbarMinionTargetRule>,
    #[serde(default)]
    pub damage_redirect_rules: Vec<NativeDamageRedirectRule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativePotionDamageRule {
    pub effect_registry_name: String,
    pub applies_to_attacker: bool,
    /// Damage entry point that owns this recovered legacy potion check.
    pub damage_channel: String,
    pub base_multiplier: f32,
    pub per_level_multiplier: f32,
    pub effect_level_offset: f32,
    pub minimum_multiplier: Option<f32>,
    pub deny_damage: bool,
    pub consume_effect: bool,
    pub lethal_guard: bool,
    pub lethal_guard_duration_ticks: Option<u32>,
    pub secondary_true_damage_base: Option<f32>,
    pub secondary_true_damage_per_level: Option<f32>,
    /// Chance, in percent, that this effect blocks a hit before health is changed.
    pub random_block_chance: Option<f32>,
    pub random_block_per_level: Option<f32>,
    /// True when the source replaces incoming damage with a level-derived fixed amount.
    pub absolute_amount: bool,
    pub required_attacker_effect: Option<String>,
    /// A hit is allowed only when its classifications include this recovered class.
    pub required_damage_class: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeLegacyPotionEffect {
    pub field_name: String,
    pub registry_name: String,
    pub negative_lost_effect: bool,
    pub liquid_color: i32,
    pub icon_x: i32,
    pub icon_y: i32,
}

pub fn legacy_effect_java_field_name(field_name: &str, registry_name: &str) -> String {
    let value = if field_name.trim().is_empty() { registry_name } else { field_name };
    let mut name = String::new();
    let mut previous_lower_or_digit = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && previous_lower_or_digit && !name.is_empty()
                && !name.ends_with('_') {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            previous_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            if !name.is_empty() && !name.ends_with('_') { name.push('_'); }
            previous_lower_or_digit = false;
        }
    }
    let name = name.trim_matches('_');
    let name = if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        format!("N_{name}")
    } else {
        name.to_owned()
    };
    format!("EFFECT_{name}")
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct NativeMaxHealthAttackHealthConditions {
    #[serde(default)]
    pub attacker_health_min_fraction: Option<f32>,
    #[serde(default)]
    pub attacker_health_max_fraction: Option<f32>,
    #[serde(default)]
    pub target_health_min_fraction: Option<f32>,
    #[serde(default)]
    pub target_health_max_fraction: Option<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeCooldownTrueDamageBranch {
    pub last_use_tag: String,
    pub window_millis: u32,
    pub multiplier: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMaxHealthAttackItemRule {
    pub registry_name: String,
    pub divisor: u32,
    /// Multiplier applied after dividing the target's maximum health.
    pub multiplier: f32,
    // An explicit boolean returned by the original legacy hit hook, when recoverable.
    // None means use the max-health damage result as the boolean fallback.
    #[serde(default)]
    pub hit_return_value: Option<bool>,
    #[serde(default)]
    pub post_hit_effects: Vec<NativeMaxHealthAttackPostEffect>,
    #[serde(default)]
    pub health_conditions: NativeMaxHealthAttackHealthConditions,
    #[serde(default)]
    pub health_exchange: bool,
    #[serde(default)]
    pub health_exchange_target_players_only: bool,
    #[serde(default)]
    pub target_effect_count_multiplier: bool,
    #[serde(default)]
    pub required_stack_boolean_tag: Option<String>,
    #[serde(default)]
    pub mode_toggle_tag: Option<String>,
    /// Heal by the recovered max-health damage amount after a successful hit.
    #[serde(default)]
    pub lifesteal_on_hit: bool,
    #[serde(default)]
    pub cooldown_true_damage: Option<NativeCooldownTrueDamageBranch>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct NativeMeleeTrueDamageRule {
    pub registry_name: String,
    pub max_health_multiplier: f32,
    #[serde(default)]
    pub damage_classes: Vec<String>,
    #[serde(default)]
    pub lifesteal_on_hit: bool,
    #[serde(default)]
    pub cleanse_negative_effects_on_kill: bool,
    #[serde(default)]
    pub reduce_negative_effect_amplifiers: bool,
    #[serde(default)]
    pub heal_to_full_on_kill: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeSelectionSoundCue {
    pub registry_name: String,
    pub category: String,
    pub volume: f32,
    pub pitch_base: f32,
    pub pitch_random_range: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeNameSelectionRule {
    pub registry_name: String,
    pub group_tag: String,
    pub cycling_tag: String,
    pub cycle_interval_ticks: u32,
    pub damage_divisor: u32,
    pub damage_multiplier: f32,
    pub group_patterns: Vec<String>,
    #[serde(default)]
    pub cycle_sound: Option<NativeSelectionSoundCue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectileTrailRule {
    pub projectile_registry_name: String,
    pub particle_registry_name: String,
    pub particles_per_tick: u32,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct NativeHotbarDeathSaveRule {
    pub registry_name: String,
    pub last_use_tag: String,
    pub cooldown_millis: u64,
    pub heal_to_full: bool,
    #[serde(default)]
    pub damage_stack_tag: Option<String>,
    #[serde(default)]
    pub damage_stack_divisor: Option<u32>,
    #[serde(default)]
    pub damage_stack_maximum: Option<u32>,
    #[serde(default)]
    pub potion_effect_registry_name: Option<String>,
    #[serde(default)]
    pub potion_duration_ticks: Option<u32>,
    #[serde(default)]
    pub sound_registry_name: Option<String>,
    #[serde(default)]
    pub sound_category: Option<String>,
    #[serde(default)]
    pub sound_volume: f32,
    #[serde(default)]
    pub sound_pitch: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativePhantomBladeRule {
    pub registry_name: String,
    pub range: f32,
    pub ray_tolerance: f32,
    pub cooldown_ticks: u32,
    pub damage_divisor: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMeleePotionEffectRule {
    pub registry_name: String,
    pub effect_registry_name: String,
    pub duration_ticks: u32,
    pub amplifier: u32,
    #[serde(default)]
    pub consumes_effect: bool,
    #[serde(default)]
    pub true_damage_per_effect_level: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectileWardHitReactionRule {
    pub registry_name: String,
    pub paired_item_registry_name: String,
    pub mode_tag: String,
    pub required_mode: i32,
    pub radius_x: f64,
    pub radius_y: f64,
    pub radius_z: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeCooldownItemRule {
    pub registry_name: String,
    pub cooldown_millis: u64,
    pub complex_cooldown: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeCooldownAccelerationHitReactionRule {
    pub registry_name: String,
    pub acceleration_fraction: f32,
    pub cooldown_items: Vec<NativeCooldownItemRule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeOwnerReactiveMinionRule {
    pub registry_name: String,
    pub entity_class: String,
    pub owner_reactive: bool,
    /// Whether maxHealthDamageEffect consumes a minion life and cancels the owner's hit.
    #[serde(default)]
    pub max_health_reactive: bool,
    pub maximum_lives: u32,
    pub initial_lives: u32,
    pub follows_owner: bool,
    #[serde(default)]
    pub mode_tag: Option<String>,
    #[serde(default)]
    pub standby_mode: i32,
    #[serde(default)]
    pub reactive_mode: i32,
    #[serde(default)]
    pub target_mode: i32,
    #[serde(default)]
    pub genocide_mode: i32,
    #[serde(default)]
    pub pose_count: u32,
    #[serde(default)]
    pub attack_divisor: u32,
    #[serde(default)]
    pub attack_cooldown_millis: u64,
    #[serde(default)]
    pub attack_speed: f64,
    #[serde(default)]
    pub genocide_radius: f64,
    #[serde(default)]
    pub attack_damage_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMinionSummonRule {
    pub item_registry_name: String,
    pub entity_registry_name: String,
    pub maximum_lives: u32,
    pub initial_lives: u32,
    pub added_lives: u32,
    pub cooldown_millis: u64,
    pub despawn_previous: bool,
    #[serde(default)]
    pub spawn_count: u32,
    #[serde(default)]
    pub sets_pose: bool,
    #[serde(default)]
    pub tracks_item_stack: bool,
    #[serde(default)]
    pub sets_hand: bool,
    #[serde(default)]
    pub sets_last_slot: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeHotbarMinionTargetRule {
    pub item_registry_name: String,
    pub minion_registry_name: String,
    pub mode_tag: String,
    pub reactive_mode: i32,
    pub unwrap_projectile_owner: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeDamageRedirectRule {
    pub registry_name: String,
    pub entity_class: String,
    pub is_mount: bool,
    pub is_relay: bool,
    pub relay_target_class: Option<String>,
    #[serde(default)]
    pub relay_target_registry_name: Option<String>,
    pub driver_cancels_hit: bool,
    pub driver_consumes_life: bool,
    pub driver_maximum_lives: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMiningBonusDropRule {
    pub tool_registry_name: String,
    pub block_registry_names: Vec<String>,
    pub drop_registry_name: String,
    pub chance_denominator: u32,
    pub chance_numerator: u32,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeModeSwitchMeleeRule {
    pub registry_name: String,
    pub mode_tag: String,
    pub max_health_divisor: u32,
    #[serde(default)]
    pub target_y_min: Option<f64>,
    #[serde(default)]
    pub area_radius: Option<f32>,
    pub launch_velocity_y: f32,
    pub launch_area_radius: Option<f32>,
    pub launch_attacker: bool,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct NativeForbiddenBladeAreaRule {
    pub registry_name: String,
    pub mode_tag: String,
    pub radius_x: f32,
    pub radius_y: f32,
    pub radius_z: f32,
    pub max_health_divisor: u32,
    pub missing_health_base: f32,
    pub missing_health_coefficient: f32,
    pub missing_health_divisor: f32,
    pub purple_sound_registry_name: Option<String>,
    pub red_sound_registry_name: Option<String>,
    pub sound_category: String,
    pub sound_volume: f32,
    pub sound_pitch_base: f32,
    pub sound_pitch_random_range: f32,
    pub particle_registry_name: Option<String>,
    pub particle_spread: [f64; 3],
    pub particle_count: u32,
    pub particle_ignore_range: bool,
}

fn one_f32() -> f32 { 1.0 }

#[derive(Debug, Clone, Serialize)]
pub struct NativeRightClickMaxHealthRule {
    pub registry_name: String,
    pub divisor: u32,
    #[serde(default = "one_f32")]
    pub damage_multiplier: f32,
    #[serde(default)]
    pub health_conditions: NativeMaxHealthAttackHealthConditions,
    pub range: f32,
    pub cooldown_ticks: u32,
    pub target_effect_count_multiplier: bool,
    #[serde(default)]
    pub required_stack_boolean_tag: Option<String>,
    #[serde(default)]
    pub required_stack_boolean_value: Option<bool>,
    pub chain_extra_targets: u32,
    pub chain_radius: f32,
    pub require_not_sneaking: bool,
    #[serde(default)]
    pub require_block_target: bool,
    /// True when the original item only activates while its durability bar is hidden.
    #[serde(default)]
    pub require_bar_hidden: bool,
    #[serde(default)]
    pub area_radius: f32,
    #[serde(default)]
    pub target_effect: Option<String>,
    #[serde(default)]
    pub effect_level_offset: Option<i32>,
    #[serde(default)]
    pub effect_base_level: Option<i32>,
    #[serde(default)]
    pub apply_target_effect_duration: Option<u32>,
    #[serde(default)]
    pub apply_effect_level_from_multiplier: bool,
    #[serde(default)]
    pub name_prefix_group_tag: Option<String>,
    #[serde(default)]
    pub name_prefix_patterns: Vec<String>,
    /// Number of MultiLife death counters removed by a qualifying selection hit.
    #[serde(default)]
    pub target_lives_to_remove: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeRightClickTrueDamageRule {
    pub registry_name: String,
    pub max_health_multiplier: f32,
    pub range: f32,
    pub ray_tolerance: f32,
    pub cooldown_ticks: u32,
    pub target_players_only: bool,
    #[serde(default)]
    pub track_players_while_held: bool,
    #[serde(default)]
    pub ghost_entity_class_name: Option<String>,
    #[serde(default)]
    pub ghost_entity_registry_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeHyperKnuckleExecuteRule {
    pub registry_name: String,
    pub offhand_item_registry_names: Vec<String>,
    pub range: f32,
    pub cooldown_ticks: u32,
    pub target_health_fraction: f32,
    pub current_health_damage_multiplier: f32,
    pub teleport_to_target: bool,
    pub heal_to_full: bool,
    pub sound_registry_name: Option<String>,
    pub sound_category: String,
    pub sound_volume: f32,
    pub sound_pitch_base: f32,
    pub sound_pitch_random_range: f32,
    pub particle_registry_name: Option<String>,
    pub particle_spread: [f64; 3],
    pub particle_count: u32,
    pub particle_ignore_range: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeHotbarDamageChargeRule {
    pub registry_name: String,
    pub charge_tag: String,
    pub maximum_charge: f32,
    /// Charge percentage gained per one full maximum-health bar of damage.
    pub charge_per_max_health_percent: f32,
    #[serde(default)]
    pub bound_target_tag: Option<String>,
    #[serde(default)]
    pub bound_target_name_tag: Option<String>,
    #[serde(default)]
    pub heal_to_full_on_use: bool,
    #[serde(default)]
    pub area_attack_divisor: Option<u32>,
    #[serde(default)]
    pub area_attack_multiplier: Option<f32>,
    #[serde(default)]
    pub area_radius: Option<[f32; 3]>,
    #[serde(default)]
    pub bind_target_on_attack: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMaxHealthAttackPostEffect {
    pub effect_registry_name: String,
    pub duration_ticks: u32,
    pub increment_existing: bool,
    pub maximum_amplifier: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeArmorSetReductionRule {
    pub registry_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct NativeEquipmentReductionPlan {
    pub per_piece_reduction: f32,
    pub normal_set_bonus: f32,
    pub enhanced_set_bonus: f32,
    pub minimum_multiplier: f32,
    pub armor_piece_ids: Vec<String>,
    pub enhanced_piece_ids: Vec<String>,
    pub armor_sets: Vec<NativeArmorSetReductionRule>,
    #[serde(default)]
    pub held_item_reductions: Vec<NativeHeldItemReductionRule>,
    #[serde(default)]
    pub held_item_reactions: Vec<NativeHeldItemReactionRule>,
    #[serde(default)]
    pub nullable_projectile_reactions: Vec<NativeNullableProjectileReactionRule>,
    #[serde(default)]
    pub bound_target_restrictions: Vec<NativeBoundTargetDamageRestrictionRule>,
    #[serde(default)]
    pub armor_set_auras: Vec<NativeArmorSetAuraRule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeArmorSetAuraRule {
    pub registry_names: Vec<String>,
    pub interval_ticks: u32,
    pub radius_x: f32,
    pub radius_y: f32,
    pub radius_z: f32,
    pub target_players_only: bool,
    pub damage_divisor_above_threshold: u32,
    pub damage_divisor_below_threshold: Option<u32>,
    pub health_threshold_fraction: Option<f32>,
    pub heal_per_target_above_fraction: f32,
    pub heal_per_target_below_fraction: Option<f32>,
    pub heal_cap_above_fraction: f32,
    pub heal_cap_below_fraction: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct NativeArmorSetAuraInput {
    pub registry_names: Vec<String>,
    pub source_texts: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeHeldItemReactionRule {
    pub registry_name: String,
    /// Radius used by IMaxNullable.nullableReaction on max-health damage.
    pub reflected_damage_radius: f32,
    /// Radius used by IMaxNullable.trueNullableReaction on true damage.
    #[serde(default)]
    pub true_damage_reflected_damage_radius: Option<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeNullableProjectileReactionRule {
    pub registry_name: String,
    pub projectile_registry_name: String,
    pub radius: f32,
    pub velocity_scale: f32,
    pub vertical_velocity: f32,
    pub angle_step: f32,
    pub maximum_angle: f32,
    pub spawn_y_offset: f32,
    pub cooldown_tag: String,
    pub cooldown_millis: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeBoundTargetDamageRestrictionRule {
    pub registry_name: String,
    pub entity_id_tags: Vec<String>,
    pub timestamp_tags: Vec<String>,
    pub expiry_millis: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeHeldItemReductionRule {
    pub registry_name: String,
    /// None means the reduction is unconditional. Otherwise it is the health/max-health threshold.
    pub health_threshold_fraction: Option<f32>,
    pub above_threshold_reduction: f32,
    pub at_or_below_threshold_reduction: f32,
    #[serde(default)]
    pub charge_tag: Option<String>,
    #[serde(default)]
    pub charge_maximum: u32,
    #[serde(default)]
    pub charge_per_max_health_percent: f32,
    #[serde(default)]
    pub charge_attack_threshold: u32,
    #[serde(default)]
    pub charge_player_target_divisor: u32,
    #[serde(default)]
    pub charge_other_target_divisor: u32,
    #[serde(default)]
    pub charge_multiplier_divisor: u32,
    /// Additional reduction applied only on the IMaxAttack true-damage pass.
    #[serde(default)]
    pub true_damage_reduction: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct NativeHeldItemReductionInput {
    pub registry_name: String,
    pub class_name: String,
    pub source_text: String,
}

#[derive(Debug, Clone)]
pub struct NativeArmorSetReductionInput {
    pub registry_names: Vec<String>,
    pub piece_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeBiomeDamageClassPlan {
    pub biome_slug: String,
    pub source_class: String,
    pub allowed_classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeDamageTypePlan {
    pub registry_name: String,
    pub source_class: String,
    pub base_message: String,
    pub player_message: String,
}

fn collect_custom_damage_types(roots: &[std::path::PathBuf]) -> Vec<NativeDamageTypePlan> {
    let class_decl = Regex::new(r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)\s+extends\s+DamageSource\b").unwrap();
    let dynamic_id = Regex::new(r#"(?is)super\s*\(\s*["']([^"']*\.)["']\s*\+\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"#).unwrap();
    let base_message = Regex::new(r#"(?is)\bbaseMsg\s*=\s*["']([^"']+)["']"#).unwrap();
    let player_suffix = Regex::new(r#"(?is)baseMsg\s*\+\s*["']([^"']*)["']"#).unwrap();
    let mut files = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                if let Ok(source) = fs::read_to_string(entry.path()) {
                    files.push((entry.path().to_path_buf(), source));
                }
            }
        }
    }

    let mut results = Vec::new();
    for (path, source) in &files {
        let Some(class_match) = class_decl.captures(source) else { continue; };
        if dynamic_id.captures(source).is_none() { continue; }
        let class_name = class_match.get(1).map(|value| value.as_str()).unwrap_or("CustomDamageSource");
        let base = base_message.captures(source)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().replace("%l$s", "%1$s"))
            .unwrap_or_else(|| "%1$s was killed by a custom damage source".to_owned());
        let suffix = player_suffix.captures(source)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| ", caused by %2$s".to_owned());
        let player = format!("{base}{suffix}");

        let instantiation = Regex::new(&format!(
            r#"(?is)new\s+{}\s*\(\s*["']([A-Za-z0-9_.-]+)["']"#,
            regex::escape(class_name)
        )).unwrap();
        for (_, caller) in &files {
            for capture in instantiation.captures_iter(caller) {
                let Some(id) = capture.get(1).map(|value| value.as_str()) else { continue; };
                let path_id = id.rsplit('.').next().unwrap_or(id).to_ascii_lowercase();
                if path_id.is_empty() || !path_id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '/') {
                    continue;
                }
                if results.iter().any(|entry: &NativeDamageTypePlan| entry.registry_name == path_id) { continue; }
                results.push(NativeDamageTypePlan {
                    registry_name: path_id,
                    source_class: class_name.to_owned(),
                    base_message: base.clone(),
                    player_message: player.clone(),
                });
            }
        }
        let _ = path;
    }
    results.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    results
}

/// Recover biome damage allowlists from source-backed `allowedTypes()` methods.
pub fn discover_biome_damage_classes(
    roots: &[std::path::PathBuf],
    biomes: &[crate::legacy_biome::LegacyBiome],
) -> Vec<NativeBiomeDamageClassPlan> {
    let method = Regex::new(r"(?is)\ballowedTypes\s*\([^)]*\)\s*\{([^}]*)\}").unwrap();
    let returned_string = Regex::new(r#"(?is)\breturn\s+["']([^"']+)["']"#).unwrap();
    let mut plans = Vec::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Some(class_name) = entry.path().file_stem().and_then(|name| name.to_str()) else { continue; };
            let Some(biome) = biomes.iter().find(|biome| biome.class_name == class_name) else { continue; };
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let Some(body) = method.captures(&source).and_then(|capture| capture.get(1)) else { continue; };

            let mut allowed_classes = returned_string.captures_iter(body.as_str())
                .filter_map(|capture| capture.get(1))
                .map(|value| value.as_str().trim().to_owned())
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>();
            allowed_classes.sort();
            allowed_classes.dedup();
            if allowed_classes.is_empty() { continue; }

            plans.push(NativeBiomeDamageClassPlan {
                biome_slug: biome.slug.clone(),
                source_class: class_name.to_owned(),
                allowed_classes,
            });
        }
    }

    plans.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
    plans.dedup_by(|left, right| left.biome_slug == right.biome_slug);
    plans
}

/// Recover biome damage allowlists from compiled return-value methods.
pub fn discover_compiled_biome_damage_classes(
    class_files: &BTreeMap<String, PathBuf>,
    biomes: &[crate::legacy_biome::LegacyBiome],
) -> Vec<NativeBiomeDamageClassPlan> {
    let mut parsed = Vec::new();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(name) = class.this_name().map(str::to_owned) else { continue; };
        parsed.push((name, path.clone(), class));
    }

    let mut plans = Vec::new();
    for biome in biomes {
        let Some((name, _, class)) = parsed.iter().find(|(name, _, _)| {
            name.rsplit('/').next() == Some(biome.class_name.as_str())
        }) else { continue; };

        let mut allowed_classes = Vec::new();
        for method in &class.methods {
            let lower_name = method.name.to_ascii_lowercase();
            let semantic_name = matches!(
                lower_name.as_str(),
                "allowedtypes" | "getallowedtypes" | "getalloweddamageTypes"
                    | "getalloweddamagetypes" | "damageclasses" | "getdamageclasses"
            ) || ((lower_name.contains("damage") || lower_name.contains("type"))
                && (method.descriptor.contains("Ljava/util/Set;")
                    || method.descriptor.contains("Ljava/util/List;")
                    || method.descriptor.contains("[Ljava/lang/String;")));
            if !semantic_name { continue; }

            for value in compiled_method_strings(class, method) {
                allowed_classes.extend(value.split([',', ';', '|'])
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned));
            }
        }

        allowed_classes.sort();
        allowed_classes.dedup();
        if allowed_classes.is_empty() { continue; }
        plans.push(NativeBiomeDamageClassPlan {
            biome_slug: biome.slug.clone(),
            source_class: name.rsplit('/').next().unwrap_or(name).to_owned(),
            allowed_classes,
        });
    }

    plans.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
    plans.dedup_by(|left, right| left.biome_slug == right.biome_slug);
    plans
}

pub fn generate_damage_policy_bootstrap_java(
    package: &str,
    mod_id: &str,
    plans: &[NativeBiomeDamageClassPlan],
) -> String {
    let mut java = format!(r#"package {package}.combat;

import java.util.Set;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.biome.Biome;

/** Registers source-recovered damage-class restrictions for target biomes. */
public final class DamagePolicyBootstrap {{
    private DamagePolicyBootstrap() {{}}

    public static void register() {{
"#);
    for plan in plans {
        let values = plan.allowed_classes.iter()
            .map(|value| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")))
            .collect::<Vec<_>>().join(", ");
        java.push_str(&format!(r#"        DamagePolicyRegistry.registerBiomeDamageClasses(
            ResourceKey.create(Registries.BIOME, ResourceLocation.fromNamespaceAndPath("{mod_id}", "{biome}")),
            Set.of({values})
        );
"#, biome=plan.biome_slug, values=values));
    }
    java.push_str("    }\n}\n");
    java
}

/// Find custom damage behavior through health arithmetic and custom DamageSource subclasses.
pub fn discover_combat_system(roots: &[std::path::PathBuf]) -> Option<NativeCombatPlan> {
    let max_health = Regex::new(r"(?i)(?:getMaxHealth|func_110138_aP)\s*\([^)]*\)\s*/").ok()?;
    let health_read = Regex::new(r"(?i)(?:getHealth|func_110143_aJ)\s*\(").ok()?;
    let health_write = Regex::new(r"(?i)(?:setHealth|func_70606_j)\s*\(").ok()?;
    let health_subtraction = Regex::new(
        r"(?is)(?:\b[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*-\s*[A-Za-z_$][A-Za-z0-9_$]*|(?:getHealth|func_110143_aJ)\s*\([^)]*\)\s*-)"
    ).ok()?;
    let result_tracking = Regex::new(r"(?i)(?:preTargetHealth|postTargetHealth|damageDealt|setIntendedDamage|finishHitData)").ok()?;
    let damage_types = collect_custom_damage_types(roots);
    let mut candidates = Vec::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let max_fraction = max_health.is_match(&source);
            let fixed_true = health_read.is_match(&source) && health_subtraction.is_match(&source) && health_write.is_match(&source);
            if !max_fraction && !fixed_true { continue; }

            let source_class = entry.path().file_stem().and_then(|name| name.to_str())
                .unwrap_or("CombatAdapter").to_owned();
            let plan = NativeCombatPlan {
                source_class,
                source_path: entry.path().to_string_lossy().to_string(),
                max_health_fraction: max_fraction,
                fixed_true_damage: fixed_true,
                result_tracking: result_tracking.is_match(&source),
                damage_types: damage_types.clone(),
                biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
            hotbar_damage_charge_items: Vec::new(),
            right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),
            };
            let score = (max_fraction as usize) * 4
                + (fixed_true as usize) * 4
                + (plan.result_tracking as usize);
            candidates.push((score, plan));
        }
    }

    if candidates.is_empty() && damage_types.is_empty() { return None; }
    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    if let Some((_, mut plan)) = candidates.into_iter().next() {
        plan.damage_types = damage_types;
        Some(plan)
    } else {
        let first = damage_types.first()?;
        Some(NativeCombatPlan {
            source_class: first.source_class.clone(),
            source_path: String::new(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            damage_types,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        })
    }
}

fn snake_case_damage_identifier(value: &str) -> String {
    let simple = value.rsplit('/').next().unwrap_or(value);
    let simple = simple.strip_suffix("Source").unwrap_or(simple);
    let mut result = String::new();
    let chars: Vec<char> = simple.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && index > 0 {
                let previous = chars[index - 1];
                let next_is_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
                if (previous.is_ascii_lowercase() || previous.is_ascii_digit())
                    || (previous.is_ascii_uppercase() && next_is_lower)
                {
                    if !result.ends_with('_') { result.push('_'); }
                }
            }
            result.push(ch.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('_') {
            result.push('_');
        }
    }
    result.trim_matches('_').to_owned()
}

fn compiled_method_strings(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> Vec<String> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    let mut values = Vec::new();
    for instruction in instructions {
        let index = match instruction.opcode {
            0x12 => instruction.operands.first().copied().map(u16::from),
            0x13 if instruction.operands.len() >= 2 => {
                Some(u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]))
            }
            _ => None,
        };
        let Some(index) = index else { continue; };
        if let Some(ConstantValue::String(value)) = class.constant(index) {
            if !values.contains(&value) { values.push(value); }
        }
    }
    values
}

fn is_damage_identifier_candidate(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value.len() <= 96
        && !value.chars().any(char::is_whitespace)
        && !value.starts_with('%')
        && !value.to_ascii_lowercase().contains("texture")
        && value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':' | '.' | '/'))
}

fn normalize_compiled_damage_identifier(value: Option<&str>, source_class: &str) -> String {
    let candidate = value.filter(|value| is_damage_identifier_candidate(value));
    if let Some(candidate) = candidate {
        let tail = candidate.rsplit([':', '.', '/']).next().unwrap_or(candidate);
        let normalized = snake_case_damage_identifier(tail);
        if !normalized.is_empty() { return normalized; }
    }
    snake_case_damage_identifier(source_class)
}

/// Recover concrete DamageSource subclasses from bytecode without assuming a
/// mod namespace or a particular catalog/helper class name.
fn discover_compiled_damage_types(class_files: &BTreeMap<String, PathBuf>) -> Vec<NativeDamageTypePlan> {
    let mut parsed = Vec::new();
    let mut superclasses = BTreeMap::new();

    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(name) = class.this_name().map(str::to_owned) else { continue; };
        superclasses.insert(name.clone(), class.super_name().map(str::to_owned));
        parsed.push((name, path.clone(), class));
    }

    let mut damage_source_classes = BTreeMap::<String, bool>::new();
    for (name, _, class) in &parsed {
        let mut parent = class.super_name().map(str::to_owned);
        let mut inherits_damage_source = false;
        for _ in 0..16 {
            let Some(super_name) = parent else { break; };
            if super_name.contains("DamageSource") {
                inherits_damage_source = true;
                break;
            }
            parent = superclasses.get(&super_name).cloned().flatten();
        }
        if inherits_damage_source {
            damage_source_classes.insert(name.clone(), true);
        }
    }

    // Many legacy mods construct concrete DamageSource subclasses in a central
    // static catalog, then assign them to fields. Recover those field identifiers
    // by following NEW -> PUTSTATIC bytecode; catalog and class names are not fixed.
    let mut static_aliases = BTreeMap::<String, String>::new();
    for (catalog_name, _, catalog) in &parsed {
        for method in catalog.methods.iter().filter(|method| method.name == "<clinit>") {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut pending_damage_source: Option<String> = None;
            for instruction in instructions {
                match instruction.opcode {
                    0xbb if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        pending_damage_source = catalog.class_name(index).map(str::to_owned)
                            .filter(|name| damage_source_classes.contains_key(name));
                    }
                    0xb3 if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let (Some(source_name), Some((owner, field_name, _))) =
                            (pending_damage_source.take(), catalog.member_reference(index))
                        {
                            if owner == *catalog_name && !field_name.is_empty() {
                                static_aliases.entry(source_name).or_insert(field_name);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let mut results = Vec::new();
    for (name, path, class) in &parsed {
        if !damage_source_classes.contains_key(name) { continue; }

        let source_class = name.rsplit('/').next().unwrap_or(name).to_owned();
        let mut constructor_strings = Vec::new();
        let mut death_message = None;
        let mut death_message_suffix = None;
        for method in &class.methods {
            let strings = compiled_method_strings(class, method);
            if method.name == "<init>" {
                constructor_strings.extend(strings.iter().cloned());
            }
            let is_message_method = method.name.to_ascii_lowercase().contains("deathmessage")
                || method.name.to_ascii_lowercase().contains("death_message");
            if is_message_method {
                death_message = strings.iter().find(|value| value.contains('%')).cloned();
            }
            // Legacy APIs often build a TextComponent from literals inside an
            // obfuscated method such as func_151519_b. Recover the message fragments
            // by their translation placeholders instead of requiring a named method.
            if death_message.is_none() {
                if let Some(base) = strings.iter().find(|value| {
                    value.contains("%l$s") || value.contains("%1$s")
                }) {
                    death_message = Some(base.clone());
                }
            }
            if let Some(suffix) = strings.iter().find(|value| value.contains("%2$s")) {
                if !suffix.contains("%l$s") && !suffix.contains("%1$s") {
                    death_message_suffix = Some(suffix.clone());
                }
            }
        }

        let id_literal = constructor_strings.iter()
            .find(|value| is_damage_identifier_candidate(value))
            .map(String::as_str);
        let static_alias = static_aliases.get(name).map(String::as_str);
        let registry_name = normalize_compiled_damage_identifier(
            id_literal.or(static_alias),
            &source_class
        );
        if registry_name.is_empty() || results.iter().any(|item: &NativeDamageTypePlan| item.registry_name == registry_name) {
            continue;
        }

        let default_message = format!("%1$s was killed by {}", registry_name.replace('_', " "));
        let base_message = death_message.as_deref()
            .map(|message| message.replace("%s", "%1$s").replace("%l$s", "%1$s"))
            .unwrap_or(default_message);
        let player_message = if base_message.contains("%2$s") {
            base_message.clone()
        } else if let Some(suffix) = death_message_suffix.as_deref() {
            format!("{}{}", base_message, suffix)
                .replace("%l$s", "%1$s")
                .replace("%s", "%1$s")
        } else {
            format!("{base_message}, caused by %2$s")
        };
        results.push(NativeDamageTypePlan {
            registry_name,
            source_class,
            base_message,
            player_message,
        });
        let _ = path;
    }

    results.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    results
}

/// Recover health arithmetic from compiled classes when decompiled/source Java is absent.
pub fn discover_compiled_combat_system(class_files: &BTreeMap<String, PathBuf>) -> Option<NativeCombatPlan> {
    let damage_types = discover_compiled_damage_types(class_files);
    let mut candidates = Vec::new();

    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let mut max_health_fraction = false;
        let mut fixed_true_damage = false;

        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut names = Vec::new();
            for instruction in &instructions {
                if !(0xb6..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
                    continue;
                }
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((_, name, _)) = class.member_reference(index) {
                    names.push(name);
                }
            }

            let reads_maximum = names.iter().any(|name| matches!(name.as_str(), "getMaxHealth" | "func_110138_aP"));
            let reads_current = names.iter().any(|name| matches!(name.as_str(), "getHealth" | "func_110143_aJ"));
            let writes_current = names.iter().any(|name| matches!(name.as_str(), "setHealth" | "func_70606_j"));
            let divides = instructions.iter().any(|instruction| matches!(instruction.opcode, 0x6c | 0x6e | 0x6a));
            let subtracts = instructions.iter().any(|instruction| matches!(instruction.opcode, 0x64 | 0x66 | 0x68 | 0x6a));

            max_health_fraction |= reads_maximum && divides;
            fixed_true_damage |= reads_current && writes_current && subtracts;
        }

        if !max_health_fraction && !fixed_true_damage { continue; }
        let source_class = class.this_name()
            .map(|name| name.rsplit('/').next().unwrap_or(name).to_owned())
            .unwrap_or_else(|| path.file_stem().and_then(|name| name.to_str()).unwrap_or("CompiledCombat").to_owned());
        let result_tracking = class.methods.iter().any(|method| {
            matches!(method.name.as_str(), "finishHitData" | "setIntendedDamage")
        }) || class.constant_pool.iter().enumerate().any(|(index, entry)| {
            entry.is_some() && class.string_constant(index as u16).is_some_and(|value| {
                matches!(value, "preTargetHealth" | "postTargetHealth" | "damageDealt")
            })
        });
        let score = (max_health_fraction as usize) * 4
            + (fixed_true_damage as usize) * 4
            + (result_tracking as usize);
        candidates.push((score, NativeCombatPlan {
            source_class,
            source_path: path.to_string_lossy().to_string(),
            max_health_fraction,
            fixed_true_damage,
            result_tracking,
            damage_types: Vec::new(),
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        }));
    }

    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    if let Some((_, mut plan)) = candidates.into_iter().next() {
        plan.damage_types = damage_types;
        Some(plan)
    } else if let Some(first) = damage_types.first() {
        Some(NativeCombatPlan {
            source_class: first.source_class.clone(),
            source_path: String::new(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            damage_types,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

        })
    } else {
        None
    }
}


/// Extract method bodies by their declaration rather than relying on source-specific method names.
fn source_method_bodies(source: &str) -> Vec<(String, String)> {
    let stripped = crate::source::java::strip_java_comments(source);
    let signature = Regex::new(
        r"(?is)\b(?:(?:public|protected|private)\s+)?(?:(?:static|final|synchronized|default)\s+)*[\w.$<>\[\],?]+\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\([^{};]*\)\s*\{"
    ).unwrap();
    let mut bodies = Vec::new();
    for capture in signature.captures_iter(&stripped) {
        let Some(full) = capture.get(0) else { continue; };
        let Some(name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
        let open = full.end().saturating_sub(1);
        if let Ok((body, _)) = crate::source::java::extract_balanced(&stripped, open, '{', '}') {
            bodies.push((name, body));
        }
    }
    bodies
}

/// Recover legacy custom potion/effect registry definitions from static fields.
/// The constructor shape is intentionally generic: name, negative flag, color, and
/// status-icon coordinates, rather than matching a particular mod or class name.
pub fn discover_legacy_potion_effects(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeLegacyPotionEffect> {
    let declaration = Regex::new(
        r#"(?is)\bstatic\s+(?:final\s+)?[A-Za-z_$][A-Za-z0-9_$.<>]*\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+[A-Za-z_$][A-Za-z0-9_$.]*\s*\(\s*"([^"]+)"\s*,\s*(true|false)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)"#
    ).unwrap();
    let mut effects = BTreeMap::<String, NativeLegacyPotionEffect>::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("Potion") && !source.contains("Effect") { continue; }
            let source = crate::source::java::strip_java_comments(&source);
            for capture in declaration.captures_iter(&source) {
                let Some(field_name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
                let Some(raw_id) = capture.get(2).map(|value| value.as_str()) else { continue; };
                let registry_name = raw_id.rsplit(':').next().unwrap_or(raw_id).trim().to_ascii_lowercase();
                if registry_name.is_empty() { continue; }
                let Some(negative_lost_effect) = capture.get(3).map(|value| value.as_str().eq_ignore_ascii_case("true")) else { continue; };
                let Some(liquid_color) = capture.get(4).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                let Some(icon_x) = capture.get(5).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                let Some(icon_y) = capture.get(6).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
                effects.entry(registry_name.clone()).or_insert(NativeLegacyPotionEffect {
                    field_name, registry_name, negative_lost_effect, liquid_color, icon_x, icon_y,
                });
            }
        }
    }
    for effect in discover_compiled_legacy_potion_effects(class_files) {
        effects.entry(effect.registry_name.clone()).or_insert(effect);
    }
    effects.into_values().collect()
}

#[derive(Clone)]
enum PotionClassValue {
    Object(Option<NativeLegacyPotionEffect>),
    String(String),
    Integer(i32),
}

fn potion_class_integer(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1],
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Reconstruct static legacy Potion fields from their class initializer. The
/// scanner follows JVM stack operations around constructor calls rather than
/// depending on decompiled source text or a mod-specific class name.
fn discover_compiled_legacy_potion_effects(
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeLegacyPotionEffect> {
    let mut effects = BTreeMap::<String, NativeLegacyPotionEffect>::new();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(initializer) = class.methods.iter().find(|method| method.name == "<clinit>") else {
            continue;
        };
        let Some(code) = initializer.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let mut stack = Vec::<PotionClassValue>::new();

        for instruction in &instructions {
            match instruction.opcode {
                // new / dup preserve the constructor receiver while its arguments
                // are evaluated, as in: new PotionBasic; dup; ldc name; ...
                0xbb if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let class_name = class.class_name(index).unwrap_or_default().to_owned();
                    stack.push(PotionClassValue::Object(None));
                    let _ = class_name;
                }
                0x59 => {
                    if let Some(value) = stack.last().cloned() {
                        stack.push(value);
                    }
                }
                0x12 | 0x13 => {
                    let index = if instruction.opcode == 0x12 {
                        *instruction.operands.first().unwrap_or(&0) as u16
                    } else if instruction.operands.len() >= 2 {
                        u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
                    } else { continue; };
                    if let Some(value) = class.string_constant(index) {
                        stack.push(PotionClassValue::String(value.to_owned()));
                    } else if let Some(ConstantValue::Integer(value)) = class.constant(index) {
                        stack.push(PotionClassValue::Integer(value));
                    } else {
                        stack.clear();
                    }
                }
                0x02..=0x08 | 0x10 | 0x11 => {
                    if let Some(value) = potion_class_integer(&class, instruction) {
                        stack.push(PotionClassValue::Integer(value));
                    }
                }
                0xb7 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((owner, name, descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    if name != "<init>" || descriptor != "(Ljava/lang/String;ZIII)V" {
                        stack.clear();
                        continue;
                    }
                    let _constructor_owner = owner;
                    let Some(PotionClassValue::Integer(icon_y)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(icon_x)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(liquid_color)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::Integer(negative)) = stack.pop() else { stack.clear(); continue; };
                    let Some(PotionClassValue::String(registry_name)) = stack.pop() else { stack.clear(); continue; };
                    if !matches!(stack.pop(), Some(PotionClassValue::Object(_))) {
                        stack.clear();
                        continue;
                    }
                    let registry_name = registry_name.rsplit(':').next().unwrap_or(&registry_name)
                        .trim().to_ascii_lowercase();
                    if registry_name.is_empty() {
                        stack.clear();
                        continue;
                    }
                    let effect = NativeLegacyPotionEffect {
                        field_name: String::new(),
                        registry_name,
                        negative_lost_effect: negative != 0,
                        liquid_color,
                        icon_x,
                        icon_y,
                    };
                    if let Some(PotionClassValue::Object(slot)) = stack.last_mut() {
                        *slot = Some(effect);
                    } else {
                        stack.clear();
                    }
                }
                0xb3 if instruction.operands.len() >= 2 => {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let Some((_, field_name, field_descriptor)) = class.member_reference(index) else {
                        stack.clear();
                        continue;
                    };
                    if !field_descriptor.contains("Potion")
                        && !field_descriptor.contains("MobEffect")
                        && !field_descriptor.contains("Effect")
                    {
                        stack.clear();
                        continue;
                    }
                    if let Some(PotionClassValue::Object(Some(mut effect))) = stack.pop() {
                        effect.field_name = field_name;
                        effects.entry(effect.registry_name.clone()).or_insert(effect);
                    }
                }
                0x00 => {}
                // A class initializer with unrelated control flow is not a
                // reliable linear stack trace. Reset rather than cross-wire fields.
                _ => stack.clear(),
            }
        }
    }
    effects.into_values().collect()
}

pub fn generate_legacy_mob_effect_java(package: &str) -> String {
    format!(r#"package {package}.effect;

import java.util.Set;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectCategory;
import net.minecraft.world.effect.MobEffectInstance;
import net.neoforged.neoforge.common.EffectCure;

/** Holds the metadata exposed by legacy Potion subclasses. */
public final class LegacyMobEffect extends MobEffect {{
    private final boolean negativeLostEffect;

    public LegacyMobEffect(boolean negativeLostEffect, int liquidColor) {{
        // Legacy PotionBasic always called Potion(false, color); preserve its
        // vanilla category while retaining the mod-specific negative flag.
        super(MobEffectCategory.BENEFICIAL, liquidColor);
        this.negativeLostEffect = negativeLostEffect;
    }}

    public boolean negativeLostEffect() {{
        return this.negativeLostEffect;
    }}

    @Override
    public void fillEffectCures(Set<EffectCure> cures, MobEffectInstance effectInstance) {{
        // PotionBasic.getCurativeItems() returned an empty list.
    }}
}}
"#)
}

pub fn generate_legacy_potion_effect_registry_java(
    package: &str,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> String {
    let registrations = effects.iter().map(|effect| {
        format!(
            "    public static final Holder<MobEffect> {} =\n        EFFECTS.register(\"{}\", () -> new LegacyMobEffect({}, {}));",
            legacy_effect_java_field_name(&effect.field_name, &effect.registry_name),
            effect.registry_name,
            effect.negative_lost_effect,
            effect.liquid_color
        )
    }).collect::<Vec<_>>().join("\n");
    format!(r#"package {package}.registry;

import {package}.effect.LegacyMobEffect;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.effect.MobEffect;
import net.neoforged.bus.api.IEventBus;
import net.minecraft.core.Holder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** Registrations reconstructed from legacy static Potion fields. */
public final class ModEffects {{
    public static final DeferredRegister<MobEffect> EFFECTS =
        DeferredRegister.create(Registries.MOB_EFFECT, "{mod_id}");

{registrations}

    private ModEffects() {{}}

    public static void register(IEventBus modEventBus) {{
        EFFECTS.register(modEventBus);
    }}
}}
"#)
}

fn decode_png_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    let file = fs::File::open(path)?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buffer)?;
    let pixels = &buffer[..frame.buffer_size()];
    let mut rgba = Vec::with_capacity((frame.width * frame.height * 4) as usize);
    match frame.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(pixels),
        png::ColorType::Rgb => {
            for pixel in pixels.chunks_exact(3) {
                rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for pixel in pixels.chunks_exact(2) {
                rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
        }
        png::ColorType::Grayscale => {
            for value in pixels {
                rgba.extend_from_slice(&[*value, *value, *value, 255]);
            }
        }
        _ => anyhow::bail!("Unsupported potion icon atlas color type"),
    }
    Ok((frame.width, frame.height, rgba))
}

fn write_legacy_potion_effect_icons(
    resources_root: &Path,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> Result<Vec<String>> {
    let textures = resources_root.join("assets").join(mod_id).join("textures");
    let atlases = [
        textures.join("gui/potion_icons.png"),
        textures.join("gui/potion_icons2.png"),
    ];
    let mut decoded = BTreeMap::<usize, (u32, u32, Vec<u8>)>::new();
    let mut generated = Vec::new();

    for effect in effects {
        let page = effect.icon_x.div_euclid(24);
        if !(0..=1).contains(&page) { continue; }
        let page = page as usize;
        if !decoded.contains_key(&page) && atlases[page].is_file() {
            if let Ok(atlas) = decode_png_rgba(&atlases[page]) {
                decoded.insert(page, atlas);
            }
        }
        let Some((width, height, pixels)) = decoded.get(&page) else { continue; };

        // Legacy Potion stores the icon index in an eight-column, 18px sprite
        // grid. PotionBasic selects a separate atlas every 24 entries.
        let local_x = effect.icon_x.rem_euclid(24);
        let sprite_column = local_x.rem_euclid(8) as u32;
        let sprite_row = (local_x.div_euclid(8) + effect.icon_y) as u32;
        let source_x = sprite_column * 18;
        let source_y = sprite_row * 18;
        if source_x + 18 > *width || source_y + 18 > *height { continue; }

        let mut icon = Vec::with_capacity(18 * 18 * 4);
        for row in 0..18u32 {
            let start = (((source_y + row) * *width + source_x) * 4) as usize;
            let end = start + 18 * 4;
            icon.extend_from_slice(&pixels[start..end]);
        }

        let destination = textures.join("mob_effect").join(format!("{}.png", effect.registry_name));
        if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
        let file = fs::File::create(&destination)?;
        let mut encoder = png::Encoder::new(file, 18, 18);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&icon)?;
        generated.push(format!(
            "assets/{mod_id}/textures/mob_effect/{}.png", effect.registry_name
        ));
    }
    generated.sort();
    generated.dedup();
    Ok(generated)
}

pub fn write_legacy_potion_effects(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> Result<(Vec<String>, Vec<String>)> {
    if effects.is_empty() { return Ok((Vec::new(), Vec::new())); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let effect_root = java_root.join("effect");
    let registry_root = java_root.join("registry");
    fs::create_dir_all(&effect_root)?;
    fs::create_dir_all(&registry_root)?;
    fs::write(effect_root.join("LegacyMobEffect.java"), generate_legacy_mob_effect_java(package))?;
    fs::write(
        registry_root.join("ModEffects.java"),
        generate_legacy_potion_effect_registry_java(package, mod_id, effects),
    )?;

    let entrypoint = java_root.join("NeoForgeMod.java");
    if entrypoint.is_file() {
        let mut source = fs::read_to_string(&entrypoint)?;
        let import = format!("import {package}.registry.ModEffects;\n");
        if !source.contains(&import) {
            let package_line = format!("package {package};\n");
            source = source.replacen(&package_line, &format!("{package_line}\n{import}"), 1);
        }
        if !source.contains("ModEffects.register(modEventBus);") {
            let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
            let position = source.find(constructor)
                .ok_or_else(|| anyhow::anyhow!("Could not locate NeoForgeMod constructor for custom effect registration"))?;
            source.insert_str(position + constructor.len(), "\n        ModEffects.register(modEventBus);");
        }
        fs::write(&entrypoint, source)?;
    }

    let generated_resources = write_legacy_potion_effect_icons(resources_root, mod_id, effects)?;
    Ok((
        vec![
            format!("src/main/java/{}/effect/LegacyMobEffect.java", package.replace('.', "/")),
            format!("src/main/java/{}/registry/ModEffects.java", package.replace('.', "/")),
        ],
        generated_resources,
    ))
}

pub fn discover_potion_field_registry_names(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> BTreeMap<String, String> {
    let declaration = Regex::new(
        r#"(?is)\bstatic\s+(?:final\s+)?[A-Za-z_$][A-Za-z0-9_$.<>]*\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+[A-Za-z_$][A-Za-z0-9_$.]*\s*\(\s*"([^"]+)""#
    ).unwrap();
    let mut fields = BTreeMap::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("Potion") && !source.contains("Effect") { continue; }
            for capture in declaration.captures_iter(&source) {
                if let (Some(field), Some(registry_name)) = (capture.get(1), capture.get(2)) {
                    fields.insert(field.as_str().to_owned(), registry_name.as_str().to_owned());
                }
            }
        }
    }
    for effect in discover_legacy_potion_effects(roots, class_files) {
        if !effect.field_name.is_empty() {
            fields.entry(effect.field_name).or_insert(effect.registry_name);
        }
    }
    fields
}

/// Recover target/attacker effect multipliers from source damage routines without
/// assuming a particular mod namespace, potion class, effect name, or multiplier.
/// Recover hotbar items which accumulate charge from max-health-scaled hits.
/// The resolver is based on inventory iteration, an item registry field, an NBT
/// float read/write pair, and a max-health-normalized damage increment.
pub fn discover_hotbar_damage_charge_items(
    items: &[NativeHeldItemReductionInput],
    roots: &[PathBuf],
) -> Vec<NativeHotbarDamageChargeRule> {
    let hotbar_loop = Regex::new(
        r"(?is)for\s*\(\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*(?:<=\s*8|<\s*9)\s*;"
    ).unwrap();
    let item_match = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_77973_b|getItem)\s*\(\s*\)\s*(?:\.equals\s*\(\s*|==\s*)(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s*\.\s*get\s*\(\s*\))?\s*\)?"
    ).unwrap();
    let charge_read = Regex::new(
        r#"(?is)\b(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*?(?:getFloat|func_74760_g)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let charge_write = Regex::new(
        r#"(?is)(?:putFloat|setFloat|func_74776_a)\s*\(\s*"([^"]+)"\s*,"#
    ).unwrap();
    let normalized_increment = Regex::new(
        r"(?is)(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*/\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).unwrap();
    let add_existing = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\+=\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*;"
    ).unwrap();
    let charge_at_cap = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*>=\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).unwrap();
    let binding_tag = Regex::new(
        r#"(?is)(?:hasUniqueId|hasUUID|func_186855_b)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();

    let normalize = |value: &str| -> String {
        value.chars().filter(|ch| ch.is_ascii_alphanumeric())
            .flat_map(char::to_lowercase).collect()
    };
    let mut discovered = BTreeMap::<String, NativeHotbarDamageChargeRule>::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for (_, body) in source_method_bodies(&source) {
                if !hotbar_loop.is_match(&body) { continue; }
                let Some(increment) = normalized_increment.captures(&body) else { continue; };
                let Some(percentage_var) = increment.get(1).map(|value| value.as_str()) else { continue; };
                let Some(per_health) = increment.get(2).and_then(|value| value.as_str().parse::<f32>().ok()) else { continue; };
                if !per_health.is_finite() || per_health <= 0.0 || per_health > 10_000.0 { continue; }
                let Some(maximum_charge) = charge_at_cap.captures_iter(&body)
                    .find_map(|capture| {
                        if capture.get(1)?.as_str() != percentage_var { return None; }
                        capture.get(2)?.as_str().parse::<f32>().ok()
                    })
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1_000_000.0)
                else { continue; };
                let Some(item_field) = item_match.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str())
                else { continue; };
                let field_key = normalize(item_field);
                let Some(item) = items.iter().find(|item| {
                    let id = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name);
                    normalize(id) == field_key || normalize(&item.class_name) == field_key
                }) else { continue; };
                let id = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase();
                if id.is_empty() { continue; }

                // Tie the stored NBT key to the local charge value added to the
                // computed percentage, avoiding unrelated stored-damage fields.
                let mut matched_charge = None;
                for capture in charge_read.captures_iter(&body) {
                    let Some(charge_var) = capture.get(1).map(|value| value.as_str()) else { continue; };
                    let Some(tag_name) = capture.get(2).map(|value| value.as_str()) else { continue; };
                    let is_added_to_percentage = add_existing.captures_iter(&body).any(|addition| {
                        addition.get(1).is_some_and(|value| value.as_str() == percentage_var)
                            && addition.get(2).is_some_and(|value| value.as_str() == charge_var)
                    });
                    if !is_added_to_percentage { continue; }
                    let is_written_back = charge_write.captures_iter(&body)
                        .filter_map(|write| write.get(1))
                        .any(|tag| tag.as_str() == tag_name);
                    if is_written_back {
                        matched_charge = Some(tag_name.to_owned());
                        break;
                    }
                }
                let Some(charge_tag) = matched_charge else { continue; };
                let bound_target_tag = binding_tag.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned());

                let charge_key_pattern = regex::escape(&charge_tag);
                let maximum_literal = java_float_literal(maximum_charge);
                let full_charge_check = Regex::new(&format!(
                    r#"(?is)(?:getFloat|func_74760_g)\s*\(\s*"{charge_key_pattern}"\s*\)\s*==\s*{}(?:\.0+)?[fF]?"#,
                    regex::escape(maximum_literal.trim_end_matches('F'))
                )).unwrap();
                let heal_pattern = Regex::new(
                    r"(?is)(?:setHealth|func_70606_j)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getMaxHealth|func_110138_aP)\s*\("
                ).unwrap();
                let radius_pattern = Regex::new(
                    r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)"
                ).unwrap();
                let bind_target_write = Regex::new(
                    r#"(?is)(?:putUniqueId|putUUID|func_186854_a)\s*\(\s*"([^"]+)"\s*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getUniqueID|getUUID|func_110124_au)\s*\(\s*\)\s*\)"#
                ).unwrap();
                let name_write = Regex::new(
                    r#"(?is)(?:putString|func_74778_a)\s*\(\s*"([^"]+)"\s*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getDisplayNameString|getName)\s*\(\s*\)\s*(?:\.getString\s*\(\s*\))?\s*\)"#
                ).unwrap();
                let mut heal_to_full_on_use = false;
                let mut area_attack = None;
                let mut bind_target_on_attack = false;
                let mut bound_target_name_tag = None;
                for (method_name, method_body) in source_method_bodies(&item.source_text) {
                    let method_name_lower = method_name.to_ascii_lowercase();
                    if !full_charge_check.is_match(&method_body) { continue; }
                    let use_method = method_name_lower.contains("77659")
                        || method_name_lower == "use"
                        || method_name_lower.contains("itemuse");
                    if use_method {
                        if heal_pattern.is_match(&method_body) {
                            heal_to_full_on_use = true;
                        }
                        if method_body.contains("func_70093_af")
                            || method_body.contains("isShiftKeyDown")
                            || method_body.contains("isSneaking")
                        {
                            if let (Some((divisor, multiplier)), Some(radius)) = (
                                source_max_health_attack_parameters(&method_body),
                                radius_pattern.captures(&method_body),
                            ) {
                                let parsed_radius = [
                                    radius.get(1).and_then(|value| value.as_str().parse::<f32>().ok()),
                                    radius.get(2).and_then(|value| value.as_str().parse::<f32>().ok()),
                                    radius.get(3).and_then(|value| value.as_str().parse::<f32>().ok()),
                                ];
                                if let [Some(x), Some(y), Some(z)] = parsed_radius {
                                    if [x, y, z].iter().all(|value| value.is_finite() && *value >= 0.0 && *value <= 256.0) {
                                        area_attack = Some((divisor, multiplier, [x, y, z]));
                                    }
                                }
                            }
                        }
                    }
                    if method_name_lower.contains("leftclickentity")
                        || (bind_target_write.is_match(&method_body)
                            && (method_body.contains("hasUniqueId")
                                || method_body.contains("hasUUID")
                                || method_body.contains("func_186855_b"))
                            && method_body.contains(&charge_tag))
                    {
                        if let Some(capture) = bind_target_write.captures(&method_body) {
                            let key = capture.get(1).map(|value| value.as_str().to_owned());
                            if key.as_deref() == bound_target_tag.as_deref() {
                                bind_target_on_attack = true;
                                bound_target_name_tag = name_write.captures(&method_body)
                                    .and_then(|capture| capture.get(1))
                                    .map(|value| value.as_str().to_owned());
                            }
                        }
                    }
                }

                discovered.entry(id.clone()).or_insert(NativeHotbarDamageChargeRule {
                    registry_name: id,
                    charge_tag,
                    maximum_charge,
                    charge_per_max_health_percent: per_health,
                    bound_target_tag,
                    bound_target_name_tag,
                    heal_to_full_on_use,
                    area_attack_divisor: area_attack.map(|action| action.0),
                    area_attack_multiplier: area_attack.map(|action| action.1),
                    area_radius: area_attack.map(|action| action.2),
                    bind_target_on_attack,
                });
            }
        }
    }

    discovered.into_values().collect()
}

pub fn discover_potion_damage_rules(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativePotionDamageRule> {
    let effect_fields = discover_potion_field_registry_names(roots, class_files);
    if effect_fields.is_empty() { return Vec::new(); }
    let effect_check = Regex::new(
        r"(?is)if\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)[^{}]*?\)\s*\{"
    ).unwrap();
    let linear_a = Regex::new(
        r"(?is)([0-9]+(?:\.[0-9]+)?)F?\s*([+-])\s*([0-9]+(?:\.[0-9]+)?)F?\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)"
    ).unwrap();
    let linear_b = Regex::new(
        r"(?is)([0-9]+(?:\.[0-9]+)?)F?\s*([+-])\s*(?:\(float\)\s*)?(?:level|amp|amplifier)\s*\*\s*([0-9]+(?:\.[0-9]+)?)F?"
    ).unwrap();
    let level_offset = Regex::new(r"(?is)\bint\s+(?:level|amp|amplifier)\s*=\s*([0-9]+)\s*\+").unwrap();
    // Math.max(minimum, expression) is the common recovered clamp shape. Capture
    // the literal first argument without assuming the second argument is literal.
    let min_clamp_first = Regex::new(r"(?is)Math\s*\.\s*max\s*\(\s*([0-9]+(?:\.[0-9]+)?)F?\s*,").unwrap();
    let min_clamp_second = Regex::new(r"(?is)Math\s*\.\s*max\s*\(\s*[^,]+,\s*([0-9]+(?:\.[0-9]+)?)F?\s*\)").unwrap();
    let zero_damage = Regex::new(r"(?is)\b(?:newDmg|newDamage|postReducedDamage|damageAmount)\s*=\s*0(?:\.0+)?F?\s*;").unwrap();
    let random_boolean = Regex::new(r"(?is)\bnextBoolean\s*\(\s*\)").unwrap();
    let random_integer = Regex::new(r"(?is)\bnextInt\s*\(\s*(\d+)\s*\)\s*(<=|<)\s*(\d+)\s*\+\s*(\d+)\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)").unwrap();
    let required_attacker_effect = Regex::new(
        r"(?is)([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).unwrap();
    let required_damage_class = Regex::new(
        r#"(?is)damageClass\s*\.\s*contains\s*\(\s*["']([^"']+)["']\s*\)"#
    ).unwrap();
    let absolute_assignment = Regex::new(
        r"(?is)\b(?:newDmg|newDamage|postReducedDamage|damageAmount)\s*=\s*([^;]+);"
    ).unwrap();
    let source_damage_identifier = Regex::new(
        r"(?i)\b(?:damage|effective_damage|originalDamage|original_damage|dmg|amount)\b"
    ).unwrap();
    let random_roll_assignment = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*?\bnextInt\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let secondary_call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").unwrap();
    let consume = Regex::new(r"(?is)\b(?:removePotionEffect|removeEffect|func_184589_d|func_184596_c)\s*\(").unwrap();
    let guard_health_check = Regex::new(
        r"(?is)\bdamage\s*/\s*2(?:\.0)?F?\s*>\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:getHealth|func_110143_aJ)\s*\("
    ).unwrap();
    let guard_charge_check = Regex::new(r"(?is)\b(?:amp|amplifier|level)\s*>\s*0\b").unwrap();
    let guard_restore = Regex::new(
        r"(?is)\b(?:setHealth|func_70606_j)\s*\([^;]*(?:getMaxHealth|func_110138_aP)\s*\("
    ).unwrap();
    let guard_reapply = Regex::new(
        r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\([^,]+,\s*(\d+)\s*,\s*(?:amp|amplifier|level)\s*-\s*1\s*\)"
    ).unwrap();

    let parse_a = |block: &str| -> Option<(f32, f32)> {
        linear_a.captures(block).and_then(|m| Some((
            m.get(1)?.as_str().parse::<f32>().ok()?,
            (if m.get(2)?.as_str() == "-" { -1.0 } else { 1.0 })
                * m.get(3)?.as_str().parse::<f32>().ok()?
        )))
    };
    let parse_b = |block: &str| -> Option<(f32, f32)> {
        linear_b.captures(block).and_then(|m| Some((
            m.get(1)?.as_str().parse::<f32>().ok()?,
            (if m.get(2)?.as_str() == "-" { -1.0 } else { 1.0 })
                * m.get(3)?.as_str().parse::<f32>().ok()?
        )))
    };

    let mut rules = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for (method_name, method_body) in source_method_bodies(&source) {
                if !method_body.to_ascii_lowercase().contains("damage") {
                    continue;
                }
                let method_name_lower = method_name.to_ascii_lowercase();
                // LIS-style potion-check helpers are part of the max-health attack
                // calculation. Only methods that actually accept/apply potion damage
                // belong to the potion-only pipeline.
                let damage_channel = if method_name_lower.contains("potiondamage") {
                    "potion_damage"
                } else if method_name_lower.contains("true") {
                    "true_damage"
                } else {
                    "max_health_damage"
                };
                for capture in effect_check.captures_iter(&method_body) {
                    let Some(full) = capture.get(0) else { continue; };
                    let Some(entity_var) = capture.get(1).map(|v| v.as_str().to_ascii_lowercase()) else { continue; };
                    let Some(field) = capture.get(2).map(|v| v.as_str()) else { continue; };
                    let Some(registry_name) = effect_fields.get(field) else { continue; };
                    let open = full.end().saturating_sub(1);
                    let Ok((block, _)) = crate::source::java::extract_balanced(&method_body, open, '{', '}') else { continue; };
                    let condition_and_block = format!("{}\n{}", full.as_str(), block);
                    let lethal_guard = guard_health_check.is_match(&condition_and_block)
                        && guard_charge_check.is_match(&condition_and_block)
                        && guard_restore.is_match(&condition_and_block)
                        && consume.is_match(&condition_and_block)
                        && guard_reapply.is_match(&condition_and_block);
                    let applies_to_attacker = entity_var.contains("attacker") || entity_var.contains("source");
                    let applies_to_target = entity_var.contains("target") || entity_var.contains("victim")
                        || (lethal_guard && entity_var.contains("player"));
                    if !applies_to_attacker && !applies_to_target { continue; }
                    let offset = level_offset.captures(&block)
                        .and_then(|m| m.get(1))
                        .and_then(|v| v.as_str().parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let policy_source = condition_and_block.as_str();
                    let linear = parse_a(&block).or_else(|| parse_b(&block));
                    let deny_damage = zero_damage.is_match(&block) && !lethal_guard;
                    let has_secondary_damage = secondary_call.is_match(&block);
                    let direct_random_chance = random_integer.captures(policy_source).and_then(|capture| {
                        let maximum = capture.get(1)?.as_str().parse::<f32>().ok()?;
                        let inclusive = capture.get(2)?.as_str() == "<=";
                        let threshold = capture.get(3)?.as_str().parse::<f32>().ok()?;
                        let per_level = capture.get(4)?.as_str().parse::<f32>().ok()?;
                        if maximum <= 0.0 { return None; }
                        let inclusive_offset = if inclusive { 1.0 } else { 0.0 };
                        Some(((threshold + inclusive_offset) / maximum * 100.0, per_level / maximum * 100.0))
                    });
                    let stored_random_chance = random_roll_assignment.captures_iter(policy_source).find_map(|roll| {
                        let variable = regex::escape(roll.get(1)?.as_str());
                        let maximum = roll.get(2)?.as_str().parse::<f32>().ok()?;
                        if maximum <= 0.0 { return None; }
                        let comparison = Regex::new(&format!(
                            r"(?is)\b{variable}\s*(<=|<)\s*(\d+)\s*\+\s*(\d+)\s*\*\s*(?:\(float\)\s*)?(?:level|amp|amplifier)"
                        )).ok()?;
                        let capture = comparison.captures(policy_source)?;
                        let inclusive = capture.get(1)?.as_str() == "<=";
                        let threshold = capture.get(2)?.as_str().parse::<f32>().ok()?;
                        let per_level = capture.get(3)?.as_str().parse::<f32>().ok()?;
                        let inclusive_offset = if inclusive { 1.0 } else { 0.0 };
                        Some(((threshold + inclusive_offset) / maximum * 100.0, per_level / maximum * 100.0))
                    });
                    let random_chance = direct_random_chance.or(stored_random_chance)
                        .or_else(|| random_boolean.is_match(policy_source).then_some((50.0, 0.0)));
                    let required_attacker = required_attacker_effect.captures_iter(policy_source).find_map(|capture| {
                        let entity = capture.get(1)?.as_str().to_ascii_lowercase();
                        if !entity.contains("attacker") && !entity.contains("source") { return None; }
                        effect_fields.get(capture.get(2)?.as_str()).cloned()
                    });
                    let required_class = required_damage_class.captures(policy_source)
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str().to_owned());
                    let absolute_amount = absolute_assignment.captures(&block).is_some_and(|capture| {
                        capture.get(1).is_some_and(|expression| !source_damage_identifier.is_match(expression.as_str()))
                    });
                    if !deny_damage && linear.is_none() && !lethal_guard && random_chance.is_none() && required_class.is_none() {
                        continue;
                    }
                    if has_secondary_damage && !deny_damage { continue; }

                    let (base_multiplier, per_level_multiplier) = linear
                        .unwrap_or(if lethal_guard { (0.5, 0.0) } else { (0.0, 0.0) });
                    let lethal_guard_duration_ticks = guard_reapply.captures(&block)
                        .or_else(|| guard_reapply.captures(policy_source))
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<u32>().ok());
                    let minimum_multiplier = min_clamp_first.captures(&block)
                        .and_then(|capture| capture.get(1))
                        .or_else(|| min_clamp_second.captures(&block).and_then(|capture| capture.get(1)))
                        .and_then(|value| value.as_str().parse::<f32>().ok());
                    let secondary = if has_secondary_damage { parse_a(&block).or_else(|| parse_b(&block)) } else { None };
                    let offset = if linear.is_some() {
                        offset
                    } else {
                        0.0
                    };
                    rules.push(NativePotionDamageRule {
                        effect_registry_name: registry_name.clone(),
                        applies_to_attacker,
                        damage_channel: damage_channel.to_owned(),
                        base_multiplier,
                        per_level_multiplier,
                        effect_level_offset: offset,
                        minimum_multiplier,
                        deny_damage,
                        consume_effect: consume.is_match(&block),
                        lethal_guard,
                        lethal_guard_duration_ticks,
                        secondary_true_damage_base: secondary.map(|v| v.0),
                        secondary_true_damage_per_level: secondary.map(|v| v.1),
                        random_block_chance: random_chance.map(|value| value.0),
                        random_block_per_level: random_chance.map(|value| value.1),
                        absolute_amount,
                        required_attacker_effect: required_attacker,
                        required_damage_class: required_class,
                    });
                }
            }
        }
    }
    rules.sort_by_key(|rule| (
        rule.effect_registry_name.clone(),
        rule.applies_to_attacker,
        format!("{rule:?}"),
    ));
    rules.dedup_by(|left, right| format!("{left:?}") == format!("{right:?}"));
    rules
}

fn is_legacy_hit_hook(name: &str) -> bool {
    matches!(name, "func_77644_a" | "hit" | "hitEntity" | "hurtEnemy" | "postHit" | "onLeftClickEntity")
}

fn source_max_health_attack_parameters(body: &str) -> Option<(u32, f32)> {
    let call = Regex::new(r"\bdealMaxHealth\s*\(").ok()?;
    let divisor_literal = Regex::new(r"(?is)^\(?\s*(\d+)\s*\)?[lL]?$").ok()?;
    let multiplier_literal = Regex::new(r"(?is)^\(?\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*[fF]?\s*\)?$").ok()?;
    for matched in call.find_iter(body) {
        let open = matched.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        // The third argument is the max-health divisor in all supported overloads.
        let Some(divisor_expression) = arguments.get(2).map(|value| value.trim()) else { continue; };
        let Some(divisor) = divisor_literal.captures(divisor_expression)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0) else { continue; };
        // A fourth float argument scales the divided max health. A fourth
        // collection argument is the optional damage-classification overload.
        let multiplier = arguments.get(3)
            .and_then(|expression| multiplier_literal.captures(expression.trim()))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .unwrap_or(1.0);
        return Some((divisor, multiplier));
    }
    None
}

fn source_true_damage_max_health_parameters(body: &str) -> Option<(f32, Vec<String>)> {
    let call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    let multiplied = Regex::new(
        r"(?is)(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    let divided = Regex::new(
        r"(?is)(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*/\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    for matched in call.find_iter(body) {
        let open = matched.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(amount) = arguments.get(2) else { continue; };
        let amount = amount.trim();
        let multiplier = multiplied.captures(amount)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .or_else(|| divided.captures(amount)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| *value > 0.0)
                .map(|value| 1.0 / value))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 8.0);
        let Some(multiplier) = multiplier else { continue; };
        let mut classes = Vec::new();
        if let Some(expression) = arguments.get(3) {
            let strings = Regex::new(r#""([^"]+)""#).ok()?;
            for capture in strings.captures_iter(expression) {
                let Some(value) = capture.get(1).map(|value| value.as_str().trim()) else { continue; };
                if value.is_empty() || value.len() > 64
                    || !value.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':'))
                { continue; }
                if !classes.iter().any(|existing| existing == value) {
                    classes.push(value.to_owned());
                }
            }
        }
        return Some((multiplier, classes));
    }
    None
}

fn source_cooldown_gated_true_damage_branch(
    hit_body: &str,
    methods: &[(String, String)],
) -> Option<NativeCooldownTrueDamageBranch> {
    let (multiplier, _) = source_true_damage_max_health_parameters(hit_body)?;
    let if_pattern = Regex::new(r"(?is)\bif\s*\(").ok()?;
    let method_pattern = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?;

    for if_match in if_pattern.find_iter(hit_body) {
        let condition_open = if_match.end().checked_sub(1)?;
        let (condition, after_condition) =
            crate::source::java::extract_balanced(hit_body, condition_open, '(', ')').ok()?;

        let mut gate_offset = None;
        let mut gate_body = None;
        for capture in method_pattern.captures_iter(&condition) {
            let Some(method_name) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let Some((_, body)) = methods.iter().find(|(name, body)| {
                name == method_name
                    && body.contains("currentTimeMillis")
                    && (body.contains("getLong") || body.contains("func_74763_f"))
                    && body.contains("getCooldown")
            }) else { continue; };
            gate_offset = capture.get(0).map(|value| value.start());
            gate_body = Some(body.as_str());
            break;
        }
        let (Some(gate_offset), Some(gate_body)) = (gate_offset, gate_body) else { continue; };

        let negated = condition[..gate_offset].trim_end().ends_with('!');
        let Some(body_offset) = hit_body[after_condition..].find(|ch: char| !ch.is_whitespace())
            .map(|offset| after_condition + offset) else { continue; };
        if hit_body[body_offset..].chars().next() != Some('{') { continue; }
        let (then_body, after_then) =
            crate::source::java::extract_balanced(hit_body, body_offset, '{', '}').ok()?;
        let rest = &hit_body[after_then..];
        let rest_trimmed = rest.trim_start();
        let else_body = if rest_trimmed.starts_with("else") {
            let else_offset = after_then + (rest.len() - rest_trimmed.len()) + "else".len();
            let Some(brace_offset) = hit_body[else_offset..].find(|ch: char| !ch.is_whitespace())
                .map(|offset| else_offset + offset) else { continue; };
            if hit_body[brace_offset..].chars().next() != Some('{') { continue; }
            Some(crate::source::java::extract_balanced(hit_body, brace_offset, '{', '}').ok()?.0)
        } else {
            None
        };

        let true_damage_in_then = Regex::new(r"(?is)\bdealTrueDamage\s*\(")
            .ok()?.is_match(&then_body);
        let true_damage_in_else = else_body.as_ref().is_some_and(|body| {
            Regex::new(r"(?is)\bdealTrueDamage\s*\(")
                .is_ok_and(|pattern| pattern.is_match(body))
        });
        if !((true_damage_in_then && !negated) || (true_damage_in_else && negated)) {
            continue;
        }

        let last_use_tag = Regex::new(
            r#"(?is)(?:getLong|func_74763_f)\s*\(\s*"([^"]+)"\s*\)"#
        ).ok()?.captures(gate_body)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())?;
        let cooldown_divisor = Regex::new(
            r"(?is)\bgetCooldown\s*\(\s*\)\s*/\s*(\d+)"
        ).ok()?.captures(gate_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0)?;
        let cooldown_body = methods.iter().find(|(name, _)| name == "getCooldown")
            .map(|(_, body)| body.as_str())?;
        let cooldown_millis = Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(cooldown_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())?;
        let window_millis = cooldown_millis.checked_div(cooldown_divisor)
            .filter(|value| (1..=300_000).contains(value))?;

        return Some(NativeCooldownTrueDamageBranch {
            last_use_tag,
            window_millis,
            multiplier,
        });
    }
    None
}

fn source_kill_reward_method(source: &str, hit_body: &str) -> Option<String> {
    if !hit_body.contains("wasTargetKilled") { return None; }
    let call = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let methods = source_method_bodies(source);
    for capture in call.captures_iter(hit_body) {
        let method = capture.get(1)?.as_str();
        if method.to_ascii_lowercase().contains("kill")
            && methods.iter().any(|(name, _)| name == method)
        {
            return Some(method.to_owned());
        }
    }
    None
}

/// Discover source-driven percentage true-damage melee hooks and their follow-up
/// lifesteal / kill-reward behavior without depending on specific item identifiers.
pub fn discover_melee_true_damage_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeMeleeTrueDamageRule> {
    let mut rules = Vec::new();
    for item in items {
        if item.source_text.trim().is_empty() { continue; }
        let variant = crate::native_lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant);
        let methods = source_method_bodies(&source);
        for (_name, hit_body) in methods.iter().filter(|(name, _)| is_legacy_hit_hook(name)) {
            if !hit_body.contains("dealTrueDamage") { continue; }
            let Some((max_health_multiplier, damage_classes)) =
                source_true_damage_max_health_parameters(hit_body) else { continue; };
            let has_lifesteal = Regex::new(
                r"(?is)(?:heal|func_70691_i)\s*\("
            ).is_ok_and(|pattern| pattern.is_match(hit_body))
                && hit_body.contains("getDamageDealt")
                && hit_body.contains("didSuccessfulHit");
            let reward_method = source_kill_reward_method(&source, hit_body);
            let reward_body = reward_method.as_ref().and_then(|method| {
                methods.iter().find(|(name, _)| name == method).map(|(_, body)| body.as_str())
            }).unwrap_or("");
            let cleanse_negative_effects_on_kill = reward_body.contains("removeAllEffects")
                || reward_body.contains("func_70674_bp")
                || reward_body.contains("removePotionEffect");
            let reduce_negative_effect_amplifiers = reward_body.contains("negativeLostEffect")
                || reward_body.contains("isBadEffect")
                || reward_body.contains("level - 1")
                || reward_body.contains("level-1")
                || Regex::new(r"(?is)(?:getAmplifier|func_76441_d)\s*\(\s*\)\s*-\s*1")
                    .is_ok_and(|pattern| pattern.is_match(reward_body));
            let heal_to_full_on_kill = Regex::new(
                r"(?is)(?:heal|func_70691_i|setHealth|func_70606_j)\s*\([^;]*(?:getMaxHealth|func_110138_aP)\s*\("
            ).is_ok_and(|pattern| pattern.is_match(reward_body));
            if !has_lifesteal
                && (reward_method.is_none()
                    || (!cleanse_negative_effects_on_kill
                        && !reduce_negative_effect_amplifiers
                        && !heal_to_full_on_kill))
            { continue; }
            rules.push(NativeMeleeTrueDamageRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                max_health_multiplier,
                damage_classes,
                lifesteal_on_hit: has_lifesteal,
                cleanse_negative_effects_on_kill,
                reduce_negative_effect_amplifiers,
                heal_to_full_on_kill,
            });
            break;
        }
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_max_health_attack_has_lifesteal(body: &str) -> bool {
    let Some(capture) = Regex::new(
        r"(?is)\b(?:float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*\bdealMaxHealth\s*\([^;]*\)\s*\.\s*getDamageDealt\s*\(\s*\)"
    ).ok().and_then(|pattern| pattern.captures(body)) else { return false; };
    let Some(variable) = capture.get(1).map(|value| value.as_str()) else { return false; };
    Regex::new(&format!(
        r"(?is)(?:heal|func_70691_i)\s*\(\s*{}\s*\)",
        regex::escape(variable)
    )).is_ok_and(|pattern| pattern.is_match(body))
}

fn source_max_health_attack_uses_target_effect_count(body: &str) -> bool {
    let Ok(call) = Regex::new(r"(?is)\bdealMaxHealth\s*\(") else { return false; };
    let Ok(effect_count) = Regex::new(
        r"(?is)\b(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70651_bq|getActiveEffects|getActivePotionEffects)\s*\(\s*\)\s*\.\s*size\s*\(\s*\)"
    ) else { return false; };
    for matched in call.find_iter(body) {
        let Some(open) = matched.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(multiplier) = arguments.get(3).map(|value| value.trim()) else { continue; };
        let variable = Regex::new(
            r"(?is)^\s*\(?\s*(?:float|double|int)?\s*\)?\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)?\s*$"
        ).ok().and_then(|pattern| pattern.captures(multiplier))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str());
        if let Some(variable) = variable {
            if effect_count.captures_iter(body).any(|capture| {
                capture.get(1).is_some_and(|name| name.as_str() == variable)
            }) {
                return true;
            }
        }
    }
    false
}

fn source_stack_boolean_tag(source: &str, hit_body: &str) -> Option<String> {
    // Decompilers preserve the source parameter's name, which is not necessarily
    // "stack". Follow helpers that receive a stack under any identifier, then
    // verify that the helper actually reads a boolean tag.
    let called_method = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let is_boolean_getter = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let methods = source_method_bodies(source);
    for call in called_method.captures_iter(hit_body) {
        let Some(method_name) = call.get(1).map(|value| value.as_str()) else { continue; };
        for (name, body) in &methods {
            if name != method_name { continue; }
            if let Some(tag) = is_boolean_getter.captures(body).and_then(|value| value.get(1)) {
                return Some(tag.as_str().to_owned());
            }
        }
    }
    None
}

fn source_mode_toggle_tag(source: &str) -> Option<String> {
    let methods = source_method_bodies(source);
    let mode_update = methods.iter().find(|(name, _)| name == "modeUpdate")?;
    // The stack argument's local name varies between source and decompiler output.
    let calls_with_stack = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\s*,|\s*\))"
    ).ok()?;
    let setter_pattern = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let getter_pattern = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;

    let mut queue = calls_with_stack.captures_iter(&mode_update.1)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    for _depth in 0..4 {
        let mut next = Vec::new();
        for method_name in queue {
            if !visited.insert(method_name.clone()) { continue; }
            let Some((_, body)) = methods.iter().find(|(name, _)| name == &method_name) else {
                continue;
            };
            if let Some(tag) = setter_pattern.captures(body).and_then(|capture| capture.get(1)) {
                let tag = tag.as_str();
                let has_reader = methods.iter().any(|(_, method_body)| {
                    getter_pattern.captures_iter(method_body)
                        .any(|capture| capture.get(1).is_some_and(|read| read.as_str() == tag))
                });
                if has_reader { return Some(tag.to_owned()); }
            }
            next.extend(calls_with_stack.captures_iter(body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        }
        queue = next;
        if queue.is_empty() { break; }
    }
    None
}

fn source_max_health_attack_health_conditions(
    body: &str,
) -> NativeMaxHealthAttackHealthConditions {
    let mut conditions = NativeMaxHealthAttackHealthConditions::default();
    let Ok(pattern) = Regex::new(
        r"(?is)\b(attacker|target)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*(>=|>|<=|<)\s*(?:(\d+(?:\.\d*)?|\.\d+)\s*[fFdD]?\s*\*\s*)?\(?\s*(attacker|target)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d*)?|\.\d+)\s*[fFdD]?\s*\)?"
    ) else {
        return conditions;
    };
    for capture in pattern.captures_iter(body) {
        let (Some(subject), Some(operator), Some(max_health_subject), Some(divisor)) =
            (capture.get(1), capture.get(2), capture.get(4), capture.get(5))
        else {
            continue;
        };
        if subject.as_str() != max_health_subject.as_str() { continue; }
        let Ok(divisor) = divisor.as_str().parse::<f32>() else { continue; };
        let coefficient = capture.get(3)
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .unwrap_or(1.0);
        if !divisor.is_finite() || divisor <= 0.0
            || !coefficient.is_finite() || coefficient < 0.0 {
            continue;
        }
        let fraction = coefficient / divisor;
        if !fraction.is_finite() || fraction > 2.0 { continue; }
        let minimum = matches!(operator.as_str(), ">=" | ">");
        match (subject.as_str(), minimum) {
            ("attacker", true) => {
                conditions.attacker_health_min_fraction = Some(
                    conditions.attacker_health_min_fraction.unwrap_or(0.0).max(fraction)
                );
            }
            ("attacker", false) => {
                conditions.attacker_health_max_fraction = Some(
                    conditions.attacker_health_max_fraction.unwrap_or(2.0).min(fraction)
                );
            }
            ("target", true) => {
                conditions.target_health_min_fraction = Some(
                    conditions.target_health_min_fraction.unwrap_or(0.0).max(fraction)
                );
            }
            ("target", false) => {
                conditions.target_health_max_fraction = Some(
                    conditions.target_health_max_fraction.unwrap_or(2.0).min(fraction)
                );
            }
            _ => {}
        }
    }
    conditions
}

fn is_legacy_item_use_hook(name: &str) -> bool {
    matches!(
        name,
        "func_77659_a" | "onItemRightClick" | "use" | "useOn" | "interactLivingEntity"
    )
}

fn source_right_click_true_damage_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickTrueDamageRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let player_loop = Regex::new(
        r"(?is)\bfor\s*\(\s*(?:EntityPlayer|ServerPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?;
    let damage_call = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    let health_multiplier = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?;
    let range_sqr = Regex::new(
        r"(?is)\b(?:lSqr|distanceSqr|distanceSquared)\s*>\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?;
    let eye_position = Regex::new(r"(?is)(?:func_174824_e|getEyePosition)\s*\(").ok()?;
    let look_vector = Regex::new(r"(?is)(?:func_70040_Z|getLookAngle)\s*\(").ok()?;
    let ray_box = Regex::new(r"(?is)(?:func_186668_a|clip)\s*\(").ok()?;
    let cooldown_method = Regex::new(
        r"(?is)\b(?:protected|public)\s+(?:int|long)\s+getCooldown\s*\(\s*\)\s*\{"
    ).ok()?;

    for (method_name, body) in source_method_bodies(&source) {
        if !is_legacy_item_use_hook(&method_name)
            || !player_loop.is_match(&body)
            || !eye_position.is_match(&body)
            || !look_vector.is_match(&body)
            || !ray_box.is_match(&body) {
            continue;
        }
        let mut multiplier = None;
        for call in damage_call.find_iter(&body) {
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            if arguments.len() < 3 { continue; }
            multiplier = health_multiplier.captures(arguments[2].trim())
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
            if multiplier.is_some() { break; }
        }
        let multiplier = multiplier?;
        let maximum_distance_squared = range_sqr.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)?;
        let range = maximum_distance_squared.sqrt() as f32;
        if !range.is_finite() || range <= 0.0 || range > 4096.0 { continue; }
        let tolerance = Regex::new(
            r"(?is)(?:func_186668_a|clip)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*\s*-\s*(\d+(?:\.\d+)?)"
        ).ok()?.captures(&body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
            .unwrap_or(0.3);
        let cooldown_millis = cooldown_method.captures(&source).and_then(|capture| {
            let full = capture.get(0)?;
            let open = full.end().checked_sub(1)?;
            let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
            Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
                .captures(&body)?.get(1)?.as_str().parse::<u32>().ok()
        }).unwrap_or(0);
        let cooldown_ticks = cooldown_millis.saturating_add(49) / 50;
        let packet_update = Regex::new(
            r"(?is)\bnew\s+[A-Za-z_$][A-Za-z0-9_$]*Update\s*\("
        ).ok();
        let track_players_while_held = source_method_bodies(&source).iter().any(|(name, body)| {
            name.eq_ignore_ascii_case("heldTick")
                && player_loop.is_match(body)
                && body.contains("sendToPlayer")
                && packet_update.as_ref().is_some_and(|regex| regex.is_match(body))
        });
        return Some(NativeRightClickTrueDamageRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            max_health_multiplier: multiplier,
            range,
            ray_tolerance: tolerance,
            cooldown_ticks,
            target_players_only: true,
            track_players_while_held,
            ghost_entity_class_name: None,
            ghost_entity_registry_name: None,
        });
    }
    None
}



/// Recover owner-registered minion callbacks and ISummon right-click handlers.
/// The runtime uses persistent owner UUIDs and life counters rather than depending
/// on the legacy CommonMinionHandler singleton or entity data-parameter IDs.
pub fn discover_owner_reactive_minions(
    entities: &[NativeHeldItemReductionInput],
    items: &[NativeHeldItemReductionInput],
) -> (Vec<NativeOwnerReactiveMinionRule>, Vec<NativeMinionSummonRule>, Vec<String>) {
    let owner_reactive = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIOwnerReactive\b"
    ).unwrap();
    let entity_minion = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMinion\b"
    ).unwrap();
    let summon_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bISummon\b"
    ).unwrap();
    let maximum_lives_pattern = Regex::new(
        r"(?is)\bMAX_LIVES\s*=\s*(\d+)"
    ).unwrap();
    let initial_lives_pattern = Regex::new(
        r"(?is)(?:func_187214_a|define|set)\s*\(\s*LIVES\s*,\s*(\d+)\s*\)"
    ).unwrap();
    let remove_one_life = Regex::new(
        r"(?is)\bremoveLives\s*\(\s*1\s*\)"
    ).unwrap();
    let life_depleted = Regex::new(
        r"(?is)\bgetLives\s*\(\s*\)\s*<=\s*0"
    ).unwrap();
    let set_hit_missed = Regex::new(
        r"(?is)\b(?:setHitMissed|markMissed)\s*\(\s*\)"
    ).unwrap();
    let discard = Regex::new(
        r"(?is)(?:func_70106_y|setDead|discard)\s*\(\s*\)"
    ).unwrap();
    let new_entity = Regex::new(
        r"(?is)\bnew\s+(Entity[A-Za-z0-9_$]*)\s*\("
    ).unwrap();
    let spawn_entity = Regex::new(
        r"(?is)(?:func_72838_d|addFreshEntity|spawnEntity)\s*\("
    ).unwrap();
    let set_lives_pattern = Regex::new(
        r"(?is)\.setLives\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let add_lives_pattern = Regex::new(
        r"(?is)\.addLives\s*\(\s*(\d+)\s*\)"
    ).unwrap();
    let cooldown_pattern = Regex::new(
        r"(?is)\breturn\s+(\d+)\s*;"
    ).unwrap();
    let mode_tag_pattern = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let spawn_count_pattern = Regex::new(
        r"(?is)for\s*\(\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).unwrap();
    let pose_loop_pattern = Regex::new(
        r"(?is)\.setPose\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).unwrap();
    let deal_max_health = Regex::new(r"(?is)\bdealMaxHealth\s*\(").unwrap();
    let attack_cooldown_pattern = Regex::new(
        r"(?is)\bATTACK_COOLDOWN\s*=\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let attack_speed_pattern = Regex::new(
        r"(?is)\bVELOCITY\s*=\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let genocide_radius_pattern = Regex::new(
        r"(?is)(?:func_186662_g|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();

    let mut minion_rules = Vec::new();
    let mut warnings = Vec::new();
    for entity in entities {
        let source = crate::source::java::strip_java_comments(&entity.source_text);
        let is_owner_reactive = owner_reactive.is_match(&source);
        if !is_owner_reactive && !entity_minion.is_match(&source) { continue; }
        let methods = source_method_bodies(&source);
        let true_body = methods.iter().find(|(name, _)| name == "trueDamageEffect")
            .map(|(_, body)| body.as_str());
        let owner_reaction_supported = is_owner_reactive && true_body.is_some_and(|body| {
            set_hit_missed.is_match(body)
                && remove_one_life.is_match(body)
                && life_depleted.is_match(body)
                && discard.is_match(body)
        });
        let max_health_body = methods.iter().find(|(name, _)| name == "maxHealthDamageEffect")
            .map(|(_, body)| body.as_str());
        let max_health_reaction_supported = is_owner_reactive && max_health_body.is_some_and(|body| {
            set_hit_missed.is_match(body)
                && remove_one_life.is_match(body)
                && life_depleted.is_match(body)
                && discard.is_match(body)
        });
        if is_owner_reactive && true_body.is_some_and(|body| !body.trim().is_empty())
            && !owner_reaction_supported
        {
            warnings.push(format!(
                "{} implements IOwnerReactive, but its trueDamageEffect is not the generic life-consuming cancellation pattern.",
                entity.class_name
            ));
        }
        if is_owner_reactive && max_health_body.is_some_and(|body| !body.trim().is_empty())
            && !max_health_reaction_supported
        {
            warnings.push(format!(
                "{} implements IOwnerReactive, but its maxHealthDamageEffect is not the generic life-consuming cancellation pattern.",
                entity.class_name
            ));
        }
        let maximum_lives = maximum_lives_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 128)
            .unwrap_or(1);
        let initial_lives = initial_lives_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1)
            .min(maximum_lives);
        let living_update = methods.iter().find(|(name, _)| name == "livingUpdate")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let position_update = methods.iter().find(|(name, _)| name == "updatePosition")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let follows_owner = living_update.contains("updatePosition")
            && position_update.contains("owner")
            && (position_update.contains("field_70165_t") || position_update.contains("posX") || position_update.contains("getX"))
            && (position_update.contains("field_70163_u") || position_update.contains("posY") || position_update.contains("getY"))
            && (position_update.contains("field_70161_v") || position_update.contains("posZ") || position_update.contains("getZ"));
        let mode_tag = methods.iter().find(|(name, _)| name == "getMode")
            .and_then(|(_, body)| mode_tag_pattern.captures(body))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        let attack_body = methods.iter()
            .find(|(name, _)| matches!(name.as_str(), "func_82167_n" | "applyEntityCollision" | "onCollision"))
            .map(|(_, body)| body.as_str()).unwrap_or(&source);
        let mut attack_divisor = 0;
        let mut attack_damage_classes = Vec::new();
        for call in deal_max_health.find_iter(attack_body) {
            let Some(open) = call.end().checked_sub(1) else { continue; };
            let Ok((arguments, _)) = crate::source::java::extract_balanced(attack_body, open, '(', ')') else { continue; };
            let args = crate::source::java::split_top_level(&arguments, ',');
            if let Some(divisor) = args.get(2).and_then(|value| value.trim().parse::<u32>().ok()).filter(|value| *value > 0) {
                attack_divisor = divisor;
                if let Some(classes) = args.iter().find(|value| value.contains("Arrays.asList") || value.contains("List.of")) {
                    if let Ok(regex) = Regex::new(r#""([^"]+)""#) {
                        attack_damage_classes.extend(regex.captures_iter(classes)
                            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
                    }
                }
                break;
            }
        }
        let attack_cooldown_millis = attack_cooldown_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
            .map(|value| value.round() as u64).unwrap_or(0);
        let attack_speed = attack_speed_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0).unwrap_or(0.0);
        let genocide_radius = genocide_radius_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0).unwrap_or(0.0);
        minion_rules.push(NativeOwnerReactiveMinionRule {
            registry_name: entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
                .trim().to_ascii_lowercase(),
            entity_class: entity.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&entity.class_name).to_owned(),
            owner_reactive: owner_reaction_supported,
            max_health_reactive: max_health_reaction_supported,
            maximum_lives,
            initial_lives,
            follows_owner,
            mode_tag,
            standby_mode: 0,
            reactive_mode: 1,
            target_mode: 2,
            genocide_mode: 3,
            pose_count: 0,
            attack_divisor,
            attack_cooldown_millis,
            attack_speed,
            genocide_radius,
            attack_damage_classes,
        });
    }
    minion_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    minion_rules.dedup_by(|left, right| left.registry_name == right.registry_name);

    let mut summon_rules = Vec::new();
    for item in items {
        let source = crate::source::java::strip_java_comments(
            &crate::native_lore::filter_legacy_registry_variant(&item.source_text, &item.registry_name)
                .unwrap_or_else(|| item.source_text.clone())
        );
        if !summon_interface.is_match(&source) { continue; }
        let methods = source_method_bodies(&source);
        let use_body = methods.iter()
            .find(|(name, _)| matches!(name.as_str(), "func_77659_a" | "onItemRightClick" | "use" | "useItem"))
            .map(|(_, body)| body.as_str());
        let has_right_click_method = Regex::new(
            r"(?is)\b(?:func_77659_a|onItemRightClick|use|useItem)\s*\("
        ).unwrap().is_match(&source);
        if !has_right_click_method {
            warnings.push(format!(
                "{} implements ISummon but has no recoverable right-click summon method.",
                item.class_name
            ));
            continue;
        }
        let body = use_body.unwrap_or(&source);
        if !body.contains("setOwner") || !spawn_entity.is_match(body) {
            continue;
        }
        let Some(entity_class) = new_entity.captures(body)
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned())
        else { continue; };
        let Some(minion_index) = minion_rules.iter().position(|rule| rule.entity_class == entity_class) else {
            continue;
        };
        let spawn_count = spawn_count_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1).clamp(1, 64);
        let sets_pose = pose_loop_pattern.is_match(body);
        let tracks_item_stack = body.contains("setTrackedItemStack");
        let sets_hand = body.contains("setHand");
        let sets_last_slot = body.contains("setLastSlot");
        let initial_lives = set_lives_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(minion_rules[minion_index].initial_lives)
            .min(minion_rules[minion_index].maximum_lives);
        let added_lives = add_lives_pattern.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(0)
            .min(minion_rules[minion_index].maximum_lives);
        let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
            .and_then(|(_, method)| cooldown_pattern.captures(method))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u64>().ok())
            .unwrap_or(5_000);
        let enum_body = Regex::new(r"(?is)\benum\s+[A-Za-z_$][A-Za-z0-9_$]*Mode\s*\{([^}]*)\}")
            .ok().and_then(|pattern| pattern.captures(&source))
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
        if let Some(enum_body) = enum_body {
            let constants = enum_body.split([';', ',']).filter_map(|part| {
                Regex::new(r"\b([A-Z][A-Z0-9_]*)\b").ok()?
                    .captures(part).and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned())
            }).collect::<Vec<_>>();
            let ordinal = |name: &str| constants.iter().position(|value| value == name).map(|value| value as i32);
            if let Some(mode) = minion_rules[minion_index].mode_tag.as_ref() {
                let _ = mode;
            }
            if !constants.is_empty() {
                minion_rules[minion_index].standby_mode = ordinal("STANDBY").unwrap_or(0);
                minion_rules[minion_index].reactive_mode = ordinal("REACTIVE").unwrap_or(1);
                minion_rules[minion_index].target_mode = ordinal("TARGET").unwrap_or(2);
                minion_rules[minion_index].genocide_mode = ordinal("GENOCIDE").unwrap_or(3);
            }
        }
        minion_rules[minion_index].pose_count = minion_rules[minion_index].pose_count.max(spawn_count);
        summon_rules.push(NativeMinionSummonRule {
            item_registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            entity_registry_name: minion_rules[minion_index].registry_name.clone(),
            maximum_lives: minion_rules[minion_index].maximum_lives,
            initial_lives,
            added_lives,
            cooldown_millis,
            despawn_previous: body.contains("despawnPrevious"),
            spawn_count,
            sets_pose,
            tracks_item_stack,
            sets_hand,
            sets_last_slot,
        });
    }
    summon_rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    summon_rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    for rule in &minion_rules {
        if rule.owner_reactive && !summon_rules.iter().any(|summon| summon.entity_registry_name == rule.registry_name) {
            warnings.push(format!(
                "Owner-reactive minion '{}' was recovered, but no registered ISummon item creates it; owner UUID binding remains unavailable.",
                rule.registry_name
            ));
        }
    }
    warnings.sort();
    warnings.dedup();
    (minion_rules, summon_rules, warnings)
}


fn compiled_class_path_for_name<'a>(
    class_name: &str,
    class_files: &'a BTreeMap<String, PathBuf>,
) -> Option<&'a PathBuf> {
    let simple = simple_java_class_name(class_name);
    class_files.get(simple).or_else(|| {
        class_files.iter().find(|(name, path)| {
            simple_java_class_name(name) == simple
                || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple)
        }).map(|(_, path)| path)
    })
}

fn compiled_class_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<ClassFile> {
    let mut hierarchy = Vec::new();
    let mut pending = class_name.to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        let simple = simple_java_class_name(&pending).to_owned();
        if simple.is_empty() || !visited.insert(simple.clone()) { break; }
        let Some(path) = compiled_class_path_for_name(&simple, class_files) else { break; };
        let Ok(bytes) = fs::read(path) else { break; };
        let Ok(class) = ClassFile::parse(&bytes) else { break; };
        let Some(parent) = class.super_name().map(str::to_owned) else {
            hierarchy.push(class);
            break;
        };
        hierarchy.push(class);
        if simple_java_class_name(&parent) == "Object" { break; }
        pending = parent;
    }
    hierarchy
}

fn compiled_hierarchy_implements(
    hierarchy: &[ClassFile],
    interface_name: &str,
) -> bool {
    hierarchy.iter().any(|class| class.interfaces_contain(interface_name))
}

fn compiled_method_named<'a>(
    hierarchy: &'a [ClassFile],
    names: &[&str],
) -> Option<(&'a ClassFile, &'a crate::bytecode::MemberInfo)> {
    hierarchy.iter().find_map(|class| {
        class.methods.iter().find(|method| names.contains(&method.name.as_str()))
            .map(|method| (class, method))
    })
}

fn compiled_method_has_call(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_names: &[&str],
) -> bool {
    compiled_method_member_calls(class, method).iter()
        .any(|(_, name, _)| call_names.contains(&name.as_str()))
}

fn compiled_method_integer_argument(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_name: &str,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
            || instruction.operands.len() < 2 { continue; }
        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        if class.member_reference(reference).is_none_or(|(_, name, _)| name != call_name) {
            continue;
        }
        if let Some(value) = instructions[..index].iter().rev().take(5)
            .find_map(|candidate| compiled_attack_integer(class, candidate)) {
            return Some(value);
        }
    }
    None
}

fn compiled_method_integer_return(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate().rev() {
        if instruction.opcode != 0xac { continue; } // IRETURN
        if let Some(value) = instructions[..index].iter().rev().take(8)
            .find_map(|candidate| compiled_attack_integer(class, candidate)) {
            return Some(value);
        }
    }
    None
}

fn compiled_constant_integer_field(class: &ClassFile, field_name: &str) -> Option<i32> {
    let field = class.fields.iter().find(|field| field.name == field_name)?;
    let attribute = field.attributes.iter().find(|attribute| attribute.name == "ConstantValue")?;
    if attribute.info.len() != 2 { return None; }
    let index = u16::from_be_bytes([attribute.info[0], attribute.info[1]]);
    match class.constant(index)? {
        ConstantValue::Integer(value) => Some(value),
        _ => None,
    }
}

fn compiled_owner_callback_supported(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> bool {
    let calls = compiled_method_member_calls(class, method);
    let has_cancel = calls.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "setHitMissed" | "markMissed")
    });
    let has_remove_one_life = compiled_method_integer_argument(class, method, "removeLives") == Some(1);
    let has_life_check = calls.iter().any(|(_, name, _)| name == "getLives");
    let removes_at_zero = calls.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "setDead" | "discard" | "func_70106_y")
    });
    has_cancel && has_remove_one_life && has_life_check && removes_at_zero
}

fn compiled_method_field_names(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> BTreeSet<String> {
    let Some(code) = method.code.as_ref() else { return BTreeSet::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeSet::new(); };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb4 | 0xb5)
            || instruction.operands.len() < 2 { return None; }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).map(|(_, name, _)| name)
    }).collect()
}

/// Extend owner-linked minion recovery to compiled classes. Source remains the
/// preferred path; bytecode fills only the registrations/callbacks which source
/// scanning cannot see in a compiled-only jar.
pub fn discover_owner_reactive_minions_with_classes(
    roots: &[PathBuf],
    entities: &[NativeHeldItemReductionInput],
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> (Vec<NativeOwnerReactiveMinionRule>, Vec<NativeMinionSummonRule>, Vec<String>) {
    let (mut minion_rules, mut summon_rules, mut warnings) =
        discover_owner_reactive_minions(entities, items);

    for entity in entities {
        let hierarchy = compiled_class_hierarchy(&entity.class_name, class_files);
        if hierarchy.is_empty() { continue; }
        let compiled_minion = hierarchy.iter().any(|class| {
            class.super_name().is_some_and(|parent| simple_java_class_name(parent) == "EntityMinion")
                || class.this_name().is_some_and(|name| simple_java_class_name(name) == "EntityMinion")
        }) || class_is_derived_from(&entity.class_name, "EntityMinion", roots, class_files);
        let compiled_owner_reactive = compiled_hierarchy_implements(&hierarchy, "IOwnerReactive");
        if !compiled_minion && !compiled_owner_reactive { continue; }

        let true_callback = compiled_method_named(
            &hierarchy, &["trueDamageEffect"]
        );
        let max_health_callback = compiled_method_named(
            &hierarchy, &["maxHealthDamageEffect"]
        );
        let owner_reactive = true_callback.is_some_and(|(class, method)| {
            compiled_owner_callback_supported(class, method)
        });
        let max_health_reactive = max_health_callback.is_some_and(|(class, method)| {
            compiled_owner_callback_supported(class, method)
        });

        if compiled_owner_reactive {
            let prefix = format!("{} implements IOwnerReactive", entity.class_name);
            warnings.retain(|warning| !warning.starts_with(&prefix));
            for (name, callback, supported) in [
                ("trueDamageEffect", true_callback, owner_reactive),
                ("maxHealthDamageEffect", max_health_callback, max_health_reactive),
            ] {
                if callback.is_some() && !supported {
                    warnings.push(format!(
                        "{} implements IOwnerReactive, but its compiled {} callback is not the generic life-consuming cancellation pattern.",
                        entity.class_name, name
                    ));
                }
            }
        }

        let maximum_lives = hierarchy.iter().find_map(|class| {
            compiled_constant_integer_field(class, "MAX_LIVES")
                .or_else(|| compiled_constant_integer_field(class, "NUMBER_OF_LIVES"))
        }).or_else(|| {
            compiled_method_named(&hierarchy, &["numberOfLives", "getMaxLives", "getMaximumLives"])
                .and_then(|(class, method)| compiled_method_integer_return(class, method))
        }).filter(|value| (1..=128).contains(value))
            .map(|value| value as u32).unwrap_or(1);
        let initial_lives = compiled_method_named(
            &hierarchy, &["entityInit", "func_70088_a", "defineSynchedData"]
        ).and_then(|(class, method)| {
            compiled_method_integer_argument(class, method, "set")
                .or_else(|| compiled_method_integer_argument(class, method, "define"))
        }).filter(|value| (0..=128).contains(value))
            .map(|value| value as u32).unwrap_or(1).min(maximum_lives);

        let follows_owner = compiled_method_named(&hierarchy, &["livingUpdate", "tick"])
            .is_some_and(|(class, method)| compiled_method_has_call(class, method, &["updatePosition"]))
            && compiled_method_named(&hierarchy, &["updatePosition"])
                .is_some_and(|(class, method)| {
                    let fields = compiled_method_field_names(class, method);
                    let calls = compiled_method_member_calls(class, method);
                    let has_owner = fields.iter().any(|field| field.to_ascii_lowercase().contains("owner"));
                    let has_x = fields.iter().any(|field| matches!(field.as_str(), "posX" | "field_70165_t"))
                        || calls.iter().any(|(_, name, _)| matches!(name.as_str(), "getX" | "func_70026_G"));
                    let has_y = fields.iter().any(|field| matches!(field.as_str(), "posY" | "field_70163_u"))
                        || calls.iter().any(|(_, name, _)| name == "getY");
                    let has_z = fields.iter().any(|field| matches!(field.as_str(), "posZ" | "field_70161_v"))
                        || calls.iter().any(|(_, name, _)| name == "getZ");
                    has_owner && has_x && has_y && has_z
                });

        let mode_tag = compiled_method_named(&hierarchy, &["getMode"])
            .and_then(|(class, method)| compiled_method_strings(class, method).into_iter()
                .find(|value| value.to_ascii_lowercase().contains("mode")));

        let simple_class = simple_java_class_name(&entity.class_name).to_owned();
        let registry_name = entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
            .trim().to_ascii_lowercase();
        if let Some(existing) = minion_rules.iter_mut().find(|rule| rule.registry_name == registry_name) {
            existing.owner_reactive |= owner_reactive;
            existing.max_health_reactive |= max_health_reactive;
            if existing.maximum_lives <= 1 && maximum_lives > 1 { existing.maximum_lives = maximum_lives; }
            if existing.initial_lives <= 1 && initial_lives > 1 { existing.initial_lives = initial_lives; }
            existing.follows_owner |= follows_owner;
            if existing.mode_tag.is_none() { existing.mode_tag = mode_tag; }
        } else {
            minion_rules.push(NativeOwnerReactiveMinionRule {
                registry_name,
                entity_class: simple_class,
                owner_reactive,
                max_health_reactive,
                maximum_lives,
                initial_lives,
                follows_owner,
                mode_tag,
                standby_mode: 0,
                reactive_mode: 1,
                target_mode: 2,
                genocide_mode: 3,
                pose_count: 0,
                attack_divisor: 0,
                attack_cooldown_millis: 0,
                attack_speed: 0.0,
                genocide_radius: 0.0,
                attack_damage_classes: Vec::new(),
            });
        }
    }

    for item in items {
        let item_registry_name = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase();
        if summon_rules.iter().any(|rule| rule.item_registry_name == item_registry_name) { continue; }
        let hierarchy = compiled_class_hierarchy(&item.class_name, class_files);
        if !compiled_hierarchy_implements(&hierarchy, "ISummon") { continue; }
        let Some((use_class, use_method)) = compiled_method_named(
            &hierarchy, &["func_77659_a", "onItemRightClick", "use", "useItem"]
        ) else {
            warnings.push(format!(
                "{} implements compiled ISummon but has no recoverable right-click method.",
                item.class_name
            ));
            continue;
        };
        let calls = compiled_method_member_calls(use_class, use_method);
        let has_owner = calls.iter().any(|(_, name, _)| {
            matches!(name.as_str(), "setOwner" | "setOwnerId")
        });
        let has_spawn = calls.iter().any(|(_, name, _)| {
            matches!(name.as_str(), "spawnEntity" | "func_72838_d" | "addFreshEntity")
        });
        if !has_owner || !has_spawn { continue; }

        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let spawned_class = instructions.iter().find_map(|instruction| {
            if instruction.opcode != 0xbb || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            use_class.class_name(index).map(simple_java_class_name).map(str::to_owned)
        });
        let Some(spawned_class) = spawned_class else { continue; };
        let Some(minion_index) = minion_rules.iter().position(|rule| rule.entity_class == spawned_class) else {
            continue;
        };

        let initial_lives = compiled_method_integer_argument(use_class, use_method, "setLives")
            .map(|value| value.max(0) as u32)
            .unwrap_or(minion_rules[minion_index].initial_lives)
            .min(minion_rules[minion_index].maximum_lives);
        let added_lives = compiled_method_integer_argument(use_class, use_method, "addLives")
            .map(|value| value.max(0) as u32)
            .unwrap_or(0)
            .min(minion_rules[minion_index].maximum_lives);
        let cooldown_millis = compiled_method_named(&hierarchy, &["getCooldown"])
            .and_then(|(class, method)| compiled_method_integer_return(class, method))
            .filter(|value| *value > 0)
            .map(|value| value as u64)
            .unwrap_or(5_000);
        let spawn_count = 1;
        minion_rules[minion_index].pose_count = minion_rules[minion_index].pose_count.max(spawn_count);
        summon_rules.push(NativeMinionSummonRule {
            item_registry_name,
            entity_registry_name: minion_rules[minion_index].registry_name.clone(),
            maximum_lives: minion_rules[minion_index].maximum_lives,
            initial_lives,
            added_lives,
            cooldown_millis,
            despawn_previous: calls.iter().any(|(_, name, _)| name == "despawnPrevious"),
            spawn_count,
            sets_pose: calls.iter().any(|(_, name, _)| name == "setPose"),
            tracks_item_stack: calls.iter().any(|(_, name, _)| name == "setTrackedItemStack"),
            sets_hand: calls.iter().any(|(_, name, _)| name == "setHand"),
            sets_last_slot: calls.iter().any(|(_, name, _)| name == "setLastSlot"),
        });
    }

    minion_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    minion_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    summon_rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    summon_rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    for rule in &minion_rules {
        if rule.owner_reactive && !summon_rules.iter().any(|summon| summon.entity_registry_name == rule.registry_name) {
            warnings.push(format!(
                "Owner-reactive minion '{}' was recovered, but no registered ISummon item creates it; owner UUID binding remains unavailable.",
                rule.registry_name
            ));
        }
    }
    warnings.sort();
    warnings.dedup();
    (minion_rules, summon_rules, warnings)
}

/// Recover multiple-life relay and mount routing contracts from registered entities.
pub fn discover_damage_redirect_rules(
    entities: &[NativeHeldItemReductionInput],
) -> (Vec<NativeDamageRedirectRule>, Vec<String>) {
    let mount_parent = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMultipleLivesMount\b"
    ).unwrap();
    let relay_interface = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIRelay\b"
    ).unwrap();
    let relay_parent = Regex::new(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityMultipleLivesRelay\s*<\s*([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    let relay_return = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$.]*)\s+getRelay\s*\(\s*\)"
    ).unwrap();
    let remove_one_life = Regex::new(r"(?is)\bremoveLives\s*\(\s*1\s*\)").unwrap();
    let life_depleted = Regex::new(r"(?is)\bgetLives\s*\(\s*\)\s*<=\s*0").unwrap();
    let discard = Regex::new(r"(?is)(?:func_70106_y|setDead|discard)\s*\(\s*\)").unwrap();
    let hit_missed = Regex::new(r"(?is)\b(?:setHitMissed|markMissed)\s*\(\s*\)").unwrap();
    let mut rules = Vec::new();
    let mut warnings = Vec::new();
    for entity in entities {
        let source = crate::source::java::strip_java_comments(&entity.source_text);
        if source.trim().is_empty() { continue; }
        let is_mount = mount_parent.is_match(&source);
        let is_relay = relay_interface.is_match(&source) || relay_parent.is_match(&source);
        if !is_mount && !is_relay { continue; }
        let methods = source_method_bodies(&source);
        let relay_target_class = relay_parent.captures(&source)
            .and_then(|capture| capture.get(1))
            .or_else(|| methods.iter().find(|(name, _)| name == "getRelay")
                .and_then(|_| relay_return.captures(&source).and_then(|capture| capture.get(1))))
            .map(|value| value.as_str().rsplit(['.', '/', '$']).next().unwrap_or(value.as_str()).to_owned());
        let driver_body = methods.iter().find(|(name, _)| name == "onDriverDamaged")
            .map(|(_, body)| body.as_str()).unwrap_or("");
        let driver_cancels_hit = hit_missed.is_match(driver_body);
        let driver_consumes_life = remove_one_life.is_match(driver_body)
            && life_depleted.is_match(driver_body) && discard.is_match(driver_body);
        let driver_maximum_lives = Regex::new(r"(?is)\bMAX_LIVES\s*=\s*(\d+)")
            .ok().and_then(|pattern| pattern.captures(&source))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .or_else(|| Regex::new(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{[^}]*\breturn\s+(\d+)\s*;")
                .ok().and_then(|pattern| pattern.captures(&source))
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok()))
            .filter(|value| *value > 0 && *value <= 128).unwrap_or(1);
        if is_relay && relay_target_class.is_none() {
            warnings.push(format!(
                "{} implements IRelay but its relay target class could not be recovered.",
                entity.class_name
            ));
        }
        if is_mount && !driver_body.trim().is_empty() && !driver_cancels_hit && !driver_consumes_life {
            warnings.push(format!(
                "{} overrides onDriverDamaged with behavior outside the currently recovered hit-cancel/life-consumption patterns.",
                entity.class_name
            ));
        }
        let relay_target_registry_name = relay_target_class.as_deref().and_then(|target_class| {
            entities.iter().find(|candidate| {
                candidate.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&candidate.class_name)
                    == target_class
            }).map(|candidate| candidate.registry_name.rsplit(':').next()
                .unwrap_or(&candidate.registry_name).trim().to_ascii_lowercase())
        });
        rules.push(NativeDamageRedirectRule {
            registry_name: entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name)
                .trim().to_ascii_lowercase(),
            entity_class: entity.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&entity.class_name).to_owned(),
            is_mount,
            is_relay,
            relay_target_class,
            relay_target_registry_name,
            driver_cancels_hit,
            driver_consumes_life,
            driver_maximum_lives,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// Recover IHotbarHit callbacks that retarget a player's owned summon minions
/// from the entity that just damaged them. Projectile shooter resolution is
/// preserved, as in the legacy EntityThrowable / EntityArrow callback.
pub fn discover_hotbar_minion_target_reactions(
    items: &[NativeHeldItemReductionInput],
    minions: &[NativeOwnerReactiveMinionRule],
) -> (Vec<NativeHotbarMinionTargetRule>, Vec<String>) {
    let hotbar_interface = Regex::new(r"(?is)\bimplements\b[^;{]*\bIHotbarHit\b").unwrap();
    let target_entity = Regex::new(r"(?is)\binstanceof\s+(Entity[A-Za-z0-9_$]*)").unwrap();
    let mode_tag = Regex::new(r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#).unwrap();
    let enum_decl = Regex::new(r"(?is)\benum\s+[A-Za-z_$][A-Za-z0-9_$]*Mode\s*\{([^}]*)\}").unwrap();
    let mut rules = Vec::new();
    let mut warnings = Vec::new();
    for item in items {
        let source = crate::source::java::strip_java_comments(
            &crate::native_lore::filter_legacy_registry_variant(&item.source_text, &item.registry_name)
                .unwrap_or_else(|| item.source_text.clone())
        );
        if !hotbar_interface.is_match(&source) { continue; }
        let callback = source_method_bodies(&source).into_iter()
            .find(|(name, _)| name == "hitReaction");
        let has_hit_reaction = Regex::new(r"(?is)\bhitReaction\s*\(")
            .unwrap().is_match(&source);
        if !has_hit_reaction {
            warnings.push(format!("{} implements IHotbarHit but its hitReaction callback could not be located.", item.class_name));
            continue;
        }
        let body = callback.as_ref().map(|(_, body)| body.as_str()).unwrap_or(&source);
        if !body.contains("getCurrentMinion") || !body.contains("setTarget") {
            warnings.push(format!("{} implements IHotbarHit but its callback is not a recovered minion target-selection hook.", item.class_name));
            continue;
        }
        let minion = target_entity.captures_iter(&body).filter_map(|capture| {
            let class_name = capture.get(1)?.as_str();
            minions.iter().find(|minion| minion.entity_class == class_name)
        }).next();
        let Some(minion) = minion else {
            warnings.push(format!("{} IHotbarHit target type does not match a recovered registered minion.", item.class_name));
            continue;
        };
        let item_methods = source_method_bodies(&source);
        let mode_getter = item_methods.iter().find(|(name, _)| name == "getMode")
            .map(|(_, getter)| getter.as_str()).unwrap_or(&source);
        let Some(tag) = mode_tag.captures(mode_getter).or_else(|| mode_tag.captures(&source))
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned()) else {
            warnings.push(format!("{} IHotbarHit mode check has no readable mode NBT tag.", item.class_name));
            continue;
        };
        let enum_constants = enum_decl.captures(&source)
            .and_then(|capture| capture.get(1)).map(|capture| capture.as_str().split([';', ','])
                .filter_map(|part| Regex::new(r"\b([A-Z][A-Z0-9_]*)\b").ok()?
                    .captures(part).and_then(|capture| capture.get(1))
                    .map(|capture| capture.as_str().to_owned()))
                .collect::<Vec<_>>()).unwrap_or_default();
        let reactive_mode = enum_constants.iter().position(|constant| constant == "REACTIVE")
            .map(|value| value as i32).unwrap_or(1);
        let throwable_owner = (
            (body.contains("EntityThrowable") || source.contains("EntityThrowable"))
                && (body.contains("func_85052_h") || body.contains("getThrower")
                    || source.contains("func_85052_h") || source.contains("getThrower"))
        );
        let arrow_owner = (
            (body.contains("EntityArrow") || source.contains("EntityArrow"))
                && (body.contains("field_70250_c") || body.contains("shootingEntity")
                    || source.contains("field_70250_c") || source.contains("shootingEntity"))
        );
        let fireball_owner = (
            ["EntityFireball", "EntityLargeFireball", "EntitySmallFireball", "EntityWitherSkull"]
                .iter().any(|kind| body.contains(kind) || source.contains(kind))
                && ["shootingEntity", "field_70235_a", "field_70234_an", "getShooter", "getOwner"]
                    .iter().any(|marker| body.contains(marker) || source.contains(marker))
        );
        let modern_projectile_owner = (
            (body.contains("Projectile") || source.contains("Projectile"))
                && (body.contains("getOwner") || source.contains("getOwner"))
        );
        let unwrap_projectile_owner =
            throwable_owner || arrow_owner || fireball_owner || modern_projectile_owner;
        if !unwrap_projectile_owner {
            warnings.push(format!("{} IHotbarHit does not expose a recognized projectile-shooter unwrap path.", item.class_name));
            continue;
        }
        rules.push(NativeHotbarMinionTargetRule {
            item_registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            minion_registry_name: minion.registry_name.clone(),
            mode_tag: tag,
            reactive_mode,
            unwrap_projectile_owner,
        });
    }
    rules.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    rules.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

/// Recover source-backed IHitReactive handlers whose effects can be represented
/// generically by the NeoForge runtime. Unsupported callback bodies are surfaced
/// as warnings instead of being silently treated as complete.
pub fn discover_max_attack_item_hit_reactions(
    items: &[NativeHeldItemReductionInput],
) -> (
    Vec<NativeProjectileWardHitReactionRule>,
    Vec<NativeCooldownAccelerationHitReactionRule>,
    Vec<String>,
) {
    let implements_hit_reactive = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIHitReactive\b"
    ).unwrap();
    let implements_hotbar_hit = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bIHotbarHit\b"
    ).unwrap();
    let implements_cooldown = Regex::new(
        r"(?is)\bimplements\b[^;{]*\bICooldown\b"
    ).unwrap();
    let class_parent = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    let projectile_bounds = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
    ).unwrap();
    let mode_tag_pattern = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let mode_value_pattern = Regex::new(
        r"(?is)\bgetMode\s*\(\s*stack\s*\)\s*==\s*(-?\d+)"
    ).unwrap();
    let paired_class_pattern = Regex::new(
        r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let cooldown_factor_pattern = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[^;]*\boriginalCD\s*\*\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)"
    ).unwrap();
    let cooldown_duration_pattern = Regex::new(
        r"(?is)\breturn\s+(\d+)\s*;"
    ).unwrap();
    let mut projectile_rules = Vec::new();
    let mut cooldown_rules = Vec::new();
    let mut warnings = Vec::new();

    // Build an input-independent ICooldown class closure from interface and base
    // class contracts. This also finds registered subclasses of ItemCooldown.
    let mut cooldown_classes = BTreeSet::from(["ItemCooldown".to_owned()]);
    for item in items {
        let source = crate::source::java::strip_java_comments(&item.source_text);
        if implements_cooldown.is_match(&source) {
            cooldown_classes.insert(item.class_name.rsplit(['.', '/', '$']).next()
                .unwrap_or(&item.class_name).to_owned());
        }
    }
    loop {
        let before = cooldown_classes.len();
        for item in items {
            let source = crate::source::java::strip_java_comments(&item.source_text);
            if let Some(parent) = class_parent.captures(&source).and_then(|capture| capture.get(1)) {
                let parent = parent.as_str().rsplit(['.', '/', '$']).next().unwrap_or(parent.as_str());
                if cooldown_classes.contains(parent) {
                    cooldown_classes.insert(item.class_name.rsplit(['.', '/', '$']).next()
                        .unwrap_or(&item.class_name).to_owned());
                }
            }
        }
        if cooldown_classes.len() == before { break; }
    }

    let mut cooldown_item_rules = Vec::new();
    for item in items {
        let class_name = item.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&item.class_name);
        if !cooldown_classes.contains(class_name) { continue; }
        let source = crate::source::java::strip_java_comments(&item.source_text);
        let methods = source_method_bodies(&source);
        let complex = methods.iter().find(|(name, _)| name == "hasSimpleCooldown")
            .is_some_and(|(_, body)| Regex::new(r"(?is)\breturn\s+false\s*;")
                .unwrap().is_match(body));
        let duration = if complex {
            Some(0)
        } else {
            methods.iter().find(|(name, _)| name == "getCooldown")
                .and_then(|(_, body)| cooldown_duration_pattern.captures(body))
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u64>().ok())
                .or(Some(5_000))
        };
        if let Some(cooldown_millis) = duration {
            cooldown_item_rules.push(NativeCooldownItemRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                cooldown_millis,
                complex_cooldown: complex,
            });
        }
    }
    cooldown_item_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    cooldown_item_rules.dedup_by(|left, right| left.registry_name == right.registry_name);

    for item in items {
        let filtered = crate::native_lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&filtered);
        if source.trim().is_empty() { continue; }
        let methods = source_method_bodies(&source);
        let is_hit_reactive = implements_hit_reactive.is_match(&source);
        let is_hotbar_hit = implements_hotbar_hit.is_match(&source);
        if !is_hit_reactive && !is_hotbar_hit { continue; }

        let hit_body = methods.iter().find(|(name, _)| name == "hitReaction")
            .map(|(_, body)| body.as_str());
        let mut recovered_any = false;
        if is_hit_reactive {
            if let Some(body) = hit_body {
                let projectile_helper = methods.iter().find(|(name, _)| name == "isProjectile")
                    .map(|(_, body)| body.as_str()).unwrap_or("");
                let removes_projectiles = (projectile_helper.contains("EntityThrowable")
                    || projectile_helper.contains("EntityArrow")
                    || projectile_helper.contains("EntityFireball")
                    || projectile_helper.contains("EntityShulkerBullet"))
                    && (body.contains("func_70106_y") || body.contains(".discard("))
                    && (body.contains("getEntities") || body.contains("func_72872_a"));
                if removes_projectiles {
                    let bounds = projectile_bounds.captures(body);
                    let mode_tag = methods.iter().find(|(name, _)| name == "getMode")
                        .and_then(|(_, getter)| mode_tag_pattern.captures(getter))
                        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
                    let required_mode = mode_value_pattern.captures(body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<i32>().ok());
                    let paired_class = methods.iter().find(|(name, _)| name == "isPaired")
                        .and_then(|(_, paired)| paired_class_pattern.captures(paired))
                        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned());
                    let paired_item = paired_class.as_deref().and_then(|class| {
                        items.iter().find(|candidate| {
                            candidate.class_name.rsplit(['.', '/', '$']).next().unwrap_or(&candidate.class_name) == class
                        })
                    });
                    let radii = bounds.and_then(|capture| Some((
                        capture.get(1)?.as_str().parse::<f64>().ok()?,
                        capture.get(2)?.as_str().parse::<f64>().ok()?,
                        capture.get(3)?.as_str().parse::<f64>().ok()?,
                    )));
                    if let (Some(mode_tag), Some(required_mode), Some(paired_item), Some((radius_x, radius_y, radius_z))) =
                        (mode_tag, required_mode, paired_item, radii)
                    {
                        if (radius_x.is_finite() && radius_y.is_finite() && radius_z.is_finite()
                            && radius_x > 0.0 && radius_y > 0.0 && radius_z > 0.0
                            && radius_x <= 256.0 && radius_y <= 256.0 && radius_z <= 256.0)
                            && (body.contains("OFF_HAND") || body.contains("getHeldItemOffhand") || body.contains("getOffhandItem"))
                            && body.contains("== stack")
                            && body.contains("isPaired")
                        {
                            projectile_rules.push(NativeProjectileWardHitReactionRule {
                                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                                    .trim().to_ascii_lowercase(),
                                paired_item_registry_name: paired_item.registry_name.rsplit(':').next()
                                    .unwrap_or(&paired_item.registry_name).trim().to_ascii_lowercase(),
                                mode_tag,
                                required_mode,
                                radius_x,
                                radius_y,
                                radius_z,
                            });
                            recovered_any = true;
                        }
                    }
                }

                // Recover the ICooldown "advance every hotbar cooldown" reaction:
                // the source derives the cooldown length from lastUse/bar progress,
                // then moves the timestamp backwards by a fixed fraction.
                let advances_cooldowns = body.contains("ICooldown")
                    && body.contains("getDurabilityForDisplay")
                    && body.contains("lastUse")
                    && (body.contains("putLong") || body.contains("func_74772_a"));
                if advances_cooldowns {
                    if let Some(factor) = cooldown_factor_pattern.captures(body)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0)
                    {
                        if !cooldown_item_rules.is_empty() {
                            cooldown_rules.push(NativeCooldownAccelerationHitReactionRule {
                                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                                    .trim().to_ascii_lowercase(),
                                acceleration_fraction: factor,
                                cooldown_items: cooldown_item_rules.clone(),
                            });
                            recovered_any = true;
                        }
                    }
                }
            }
            if !recovered_any {
                warnings.push(format!(
                    "{} implements IHitReactive, but its hitReaction is not a recognized generic projectile-ward or hotbar-cooldown callback.",
                    item.class_name
                ));
            }
        }
        if is_hotbar_hit {
            warnings.push(format!(
                "{} implements IHotbarHit; its callback requires owner/minion target state and remains unsupported by this adapter.",
                item.class_name
            ));
        }
    }
    projectile_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    projectile_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    cooldown_rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    cooldown_rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (projectile_rules, cooldown_rules, warnings)
}

/// Recover potion effects applied directly by registered melee item hit hooks.
/// This remains separate from max-health attacks because ordinary melee weapons
/// can apply effects without calling the converter's IMaxAttack API.
pub fn discover_melee_potion_effect_items(
    items: &[NativeHeldItemReductionInput],
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMeleePotionEffectRule> {
    let application = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addPotionEffect|addEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)\s*(?:,\s*(\d+)\s*)?"
    ).unwrap();
    let living_declaration = Regex::new(
        r"(?is)\b(?:EntityLivingBase|LivingEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).unwrap();
    let mut rules = Vec::new();
    for item in items {
        if item.source_text.trim().is_empty() { continue; }
        let variant_source = crate::native_lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let living_names = living_declaration.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if living_names.is_empty() { continue; }
        for (method_name, body) in source_method_bodies(&source) {
            if !is_legacy_hit_hook(&method_name) { continue; }
            if body.contains("dealTrueDamage") {
                let removals = Regex::new(
                    r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
                ).unwrap();
                for removal in removals.captures_iter(&body) {
                    let Some(receiver) = removal.get(1).map(|value| value.as_str()) else { continue; };
                    if !living_names.contains(receiver) { continue; }
                    let Some(field) = removal.get(2).map(|value| value.as_str()) else { continue; };
                    let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                    let level_pattern = Regex::new(&format!(
                        r"(?is)\b(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*1",
                        regex::escape(field)
                    ));
                    let Some(level_variable) = level_pattern.ok()
                        .and_then(|pattern| pattern.captures(&body))
                        .and_then(|capture| capture.get(1))
                        .map(|value| value.as_str().to_owned()) else { continue; };
                    let Some(call) = Regex::new(r"(?is)\bdealTrueDamage\s*\(").ok()
                        .and_then(|pattern| pattern.find(&body)) else { continue; };
                    let Some(open) = call.end().checked_sub(1) else { continue; };
                    let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
                    let arguments = crate::source::java::split_top_level(&arguments, ',');
                    let Some(amount) = arguments.get(2) else { continue; };
                    if !amount.contains(&level_variable) { continue; }
                    let Some(denominator) = Regex::new(
                        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
                    ).ok().and_then(|pattern| pattern.captures(amount))
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1000.0) else { continue; };
                    rules.push(NativeMeleePotionEffectRule {
                        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                            .trim().to_ascii_lowercase(),
                        effect_registry_name: effect_registry_name.clone(),
                        duration_ticks: 0,
                        amplifier: 0,
                        consumes_effect: true,
                        true_damage_per_effect_level: Some(1.0 / denominator),
                    });
                }
            }
            for capture in application.captures_iter(&body) {
                let Some(receiver) = capture.get(1).map(|value| value.as_str()) else { continue; };
                if !living_names.contains(receiver) { continue; }
                let Some(field) = capture.get(2).map(|value| value.as_str()) else { continue; };
                let Some(effect_registry_name) = effect_fields.get(field) else { continue; };
                let Some(duration_ticks) = capture.get(3).and_then(|value| value.as_str().parse::<u32>().ok()) else { continue; };
                let amplifier = capture.get(4)
                    .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
                if duration_ticks == 0 || duration_ticks > 20 * 60 * 60 * 24 {
                    continue;
                }
                rules.push(NativeMeleePotionEffectRule {
                    registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                        .trim().to_ascii_lowercase(),
                    effect_registry_name: effect_registry_name.clone(),
                    duration_ticks,
                    amplifier: amplifier.min(255),
                    consumes_effect: false,
                    true_damage_per_effect_level: None,
                });
            }
        }
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name)
        .then(left.effect_registry_name.cmp(&right.effect_registry_name)));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name
        && left.effect_registry_name == right.effect_registry_name);
    rules
}

/// Read a color/variant-specific max-health percentage and health threshold
/// from the filtered tooltip text. The values are generic and can drive any
/// source-discovered weapon action that has this tooltip convention.
fn source_tooltip_max_health_attack_profile(
    variant_source: &str,
) -> Option<(f32, NativeMaxHealthAttackHealthConditions)> {
    let damage_percent = Regex::new(
        r"(?is)Deal\s+(\d+(?:\.\d+)?)\s*%\s+Max\s+Health\s+Damage"
    ).ok()?.captures(variant_source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 500.0)?;
    let mut conditions = NativeMaxHealthAttackHealthConditions::default();
    let patterns = [
        (r"(?is)While\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Life", 0u8),
        (r"(?is)While\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Life", 1u8),
        (r"(?is)To\s+Targets\s+Above\s+(\d+(?:\.\d+)?)\s*%\s+Health", 2u8),
        (r"(?is)To\s+Targets\s+Below\s+(\d+(?:\.\d+)?)\s*%\s+Health", 3u8),
    ];
    for (pattern, kind) in patterns {
        if let Some(value) = Regex::new(pattern).ok()?.captures(variant_source)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
        {
            let fraction = value / 100.0;
            match kind {
                0 => conditions.attacker_health_min_fraction = Some(fraction),
                1 => conditions.attacker_health_max_fraction = Some(fraction),
                2 => conditions.target_health_min_fraction = Some(fraction),
                3 => conditions.target_health_max_fraction = Some(fraction),
                _ => {}
            }
        }
    }
    Some((damage_percent, conditions))
}

fn source_right_click_effect_level_profile(
    source: &str,
    damage_source: &str,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<(String, i32, i32, u32)> {
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.find(damage_source)?;
    let open = damage_call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let multiplier_expression = arguments.get(3)?.trim();
    let variable = Regex::new(
        r"(?is)^(?:\(\s*(?:float|double|int)\s*\)\s*)?([A-Za-z_$][A-Za-z0-9_$]*)$"
    ).ok()?.captures(multiplier_expression)?.get(1)?.as_str().to_owned();

    let field_assignment = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70660_b|getActivePotionEffect|getEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:func_76458_c|getAmplifier)\s*\(\s*\)\s*\+\s*(\d+)",
        regex::escape(&variable)
    )).ok()?;
    let assignment = field_assignment.captures(source)?;
    let field = assignment.get(1)?.as_str();
    let offset = assignment.get(2)?.as_str().parse::<i32>().ok()
        .filter(|value| (-32..=32).contains(value))?;
    let effect_id = effect_registry_names.get(field)?.clone();

    let initial_level = Regex::new(&format!(
        r"(?is)\b(?:int|Integer)\s+{}\s*=\s*(\d+)\s*;",
        regex::escape(&variable)
    )).ok()?.captures(source)?
        .get(1)?.as_str().parse::<i32>().ok()
        .filter(|value| (0..=255).contains(value))?;

    let effect_check = Regex::new(&format!(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70644_a|isPotionActive|hasEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)",
        regex::escape(field)
    )).ok()?;
    if !effect_check.is_match(source) { return None; }

    let effect_apply = Regex::new(&format!(
        r"(?is)\bnew\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)\s*,\s*{}\s*\)",
        regex::escape(field), regex::escape(&variable)
    )).ok()?;
    let duration = effect_apply.captures(source)?.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| (1..=72_000).contains(value))?;
    Some((effect_id, offset, initial_level, duration))
}

fn source_right_click_max_health_rule(
    item: &NativeHeldItemReductionInput,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    let trace_pattern = Regex::new(r"(?is)\b(?:standardFXTrace|entityTrace)\s*\(").ok()?;
    let trace = trace_pattern.find(use_body)?;
    let open = trace.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let damage_source = if Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?.is_match(use_body) {
        use_body.as_str()
    } else {
        let helper_name = Regex::new(
            r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
        ).ok()?.captures_iter(use_body).find_map(|capture| {
            let name = capture.get(1)?.as_str();
            methods.iter().any(|(method, body)| {
                method == name && Regex::new(r"(?is)\bdealMaxHealth\s*\(")
                    .is_ok_and(|pattern| pattern.is_match(body))
            }).then_some(name)
        })?;
        methods.iter().find(|(name, _)| name == helper_name)?.1.as_str()
    };

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    for call in damage_call.find_iter(damage_source) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(damage_source, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        if divisor.is_some() { break; }
    }
    let divisor = divisor?;
    let target_effect_count_multiplier = source_max_health_attack_uses_target_effect_count(damage_source);
    let effect_level_profile = source_right_click_effect_level_profile(
        &source, damage_source, effect_registry_names
    );

    let mode_tag = source_stack_boolean_tag(&source, use_body);
    let require_bar_hidden = Regex::new(
        r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
    ).ok()?.is_match(use_body);
    let required_stack_boolean_value = mode_tag.as_ref().and_then(|_| {
        let negated = Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        let positive = Regex::new(
            r"(?is)(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
        ).ok()?;
        if negated.is_match(use_body) { Some(false) }
        else if positive.is_match(use_body) { Some(true) }
        else { None }
    });

    // Match call sites independently. A greedy argument pattern can consume
    // several adjacent calls in a condition or statement and skip the actual
    // helper which builds the chained-target search volume.
    let chain_helper = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?.captures_iter(use_body).find_map(|capture| {
        let name = capture.get(1)?.as_str();
        methods.iter().any(|(method, body)| {
            method == name && Regex::new(r"(?is)func_177982_a|inflate\s*\(")
                .is_ok_and(|pattern| pattern.is_match(body))
        }).then_some(name)
    });
    let (chain_extra_targets, chain_radius) = if let Some(helper) = chain_helper {
        let body = methods.iter().find(|(name, _)| name == helper)?.1.as_str();
        let count = Regex::new(r"(?is)<\s*(\d+)\s*;\s*\+\+")
            .ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 32)?;
        let radius = Regex::new(
            r"(?is)func_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
        ).ok()?.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)
            .unwrap_or(10.0);
        (count, radius)
    } else {
        (0, 0.0)
    };

    let cooldown_millis = Regex::new(
        r"(?is)\bprotected\s+int\s+getCooldown\s*\(\s*\)\s*\{"
    ).ok()?.captures(&source).and_then(|capture| {
        let full = capture.get(0)?;
        let open = full.end().checked_sub(1)?;
        let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
        Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(&body)?.get(1)?.as_str().parse::<u32>().ok()
    }).unwrap_or(0);
    let cooldown_ticks = cooldown_millis.saturating_add(49) / 50;
    let lives_pattern = Regex::new(r"(?is)\btakeawayNumLives\s*\(\s*(\d+)\s*\)").ok()?;
    let target_lives_to_remove = [use_body.as_str(), damage_source].into_iter()
        .find_map(|body| lives_pattern.captures_iter(body).last()
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=100).contains(value)));
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if effect_level_profile.is_some() {
        (divisor, 1.0)
    } else if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks,
        target_effect_count_multiplier,
        required_stack_boolean_tag: mode_tag,
        required_stack_boolean_value,
        chain_extra_targets,
        chain_radius,
        require_not_sneaking: use_body.contains("func_70093_af") || use_body.contains("isShiftKeyDown"),
        require_block_target: false,
        require_bar_hidden,
        area_radius: 0.0,
        target_effect: effect_level_profile.as_ref().map(|profile| profile.0.clone()),
        effect_level_offset: effect_level_profile.as_ref().map(|profile| profile.1),
        effect_base_level: effect_level_profile.as_ref().map(|profile| profile.2),
        apply_target_effect_duration: effect_level_profile.as_ref().map(|profile| profile.3),
        apply_effect_level_from_multiplier: effect_level_profile.is_some(),
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove,
    })
}


fn compact_legacy_identifier(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .map(|ch| ch.to_ascii_lowercase()).collect()
}

fn legacy_vanilla_block_registry_id(field: &str) -> Option<&'static str> {
    match field {
        "field_150482_ag" | "DIAMOND_ORE" => Some("diamond_ore"),
        "field_150412_bA" | "EMERALD_ORE" => Some("emerald_ore"),
        "field_150449_bY" | "QUARTZ_ORE" => Some("nether_quartz_ore"),
        "field_150366_p" | "IRON_ORE" => Some("iron_ore"),
        "field_150450_ax" | "field_150439_ay" | "REDSTONE_ORE" | "LIT_REDSTONE_ORE" => Some("redstone_ore"),
        _ => None,
    }
}

/// Recover tool-specific extra drops from legacy global harvest event handlers.
/// Item/tool/block IDs, random chance and stack quantity are extracted from the
/// handler; the algorithm does not depend on a particular mod's names.
pub fn discover_mining_bonus_drops(
    roots: &[PathBuf],
    registered_items: &[NativeHeldItemReductionInput],
) -> Vec<NativeMiningBonusDropRule> {
    let Ok(drop_pattern) = Regex::new(
        r"(?is)\bgetDrops\s*\(\s*\)\s*\.add\s*\(\s*new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(tool_pattern) = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(chance_pattern) = Regex::new(
        r"(?is)\bnextInt\s*\(\s*(\d+)\s*\)\s*==\s*(\d+)"
    ) else { return Vec::new(); };
    let Ok(block_pattern) = Regex::new(
        r"(?is)\bgetState\s*\(\s*\)\s*\.\s*(?:func_177230_c|getBlock)\s*\(\s*\)\s*(==|!=)\s*Blocks\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ) else { return Vec::new(); };
    let Ok(quantity_pattern) = Regex::new(
        r"(?is)new\s+ItemStack\s*\(\s*ItemInit\.[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(\d+)"
    ) else { return Vec::new(); };

    let resolve_item = |field: &str| -> Option<String> {
        let key = compact_legacy_identifier(field);
        registered_items.iter()
            .find(|item| {
                let registry_path = item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name);
                compact_legacy_identifier(registry_path) == key
                    || compact_legacy_identifier(item.class_name.strip_prefix("Item").unwrap_or(&item.class_name)) == key
            })
            .map(|item| item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).to_owned())
    };

    let mut rules = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !source.contains("HarvestDropsEvent") { continue; }
            let source = crate::source::java::strip_java_comments(&source);

            for (_method_name, body) in source_method_bodies(&source) {
                if !body.contains("getDrops") { continue; }
                let drops = drop_pattern.captures_iter(&body).collect::<Vec<_>>();
                for (index, drop_match) in drops.iter().enumerate() {
                    let Some(drop_field) = drop_match.get(1).map(|value| value.as_str()) else { continue; };
                    let Some(drop_id) = resolve_item(drop_field) else { continue; };
                    let Some(drop_match_text) = drop_match.get(0).map(|value| value.as_str()) else { continue; };
                    let Some(drop_start) = drop_match.get(0).map(|value| value.start()) else { continue; };
                    let previous_drop_end = if index == 0 { 0 } else {
                        drops[index - 1].get(0).map(|value| value.end()).unwrap_or(0)
                    };
                    let segment = &body[previous_drop_end.min(drop_start)..drop_start];

                    let Some(tool_field) = tool_pattern.captures_iter(segment)
                        .last().and_then(|capture| capture.get(1))
                        .map(|value| value.as_str()) else { continue; };
                    let Some(tool_id) = resolve_item(tool_field) else { continue; };

                    let Some((denominator, numerator)) = chance_pattern.captures_iter(segment)
                        .last().and_then(|capture| {
                            let denominator = capture.get(1)?.as_str().parse::<u32>().ok()?;
                            let numerator = capture.get(2)?.as_str().parse::<u32>().ok()?;
                            (denominator > 0 && numerator < denominator).then_some((denominator, numerator))
                        }) else { continue; };

                    let mut block_names = block_pattern.captures_iter(segment)
                        .filter_map(|capture| {
                            if capture.get(1)?.as_str() != "==" { return None; }
                            legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                .map(|name| format!("minecraft:{name}"))
                        })
                        .collect::<Vec<_>>();
                    // A final else branch often represents the complement of
                    // explicit != block exclusions (such as normal and lit ore).
                    if block_names.is_empty() {
                        block_names = block_pattern.captures_iter(&body[..drop_start])
                            .filter_map(|capture| {
                                if capture.get(1)?.as_str() != "!=" { return None; }
                                legacy_vanilla_block_registry_id(capture.get(2)?.as_str())
                                    .map(|name| format!("minecraft:{name}"))
                            })
                            .collect::<Vec<_>>();
                    }
                    block_names.sort();
                    block_names.dedup();
                    if block_names.is_empty() { continue; }

                    let quantity = quantity_pattern.captures(drop_match_text)
                        .and_then(|capture| capture.get(1))
                        .and_then(|value| value.as_str().parse::<u32>().ok())
                        .filter(|value| *value > 0)
                        .unwrap_or(1);

                    rules.push(NativeMiningBonusDropRule {
                        tool_registry_name: tool_id,
                        block_registry_names: block_names,
                        drop_registry_name: drop_id,
                        chance_denominator: denominator,
                        chance_numerator: numerator,
                        quantity,
                    });
                }
            }
        }
    }
    rules.sort_by(|left, right| {
        left.tool_registry_name.cmp(&right.tool_registry_name)
            .then_with(|| left.drop_registry_name.cmp(&right.drop_registry_name))
            .then_with(|| left.block_registry_names.cmp(&right.block_registry_names))
    });
    rules.dedup_by(|left, right| {
        left.tool_registry_name == right.tool_registry_name
            && left.drop_registry_name == right.drop_registry_name
            && left.block_registry_names == right.block_registry_names
    });
    rules
}

/// Recover direct and chained potion-scaled max-health attacks from legacy use
/// handlers. Chain target limits and stack mode gates remain portable rule data.
pub fn discover_right_click_max_health_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickMaxHealthRule> {
    discover_right_click_max_health_items_with_effects(items, &BTreeMap::new())
}


/// Recover compiled right-click selection shots from their control flow, range,
/// cooldown, damage call, NBT group key, and regex constants.
pub fn discover_compiled_sniper_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = Vec::new();
    for item in items {
        let class_key = item.class_name.rsplit(|ch| ch == '/' || ch == '.')
            .next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(class_key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let member_calls = instructions.iter().filter_map(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index)
        }).collect::<Vec<_>>();
        let calls = member_calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_selection_trace = member_calls.iter().any(|(_, name, descriptor)| {
            name == "standardFXTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains('I')
        });
        let has_regex_filter = calls.contains("regexMatch");
        let has_max_health_damage = member_calls.iter().any(|(_, name, descriptor)| {
            name == "dealMaxHealth" && descriptor.contains("IF")
        });
        let group_tag = class.constant_pool.iter().enumerate().find_map(|(index, _)| {
            class.string_constant(index as u16)
                .filter(|value| *value == "characters_data")
                .map(str::to_owned)
        });
        let has_life_target = calls.contains("takeawayNumLives");
        let life_call = instructions.iter().enumerate().find(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "takeawayNumLives" && descriptor.contains('I')
            })
        });
        let target_lives_to_remove = life_call.and_then(|(index, _)| {
            instructions[..index].iter().rev().take(8)
                .find_map(|instruction| compiled_attack_integer(&class, instruction))
        }).and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=100).contains(value));
        if !(has_selection_trace && has_regex_filter && has_max_health_damage && has_life_target
            && group_tag.is_some() && target_lives_to_remove.is_some()) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, _)| name == "standardFXTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(10)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=4096).contains(value));
        let Some(range) = range else { continue; };

        let damage_index = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                name == "dealMaxHealth" && descriptor.contains("IF")
            })
        });
        let Some(damage_index) = damage_index else { continue; };
        let divisor = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let multiplier = instructions[..damage_index].iter().rev().take(14)
            .find_map(|instruction| compiled_attack_float(&class, instruction))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        let (Some(divisor), Some(multiplier)) = (divisor, multiplier) else { continue; };

        let mut patterns = class.constant_pool.iter().enumerate().filter_map(|(index, _)| {
            class.string_constant(index as u16).filter(|value| {
                let chars = value.trim_start_matches('[').trim_end_matches(']');
                value.starts_with('[') && value.ends_with(']')
                    && chars.contains('-') && chars.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
            }).map(str::to_owned)
        }).collect::<Vec<_>>();
        patterns.dedup();
        if patterns.len() != 4 { continue; }

        let cooldown_millis = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| compiled_attack_integer(&class, instruction))
            })
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0);
        let Some(cooldown_millis) = cooldown_millis else { continue; };

        // The cooldown base's display predicate is explicitly consulted in the
        // use hook, so the shot must wait until that bar is hidden.
        let require_bar_hidden = calls.contains("showDurabilityBar");
        rules.push(NativeRightClickMaxHealthRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            damage_multiplier: multiplier,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: range as f32,
            cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 0,
            chain_radius: 0.0,
            require_not_sneaking: false,
            require_block_target: false,
            require_bar_hidden,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: group_tag,
            name_prefix_patterns: patterns,
            target_lives_to_remove,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_max_health_items_with_effects(
    items: &[NativeHeldItemReductionInput],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeRightClickMaxHealthRule> {
    let mut rules = items.iter()
        .filter_map(|item| source_right_click_max_health_rule(item, effect_registry_names))
        .collect::<Vec<_>>();
    rules.extend(items.iter().filter_map(source_right_click_block_area_rule));
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_right_click_block_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickMaxHealthRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;
    if !use_body.contains("showDurabilityBar") {
        return None;
    }
    let ray_helper = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*worldIn\s*,\s*playerIn\s*,\s*true\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned())
        .or_else(|| {
            Regex::new(r"(?is)\b(func_77621_a|getPlayerPOVHitResult)\s*\(").ok()?
                .captures(use_body).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        })?;
    let ray_body = methods.iter().find(|(name, _)| name == &ray_helper)?.1.as_str();
    let range = Regex::new(
        r"(?is)\bdouble\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*\(double\)\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(ray_body).and_then(|capture| capture.get(1))
        .and_then(|capture| capture.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4096.0)?;
    if !Regex::new(r"(?is)(?:Type\s*\.\s*BLOCK|HitResult\s*\.\s*Type\s*\.\s*BLOCK)")
        .ok()?.is_match(use_body) {
        return None;
    }
    let radius = Regex::new(
        r"(?is)\bfunc_177982_a\s*\(\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*,\s*-\s*(\d+)\s*\)"
    ).ok()?.captures(use_body).and_then(|capture| {
        let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
        let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
        let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
        ((x - y).abs() < 0.0001 && (x - z).abs() < 0.0001).then_some(x)
    }).or_else(|| {
        Regex::new(r"(?is)\.inflate\s*\(\s*(\d+(?:\.\d+)?)[fFdD]?")
            .ok()?.captures(use_body).and_then(|capture| capture.get(1))
            .and_then(|capture| capture.as_str().parse::<f32>().ok())
    }).filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)?;
    if !Regex::new(r"(?is)\bnew\s+AxisAlignedBB\b|\bAABB\b").ok()?.is_match(use_body)
        || !Regex::new(r"(?is)\bfor\s*\(\s*(?:EntityLivingBase|LivingEntity)\s+")
            .ok()?.is_match(use_body) {
        return None;
    }
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(use_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    let cooldown_seconds = methods.iter().find(|(name, _)| name == "showDurabilityBar")
        .and_then(|(_, body)| Regex::new(
            r"(?is)TimeUnit\s*\.\s*SECONDS\s*\.\s*toMillis\s*\(\s*(\d+)L?\s*\)"
        ).ok()?.captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    let (tooltip_percent, health_conditions) =
        source_tooltip_max_health_attack_profile(&source)
            .unwrap_or((0.0, NativeMaxHealthAttackHealthConditions::default()));
    let (divisor, damage_multiplier) = if tooltip_percent > 0.0 {
        (100, tooltip_percent)
    } else {
        (divisor, 1.0)
    };
    Some(NativeRightClickMaxHealthRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        divisor,
        damage_multiplier,
        health_conditions,
        range,
        cooldown_ticks: cooldown_seconds.saturating_mul(20),
        target_effect_count_multiplier: false,
        required_stack_boolean_tag: None,
        required_stack_boolean_value: None,
        chain_extra_targets: 0,
        chain_radius: 0.0,
        require_not_sneaking: false,
        require_block_target: true,
        require_bar_hidden: Regex::new(
            r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
        ).ok()?.is_match(use_body),
        area_radius: radius,
        target_effect: None,
        effect_level_offset: None,
        effect_base_level: None,
        apply_target_effect_duration: None,
        apply_effect_level_from_multiplier: false,
        name_prefix_group_tag: None,
        name_prefix_patterns: Vec::new(),
        target_lives_to_remove: None,
    })
}

fn source_phantom_blade_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativePhantomBladeRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut divisor = None;
    let mut effect_count_variable = None;
    for call in damage_call.find_iter(use_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        divisor = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        effect_count_variable = arguments.get(3).and_then(|value| {
            Regex::new(r"(?is)\(\s*float\s*\)\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*size\s*\(\s*\)")
                .ok()?.captures(value).and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned())
        });
        if divisor.is_some() && effect_count_variable.is_some() { break; }
    }
    let divisor = divisor?;
    let effect_count_variable = effect_count_variable?;
    let list_declaration = Regex::new(&format!(
        r"(?is)\bList\s*<\s*PotionEffect\s*>\s*{}\s*=\s*new\s+ArrayList",
        regex::escape(&effect_count_variable)
    )).ok()?;
    let effect_iteration = Regex::new(r"(?is)\bfor\s*\(\s*PotionEffect\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:").ok()?;
    let negative_effect = Regex::new(r"(?is)(?:isBadEffect|negativeLostEffect|func_76398_f)\s*\(").ok()?;
    let effect_transfer = Regex::new(r"(?is)(?:addPotionEffect|addEffect|func_70690_d)\s*\(").ok()?;
    let player_teleport = Regex::new(r"(?is)(?:func_70634_a|teleportTo|teleportTowards)\s*\(").ok()?;
    if !list_declaration.is_match(use_body)
        || !effect_iteration.is_match(use_body)
        || !negative_effect.is_match(use_body)
        || !effect_transfer.is_match(use_body)
        || !player_teleport.is_match(use_body)
    {
        return None;
    }

    let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()?
            .captures(body)?.get(1)?.as_str().parse::<u32>().ok())
        .unwrap_or(0);
    Some(NativePhantomBladeRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        damage_divisor: divisor,
    })
}

/// Recover entity-targeted teleport-and-effect-transfer abilities from a use
/// hook. All values are read from source; the generated adapter is not item-name keyed.
pub fn discover_phantom_blade_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativePhantomBladeRule> {
    let mut rules = items.iter().filter_map(source_phantom_blade_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Recover player-targeted true-damage ray attacks from legacy right-click
/// handlers. The registry id, range, damage multiplier and cooldown are data.
fn source_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeRightClickTrueDamageRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, use_body) = methods.iter()
        .find(|(name, _)| is_legacy_item_use_hook(name))?;

    // The multiversal strike traces a living target and creates a player-copy
    // ghost; the tooltip supplies the true-damage fraction used by that strike.
    let trace_call = Regex::new(r"(?is)\bcomplexTrace\s*\(").ok()?.find(use_body)?;
    let trace_open = trace_call.end().checked_sub(1)?;
    let (trace_args, _) = crate::source::java::extract_balanced(use_body, trace_open, '(', ')').ok()?;
    let trace_args = crate::source::java::split_top_level(&trace_args, ',');
    let range = trace_args.get(2)?.trim()
        .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()?;
    if !range.is_finite() || range <= 0.0 || range > 4096.0 { return None; }

    let lower_use = use_body.to_ascii_lowercase();
    if !Regex::new(r"(?is)\bnew\s+[A-Za-z_$][A-Za-z0-9_$.]*ghost\s*\(").ok()?.is_match(&lower_use)
        || !lower_use.contains("setcopied") {
        return None;
    }
    let ghost_entity_class_name = Regex::new(
        r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*ghost)\s*\("
    ).ok()?.captures(use_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())?;
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures(&source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;
    let cooldown_millis = methods.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|(_, body)| Regex::new(r"(?is)\breturn\s+(\d+)\s*;").ok()
            .and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok()))
        .unwrap_or(0);
    let tolerance = trace_args.last()
        .and_then(|value| value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D')).parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)
        .unwrap_or(0.3);

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: tolerance,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name: Some(ghost_entity_class_name),
        ghost_entity_registry_name: None,
    })
}

fn compiled_multiversal_ghost_strike_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeRightClickTrueDamageRule> {
    let simple_name = item.class_name.rsplit(['/', '.']).next().unwrap_or(&item.class_name);
    let path = class_files.get(simple_name).or_else(|| {
        class_files.iter().find(|(name, path)| {
            name.rsplit(['/', '.']).next() == Some(simple_name)
                || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple_name)
        }).map(|(_, path)| path)
    })?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;
    let use_method = class.methods.iter()
        .find(|method| is_legacy_item_use_hook(&method.name))?;
    let use_code = use_method.code.as_ref()?;
    let instructions = decode_instructions(&use_code.code).ok()?;

    let mut trace_index = None;
    let mut creates_ghost = false;
    let mut ghost_entity_class_name = None;
    let mut copies_player = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
            let class_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some(name) = class.class_name(class_index) {
                let simple = name.rsplit('/').next().unwrap_or(&name);
                if simple.to_ascii_lowercase().contains("multiverseghost") {
                    creates_ghost = true;
                    ghost_entity_class_name = Some(simple.to_owned());
                }
            }
        }
        if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) && instruction.operands.len() >= 2 {
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if let Some((_, name, _)) = class.member_reference(reference) {
                if name == "complexTrace" { trace_index = Some(index); }
                if name.to_ascii_lowercase().contains("setcopied") { copies_player = true; }
            }
        }
    }
    if trace_index.is_none() || !creates_ghost || !copies_player {
        return None;
    }

    // The range is the first non-flag integer passed after the world and player
    // arguments. Search only the argument-loading window immediately before the
    // trace invocation, ignoring the trailing 0/1 boolean and enum constants.
    let trace_index = trace_index?;
    let range = instructions[..trace_index].iter().rev().take(24)
        .filter_map(|instruction| compiled_attack_integer(&class, instruction))
        .find(|value| (4..=4096).contains(value))? as f32;

    let mut cooldown_millis = class.methods.iter()
        .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
        .and_then(|method| method.code.as_ref())
        .and_then(|code| decode_instructions(&code.code).ok())
        .and_then(|instructions| instructions.iter().rev()
            .find_map(|instruction| compiled_attack_integer(&class, instruction)))
        .filter(|value| *value > 0)
        .map(|value| value as u32);
    if cooldown_millis.is_none() {
        let mut parent_name = class.super_name().map(str::to_owned);
        let mut visited = BTreeSet::new();
        for _ in 0..12 {
            let Some(name) = parent_name.take() else { break; };
            if !visited.insert(name.clone()) { break; }
            let simple = name.rsplit('/').next().unwrap_or(&name);
            let Some(parent_path) = class_files.iter().find(|(key, path)| {
                *key == &name
                    || key.rsplit('/').next() == Some(simple)
                    || path.file_stem().and_then(|stem| stem.to_str()) == Some(simple)
            }).map(|(_, path)| path) else { break; };
            let Ok(parent_bytes) = fs::read(parent_path) else { break; };
            let Ok(parent) = ClassFile::parse(&parent_bytes) else { break; };
            cooldown_millis = parent.methods.iter()
                .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
                .and_then(|method| method.code.as_ref())
                .and_then(|code| decode_instructions(&code.code).ok())
                .and_then(|instructions| instructions.iter().rev()
                    .find_map(|instruction| compiled_attack_integer(&parent, instruction)))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            if cooldown_millis.is_some() { break; }
            parent_name = parent.super_name().map(str::to_owned);
        }
    }
    let cooldown_millis = cooldown_millis.unwrap_or(0);

    let all_strings = class.methods.iter()
        .flat_map(|method| compiled_method_strings(&class, method))
        .collect::<Vec<_>>();
    let percent = Regex::new(
        r"(?is)(\d+(?:\.\d+)?)\s*%\s*(?:of\s*)?(?:the\s*)?(?:target(?:'s)?\s*)?(?:max(?:imum)?\s*)?health\s+true\s+damage"
    ).ok()?.captures_iter(&all_strings.join("\n"))
        .find_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)?;

    Some(NativeRightClickTrueDamageRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        max_health_multiplier: percent / 100.0,
        range,
        ray_tolerance: 0.3,
        cooldown_ticks: cooldown_millis.saturating_add(49) / 50,
        target_players_only: false,
        track_players_while_held: false,
        ghost_entity_class_name,
        ghost_entity_registry_name: None,
    })
}

fn compiled_method_member_calls(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Vec<(String, String, String)> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
            || instruction.operands.len() < 2 { return None; }
        class.member_reference(u16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]))
    }).collect()
}

/// Recognize the low-health execute as a complete secondary ability from its
/// method shape. It is deliberately not inferred from an item name or tooltip:
/// the legacy class must trace living targets, gate on the offhand, teleport,
/// heal, and invoke current-health true damage in the same right-click hook.
pub fn discover_hyper_knuckle_execute_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeHyperKnuckleExecuteRule> {
    let mut rules = Vec::new();
    for item in items {
        let key = item.class_name.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(&item.class_name);
        let Some(path) = class_files.get(key) else { continue; };
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(use_method) = class.methods.iter().find(|method| is_legacy_item_use_hook(&method.name)) else {
            continue;
        };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let calls = compiled_method_member_calls(&class, use_method);
        let call_names = calls.iter().map(|(_, name, _)| name.as_str()).collect::<BTreeSet<_>>();
        let has_entity_trace = calls.iter().any(|(owner, name, descriptor)| {
            name == "entityTrace" && descriptor.contains("EntityLivingBase")
                && descriptor.contains("I") && owner.contains("Item")
        });
        let has_true_damage = call_names.contains("dealTrueDamage");
        let has_current_health_damage = call_names.contains("func_110143_aJ")
            || call_names.contains("getHealth");
        let has_max_health_gate = call_names.contains("func_110138_aP")
            || call_names.contains("getMaxHealth");
        let has_teleport = call_names.contains("func_70634_a")
            || call_names.contains("setPositionAndUpdate")
            || call_names.contains("teleportTo");
        let has_full_heal = call_names.contains("func_70691_i") || call_names.contains("heal");
        let offhand_gate = calls.iter().any(|(owner, name, descriptor)| {
            matches!(name.as_str(), "func_184592_cb" | "getOffhandItem")
                || (name == "func_184586_b" && descriptor.contains("EnumHand"))
                || (owner.ends_with("EntityLivingBase") && name.contains("Offhand"))
        });
        let main_hand_gate = class.constant_pool.iter().enumerate().any(|(index, entry)| {
            matches!(entry, Some(crate::bytecode::ConstantPoolEntry::Fieldref { .. }))
                && class.member_reference(index as u16).is_some_and(|(owner, name, _)| {
                    owner.ends_with("EnumHand") && name == "MAIN_HAND"
                })
        });
        let has_damage_math = instructions.iter().any(|instruction| instruction.opcode == 0x6a)
            && instructions.iter().any(|instruction| {
                (instruction.opcode == 0x0d
                    || compiled_attack_float(&class, instruction).is_some_and(|value| (value - 2.0).abs() < 0.0001))
            });
        let has_threshold_division = instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x6c | 0x6e)
        }) && instructions.iter().any(|instruction| {
            compiled_attack_float(&class, instruction)
                .is_some_and(|value| (value - 3.0).abs() < 0.0001)
        });
        if !(has_entity_trace && has_true_damage && has_current_health_damage
            && has_max_health_gate && has_teleport && has_full_heal && offhand_gate
            && main_hand_gate && has_damage_math && has_threshold_division) {
            continue;
        }

        let trace_index = instructions.iter().position(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "entityTrace")
        });
        let Some(trace_index) = trace_index else { continue; };
        let range = instructions[..trace_index].iter().rev().take(8)
            .find_map(|instruction| compiled_attack_integer(&class, instruction))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=128).contains(value));
        let Some(range) = range else { continue; };

        let member = |instruction: &crate::bytecode::Instruction| {
            if instruction.operands.len() < 2 { return None; }
            class.member_reference(u16::from_be_bytes([
                instruction.operands[0], instruction.operands[1]
            ]))
        };
        let static_fields = instructions.iter()
            .filter(|instruction| instruction.opcode == 0xb2)
            .filter_map(|instruction| member(instruction))
            .collect::<Vec<_>>();
        let sound_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundEvent"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let sound_category = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("SoundCategory"))
            .map(|(_, field, _)| field.clone())
            .unwrap_or_else(|| "PLAYERS".to_owned());
        let sound_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
        });
        let random_pitch_index = sound_call_index.and_then(|call_index| {
            instructions[..call_index].iter().rposition(|instruction| {
                member(instruction).is_some_and(|(_, name, _)| name == "nextFloat")
            })
        });
        let (sound_volume, sound_pitch_base, sound_pitch_random_range) =
            if let (Some(call_index), Some(random_index)) = (sound_call_index, random_pitch_index) {
                let before_random = instructions[..random_index].iter()
                    .filter_map(|instruction| compiled_attack_float(&class, instruction))
                    .collect::<Vec<_>>();
                let after_random = instructions[random_index + 1..call_index].iter()
                    .rev().find_map(|instruction| compiled_attack_float(&class, instruction))
                    .unwrap_or(0.0);
                (
                    before_random.get(before_random.len().saturating_sub(2)).copied().unwrap_or(1.0),
                    before_random.last().copied().unwrap_or(1.0),
                    after_random,
                )
            } else {
                (1.0, 1.0, 0.0)
            };

        let particle_registry_name = static_fields.iter()
            .find(|(_, _, descriptor)| descriptor.contains("EnumParticleTypes")
                || descriptor.contains("ParticleType"))
            .map(|(_, field, _)| field.to_ascii_lowercase());
        let spread_call_index = instructions.iter().position(|instruction| {
            member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setSpread" && descriptor.starts_with("(DDD)")
            })
        });
        let mut particle_spread_values = spread_call_index.map(|index| {
            instructions[..index].iter().rev()
                .filter_map(|instruction| compiled_attack_double(&class, instruction))
                .take(3).collect::<Vec<_>>()
        }).unwrap_or_default();
        particle_spread_values.reverse();
        let particle_spread = if particle_spread_values.len() == 3 {
            [particle_spread_values[0], particle_spread_values[1], particle_spread_values[2]]
        } else {
            [0.0, 0.0, 0.0]
        };
        let particle_count = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setCount" && descriptor.starts_with("(I")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .and_then(|value| u32::try_from(value).ok())
        }).unwrap_or(0);
        let particle_ignore_range = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !member(instruction).is_some_and(|(_, name, descriptor)| {
                name == "setIgnoreRange" && descriptor.starts_with("(Z")
            }) { return None; }
            instructions[..index].iter().rev()
                .find_map(|candidate| compiled_attack_integer(&class, candidate))
                .map(|value| value != 0)
        }).unwrap_or(false);

        let offhand_classes = instructions.iter().filter_map(|instruction| {
            if instruction.opcode != 0xc1 || instruction.operands.len() < 2 { return None; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.class_name(index).map(str::to_owned)
        }).collect::<BTreeSet<_>>();
        let mut offhand_item_registry_names = items.iter().filter_map(|candidate| {
            let class_name = candidate.class_name.rsplit(|ch| ch == '/' || ch == '.')
                .next().unwrap_or(&candidate.class_name);
            offhand_classes.iter().any(|offhand_class| {
                simple_java_class_name(offhand_class) == class_name
            }).then(|| {
                candidate.registry_name.rsplit(':').next().unwrap_or(&candidate.registry_name)
                    .trim().to_ascii_lowercase()
            })
        }).collect::<Vec<_>>();
        offhand_item_registry_names.sort();
        offhand_item_registry_names.dedup();
        if offhand_item_registry_names.is_empty() { continue; }

        let cooldown_ticks = class.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| {
                let code = method.code.as_ref()?;
                let decoded = decode_instructions(&code.code).ok()?;
                decoded.iter().rev().find_map(|instruction| {
                    compiled_attack_integer(&class, instruction)
                })
            })
            .and_then(|value| u32::try_from(value).ok())
            .map(|millis| millis.saturating_add(49) / 50)
            .unwrap_or(10);
        rules.push(NativeHyperKnuckleExecuteRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            offhand_item_registry_names,
            range: range as f32,
            cooldown_ticks,
            target_health_fraction: 1.0 / 3.0,
            current_health_damage_multiplier: 2.0,
            teleport_to_target: true,
            heal_to_full: true,
            sound_registry_name,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
            particle_registry_name,
            particle_spread,
            particle_count,
            particle_ignore_range,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_right_click_true_damage_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeRightClickTrueDamageRule> {
    discover_right_click_true_damage_items_with_classes(items, &BTreeMap::new())
}

pub fn discover_right_click_true_damage_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeRightClickTrueDamageRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_right_click_true_damage_rule(item)
            .or_else(|| source_multiversal_ghost_strike_rule(item))
            .or_else(|| compiled_multiversal_ghost_strike_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_health_exchange_parameters(body: &str) -> Option<bool> {
    let rounded_health = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*/\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*100(?:\.0)?[fFdD]?\s*\)"
    ).ok()?;
    let mut has_attacker_fraction = false;
    let mut has_target_fraction = false;
    for capture in rounded_health.captures_iter(body) {
        let (Some(health_subject), Some(maximum_subject)) = (capture.get(1), capture.get(2)) else {
            continue;
        };
        if health_subject.as_str() != maximum_subject.as_str() { continue; }
        match health_subject.as_str() {
            "attacker" => has_attacker_fraction = true,
            "target" => has_target_fraction = true,
            _ => {}
        }
    }
    if !has_attacker_fraction || !has_target_fraction { return None; }

    // A percentage exchange writes both participants' health from the other
    // participant's saved percentage. Require two health mutations in the
    // same hit hook so ordinary health snapshots are not misclassified.
    let health_writes = Regex::new(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:setHealth|func_70606_j)\s*\("
    ).ok()?;
    let maximum_health_reads = Regex::new(
        r"(?is)\b(?:func_110138_aP|getMaxHealth)\s*\("
    ).ok()?;
    if health_writes.find_iter(body).count() < 2
        || maximum_health_reads.find_iter(body).count() < 4 {
        return None;
    }
    let player_only = Regex::new(
        r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|ServerPlayer|Player)\b"
    ).ok()?.is_match(body);
    Some(player_only)
}

fn source_hit_hook_constant_return(body: &str) -> Option<bool> {
    let returns = Regex::new(r"(?is)\breturn\s+(true|false)\s*;").ok()?;
    returns.captures_iter(body).last()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().eq_ignore_ascii_case("true"))
}

fn compiled_attack_integer(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_post_hit_effects(
    class: &ClassFile,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut effects = BTreeMap::<String, NativeMaxHealthAttackPostEffect>::new();
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let Some(hit_result_index) = instructions.iter().position(|instruction| {
            if instruction.opcode != 0xb6 && instruction.opcode != 0xb8 {
                return false;
            }
            if instruction.operands.len() < 2 { return false; }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| name == "didSuccessfulHit")
        }) else { continue; };

        let reads_existing_level = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_70660_b" | "getActivePotionEffect" | "getEffect")
            })
        }) && instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_76458_c" | "getAmplifier")
            })
        });

        for (apply_index, _apply) in instructions.iter().enumerate().filter(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6 | 0xb8 | 0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_70690_d" | "addPotionEffect" | "addEffect")
                    && (descriptor.contains("PotionEffect") || descriptor.contains("MobEffectInstance"))
                    && descriptor.ends_with(")V")
            })
        }) {
            // The custom effect is applied only when the preceding successful-hit
            // result is followed by a conditional branch guarding this application.
            let has_success_gate = instructions.iter().enumerate().any(|(index, instruction)| {
                index > hit_result_index && index < apply_index
                    && matches!(instruction.opcode, 0x99..=0xa6 | 0xc6 | 0xc7)
            });
            if !has_success_gate { continue; }

            let Some(constructor_index) = (hit_result_index + 1..apply_index).rev().find(|index| {
                let instruction = &instructions[*index];
                if instruction.opcode != 0xb7 || instruction.operands.len() < 2 {
                    return false;
                }
                let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                class.member_reference(reference).is_some_and(|(_, name, descriptor)| {
                    name == "<init>"
                        && (descriptor.contains("Potion;II)V")
                            || descriptor.contains("Potion;I)V")
                            || descriptor.contains("MobEffect;II)V")
                            || descriptor.contains("MobEffect;I)V"))
                })
            }) else { continue; };

            let Some((_, constructor_name, constructor_descriptor)) = class.member_reference(
                u16::from_be_bytes([
                    instructions[constructor_index].operands[0],
                    instructions[constructor_index].operands[1],
                ])
            ) else { continue; };
            if constructor_name != "<init>" { continue; }
            let takes_amplifier = constructor_descriptor.contains(";II)V");

            let Some((effect_field_index, registry_name)) = (hit_result_index + 1..constructor_index).rev()
                .filter_map(|index| {
                    let instruction = &instructions[index];
                    if instruction.opcode != 0xb2 || instruction.operands.len() < 2 {
                        return None;
                    }
                    let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    let (_, field_name, descriptor) = class.member_reference(reference)?;
                    if !descriptor.contains("Potion") && !descriptor.contains("MobEffect") && !descriptor.contains("Effect") {
                        return None;
                    }
                    effect_fields.get(&field_name).cloned().map(|registry_name| (index, registry_name))
                }).next() else { continue; };

            let Some(duration_ticks) = instructions[effect_field_index + 1..constructor_index].iter()
                .find_map(|instruction| compiled_attack_integer(class, instruction))
                .and_then(|value| u32::try_from(value).ok()) else { continue; };

            let maximum_amplifier = if takes_amplifier {
                instructions[effect_field_index + 1..constructor_index].iter().enumerate()
                    .filter_map(|(offset, instruction)| {
                        if !matches!(instruction.opcode, 0xb8 | 0xb6) || instruction.operands.len() < 2 {
                            return None;
                        }
                        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let (_, name, descriptor) = class.member_reference(reference)?;
                        if name != "min" || !descriptor.ends_with("(II)I") {
                            return None;
                        }
                        instructions[effect_field_index + 1..effect_field_index + 1 + offset].iter()
                            .rev().take(4).find_map(|candidate| compiled_attack_integer(class, candidate))
                            .and_then(|value| u32::try_from(value).ok())
                    }).next()
            } else {
                None
            };

            let rule = NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: reads_existing_level,
                maximum_amplifier,
            };
            effects.entry(registry_name)
                .and_modify(|existing| {
                    if rule.maximum_amplifier.is_some() {
                        existing.maximum_amplifier = rule.maximum_amplifier;
                    }
                    existing.increment_existing |= rule.increment_existing;
                    existing.duration_ticks = existing.duration_ticks.max(rule.duration_ticks);
                })
                .or_insert(rule);
        }
    }
    effects.into_values().collect()
}

fn compiled_max_health_post_hit_effects_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) { break; }
        let Some(path) = class_files.get(&current) else { break; };
        let Ok(bytes) = fs::read(path) else { break; };
        let Ok(class) = ClassFile::parse(&bytes) else { break; };
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_post_hit_effects(&class, effect_fields);
        }
        if compiled_class_declares_legacy_hit_hook(&class) { break; }
        let Some(super_name) = class.super_name() else { break; };
        current = simple_java_class_name(super_name).to_owned();
    }
    Vec::new()
}

fn compiled_class_declares_legacy_hit_hook(class: &ClassFile) -> bool {
    class.methods.iter().any(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    })
}

fn compiled_max_health_attack_parameters_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(u32, f32)> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if let Some(parameters) = compiled_max_health_attack_parameters(&class) {
            return Some(parameters);
        }
        // An overriding hit hook replaces the parent implementation. Do not
        // accidentally apply a parent's max-health attack to an override that
        // intentionally uses ordinary damage.
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_max_health_attack_divisor_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<u32> {
    compiled_max_health_attack_parameters_in_hierarchy(class_name, class_files)
        .map(|(divisor, _)| divisor)
}

fn compiled_max_health_attack_return_value(class: &ClassFile) -> Option<bool> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for window in instructions.windows(2).rev() {
            if window[1].opcode != 0xac {
                continue;
            }
            if let Some(value) = compiled_attack_integer(class, &window[0]) {
                if value == 0 { return Some(false); }
                if value == 1 { return Some(true); }
            }
        }
    }
    None
}

fn compiled_max_health_attack_return_value_in_hierarchy(
    class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<bool> {
    let mut current = simple_java_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..16 {
        if !visited.insert(current.clone()) {
            break;
        }
        let path = class_files.get(&current)?;
        let bytes = fs::read(path).ok()?;
        let class = ClassFile::parse(&bytes).ok()?;
        if compiled_max_health_attack_divisor(&class).is_some() {
            return compiled_max_health_attack_return_value(&class);
        }
        if compiled_class_declares_legacy_hit_hook(&class) {
            return None;
        }
        current = simple_java_class_name(class.super_name()?).to_owned();
    }
    None
}

fn compiled_attack_float(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_attack_double(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        0x14 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Double(value) => Some(value),
                ConstantValue::Float(value) => Some(value as f64),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_max_health_attack_parameters(class: &ClassFile) -> Option<(u32, f32)> {
    for method in class.methods.iter().filter(|method| {
        is_legacy_hit_hook(&method.name) && method.descriptor.ends_with(")Z")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb8 || instruction.operands.len() < 2 {
                continue;
            }
            let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, descriptor)) = class.member_reference(reference) else { continue; };
            let argument_descriptor = descriptor.split(')').next().unwrap_or("");
            if name != "dealMaxHealth" || !argument_descriptor.contains('I') {
                continue;
            }
            let mut preceding = instructions.iter().take(index).rev().take(12);
            let divisor = preceding.clone()
                .find_map(|candidate| compiled_attack_integer(class, candidate))
                .filter(|value| *value > 0)
                .map(|value| value as u32);
            let Some(divisor) = divisor else { continue; };
            let multiplier = if argument_descriptor.contains('F') {
                preceding.find_map(|candidate| compiled_attack_float(class, candidate))
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .unwrap_or(1.0)
            } else {
                1.0
            };
            return Some((divisor, multiplier));
        }
    }
    None
}

fn compiled_max_health_attack_divisor(class: &ClassFile) -> Option<u32> {
    compiled_max_health_attack_parameters(class).map(|(divisor, _)| divisor)
}

/// Detect item hit hooks that delegate to a max-health damage API. The attack
/// amount is retained as a divisor so the generated runtime does not assume a
/// fixed percentage or any Lost Infinity-specific registry names.
fn discover_successful_hit_effects(
    hit_body: &str,
    effect_fields: &BTreeMap<String, String>,
) -> Vec<NativeMaxHealthAttackPostEffect> {
    let successful_hit = Regex::new(
        r"(?is)if\s*\([^{}]*\bdidSuccessfulHit\s*\(\s*\)[^{}]*\)\s*\{"
    ).unwrap();
    let effect_check = Regex::new(
        r"(?is)\bif\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:hasEffect|isPotionActive|func_70644_a)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\)\s*\{"
    ).unwrap();
    let effect_apply = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:addEffect|addPotionEffect|func_70690_d)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)"
    ).unwrap();
    let level_increment = Regex::new(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:getActivePotionEffect|func_70660_b)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*(?:getAmplifier|func_76458_c)\s*\(\s*\)\s*\+\s*1\b"
    ).unwrap();
    let maximum = Regex::new(
        r"(?is)Math\s*\.\s*min\s*\(\s*(\d+)\s*,\s*(?:level|amplifier)\s*\)"
    ).unwrap();

    let mut effects = Vec::new();
    for capture in successful_hit.captures_iter(hit_body) {
        let Some(full) = capture.get(0) else { continue; };
        let open = full.end().saturating_sub(1);
        let Ok((success_body, _)) =
            crate::source::java::extract_balanced(hit_body, open, '{', '}')
        else { continue; };

        for check in effect_check.captures_iter(&success_body) {
            let (Some(check_full), Some(target), Some(field)) =
                (check.get(0), check.get(1), check.get(2))
            else { continue; };
            let Some(registry_name) = effect_fields.get(field.as_str()) else { continue; };
            let Some(duration_ticks) = effect_apply.captures_iter(&success_body).find_map(|apply| {
                let receiver = apply.get(1)?.as_str();
                let applied_field = apply.get(2)?.as_str();
                if receiver != target.as_str() || applied_field != field.as_str() {
                    return None;
                }
                apply.get(3)?.as_str().parse::<u32>().ok()
            }) else { continue; };

            let check_open = check_full.end().saturating_sub(1);
            let existing_body = crate::source::java::extract_balanced(
                &success_body, check_open, '{', '}'
            ).map(|(body, _)| body).unwrap_or_default();
            let increments_existing = level_increment.captures(&existing_body).is_some_and(|level| {
                level.get(1).is_some_and(|receiver| receiver.as_str() == target.as_str())
                    && level.get(2).is_some_and(|name| name.as_str() == field.as_str())
            });
            let maximum_amplifier = maximum.captures(&existing_body)
                .and_then(|maximum| maximum.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok());

            effects.push(NativeMaxHealthAttackPostEffect {
                effect_registry_name: registry_name.clone(),
                duration_ticks,
                increment_existing: increments_existing,
                maximum_amplifier,
            });
        }
    }
    effects.sort_by(|left, right| left.effect_registry_name.cmp(&right.effect_registry_name));
    effects.dedup_by(|left, right| left.effect_registry_name == right.effect_registry_name);
    effects
}


fn source_hotbar_death_save_rule(
    item: &NativeHeldItemReductionInput,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<NativeHotbarDeathSaveRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, death_body) = methods.iter().find(|(name, _)| name == "playedKilled")?;

    if !Regex::new(r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\(")
        .ok()?.is_match(death_body)
        || !death_body.contains("System.currentTimeMillis")
        || !death_body.contains("lastUse") {
        return None;
    }

    let cooldown_millis = methods.iter().find(|(name, _)| name == "getCooldown")
        .and_then(|(_, body)| Regex::new(r"(?is)return\s+(\d+)\s*;").ok()?.captures(body))
        .and_then(|capture| capture.get(1)?.as_str().parse::<u64>().ok())
        .filter(|value| *value > 0 && *value <= 3_600_000)?;

    let heal_to_full = Regex::new(
        r"(?is)(?:func_70691_i|heal)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\("
    ).ok()?.is_match(death_body);
    if !heal_to_full { return None; }

    let last_use_tag = Regex::new(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"([^"]+)"\s*,\s*System\s*\.\s*currentTimeMillis"#
    ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;

    let damage_stack_tag = Regex::new(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned());
    let damage_stack_divisor = if let Some(tag) = damage_stack_tag.as_deref() {
        let reads_stack = Regex::new(&format!(
            r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"{}"\s*\)"#,
            regex::escape(tag)
        )).ok()?.is_match(death_body);
        let max_health_divisor = Regex::new(
            r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+)\s*(?:\.0)?[fFdD]?"
        ).ok()?.captures(death_body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0);
        if reads_stack { max_health_divisor } else { None }
    } else {
        None
    };
    let damage_stack_maximum = damage_stack_tag.as_ref().and_then(|_| {
        Regex::new(r"(?is)Math\s*\.\s*min\s*\([^,]+,\s*(\d+)\s*\)")
            .ok()?.captures(death_body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0)
    });

    let (potion_effect_registry_name, potion_duration_ticks) =
        Regex::new(r"(?is)new\s+PotionEffect\s*\(\s*(?:PotionInit|Potion)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)")
            .ok()?.captures(death_body).and_then(|capture| {
                let field = capture.get(1)?.as_str();
                let effect = effect_registry_names.get(field)?.clone();
                let duration = capture.get(2)?.as_str().parse::<u32>().ok()?;
                Some((Some(effect), Some(duration)))
            }).unwrap_or((None, None));
    let sound = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:SoundCategory|SoundSource)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?.captures(death_body);
    let sound_registry_name = sound.as_ref().and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let sound_category = sound.as_ref().and_then(|capture| capture.get(2))
        .map(|value| value.as_str().to_owned());
    let sound_volume = sound.as_ref().and_then(|capture| capture.get(3))
        .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(1.0);
    let sound_pitch = sound.as_ref().and_then(|capture| capture.get(4))
        .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(1.0);

    Some(NativeHotbarDeathSaveRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        last_use_tag,
        cooldown_millis,
        heal_to_full,
        damage_stack_tag: damage_stack_tag.filter(|_| damage_stack_divisor.is_some()),
        damage_stack_divisor,
        damage_stack_maximum,
        potion_effect_registry_name,
        potion_duration_ticks,
        sound_registry_name,
        sound_category,
        sound_volume,
        sound_pitch,
    })
}

/// Recover the IHotbarDeath contract used by max-health damage when a player would
/// otherwise be killed. Rules preserve the item's own cooldown, heal, stack, and
/// potion side effects rather than replacing the hook with a generic resurrection.
pub fn discover_hotbar_death_save_items(
    items: &[NativeHeldItemReductionInput],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeHotbarDeathSaveRule> {
    let mut rules = items.iter()
        .filter_map(|item| source_hotbar_death_save_rule(item, effect_registry_names))
        .collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_selection_sound_profile(
    body: &str,
    default_category: &str,
) -> Option<NativeSelectionSoundCue> {
    let pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*)?([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?\s*,\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+))[fFdD]?(?:\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?)?"
    ).ok()?;
    let capture = pattern.captures(body)?;
    Some(NativeSelectionSoundCue {
        registry_name: capture.get(1)?.as_str().to_ascii_lowercase(),
        category: capture.get(2).map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| default_category.to_owned()),
        volume: capture.get(3)?.as_str().parse::<f32>().ok()?,
        pitch_base: capture.get(4)?.as_str().parse::<f32>().ok()?,
        pitch_random_range: capture.get(5)
            .and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0),
    })
}

fn source_name_selection_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeNameSelectionRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (hit_name, hit_body) = methods.iter().find(|(name, body)| {
        (is_legacy_hit_hook(name) || is_legacy_item_use_hook(name))
            && Regex::new(r"(?is)\bregexMatch\s*\(").is_ok_and(|pattern| pattern.is_match(body))
            && Regex::new(r"(?is)\bdealMaxHealth\s*\(").is_ok_and(|pattern| pattern.is_match(body))
    })?;

    let group_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInt|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))?.as_str().to_owned();
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let mut damage_divisor = None;
    let mut damage_multiplier = None;
    for call in damage_call.find_iter(hit_body) {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        damage_divisor = arguments.get(2)
            .and_then(|value| value.trim().parse::<u32>().ok())
            .filter(|value| *value > 0);
        damage_multiplier = arguments.get(3)
            .and_then(|value| value.trim().trim_end_matches('F').trim_end_matches('f').parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0);
        if damage_divisor.is_some() && damage_multiplier.is_some() { break; }
    }
    let damage_divisor = damage_divisor?;
    let damage_multiplier = damage_multiplier?;

    let regex_method = methods.iter().find(|(name, _)| name == "regexMatch")?.1.as_str();
    let referenced_patterns = Regex::new(
        r"(?is)return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*matcher\s*\("
    ).ok()?.captures_iter(regex_method)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    if referenced_patterns.len() < 2 { return None; }
    let pattern_fields = Regex::new(
        r#"(?is)\bPattern\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Pattern\s*\.\s*compile\s*\(\s*"((?:\\.|[^"])*)"\s*\)"#
    ).ok()?;
    let pattern_map = pattern_fields.captures_iter(&source).filter_map(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let pattern = crate::native_lore::decode_java_string(capture.get(2)?.as_str());
        Some((name, pattern))
    }).collect::<BTreeMap<_, _>>();
    let group_patterns = referenced_patterns.iter().filter_map(|name| pattern_map.get(name).cloned())
        .collect::<Vec<_>>();
    if group_patterns.len() != referenced_patterns.len() || group_patterns.len() > 16 {
        return None;
    }

    let mode_body = methods.iter()
        .find(|(name, _)| name == "modeUpdate")
        .map(|(_, body)| body.as_str())
        .or_else(|| {
            // Some legacy selection items initialize and toggle their cycling
            // flag directly in the right-click hook instead of using modeUpdate.
            let setter = Regex::new(
                r#"(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
            ).ok()?;
            let getter = Regex::new(
                r#"(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
            ).ok()?;
            methods.iter().find_map(|(_, body)| {
                setter.captures_iter(body).find_map(|capture| {
                    let tag = capture.get(1)?.as_str();
                    getter.captures_iter(body)
                        .any(|read| read.get(1).is_some_and(|value| value.as_str() == tag))
                        .then_some(body.as_str())
                })
            })
        })?;
    let cycling_tag = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures_iter(mode_body).find_map(|capture| {
        let tag = capture.get(1)?.as_str();
        let getter = Regex::new(
            &format!(r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"{}"\s*\)"#, regex::escape(tag))
        ).ok()?;
        getter.is_match(mode_body).then_some(tag.to_owned())
    }).or_else(|| source_mode_switch_tag(&source, mode_body))?;
    let held_tick = methods.iter().find(|(name, _)| name == "heldTick")?.1.as_str();
    let cycle_interval_ticks = Regex::new(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?.captures(held_tick).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1200)?;
    if !held_tick.contains(&group_tag) || !held_tick.contains(&cycling_tag) {
        return None;
    }
    let cycle_sound = source_selection_sound_profile(held_tick, "MASTER");
    let _ = hit_name;
    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns,
        cycle_sound,
    })
}

fn compiled_selection_instruction_member(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb2..=0xb9) || instruction.operands.len() < 2 {
        return None;
    }
    class.member_reference(u16::from_be_bytes([
        instruction.operands[0], instruction.operands[1]
    ]))
}

fn compiled_selection_instruction_string(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 | 0x14 if instruction.operands.len() >= 2 =>
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
        _ => return None,
    };
    match class.constant(index)? {
        ConstantValue::String(value) => Some(value),
        _ => None,
    }
}

fn compiled_selection_string_before(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    call_index: usize,
) -> Option<String> {
    instructions.iter().take(call_index).rev().take(10)
        .find_map(|instruction| compiled_selection_instruction_string(class, instruction))
}

fn compiled_selection_method_key_set(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    call_names: &[&str],
) -> BTreeSet<String> {
    let Some(code) = method.code.as_ref() else { return BTreeSet::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeSet::new(); };
    instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(class, instruction)?;
        call_names.contains(&name.as_str())
            .then(|| compiled_selection_string_before(class, &instructions, index))
            .flatten()
    }).collect()
}

fn compiled_name_selection_patterns(class: &ClassFile) -> Option<Vec<String>> {
    let initializer = class.methods.iter().find(|method| method.name == "<clinit>")?;
    let code = initializer.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let class_name = class.this_name()?;
    let mut field_patterns = BTreeMap::<String, String>::new();

    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, _)) = compiled_selection_instruction_member(class, instruction) else {
            continue;
        };
        if name != "compile" { continue; }
        let Some(pattern) = compiled_selection_string_before(class, &instructions, index) else {
            continue;
        };
        let Some(field) = instructions.iter().skip(index + 1).take(6).find_map(|candidate| {
            if candidate.opcode != 0xb3 { return None; }
            let (owner, name, descriptor) = compiled_selection_instruction_member(class, candidate)?;
            (owner == class_name && descriptor == "Ljava/util/regex/Pattern;")
                .then_some(name)
        }) else { continue; };
        field_patterns.insert(field, pattern);
    }

    let matcher = class.methods.iter().find(|method| method.name == "regexMatch")?;
    let matcher_code = matcher.code.as_ref()?;
    let matcher_instructions = decode_instructions(&matcher_code.code).ok()?;
    let mut ordered_patterns = Vec::new();
    let mut seen_fields = BTreeSet::new();
    for instruction in matcher_instructions.iter().filter(|instruction| instruction.opcode == 0xb2) {
        let Some((owner, field, descriptor)) =
            compiled_selection_instruction_member(class, instruction) else { continue; };
        if owner != class_name || descriptor != "Ljava/util/regex/Pattern;"
            || !seen_fields.insert(field.clone()) {
            continue;
        }
        if let Some(pattern) = field_patterns.get(&field) {
            ordered_patterns.push(pattern.clone());
        }
    }
    (ordered_patterns.len() >= 2 && ordered_patterns.len() <= 16)
        .then_some(ordered_patterns)
}

fn compiled_selection_sound_profile(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<NativeSelectionSoundCue> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let call_index = instructions.iter().position(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "func_184133_a" | "func_184185_a" | "playSound")
                    && descriptor.contains("SoundEvent")
            })
    })?;
    let (_, call_name, _) = compiled_selection_instruction_member(class, &instructions[call_index])?;
    let (sound_owner, sound_field, _) = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (owner, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundEvent").then_some((owner, field, descriptor))
        })?;
    let category = instructions[..call_index].iter().rev()
        .filter(|instruction| instruction.opcode == 0xb2)
        .find_map(|instruction| {
            let (_, field, descriptor) = compiled_selection_instruction_member(class, instruction)?;
            descriptor.contains("SoundCategory").then_some(field)
        })
        .unwrap_or_else(|| if call_name == "func_184185_a" {
            "PLAYERS".to_owned()
        } else {
            "MASTER".to_owned()
        });
    let random_index = instructions[..call_index].iter().rposition(|instruction| {
        compiled_selection_instruction_member(class, instruction)
            .is_some_and(|(_, name, _)| name == "nextFloat")
    });
    let constants = instructions[..call_index].iter().enumerate()
        .filter_map(|(index, instruction)| {
            compiled_attack_float(class, instruction).map(|value| (index, value))
        }).collect::<Vec<_>>();
    let (volume, pitch_base, pitch_random_range) = if let Some(random_index) = random_index {
        let before = constants.iter().filter(|(index, _)| *index < random_index)
            .map(|(_, value)| *value).collect::<Vec<_>>();
        let range = instructions[random_index + 1..call_index].iter().rev()
            .find_map(|instruction| compiled_attack_float(class, instruction)).unwrap_or(0.0);
        (
            before.get(before.len().saturating_sub(2)).copied().unwrap_or(1.0),
            before.last().copied().unwrap_or(1.0),
            range,
        )
    } else {
        (
            constants.get(constants.len().saturating_sub(2)).map(|(_, value)| *value).unwrap_or(1.0),
            constants.last().map(|(_, value)| *value).unwrap_or(1.0),
            0.0,
        )
    };
    Some(NativeSelectionSoundCue {
        registry_name: sound_field.to_ascii_lowercase(),
        category,
        volume,
        pitch_base,
        pitch_random_range,
    })
}

fn compiled_name_selection_rule(
    item: &NativeHeldItemReductionInput,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<NativeNameSelectionRule> {
    let class_key = simple_java_class_name(&item.class_name);
    let path = class_files.get(class_key)?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;

    let use_method = class.methods.iter().find(|method| {
        is_legacy_item_use_hook(&method.name)
    })?;
    let use_code = use_method.code.as_ref()?;
    let use_instructions = decode_instructions(&use_code.code).ok()?;
    let regex_match_indices = use_instructions.iter().enumerate().filter_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        (name == "regexMatch").then_some(index)
    }).collect::<Vec<_>>();
    if regex_match_indices.is_empty() { return None; }
    let has_damage = use_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    });
    if !has_damage { return None; }

    let group_tag = use_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_selection_instruction_member(&class, instruction)?;
        if !matches!(name.as_str(), "func_74762_e" | "getInt" | "getInteger") {
            return None;
        }
        let next_regex_call = regex_match_indices.iter()
            .any(|regex_index| *regex_index > index && *regex_index <= index + 14);
        next_regex_call.then(|| compiled_selection_string_before(&class, &use_instructions, index))
            .flatten()
    })?;

    let damage_call = use_instructions.iter().enumerate().find(|(_, instruction)| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, _)| name == "dealMaxHealth")
    })?;
    let damage_window = use_instructions.iter().take(damage_call.0).rev().take(18)
        .collect::<Vec<_>>();
    let damage_divisor = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_integer(&class, instruction).filter(|value| *value > 0)
        })
        .and_then(|value| u32::try_from(value).ok())?;
    let damage_multiplier = damage_window.iter()
        .find_map(|instruction| {
            compiled_attack_float(&class, instruction)
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 100.0)
        })
        .unwrap_or(1.0);

    let mode_method = class.methods.iter().find(|method| method.name == "modeUpdate")?;
    let boolean_writes = compiled_selection_method_key_set(
        &class, mode_method, &["func_74757_a", "putBoolean", "setBoolean"]
    );
    let boolean_reads = compiled_selection_method_key_set(
        &class, mode_method, &["func_74767_n", "getBoolean"]
    );
    let cycling_tag = boolean_writes.intersection(&boolean_reads)
        .next()?.to_owned();

    let held_tick = class.methods.iter().find(|method| method.name == "heldTick")?;
    let held_booleans = compiled_selection_method_key_set(
        &class, held_tick, &["func_74767_n", "getBoolean"]
    );
    let held_integers = compiled_selection_method_key_set(
        &class, held_tick, &["func_74762_e", "getInt", "getInteger"]
    );
    if !held_booleans.contains(&cycling_tag) || !held_integers.contains(&group_tag) {
        return None;
    }
    let held_code = held_tick.code.as_ref()?;
    let held_instructions = decode_instructions(&held_code.code).ok()?;
    let reads_entity_age = held_instructions.iter().any(|instruction| {
        compiled_selection_instruction_member(&class, instruction)
            .is_some_and(|(_, name, descriptor)| {
                matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount")
                    && descriptor == "I"
            })
    });
    if !reads_entity_age { return None; }
    let cycle_sound = compiled_selection_sound_profile(&class, held_tick);
    let cycle_interval_ticks = held_instructions.iter().enumerate().find_map(|(index, instruction)| {
        if instruction.opcode != 0x70 { return None; } // irem
        held_instructions.iter().take(index).rev().take(8)
            .find_map(|candidate| compiled_attack_integer(&class, candidate))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=1200).contains(value))
    })?;

    Some(NativeNameSelectionRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        group_tag,
        cycling_tag,
        cycle_interval_ticks,
        damage_divisor,
        damage_multiplier,
        group_patterns: compiled_name_selection_patterns(&class)?,
        cycle_sound,
    })
}

/// Recover name-prefix selection attacks from source or compiled classes. The
/// bytecode path retains pattern field order and the original NBT toggle keys.
pub fn discover_name_selection_items_with_classes(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(|item| {
        source_name_selection_rule(item)
            .or_else(|| compiled_name_selection_rule(item, class_files))
    }).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Source-only compatibility wrapper for focused parser tests and callers that
/// do not have compiled class metadata.
pub fn discover_name_selection_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeNameSelectionRule> {
    let mut rules = items.iter().filter_map(source_name_selection_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_tag(source: &str, hit_body: &str) -> Option<String> {
    let methods = source_method_bodies(source);
    // modeUpdate helpers use the ItemStack as their first argument, regardless
    // of whether the decompiler named it stack, heldStack, or p_77644_1_.
    let calls_with_stack = Regex::new(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\s*,|\s*\))"
    ).ok()?;
    let setter_pattern = Regex::new(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let getter_pattern = Regex::new(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let mut queue = calls_with_stack.captures_iter(hit_body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    for _depth in 0..4 {
        let mut next = Vec::new();
        for method_name in queue {
            if !visited.insert(method_name.clone()) { continue; }
            let Some((_, body)) = methods.iter().find(|(name, _)| name == &method_name) else {
                continue;
            };
            if let Some(tag) = setter_pattern.captures(body).and_then(|capture| capture.get(1)) {
                let tag = tag.as_str();
                let has_reader = methods.iter().any(|(_, method_body)| {
                    getter_pattern.captures_iter(method_body)
                        .any(|capture| capture.get(1).is_some_and(|read| read.as_str() == tag))
                });
                if has_reader { return Some(tag.to_owned()); }
            }
            next.extend(calls_with_stack.captures_iter(body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        }
        queue = next;
        if queue.is_empty() { break; }
    }
    None
}


fn source_forbidden_blade_area_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeForbiddenBladeAreaRule> {
    let variant_source = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&variant_source);
    let methods = source_method_bodies(&source);
    let (_, hit_body) = methods.iter().find(|(name, _)| is_legacy_hit_hook(name))?;
    if !(hit_body.contains("setHealth") || hit_body.contains("func_70606_j")) || !hit_body.contains("lowestHP") {
        return None;
    }
    let mode_tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(hit_body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let (_, mode_body) = methods.iter().find(|(name, _)| name == "modeUpdate")?;
    let int_setter = Regex::new(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*([01])\s*\)"#
    ).ok()?;
    let mode_values = int_setter.captures_iter(mode_body)
        .filter(|capture| capture.get(1).is_some_and(|value| value.as_str() == mode_tag.as_str()))
        .filter_map(|capture| capture.get(2)?.as_str().parse::<u8>().ok())
        .collect::<BTreeSet<_>>();
    if !mode_values.contains(&0) || !mode_values.contains(&1) {
        return None;
    }

    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?([\d.]+)\s*[fFdD]?\s*\)"
    ).ok()?.captures(hit_body)?;
    let radius_x = radius.get(1)?.as_str().parse::<f32>().ok()?;
    let radius_y = radius.get(2)?.as_str().parse::<f32>().ok()?;
    let radius_z = radius.get(3)?.as_str().parse::<f32>().ok()?;
    if ![radius_x, radius_y, radius_z].iter().all(|value| value.is_finite() && *value > 0.0 && *value <= 128.0) {
        return None;
    }

    let health_loss_assignment = Regex::new(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:MathHelper\s*\.\s*func_76141_d|Math\s*\.\s*floor)\s*\(\s*([^;]+?)\s*\)\s*;"
    ).ok()?;
    let (multiplier_name, expression) = health_loss_assignment.captures(hit_body).and_then(|capture| {
        let name = capture.get(1)?.as_str().to_owned();
        let expr = capture.get(2)?.as_str().to_owned();
        (expr.contains("func_110143_aJ") || expr.contains("getHealth"))
            .then_some((name, expr))
    })?;
    let numbers = Regex::new(r"\d+(?:\.\d+)?").ok()?
        .captures_iter(&expression)
        .filter_map(|capture| capture.get(0)?.as_str().parse::<f32>().ok())
        .collect::<Vec<_>>();
    if numbers.len() < 3 { return None; }
    let missing_health_base = numbers[0];
    let missing_health_coefficient = numbers[1];
    let missing_health_divisor = *numbers.last()?;
    if ![missing_health_base, missing_health_coefficient, missing_health_divisor]
        .iter().all(|value| value.is_finite() && *value > 0.0) {
        return None;
    }

    let sound_pattern = Regex::new(
        r"(?is)SoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*SoundCategory\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\+\s*[^,;]*?nextFloat\s*\(\s*\)\s*\*\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?"
    ).ok()?;
    let sounds = sound_pattern.captures_iter(hit_body).collect::<Vec<_>>();
    let purple_sound_registry_name = sounds.first()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let red_sound_registry_name = sounds.get(1)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let sound_category = sounds.first()
        .and_then(|capture| capture.get(2))
        .map(|value| value.as_str().to_owned())
        .unwrap_or_else(|| "PLAYERS".to_owned());
    let sound_volume = sounds.first()
        .and_then(|capture| capture.get(3))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_base = sounds.first()
        .and_then(|capture| capture.get(4))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(1.0);
    let sound_pitch_random_range = sounds.first()
        .and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(0.0);

    let particle_pattern = Regex::new(
        r"(?is)setParticle\s*\(\s*ParticleInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\.\s*setSpread\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)\s*\.\s*setCount\s*\(\s*(\d+)\s*\)\s*\.\s*setIgnoreRange\s*\(\s*(true|false)\s*\)"
    ).ok()?;
    let particle = particle_pattern.captures(hit_body);
    let particle_registry_name = particle.as_ref()
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let particle_spread = [
        particle.as_ref().and_then(|capture| capture.get(2))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(3))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
        particle.as_ref().and_then(|capture| capture.get(4))
            .and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(0.0),
    ];
    let particle_count = particle.as_ref().and_then(|capture| capture.get(5))
        .and_then(|value| value.as_str().parse::<u32>().ok()).unwrap_or(0);
    let particle_ignore_range = particle.as_ref().and_then(|capture| capture.get(6))
        .is_some_and(|value| value.as_str().eq_ignore_ascii_case("true"));

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let max_health_divisor = damage_call.find_iter(hit_body).find_map(|call| {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
        let parts = crate::source::java::split_top_level(&arguments, ',');
        let divisor = parts.get(2)?.trim().parse::<u32>().ok()?;
        let multiplier = parts.get(3)?.trim();
        (divisor > 0 && multiplier.contains(&multiplier_name)).then_some(divisor)
    })?;
    Some(NativeForbiddenBladeAreaRule {
        registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
            .trim().to_ascii_lowercase(),
        mode_tag,
        radius_x,
        radius_y,
        radius_z,
        max_health_divisor: max_health_divisor,
        missing_health_base,
        missing_health_coefficient,
        missing_health_divisor,
        purple_sound_registry_name,
        red_sound_registry_name,
        sound_category,
        sound_volume,
        sound_pitch_base,
        sound_pitch_random_range,
        particle_registry_name,
        particle_spread,
        particle_count,
        particle_ignore_range,
    })
}

/// Recover the Forbidden Blade's two mode-driven area effects without relying on
/// the item's localized name: health equalization in one mode, and missing-health
/// scaled max-health damage in the other.
pub fn discover_forbidden_blade_area_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeForbiddenBladeAreaRule> {
    let mut rules = items.iter()
        .filter_map(source_forbidden_blade_area_rule)
        .collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn source_mode_switch_melee_rule(
    item: &NativeHeldItemReductionInput,
) -> Option<NativeModeSwitchMeleeRule> {
    let filtered = crate::native_lore::filter_legacy_registry_variant(
        &item.source_text, &item.registry_name
    ).unwrap_or_else(|| item.source_text.clone());
    let source = crate::source::java::strip_java_comments(&filtered);
    let methods = source_method_bodies(&source);
    for (name, body) in methods.iter().filter(|(name, _)| is_legacy_hit_hook(name)) {
        let Some(mode_tag) = source_stack_boolean_tag(&source, body)
            .or_else(|| source_mode_switch_tag(&source, body)) else { continue; };
        let Some(toggle_tag) = source_mode_switch_tag(&source, body) else { continue; };
        if toggle_tag != mode_tag { continue; }
        let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        let mut divisor = None;
        let mut target_y_min = None;
        for call in damage_call.find_iter(body) {
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(entity) = arguments.get(1).map(|value| value.trim()) else { continue; };
            let Some(value) = arguments.get(2).and_then(|value| value.trim().parse::<u32>().ok()) else { continue; };
            if value == 0 { continue; }
            let y_pattern = Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70163_u|getY\s*\(\s*\))\s*>\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?",
                regex::escape(entity)
            )).ok()?;
            target_y_min = y_pattern.captures(body).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f64>().ok())
                .filter(|value| value.is_finite() && *value >= -4096.0 && *value <= 4096.0);
            divisor = Some(value);
            break;
        }
        let Some(divisor) = divisor else { continue; };
        let toggle_called = source_mode_switch_tag(&source, body).is_some();
        if !toggle_called { continue; }
        let radius_pattern = Regex::new(
            r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
        ).ok()?;
        let area_radius = radius_pattern.captures(body).and_then(|capture| {
            let x = capture.get(1)?.as_str().parse::<f32>().ok()?;
            let y = capture.get(2)?.as_str().parse::<f32>().ok()?;
            let z = capture.get(3)?.as_str().parse::<f32>().ok()?;
            (x.is_finite() && y.is_finite() && z.is_finite()
                && x > 0.0 && y > 0.0 && z > 0.0
                && (x-y).abs() < 0.001 && (x-z).abs() < 0.001)
                .then_some(x)
        });
        let Some(launch_velocity_y) = Regex::new(
            r"(?is)(?:field_70181_x\s*=|setDeltaMovement\s*\([^,]+,)\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
        ).ok().and_then(|pattern| pattern.captures(body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 64.0) else { continue; };
        let has_launch = Regex::new(r"(?is)field_70181_x\s*=|setDeltaMovement\s*\(")
            .ok()?.is_match(body);
        if !has_launch { continue; }
        let launch_area_radius = area_radius.filter(|_| {
            Regex::new(r"(?is)for\s*\(\s*EntityLivingBase\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:")
                .ok().is_some_and(|pattern| pattern.is_match(body))
        });
        let mut player_variables = BTreeSet::<String>::new();
        let typed_player = Regex::new(
            r"(?i)\b(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
        ).ok()?;
        player_variables.extend(typed_player.captures_iter(&source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        // Some handlers accept EntityLivingBase and narrow the player variable at runtime.
        let narrowed_player = Regex::new(
            r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s+instanceof\s+(?:EntityPlayerMP|EntityPlayer|ServerPlayer|Player)\b"
        ).ok()?;
        player_variables.extend(narrowed_player.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        let launch_attacker = player_variables.iter().any(|variable| {
            Regex::new(&format!(
                r"(?is)\b{}\s*\.\s*(?:field_70181_x|setDeltaMovement)",
                regex::escape(variable)
            )).ok().is_some_and(|pattern| pattern.is_match(body))
        });
        return Some(NativeModeSwitchMeleeRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            mode_tag,
            max_health_divisor: divisor,
            target_y_min,
            area_radius,
            launch_velocity_y,
            launch_area_radius,
            launch_attacker,
        });
    }
    None
}

/// Recover paired mode-switch melee behavior when a hit both toggles a boolean
/// stack tag and chooses between a max-health execution and a launch effect.
pub fn discover_mode_switch_melee_items(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeModeSwitchMeleeRule> {
    let mut rules = items.iter().filter_map(source_mode_switch_melee_rule).collect::<Vec<_>>();
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn discover_max_health_attack_items(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
    roots: &[PathBuf],
) -> Vec<NativeMaxHealthAttackItemRule> {
    let effect_fields = discover_potion_field_registry_names(roots, class_files);
    let mut rules = Vec::new();
    for item in items {
        if source_mode_switch_melee_rule(item).is_some()
            || source_name_selection_rule(item).is_some()
        {
            continue;
        }
        let variant_source = crate::native_lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&variant_source);
        let source_methods = source_method_bodies(&source);
        let hit_hooks = source_methods.iter()
            .filter(|(name, _)| is_legacy_hit_hook(name))
            .cloned()
            .collect::<Vec<_>>();
        if let Some((_, player_only)) = hit_hooks.iter()
            .find_map(|(_, body)| source_health_exchange_parameters(body).map(|player_only| (body, player_only))) {
            rules.push(NativeMaxHealthAttackItemRule {
                registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                    .trim().to_ascii_lowercase(),
                divisor: 1,
                multiplier: 0.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: true,
                health_exchange_target_players_only: player_only,
                target_effect_count_multiplier: false,
                required_stack_boolean_tag: None,
                mode_toggle_tag: None,
                lifesteal_on_hit: false,
                cooldown_true_damage: None,
            });
            continue;
        }
        let source_hit_hook = hit_hooks.into_iter()
            .find_map(|(_, body)| source_max_health_attack_parameters(&body).map(|parameters| (parameters, body)));
        let health_conditions = source_hit_hook.as_ref()
            .map(|(_, body)| source_max_health_attack_health_conditions(body))
            .unwrap_or_default();
        let target_effect_count_multiplier = source_hit_hook.as_ref()
            .is_some_and(|(_, body)| source_max_health_attack_uses_target_effect_count(body));
        let required_stack_boolean_tag = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_stack_boolean_tag(&source, body));
        let mode_toggle_tag = source_mode_toggle_tag(&source);
        let cooldown_true_damage = source_hit_hook.as_ref().and_then(|(_, body)| {
            source_cooldown_gated_true_damage_branch(body, &source_methods)
        });
        let source_parameters = source_hit_hook.as_ref().map(|(parameters, _)| *parameters);
        let source_divisor = source_parameters.map(|(divisor, _)| divisor);
        let mut post_hit_effects = source_hit_hook.as_ref()
            .map(|(_, body)| discover_successful_hit_effects(body, &effect_fields))
            .unwrap_or_default();
        if post_hit_effects.is_empty() {
            post_hit_effects = compiled_max_health_post_hit_effects_in_hierarchy(
                &item.class_name, class_files, &effect_fields
            );
        }
        let source_return_value = source_hit_hook.as_ref()
            .and_then(|(_, body)| source_hit_hook_constant_return(body));

        let compiled_parameters = if source_parameters.is_none() {
            compiled_max_health_attack_parameters_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let compiled_return_value = if source_parameters.is_none() {
            compiled_max_health_attack_return_value_in_hierarchy(&item.class_name, class_files)
        } else {
            None
        };
        let Some((divisor, multiplier)) = source_parameters.or(compiled_parameters) else { continue; };
        rules.push(NativeMaxHealthAttackItemRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            divisor,
            multiplier,
            hit_return_value: source_return_value.or(compiled_return_value),
            post_hit_effects,
            health_conditions,
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier,
            required_stack_boolean_tag,
            mode_toggle_tag,
            lifesteal_on_hit: source_hit_hook.as_ref().is_some_and(|(_, body)| {
                source_max_health_attack_has_lifesteal(body)
            }),
            cooldown_true_damage,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

fn enhanced_class_returns_true(
    class_name: &str,
    method_name: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let simple_name = class_name.rsplit('/').next().unwrap_or(class_name);
    let class_decl = Regex::new(&format!(
        r"(?is)\bclass\s+{}\b[^{{]*\{{",
        regex::escape(simple_name)
    )).unwrap();
    let returns_true = Regex::new(r"(?is)\breturn\s+true\s*;").unwrap();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            let Some(class_match) = class_decl.find(&source) else { continue; };
            let open = class_match.end().saturating_sub(1);
            let Ok((class_body, _)) = crate::source::java::extract_balanced(&source, open, '{', '}') else { continue; };
            if source_method_bodies(&class_body).iter().any(|(name, body)| {
                name == method_name && returns_true.is_match(body)
            }) {
                return true;
            }
        }
    }

    // Compiled-only input: recognize a boolean marker method that returns true.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        if class.this_name().is_none_or(|name| name.rsplit('/').next() != Some(simple_name)) {
            continue;
        }
        for method in class.methods.iter().filter(|method| method.name == method_name && method.descriptor.ends_with(")Z")) {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            if instructions.windows(2).any(|window| window[0].opcode == 0x04 && window[1].opcode == 0xac) {
                return true;
            }
        }
    }
    false
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// applies a complete-set branch, and clamps the multiplier. No source method,
/// armor class, registry prefix, or mod namespace is assumed.
/// Recover simple IMaxReducible item hooks as multiplier rules. This deliberately
/// skips cooldown/NBT side-effect methods until their state adapters are available.
#[derive(Debug, Clone)]
struct NativeHeldItemDamageChargeProfile {
    tag: String,
    maximum: u32,
    charge_per_max_health_percent: f32,
    attack_threshold: u32,
    player_target_divisor: u32,
    other_target_divisor: u32,
    multiplier_divisor: u32,
}

/// Recover a held item's normalized incoming-damage charge and its charged melee
/// release. The tag, cap, charge rate, thresholds and target divisors all come
/// from source; no registry name or Lost Infinity class name is required.
fn source_held_item_damage_charge_profile(
    source: &str,
) -> Option<NativeHeldItemDamageChargeProfile> {
    let source = crate::source::java::strip_java_comments(source);
    let methods = source_method_bodies(&source);
    let (_, reduction_body) = methods.iter()
        .find(|(name, _)| name == "reduceMaxDamage")?;

    let charge_rate = Regex::new(
        r"(?is)Math\s*\.\s*round\s*\(\s*damage\s*/\s*player\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10000.0)?;
    let tag = Regex::new(
        r#"(?is)(?:func_74762_e|getInteger)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let tag_pattern = regex::escape(&tag);
    let write_pattern = Regex::new(&format!(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,"#
    )).ok()?;
    if !write_pattern.is_match(reduction_body) {
        return None;
    }
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*[^;]*(?:getInteger|func_74762_e)\s*\(")
        .ok()?.is_match(reduction_body) {
        return None;
    }
    let maximum = Regex::new(
        r"(?is)if\s*\(\s*newChargeTotal\s*>\s*(\d+)\s*\)"
    ).ok()?.captures(reduction_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0 && *value <= 1_000_000)?;
    if !Regex::new(r"(?is)newChargeTotal\s*=\s*\d+\s*;")
        .ok()?.is_match(reduction_body) {
        return None;
    }

    let (_, hit_body) = methods.iter().find(|(name, _)| {
        name.eq_ignore_ascii_case("func_77644_a")
            || name.eq_ignore_ascii_case("hitEntity")
            || name.eq_ignore_ascii_case("hurtEnemy")
    })?;
    if !write_pattern.is_match(hit_body) {
        return None;
    }
    let charge_read = Regex::new(&format!(
        r#"(?is)(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_74762_e|getInteger)\s*\(\s*"{tag_pattern}"\s*\)"#
    )).ok()?.captures(hit_body)?;
    let charge_variable = charge_read.get(1)?.as_str();
    let threshold = Regex::new(&format!(
        r"(?is)\b{}\s*>=\s*(\d+)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value > 0)?;
    let multiplier = Regex::new(&format!(
        r"(?is)(?:int|float|double)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Math\s*\.\s*floorDiv\s*\(\s*{}\s*,\s*(\d+)\s*\)",
        regex::escape(charge_variable)
    )).ok()?.captures(hit_body)?;
    let multiplier_variable = multiplier.get(1)?.as_str();
    let multiplier_divisor = multiplier.get(2)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;

    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(hit_body)?;
    let open = call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(hit_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    if arguments.len() < 4 {
        return None;
    }
    let divisor_variable = arguments.get(2)?.trim();
    let multiplier_argument = arguments.get(3)?.trim();
    if !Regex::new(&format!(r"(?is)\b{}\b", regex::escape(multiplier_variable)))
        .ok()?.is_match(multiplier_argument) {
        return None;
    }
    let divisor_declaration = Regex::new(&format!(
        r"(?is)(?:int|Integer)\s+{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures(hit_body)?;
    let player_target_divisor = divisor_declaration.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| *value > 0)?;
    if !Regex::new(r"(?is)\btarget\s+instanceof\s+(?:EntityPlayer|Player|ServerPlayer)\b")
        .ok()?.is_match(hit_body) {
        return None;
    }
    let other_target_divisor = Regex::new(&format!(
        r"(?is)\b{}\s*=\s*(\d+)",
        regex::escape(divisor_variable)
    )).ok()?.captures_iter(hit_body).filter_map(|capture| {
        capture.get(1)?.as_str().parse::<u32>().ok()
    }).find(|value| *value != player_target_divisor)
        .filter(|value| *value > 0)?;
    if !Regex::new(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag_pattern}"\s*,\s*0\s*\)"#
        )).ok()?.is_match(hit_body) {
        return None;
    }

    Some(NativeHeldItemDamageChargeProfile {
        tag,
        maximum,
        charge_per_max_health_percent: charge_rate,
        attack_threshold: threshold,
        player_target_divisor,
        other_target_divisor,
        multiplier_divisor,
    })
}

pub fn discover_held_item_reductions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReductionRule> {
    let class_implements = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxReducible\b"
    ).unwrap();
    let reduction = Regex::new(
        r"(?is)(?:newMulti\s*=\s*)?reductionMultiplier\s*-\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).unwrap();
    let health_threshold = Regex::new(
        r"(?is)(?:getHealth|func_110143_aJ)\s*\(\s*\)\s*>\s*[^;{}]*(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !class_implements.is_match(&item.source_text) {
            continue;
        }
        let bodies = source_method_bodies(&item.source_text);
        let Some((_, body)) = bodies.iter().find(|(name, _)| name == "reduceMaxDamage") else {
            continue;
        };
        if body.contains("showDurabilityBar") || body.contains("getTagCompound") || body.contains("lastUse") {
            continue;
        }
        let amounts = reduction.captures_iter(body)
            .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
            .collect::<Vec<_>>();
        if amounts.is_empty() || amounts.len() > 2 || !body.contains("return") {
            continue;
        }
        let threshold = health_threshold.captures(body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0);
        if amounts.len() == 2 && threshold.is_none() {
            continue;
        }
        if amounts.len() == 1 && threshold.is_some() {
            continue;
        }

        let charge = source_held_item_damage_charge_profile(&item.source_text);
        rules.push(NativeHeldItemReductionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            health_threshold_fraction: threshold.map(|divisor| 1.0 / divisor),
            above_threshold_reduction: amounts[0],
            at_or_below_threshold_reduction: amounts.get(1).copied().unwrap_or(amounts[0]),
            charge_tag: charge.as_ref().map(|profile| profile.tag.clone()),
            charge_maximum: charge.as_ref().map(|profile| profile.maximum).unwrap_or(0),
            charge_per_max_health_percent: charge.as_ref()
                .map(|profile| profile.charge_per_max_health_percent).unwrap_or(0.0),
            charge_attack_threshold: charge.as_ref().map(|profile| profile.attack_threshold).unwrap_or(0),
            charge_player_target_divisor: charge.as_ref().map(|profile| profile.player_target_divisor).unwrap_or(0),
            charge_other_target_divisor: charge.as_ref().map(|profile| profile.other_target_divisor).unwrap_or(0),
            charge_multiplier_divisor: charge.as_ref().map(|profile| profile.multiplier_divisor).unwrap_or(0),
            true_damage_reduction: bodies.iter()
                .find(|(name, _)| name == "trueReduceMaxDamage")
                .and_then(|(_, body)| {
                    let values = reduction.captures_iter(body)
                        .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                        .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                        .collect::<Vec<_>>();
                    (values.len() == 1
                        && body.matches("return").count() == 1
                        && !body.contains("if")
                        && !body.contains("getTagCompound")
                        && !body.contains("lastUse"))
                        .then_some(values[0])
                }),
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

/// Keep held-item rules even when the source mod has no recoverable custom armor set.
/// Some combat systems derive mitigation entirely from the items a player is holding.
/// Recover the source-backed reflection pattern independently for the normal and
/// true-damage IMaxNullable callbacks. More stateful callback bodies remain excluded.
pub fn discover_held_item_reactions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeHeldItemReactionRule> {
    let implements_nullable = Regex::new(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^{]*\bimplements\b[^{]*\bIMaxNullable\b"
    ).unwrap();
    let radius_pattern = Regex::new(
        r"(?is)(?:func_72314_?b\s*\(\s*(?:\(double\)\s*)?|inflate\s*\(\s*)(\d+(?:\.\d+)?)"
    ).unwrap();
    let delta = Regex::new(
        r"(?is)\b(?:float|double)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*originalDamage\s*-\s*newDamage"
    ).unwrap();
    let excludes_self = Regex::new(
        r"(?is)(?:func_110124_au|getUUID)\s*\(\s*\)\s*\.equals\s*\("
    ).unwrap();
    let living_entities = Regex::new(
        r"(?is)(?:EntityLivingBase|LivingEntity)\s*\.class"
    ).unwrap();
    let returns_new_damage = Regex::new(r"(?is)\breturn\s+newDamage\s*;").unwrap();
    let reflection_call = Regex::new(
        r"(?is)\bdealTrueDamage\s*\([^,]+,\s*[A-Za-z_$][A-Za-z0-9_$]*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).unwrap();

    let reflected_radius = |source: &str, method_name: &str| -> Option<f32> {
        let (_, body) = source_method_bodies(source).into_iter()
            .find(|(name, _)| name == method_name)?;
        if !delta.is_match(&body)
            || !excludes_self.is_match(&body)
            || !living_entities.is_match(&body)
            || !returns_new_damage.is_match(&body)
            || !reflection_call.is_match(&body)
        {
            return None;
        }
        let value = radius_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())?;
        (value.is_finite() && value > 0.0 && value <= 256.0).then_some(value)
    };

    let mut rules = Vec::new();
    for item in items {
        if item.source_text.is_empty() || !implements_nullable.is_match(&item.source_text) {
            continue;
        }
        let normal_radius = reflected_radius(&item.source_text, "nullableReaction");
        let true_radius = reflected_radius(&item.source_text, "trueNullableReaction");
        if normal_radius.is_none() && true_radius.is_none() {
            continue;
        }
        rules.push(NativeHeldItemReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            reflected_damage_radius: normal_radius.unwrap_or(0.0),
            true_damage_reflected_damage_radius: true_radius,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_held_item_reactions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReactionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reactions.append(&mut rules);
    plan.held_item_reactions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reactions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

/// Recover expiring entity bindings stored on held items and used by custom
/// max-health damage to reject attacks from a bound attacker. The source must
/// show entity-id capture, timestamp capture, and a matching expiry comparison.
pub fn discover_bound_target_damage_restrictions(
    items: &[NativeHeldItemReductionInput],
) -> Vec<NativeBoundTargetDamageRestrictionRule> {
    let entity_id_local = Regex::new(
        r"(?is)\b(?:int|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_145782_y|getId)\s*\(\s*\)\s*;"
    ).unwrap();
    let id_write = Regex::new(
        r#"(?is)(?:func_74768_a|putInt)\s*\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"#
    ).unwrap();
    let time_write = Regex::new(
        r#"(?is)(?:func_74772_a|putLong)\s*\(\s*["']([^"']+)["']\s*,\s*System\.currentTimeMillis\s*\(\s*\)\s*\)"#
    ).unwrap();
    let expiry_check = Regex::new(
        r#"(?is)System\.currentTimeMillis\s*\(\s*\)\s*<\s*[A-Za-z_$][A-Za-z0-9_$]*\.(?:func_74763_f|getLong)\s*\(\s*["']([^"']+)["']\s*\)\s*\+\s*(\d+)(?:L|l)?"#
    ).unwrap();

    let mut rules = Vec::new();
    for item in items {
        let source = item.source_text.as_str();
        if source.trim().is_empty() { continue; }
        let id_locals = entity_id_local.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        if id_locals.is_empty() { continue; }
        let id_tags = id_write.captures_iter(source)
            .filter(|capture| capture.get(2).is_some_and(|value| id_locals.contains(value.as_str())))
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let time_tags = time_write.captures_iter(source)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        let expiries = expiry_check.captures_iter(source)
            .filter_map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().parse::<u64>().ok()?,
            )))
            .collect::<BTreeMap<_, _>>();
        let mut paired_ids = Vec::new();
        let mut paired_times = Vec::new();
        for id_tag in id_tags {
            let Some(suffix) = id_tag.strip_prefix("id") else { continue; };
            let time_tag = format!("time{suffix}");
            if time_tags.contains(&time_tag) {
                paired_ids.push(id_tag);
                paired_times.push(time_tag);
            }
        }
        let windows = expiries.iter()
            .filter(|(tag, _)| time_tags.contains(*tag))
            .map(|(_, window)| *window)
            .collect::<BTreeSet<_>>();
        if paired_ids.is_empty() || windows.len() != 1 { continue; }
        let Some(expiry_millis) = windows.first().copied().filter(|value| *value > 0) else { continue; };
        rules.push(NativeBoundTargetDamageRestrictionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            entity_id_tags: paired_ids,
            timestamp_tags: paired_times,
            expiry_millis,
        });
    }
    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    rules
}

pub fn merge_bound_target_damage_restrictions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeBoundTargetDamageRestrictionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.bound_target_restrictions.append(&mut rules);
    plan.bound_target_restrictions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.bound_target_restrictions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

pub fn merge_held_item_reductions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeHeldItemReductionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.held_item_reductions.append(&mut rules);
    plan.held_item_reductions.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    plan.held_item_reductions.dedup_by(|left, right| left.registry_name == right.registry_name);
    Some(plan)
}

fn simple_java_class_name(value: &str) -> &str {
    value.rsplit(['/', '.']).next().unwrap_or(value)
}

fn class_is_derived_from(
    class_name: &str,
    base_class: &str,
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
) -> bool {
    let target = simple_java_class_name(base_class);
    let child = simple_java_class_name(class_name);
    if child == target { return true; }

    let declaration = Regex::new(
        r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)(?:\s+extends\s+([A-Za-z0-9_$.]+))?"
    ).unwrap();
    let mut parents = BTreeMap::<String, String>::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for capture in declaration.captures_iter(&source) {
                let (Some(class_name), Some(parent_name)) = (capture.get(1), capture.get(2)) else { continue; };
                parents.insert(
                    class_name.as_str().to_owned(),
                    simple_java_class_name(parent_name.as_str()).to_owned(),
                );
            }
        }
    }

    // Compiled-only classes expose their direct superclass in the class-file header.
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let (Some(name), Some(parent)) = (class.this_name(), class.super_name()) else { continue; };
        parents.insert(
            simple_java_class_name(name).to_owned(),
            simple_java_class_name(parent).to_owned(),
        );
    }

    let mut current = child.to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if !visited.insert(current.clone()) { break; }
        let Some(parent) = parents.get(&current) else { break; };
        if parent == target { return true; }
        current = parent.clone();
    }
    false
}

fn compiled_equipment_reduction_candidate(
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<(f32, f32, f32, f32, f32, String, Option<String>)> {
    let mut best = None::<(f32, f32, f32, f32, f32, String, Option<String>)>;
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            let mut calls = Vec::<(String, String, String)>::new();
            let mut instance_types = Vec::<String>::new();
            let mut float_constants = Vec::<(usize, f32)>::new();
            let mut max_call_offsets = BTreeSet::new();

            for instruction in &instructions {
                match instruction.opcode {
                    0xb6..=0xb9 if instruction.operands.len() >= 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(reference) = class.member_reference(index) {
                            if reference.0 == "java/lang/Math" && reference.1 == "max" {
                                max_call_offsets.insert(instruction.offset);
                            }
                            calls.push(reference);
                        }
                    }
                    0xc1 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(name) = class.class_name(index) {
                            instance_types.push(name.rsplit('/').next().unwrap_or(name).to_owned());
                        }
                    }
                    0x12 if instruction.operands.len() == 1 => {
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(instruction.operands[0] as u16) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x13 if instruction.operands.len() == 2 => {
                        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        if let Some(crate::bytecode::ConstantValue::Float(value)) = class.constant(index) {
                            float_constants.push((instruction.offset, value));
                        }
                    }
                    0x0b => float_constants.push((instruction.offset, 0.0)),
                    0x0c => float_constants.push((instruction.offset, 1.0)),
                    0x0d => float_constants.push((instruction.offset, 2.0)),
                    _ => {}
                }
            }

            let has_armor_inventory = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "getArmorInventoryList" | "getArmorSlots" | "func_184193_aE" | "armorSlots")
            });
            let has_complete_set = calls.iter().any(|(_, name, _)| {
                matches!(name.as_str(), "isWearingAnySet" | "isWearingFullSet" | "hasFullSet" | "hasCompleteSet" | "isFullSet")
            });
            let Some(base_class) = instance_types.first().cloned() else { continue; };
            if !has_armor_inventory || !has_complete_set || max_call_offsets.is_empty() { continue; }

            let mut reductions = Vec::new();
            for (offset, value) in &float_constants {
                if !value.is_finite() || *value <= 0.0 || *value >= 1.0 { continue; }
                let Some(index) = instructions.iter().position(|instruction| instruction.offset == *offset) else { continue; };
                if instructions.iter().skip(index + 1).take(3).any(|instruction| instruction.opcode == 0x66) {
                    reductions.push(*value);
                }
            }
            reductions.sort_by(f32::total_cmp);
            reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
            if reductions.len() < 2 { continue; }

            let Some(minimum) = float_constants.iter().find_map(|(offset, value)| {
                if (*value - 0.2).abs() > 0.0001 { return None; }
                max_call_offsets.iter().any(|call_offset| call_offset > offset && call_offset - offset <= 16)
                    .then_some(*value)
            }) else { continue; };

            let enhanced_method = calls.iter().find_map(|(_, name, _)| {
                let lower = name.to_ascii_lowercase();
                ["prime", "enhanced", "upgraded", "elite", "advanced"]
                    .iter().any(|marker| lower.contains(marker))
                    .then(|| name.clone())
            });
            let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
            if best.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                best = Some((
                    score, reductions[0], reductions[1],
                    *reductions.last().unwrap_or(&reductions[1]),
                    minimum, base_class, enhanced_method
                ));
            }
        }
    }
    best.map(|(score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)| {
        (score, per_piece, normal_bonus, enhanced_bonus, minimum, base_class, method)
    })
}

/// Recover a source mod's equipment multiplier from a method that iterates armor,
/// checks a custom armor base type, applies a complete-set branch, and clamps the
/// result. Registry names and the base class are both discovered from source/bytecode.
pub fn discover_equipment_damage_reduction(
    roots: &[PathBuf],
    class_files: &BTreeMap<String, PathBuf>,
    sets: &[NativeArmorSetReductionInput],
) -> Option<NativeEquipmentReductionPlan> {
    let armor_inventory = Regex::new(
        r"(?i)(?:getArmorInventoryList|getArmorSlots|func_184193_aE|armorSlots)"
    ).unwrap();
    let complete_set = Regex::new(
        r"(?i)(?:isWearingAnySet|isWearingFullSet|hasFullSet|hasCompleteSet|isFullSet)"
    ).unwrap();
    let armor_base_type = Regex::new(r"(?i)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").unwrap();
    let subtract = Regex::new(r"(?i)-=\s*(\d+(?:\.\d+)?)[fFdD]?").unwrap();
    let floor = Regex::new(
        r"(?is)Math\s*\.\s*max\s*\(\s*[^,]+,\s*(\d*\.\d+)\s*[fF]?\s*\)"
    ).unwrap();
    let method_call = Regex::new(r"(?i)\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").unwrap();

    let mut candidate: Option<(f32, f32, f32, f32, f32, String, Option<String>)> = None;
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            for (_, body) in source_method_bodies(&source) {
                if !armor_inventory.is_match(&body)
                    || !complete_set.is_match(&body)
                { continue; }
                let Some(base_class) = armor_base_type.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .map(|value| value.as_str().to_owned())
                else { continue; };
                let Some(minimum) = floor.captures(&body)
                    .and_then(|capture| capture.get(1))
                    .and_then(|value| value.as_str().parse::<f32>().ok())
                else { continue; };

                let mut reductions = subtract.captures_iter(&body)
                    .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
                    .filter(|value| value.is_finite() && *value > 0.0 && *value < 1.0)
                    .collect::<Vec<_>>();
                reductions.sort_by(f32::total_cmp);
                reductions.dedup_by(|left, right| (*left - *right).abs() < 0.000001);
                if reductions.len() < 2 { continue; }

                let per_piece = reductions[0];
                let normal_bonus = reductions.get(1).copied().unwrap_or(per_piece);
                let enhanced_bonus = reductions.last().copied().unwrap_or(normal_bonus);
                let enhanced_method = method_call.captures_iter(&body).find_map(|capture| {
                    let name = capture.get(1)?.as_str();
                    let lower = name.to_ascii_lowercase();
                    ["prime", "enhanced", "upgraded", "elite", "advanced"]
                        .iter().any(|marker| lower.contains(marker))
                        .then(|| name.to_owned())
                });
                let score = reductions.len() as f32 + if enhanced_method.is_some() { 2.0 } else { 0.0 };
                if candidate.as_ref().is_none_or(|(old_score, ..)| score > *old_score) {
                    candidate = Some((
                        score, per_piece, normal_bonus, enhanced_bonus, minimum,
                        base_class, enhanced_method
                    ));
                }
            }
        }
    }

    let candidate = candidate.or_else(|| compiled_equipment_reduction_candidate(class_files));
    let (_, per_piece_reduction, normal_set_bonus, enhanced_set_bonus, minimum_multiplier, base_class, enhanced_method) =
        candidate?;

    let mut armor_piece_ids = BTreeSet::new();
    let mut enhanced_piece_ids = BTreeSet::new();
    let mut armor_sets = Vec::new();
    for set in sets {
        let mut valid_pieces = Vec::<(String, String)>::new();
        for (registry_name, piece_class) in set.registry_names.iter().zip(set.piece_classes.iter()) {
            if !class_is_derived_from(piece_class, &base_class, roots, class_files) { continue; }
            let id = registry_name.rsplit(':').next().unwrap_or(registry_name)
                .trim().to_ascii_lowercase();
            if id.is_empty() { continue; }
            armor_piece_ids.insert(id.clone());
            if enhanced_method.as_deref().is_some_and(|method| {
                enhanced_class_returns_true(piece_class, method, roots, class_files)
            }) {
                enhanced_piece_ids.insert(id.clone());
            }
            valid_pieces.push((id, piece_class.clone()));
        }
        let mut registry_names = valid_pieces.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
        registry_names.sort();
        registry_names.dedup();
        if registry_names.len() == 4 {
            armor_sets.push(NativeArmorSetReductionRule { registry_names });
        }
    }

    if armor_piece_ids.is_empty() || armor_sets.is_empty() { return None; }
    Some(NativeEquipmentReductionPlan {
        per_piece_reduction,
        normal_set_bonus,
        enhanced_set_bonus,
        minimum_multiplier,
        armor_piece_ids: armor_piece_ids.into_iter().collect(),
        enhanced_piece_ids: enhanced_piece_ids.into_iter().collect(),
        armor_sets,
        held_item_reductions: Vec::new(),
        held_item_reactions: Vec::new(),
        nullable_projectile_reactions: Vec::new(),
        bound_target_restrictions: Vec::new(),
        armor_set_auras: Vec::new(),
    })
}

fn aura_health_fractions(expression: &str) -> Option<(f32, Option<f32>)> {
    let regex = Regex::new(
        r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?\(?\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\?\s*)?(\d+(?:\.\d+)?)(?:\s*:\s*(\d+(?:\.\d+)?))?"
    ).ok()?;
    let capture = regex.captures(expression)?;
    let low = capture.get(1)?.as_str().parse::<f32>().ok()?;
    if let Some(high) = capture.get(2).and_then(|value| value.as_str().parse::<f32>().ok()) {
        (low > 0.0 && high > 0.0).then_some((1.0 / high, Some(1.0 / low)))
    } else {
        (low > 0.0).then_some((1.0 / low, None))
    }
}

fn aura_damage_divisors(expression: &str) -> Option<(u32, Option<u32>)> {
    let regex = Regex::new(r"(?is)\?\s*(\d+)\s*:\s*(\d+)").ok()?;
    if let Some(capture) = regex.captures(expression) {
        let low = capture.get(1)?.as_str().parse::<u32>().ok()?;
        let high = capture.get(2)?.as_str().parse::<u32>().ok()?;
        return (low > 0 && high > 0).then_some((high, Some(low)));
    }
    let regex = Regex::new(r"^\s*(\d+)\s*$").ok()?;
    let value = regex.captures(expression)?.get(1)?.as_str().parse::<u32>().ok()?;
    (value > 0).then_some((value, None))
}

fn recover_armor_set_aura(source: &str, registry_names: &[String]) -> Option<NativeArmorSetAuraRule> {
    let source = crate::source::java::strip_java_comments(source);
    let interval = Regex::new(r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0").ok()?;
    let radius = Regex::new(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*,\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)"
    ).ok()?;
    let threshold = Regex::new(
        r"(?is)(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*<=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(?:\(float\)\s*)?(\d+(?:\.\d+)?)"
    ).ok()?;
    let damage_call = Regex::new(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let heal_call = Regex::new(r"(?is)Math\s*\.\s*min\s*\(").ok()?;
    let players_only = Regex::new(
        r"(?is)\bfor\s*\(\s*(?:EntityPlayer|ServerPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?;

    for (_, body) in source_method_bodies(&source) {
        if !damage_call.is_match(&body) { continue; }
        let Some(ticks) = interval.captures(&body)
            .and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<u32>().ok())
            .filter(|v| *v > 0 && *v <= 1200) else { continue; };
        let Some(r) = radius.captures(&body) else { continue; };
        let (Some(x),Some(y),Some(z)) = (r.get(1),r.get(2),r.get(3)) else { continue; };
        let (Ok(x),Ok(y),Ok(z)) = (x.as_str().parse::<f32>(),y.as_str().parse::<f32>(),z.as_str().parse::<f32>()) else { continue; };
        if [x,y,z].iter().any(|v| !v.is_finite() || *v <= 0.0 || *v > 256.0) { continue; }

        let mut damage_expr = None;
        for call in damage_call.find_iter(&body) {
            let open = call.end().checked_sub(1)?;
            let (args,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
            let args = crate::source::java::split_top_level(&args,',');
            if args.len() >= 3 { damage_expr = args.last().map(|v| v.trim().to_owned()); break; }
        }
        let Some(damage_expr) = damage_expr else { continue; };
        let (damage_high,damage_low) = aura_damage_divisors(&damage_expr)?;
        let threshold = threshold.captures(&body).and_then(|c| c.get(1))
            .and_then(|v| v.as_str().parse::<f32>().ok())
            .and_then(|v| (v > 0.0).then_some(1.0/v));
        if damage_low.is_some() && threshold.is_none() { continue; }

        let Some(heal) = heal_call.find(&body) else { continue; };
        let open = heal.end().checked_sub(1)?;
        let (heal_body,_) = crate::source::java::extract_balanced(&body,open,'(',')').ok()?;
        let args = crate::source::java::split_top_level(&heal_body,',');
        if args.len() != 2 { continue; }
        let Some((heal_high,heal_low)) = aura_health_fractions(&args[0]) else { continue; };
        let Some((cap_high,cap_low)) = aura_health_fractions(&args[1]) else { continue; };
        if heal_low.is_some() != threshold.is_some() || cap_low.is_some() != threshold.is_some() { continue; }

        let mut ids = registry_names.iter().map(|v| v.rsplit(':').next().unwrap_or(v).trim().to_ascii_lowercase())
            .filter(|v| !v.is_empty()).collect::<Vec<_>>();
        ids.sort(); ids.dedup();
        if ids.len() != 4 { continue; }
        return Some(NativeArmorSetAuraRule {
            registry_names: ids,
            interval_ticks: ticks,
            radius_x: x, radius_y: y, radius_z: z,
            target_players_only: players_only.is_match(&body),
            damage_divisor_above_threshold: damage_high,
            damage_divisor_below_threshold: damage_low,
            health_threshold_fraction: threshold,
            heal_per_target_above_fraction: heal_high,
            heal_per_target_below_fraction: heal_low,
            heal_cap_above_fraction: cap_high,
            heal_cap_below_fraction: cap_low,
        });
    }
    None
}

/// Recover full-set aura handlers from armor piece source; runtime set identity is
/// determined by all four registered item IDs, not by the original class name.
pub fn discover_armor_set_auras(inputs: &[NativeArmorSetAuraInput]) -> Vec<NativeArmorSetAuraRule> {
    let mut output = Vec::new();
    for input in inputs {
        let mut seen = BTreeSet::new();
        for source in &input.source_texts {
            if source.trim().is_empty() || !seen.insert(source) { continue; }
            if let Some(rule) = recover_armor_set_aura(source,&input.registry_names) {
                output.push(rule);
                break;
            }
        }
    }
    output.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    output.dedup_by(|a,b| a.registry_names == b.registry_names);
    output
}

pub fn merge_armor_set_auras(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeArmorSetAuraRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() { return plan; }
    let mut plan = plan.unwrap_or_default();
    plan.armor_set_auras.append(&mut rules);
    plan.armor_set_auras.sort_by(|a,b| a.registry_names.cmp(&b.registry_names));
    plan.armor_set_auras.dedup_by(|a,b| a.registry_names == b.registry_names);
    Some(plan)
}

fn java_float_literal(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

/// Generate the equipment multiplier used by custom max-health damage. Vanilla
/// damage remains governed by vanilla armor attributes and ordinary damage tags.
pub fn generate_equipment_damage_reduction_java(
    package: &str,
    mod_id: &str,
    plan: Option<&NativeEquipmentReductionPlan>,
) -> String {
    let plan = plan.cloned().unwrap_or_default();
    let item_location = |id: &str| {
        format!(
            "ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\")",
            id.replace('\\', "").replace('"', "")
        )
    };
    let pieces = plan.armor_piece_ids.iter()
        .map(|id| format!("        {}", item_location(id)))
        .collect::<Vec<_>>().join(",\n");
    let enhanced_pieces = plan.enhanced_piece_ids.iter()
        .map(|id| format!("        {}", item_location(id)))
        .collect::<Vec<_>>().join(",\n");
    let reaction_rules = plan.held_item_reactions.iter().map(|rule| {
        let true_radius = rule.true_damage_reflected_damage_radius
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        format!(
            "        new ReactionRule({}, {}, {})",
            item_location(&rule.registry_name),
            java_float_literal(rule.reflected_damage_radius),
            true_radius
        )
    }).collect::<Vec<_>>().join(",\n");
    let nullable_projectile_rules = plan.nullable_projectile_reactions.iter().map(|rule| format!(
        "        new NullableProjectileRule({}, {}, {}D, {}D, {}D, {}D, {}D, {}D, {}, {}L)",
        item_location(&rule.registry_name),
        item_location(&rule.projectile_registry_name),
        rule.radius,
        rule.velocity_scale,
        rule.vertical_velocity,
        rule.angle_step,
        rule.maximum_angle,
        rule.spawn_y_offset,
        java_string_literal(&rule.cooldown_tag),
        rule.cooldown_millis
    )).collect::<Vec<_>>().join(",\n");
    let bound_target_rules = plan.bound_target_restrictions.iter().map(|rule| {
        let id_tags = rule.entity_id_tags.iter().map(|tag| java_string_literal(tag))
            .collect::<Vec<_>>().join(", ");
        let timestamp_tags = rule.timestamp_tags.iter().map(|tag| java_string_literal(tag))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new BoundTargetRule({}, List.of({}), List.of({}), {}L)",
            item_location(&rule.registry_name), id_tags, timestamp_tags, rule.expiry_millis
        )
    }).collect::<Vec<_>>().join(",\n");
    let held_rules = plan.held_item_reductions.iter().map(|rule| {
        let threshold = rule.health_threshold_fraction
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        let charge_tag = rule.charge_tag.as_deref()
            .map(java_string_literal).unwrap_or_else(|| "null".to_owned());
        let true_damage_reduction = rule.true_damage_reduction
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        format!(
            "        new HeldRule({}, {}, {}, {}, {}, {}, {}F, {}, {}, {}, {}, {})",
            item_location(&rule.registry_name),
            threshold,
            java_float_literal(rule.above_threshold_reduction),
            java_float_literal(rule.at_or_below_threshold_reduction),
            charge_tag,
            rule.charge_maximum,
            rule.charge_per_max_health_percent,
            rule.charge_attack_threshold,
            rule.charge_player_target_divisor,
            rule.charge_other_target_divisor,
            rule.charge_multiplier_divisor,
            true_damage_reduction
        )
    }).collect::<Vec<_>>().join(",\n");
    let aura_rules = plan.armor_set_auras.iter().filter_map(|rule| {
        if rule.registry_names.len() != 4 { return None; }
        let ids = rule.registry_names.iter().map(|id| item_location(id))
            .collect::<Vec<_>>().join(", ");
        let below_divisor = rule.damage_divisor_below_threshold.unwrap_or(0);
        let threshold = rule.health_threshold_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        let heal_below = rule.heal_per_target_below_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        let cap_below = rule.heal_cap_below_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        Some(format!(
            "        new AuraRule(Set.of({ids}), {}, {}D, {}D, {}D, {}, {}, {}, {}, {}, {}, {}, {})",
            rule.interval_ticks, rule.radius_x, rule.radius_y, rule.radius_z,
            rule.target_players_only, rule.damage_divisor_above_threshold, below_divisor,
            threshold, java_float_literal(rule.heal_per_target_above_fraction), heal_below,
            java_float_literal(rule.heal_cap_above_fraction), cap_below
        ))
    }).collect::<Vec<_>>().join(",\n");
    let sets = plan.armor_sets.iter().filter_map(|set| {
        let ids = set.registry_names.iter().map(|id| item_location(id))
            .collect::<Vec<_>>().join(", ");
        (set.registry_names.len() == 4).then(|| format!(
            "        new SetRule(Set.of({ids}))"
        ))
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.HashSet;
import java.util.List;
import java.util.Set;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.projectile.Projectile;
import {package}.NeoForgeMod;
import {package}.entity.*;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

/** Equipment mitigation and armor auras recovered from legacy source behavior. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class EquipmentDamageReduction {{
    private static final float PER_PIECE = {per_piece};
    private static final float NORMAL_SET_BONUS = {normal_bonus};
    private static final float ENHANCED_SET_BONUS = {enhanced_bonus};
    private static final float MINIMUM_MULTIPLIER = {minimum};
    private static final Set<ResourceLocation> ARMOR_PIECES = Set.of(
{pieces}
    );
    private static final Set<ResourceLocation> ENHANCED_PIECES = Set.of(
{enhanced_pieces}
    );
    private static final List<SetRule> ARMOR_SETS = List.of(
{sets}
    );
    private static final List<HeldRule> HELD_ITEM_RULES = List.of(
{held_rules}
    );
    private static final List<HeldRule> TRUE_HELD_ITEM_RULES = HELD_ITEM_RULES.stream()
        .filter(rule -> rule.trueDamageReduction() >= 0.0F).toList();
    private static final List<ReactionRule> HELD_ITEM_REACTIONS = List.of(
{reaction_rules}
    );
    private static final List<NullableProjectileRule> NULLABLE_PROJECTILE_REACTIONS = List.of(
{nullable_projectile_rules}
    );
    private static final List<BoundTargetRule> BOUND_TARGET_RESTRICTIONS = List.of(
{bound_target_rules}
    );
    private static final List<AuraRule> ARMOR_AURAS = List.of(
{aura_rules}
    );

    private record SetRule(Set<ResourceLocation> pieces) {{}}
    private record HeldRule(ResourceLocation item, float healthThreshold, float aboveReduction, float belowReduction,
        String chargeTag, int chargeMaximum, float chargePerMaxHealthPercent, int chargeAttackThreshold,
        int chargePlayerTargetDivisor, int chargeOtherTargetDivisor, int chargeMultiplierDivisor,
        float trueDamageReduction) {{}}
    private record ReactionRule(ResourceLocation item, float radius, float trueDamageRadius) {{}}
    private record NullableProjectileRule(ResourceLocation item, ResourceLocation projectile,
        double radius, double velocityScale, double verticalVelocity, double angleStep,
        double maximumAngle, double spawnYOffset, String cooldownTag, long cooldownMillis) {{}}
    private record BoundTargetRule(ResourceLocation item, List<String> idTags,
        List<String> timestampTags, long windowMillis) {{}}
    private record AuraRule(Set<ResourceLocation> pieces, int interval, double radiusX, double radiusY,
        double radiusZ, boolean playersOnly, int damageAbove, int damageBelow, float healthThreshold,
        float healPerTargetAbove, float healPerTargetBelow, float healCapAbove, float healCapBelow) {{}}

    private EquipmentDamageReduction() {{}}

    @SubscribeEvent
    public static void onPlayerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide() || ARMOR_AURAS.isEmpty()) return;
        for (AuraRule rule : ARMOR_AURAS) {{
            if (player.tickCount % rule.interval() != 0) continue;
            Set<ResourceLocation> worn = new HashSet<>();
            for (ItemStack stack : player.getArmorSlots()) {{
                if (!stack.isEmpty()) worn.add(BuiltInRegistries.ITEM.getKey(stack.getItem()));
            }}
            if (!worn.containsAll(rule.pieces())) continue;
            boolean below = rule.healthThreshold() >= 0.0F
                && player.getHealth() <= player.getMaxHealth() * rule.healthThreshold();
            int divisor = below && rule.damageBelow() > 0 ? rule.damageBelow() : rule.damageAbove();
            AABB bounds = player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ());
            List<? extends LivingEntity> targets = rule.playersOnly()
                ? player.level().getEntitiesOfClass(Player.class, bounds, target -> target != player)
                : player.level().getEntitiesOfClass(LivingEntity.class, bounds, target -> target != player);
            int drained = 0;
            for (LivingEntity target : targets) {{
                drained++;
                CombatDamage.dealMaxHealthDamage(player, target, divisor, 1.0F);
            }}
            if (drained > 0) {{
                float perTarget = below && rule.healPerTargetBelow() >= 0.0F
                    ? rule.healPerTargetBelow() : rule.healPerTargetAbove();
                float cap = below && rule.healCapBelow() >= 0.0F
                    ? rule.healCapBelow() : rule.healCapAbove();
                player.heal(Math.min(drained * player.getMaxHealth() * perTarget,
                    player.getMaxHealth() * cap));
            }}
        }}
    }}

    @SubscribeEvent
    public static void onHeldChargeAttack(AttackEntityEvent event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        if (!(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack held = player.getMainHandItem();
        if (held.isEmpty()) return;
        ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
        if (heldId == null) return;
        for (HeldRule rule : HELD_ITEM_RULES) {{
            if (rule.chargeTag() == null || !heldId.equals(rule.item())) continue;
            CompoundTag customData = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            int charge = customData.getInt(rule.chargeTag());
            if (charge < rule.chargeAttackThreshold()) return;
            int divisor = target instanceof Player
                ? rule.chargePlayerTargetDivisor() : rule.chargeOtherTargetDivisor();
            if (divisor <= 0 || rule.chargeMultiplierDivisor() <= 0) return;
            float multiplier = (float)Math.floorDiv(charge, rule.chargeMultiplierDivisor());
            customData.putInt(rule.chargeTag(), 0);
            held.set(DataComponents.CUSTOM_DATA, CustomData.of(customData));
            CombatDamage.dealMaxHealthDamage(player, target, divisor, multiplier);
            return;
        }}
    }}

    public static float apply(LivingEntity target, float damage, DamageResult result) {{
        return apply(target, result == null ? null : result.getAttacker(), damage, result);
    }}

    public static float apply(LivingEntity target, Entity attacker, float damage, DamageResult result) {{
        if (!(target instanceof Player player) || damage <= 0.0F ||
            (ARMOR_PIECES.isEmpty() && HELD_ITEM_RULES.isEmpty()
                && HELD_ITEM_REACTIONS.isEmpty() && NULLABLE_PROJECTILE_REACTIONS.isEmpty()
                && BOUND_TARGET_RESTRICTIONS.isEmpty())) {{
            return damage;
        }}
        if (attacker != null && !BOUND_TARGET_RESTRICTIONS.isEmpty()) {{
            long now = System.currentTimeMillis();
            for (BoundTargetRule rule : BOUND_TARGET_RESTRICTIONS) {{
                for (ItemStack stack : player.getInventory().items) {{
                    if (stack.isEmpty()) continue;
                    ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
                    if (!rule.item().equals(id)) continue;
                    CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    int pairCount = Math.min(rule.idTags().size(), rule.timestampTags().size());
                    for (int pair = 0; pair < pairCount; pair++) {{
                        if (data.getInt(rule.idTags().get(pair)) == attacker.getId()
                            && now < data.getLong(rule.timestampTags().get(pair)) + rule.windowMillis()) {{
                            result.markInvalid();
                            return 0.0F;
                        }}
                    }}
                }}
            }}
        }}
        float multiplier = 1.0F;
        Set<ResourceLocation> worn = new HashSet<>();
        for (ItemStack stack : player.getArmorSlots()) {{
            if (stack.isEmpty()) continue;
            ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (ARMOR_PIECES.contains(id)) {{
                multiplier -= PER_PIECE;
                worn.add(id);
            }}
        }}

        boolean completeSet = ARMOR_SETS.stream().anyMatch(rule -> worn.containsAll(rule.pieces()));
        if (completeSet) {{
            boolean enhanced = worn.stream().anyMatch(ENHANCED_PIECES::contains);
            multiplier -= enhanced ? ENHANCED_SET_BONUS : NORMAL_SET_BONUS;
        }}

        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (HeldRule rule : HELD_ITEM_RULES) {{
                if (!heldId.equals(rule.item())) continue;
                float reduction = rule.healthThreshold() < 0.0F
                    ? rule.aboveReduction()
                    : player.getHealth() > player.getMaxHealth() * rule.healthThreshold()
                        ? rule.aboveReduction() : rule.belowReduction();
                multiplier -= reduction;
                if (rule.chargeTag() != null && player.getMaxHealth() > 0.0F) {{
                    CompoundTag customData = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    int gained = Math.max(0, Math.round(damage / player.getMaxHealth()
                        * rule.chargePerMaxHealthPercent()));
                    int updated = Math.min(rule.chargeMaximum(), customData.getInt(rule.chargeTag()) + gained);
                    customData.putInt(rule.chargeTag(), updated);
                    held.set(DataComponents.CUSTOM_DATA, CustomData.of(customData));
                }}
            }}
        }}

        multiplier = Math.max(multiplier, MINIMUM_MULTIPLIER);
        float adjusted = damage * multiplier;
        float reduced = damage - adjusted;
        if (reduced > 0.0F) result.addReduction(reduced);
        applyHeldItemReactions(player, damage, adjusted, false);
        return applyNullableProjectileReactions(player, adjusted, result);
    }}

    public static float applyTrueDamage(LivingEntity target, float damage, DamageResult result) {{
        if (!(target instanceof Player player) || damage <= 0.0F ||
            (TRUE_HELD_ITEM_RULES.isEmpty() && HELD_ITEM_REACTIONS.isEmpty()
                && NULLABLE_PROJECTILE_REACTIONS.isEmpty())) return damage;
        float multiplier = 1.0F;
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (HeldRule rule : TRUE_HELD_ITEM_RULES) {{
                if (heldId.equals(rule.item())) multiplier -= rule.trueDamageReduction();
            }}
        }}
        multiplier = Math.max(Math.max(0.2F, MINIMUM_MULTIPLIER), multiplier);
        float adjusted = damage * multiplier;
        if (damage > adjusted) result.addReduction(damage - adjusted);
        applyHeldItemReactions(player, damage, adjusted, true);
        return applyNullableProjectileReactions(player, adjusted, result);
    }}

    private static void applyHeldItemReactions(
        Player player, float originalDamage, float adjustedDamage, boolean trueDamage
    ) {{
        if (HELD_ITEM_REACTIONS.isEmpty() || player.level().isClientSide) return;
        float mitigatedDamage = originalDamage - adjustedDamage;
        if (mitigatedDamage <= 0.0F) return;
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (ReactionRule rule : HELD_ITEM_REACTIONS) {{
                if (!heldId.equals(rule.item())) continue;
                if (trueDamage && rule.trueDamageRadius() > 0.0F) {{
                    reflectMitigatedDamage(player, mitigatedDamage, rule.trueDamageRadius());
                }}
                // IMaxAttack.performTrueReduction invokes both trueNullableReaction
                // and nullableReaction for true damage; normal max-health damage
                // invokes nullableReaction only.
                if (rule.radius() > 0.0F) {{
                    reflectMitigatedDamage(player, mitigatedDamage, rule.radius());
                }}
            }}
        }}
    }}

    private static float applyNullableProjectileReactions(Player player, float damage, DamageResult result) {{
        if (NULLABLE_PROJECTILE_REACTIONS.isEmpty() || player.level().isClientSide()) return damage;
        long now = System.currentTimeMillis();
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (NullableProjectileRule rule : NULLABLE_PROJECTILE_REACTIONS) {{
                if (!rule.item().equals(heldId)) continue;
                CompoundTag data = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                long lastUse = data.getLong(rule.cooldownTag());
                if (lastUse > 0L && now - lastUse < rule.cooldownMillis()) continue;
                Entity created = BuiltInRegistries.ENTITY_TYPE.get(rule.projectile()).create(player.level());
                if (!(created instanceof Projectile projectile)) continue;
                projectile.setOwner(player);
                int spawned = 0;
                for (double angle = 0.0D; angle <= rule.maximumAngle() + 1.0E-8D; angle += rule.angleStep()) {{
                    Entity shotEntity = angle == 0.0D ? projectile
                        : BuiltInRegistries.ENTITY_TYPE.get(rule.projectile()).create(player.level());
                    if (!(shotEntity instanceof Projectile shot)) continue;
                    shot.setOwner(player);
                    shot.setPos(player.getX(), player.getY() + rule.spawnYOffset(), player.getZ());
                    shot.setDeltaMovement(
                        Math.cos(angle) * rule.radius() * rule.velocityScale(),
                        rule.verticalVelocity(),
                        Math.sin(angle) * rule.radius() * rule.velocityScale()
                    );
                    player.level().addFreshEntity(shot);
                    spawned++;
                }}
                if (spawned > 0) {{
                    data.putLong(rule.cooldownTag(), now);
                    held.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                    result.markMissed();
                    return 0.0F;
                }}
            }}
        }}
        return damage;
    }}

    private static void reflectMitigatedDamage(Player player, float mitigatedDamage, float radius) {{
        for (LivingEntity nearby : player.level().getEntitiesOfClass(
            LivingEntity.class, player.getBoundingBox().inflate(radius)
        )) {{
            if (nearby != player) {{
                CombatDamage.dealTrueDamage(player, nearby, mitigatedDamage);
            }}
        }}
    }}
}}
"#,
        per_piece=java_float_literal(plan.per_piece_reduction),
        normal_bonus=java_float_literal(plan.normal_set_bonus),
        enhanced_bonus=java_float_literal(plan.enhanced_set_bonus),
        minimum=java_float_literal(plan.minimum_multiplier),
        pieces=if pieces.is_empty() { "        // No source-backed custom armor pieces were identified.".to_owned() } else { pieces },
        enhanced_pieces=if enhanced_pieces.is_empty() { "        // No enhanced armor pieces were identified.".to_owned() } else { enhanced_pieces },
        sets=if sets.is_empty() { "        // No complete four-piece armor sets were identified.".to_owned() } else { sets },
        held_rules=if held_rules.is_empty() { "        // No source-backed held-item damage modifiers were identified.".to_owned() } else { held_rules },
        reaction_rules=if reaction_rules.is_empty() { "        // No source-backed held-item reactions were identified.".to_owned() } else { reaction_rules },
        nullable_projectile_rules=if nullable_projectile_rules.is_empty() {
            "        // No source-backed radial IMaxNullable projectile callbacks were identified.".to_owned()
        } else { nullable_projectile_rules },
        bound_target_rules=if bound_target_rules.is_empty() { "        // No expiring held-item entity bindings were identified.".to_owned() } else { bound_target_rules },
        aura_rules=if aura_rules.is_empty() { "        // No generic armor-set aura hooks were recovered.".to_owned() } else { aura_rules },
    )
}

fn java_string_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}

pub fn generate_name_selection_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeNameSelectionRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let patterns = rule.group_patterns.iter().map(|pattern| java_string_literal(pattern))
            .collect::<Vec<_>>().join(", ");
        let cycle_sound = rule.cycle_sound.as_ref().map(|cue| format!(
            "new SoundCue(ResourceLocation.fromNamespaceAndPath({}, {}), SoundSource.{}, {}, {}, {})",
            java_string_literal(mod_id), java_string_literal(&cue.registry_name),
            cue.category, java_float_literal(cue.volume),
            java_float_literal(cue.pitch_base), java_float_literal(cue.pitch_random_range)
        )).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, List.of({}), {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.group_tag.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.cycling_tag.replace('"', "").replace('\\', "")),
            rule.cycle_interval_ticks, patterns, cycle_sound
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.ServerTickEvent;

/** Source-driven selection-group toggle and held-tick cycling for name-filter weapons. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class NameSelectionAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record SoundCue(ResourceLocation id, SoundSource category, float volume,
        float pitchBase, float pitchRandomRange) {{}}
    private record Rule(ResourceLocation item, String groupTag, String cyclingTag,
        int interval, List<String> patterns, SoundCue cycleSound) {{}}

    private NameSelectionAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onModeToggle(PlayerInteractEvent.RightClickItem event) {{
        if (event.isCanceled()) return;
        Player player = event.getEntity();
        if (player.level().isClientSide() || !player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        Rule rule = matchingRule(stack);
        if (rule == null) return;

        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        if (!data.contains(rule.cyclingTag())) {{
            data.putInt(rule.groupTag(), 0);
            data.putBoolean(rule.cyclingTag(), true);
        }} else {{
            data.putBoolean(rule.cyclingTag(), !data.getBoolean(rule.cyclingTag()));
        }}
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA,
            new CustomModelData(Math.floorMod(data.getInt(rule.groupTag()), rule.patterns().size())));
        event.setCanceled(true);
    }}

    @SubscribeEvent
    public static void onServerTick(ServerTickEvent.Post event) {{
        for (ServerPlayer player : event.getServer().getPlayerList().getPlayers()) {{
            cycleHeldStack(player, player.getMainHandItem());
            cycleHeldStack(player, player.getOffhandItem());
        }}
    }}

    private static void cycleHeldStack(Player player, ItemStack stack) {{
        Rule rule = matchingRule(stack);
        if (rule == null || rule.interval() <= 0 || player.tickCount % rule.interval() != 0) return;
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        if (!data.getBoolean(rule.cyclingTag())) return;
        int selected = Math.floorMod(data.getInt(rule.groupTag()) + 1, rule.patterns().size());
        data.putInt(rule.groupTag(), selected);
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(selected));
        if (rule.cycleSound() != null) {{
            SoundCue cue = rule.cycleSound();
            BuiltInRegistries.SOUND_EVENT.getOptional(cue.id()).ifPresent(sound ->
                player.level().playSound(null, player.blockPosition(), sound, cue.category(),
                    cue.volume(), cue.pitchBase() + player.getRandom().nextFloat() * cue.pitchRandomRange())
            );
        }}
    }}
}}
"#,
        entries = if entries.is_empty() {
            "        // No source-backed dynamic name-selection weapons were identified.".to_owned()
        } else { entries }
    )
}


pub fn generate_forbidden_blade_area_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeForbiddenBladeAreaRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let sound_id = |value: &Option<String>| value.as_deref().map(|name| {
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(name))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_string_literal(&rule.mode_tag),
            java_float_literal(rule.radius_x),
            java_float_literal(rule.radius_y),
            java_float_literal(rule.radius_z),
            rule.max_health_divisor,
            java_float_literal(rule.missing_health_base),
            java_float_literal(rule.missing_health_coefficient),
            java_float_literal(rule.missing_health_divisor),
            sound_id(&rule.purple_sound_registry_name),
            sound_id(&rule.red_sound_registry_name),
            rule.sound_category,
            java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch_base),
            java_float_literal(rule.sound_pitch_random_range),
            rule.particle_registry_name.as_deref().map(|name| format!(
                "ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(name)
            )).unwrap_or_else(|| "null".to_owned()),
            rule.particle_spread[0], rule.particle_spread[1], rule.particle_spread[2],
            rule.particle_count, rule.particle_ignore_range
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.minecraft.world.phys.AABB;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-derived two-mode area health equalization and missing-health damage. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ForbiddenBladeAreaAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String modeTag, float radiusX, float radiusY,
        float radiusZ, int damageDivisor, float missingHealthBase,
        float missingHealthCoefficient, float missingHealthDivisor,
        ResourceLocation purpleSound, ResourceLocation redSound,
        SoundSource soundCategory, float soundVolume, float soundPitchBase,
        float soundPitchRandomRange, ResourceLocation particle,
        double particleSpreadX, double particleSpreadY, double particleSpreadZ,
        int particleCount, boolean particleIgnoreRange) {{}}

    private ForbiddenBladeAreaAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onModeToggle(PlayerInteractEvent.RightClickItem event) {{
        if (event.isCanceled()) return;
        Player player = event.getEntity();
        if (player.level().isClientSide() || !player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        Rule rule = matchingRule(stack);
        if (rule == null) return;
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int nextMode = Math.floorMod(data.getInt(rule.modeTag()) + 1, 2);
        data.putInt(rule.modeTag(), nextMode);
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode));
        event.setCanceled(true);
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        Player attacker = event.getEntity();
        if (attacker.level().isClientSide()) return;
        ItemStack stack = attacker.getMainHandItem();
        Rule rule = matchingRule(stack);
        if (rule == null) return;
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int mode = Math.floorMod(data.getInt(rule.modeTag()), 2);
        AABB bounds = attacker.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ());
        List<LivingEntity> nearby = attacker.level().getEntitiesOfClass(
            LivingEntity.class, bounds, candidate -> candidate != attacker
        );
        if (mode == 0) {{
            float lowestHealth = attacker.getHealth();
            for (LivingEntity candidate : nearby) lowestHealth = Math.min(lowestHealth, candidate.getHealth());
            for (LivingEntity candidate : nearby) {{
                candidate.setHealth(lowestHealth);
                if (rule.particle() != null && rule.particle().equals(
                    ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "quantum_mark"))
                    && attacker.level() instanceof ServerLevel level) {{
                    double particleY = candidate.getY() + candidate.getBbHeight() / 2.0D;
                    for (ServerPlayer recipient : level.players()) {{
                        level.sendParticles(recipient, LegacyParticleRegistry.QUANTUM_MARK.get(),
                            rule.particleIgnoreRange(), candidate.getX(), particleY, candidate.getZ(),
                            rule.particleCount(), rule.particleSpreadX(), rule.particleSpreadY(),
                            rule.particleSpreadZ(), 0.0D);
                    }}
                }}
            }}
            playModeSound(attacker, rule.purpleSound(), rule);
            return;
        }}
        for (LivingEntity candidate : nearby) {{
            if (candidate.getMaxHealth() <= 0.0F) continue;
            float healthRatio = candidate.getHealth() / candidate.getMaxHealth();
            float multiplier = (float)Math.floor(rule.missingHealthBase()
                - rule.missingHealthCoefficient() * healthRatio / rule.missingHealthDivisor());
            if (multiplier <= 0.0F) continue;
            CombatDamage.dealMaxHealthDamage(attacker, candidate, rule.damageDivisor(), multiplier);
        }}
        playModeSound(attacker, rule.redSound(), rule);
    }}

    private static void playModeSound(Player player, ResourceLocation id, Rule rule) {{
        if (id == null) return;
        BuiltInRegistries.SOUND_EVENT.getOptional(id).ifPresent(sound ->
            player.level().playSound(null, player.blockPosition(), sound, rule.soundCategory(),
                rule.soundVolume(), rule.soundPitchBase()
                    + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
        );
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed Forbidden Blade area modes were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_mode_switch_melee_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeModeSwitchMeleeRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let y_min = rule.target_y_min.map(|value| format!("{value}D")).unwrap_or_else(|| "-4097D".to_owned());
        let area = rule.area_radius.map(|value| format!("{value}D")).unwrap_or_else(|| "0D".to_owned());
        let launch_area = rule.launch_area_radius.map(|value| format!("{value}D")).unwrap_or_else(|| "0D".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), \"{}\", {}, {}, {}, {}F, {}, {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.mode_tag.replace('"', "").replace('\\', ""),
            rule.max_health_divisor, y_min, area, rule.launch_velocity_y, launch_area, rule.launch_attacker
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.protocol.game.ClientboundSetEntityMotionPacket;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.minecraft.world.phys.AABB;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingKnockBackEvent;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.tick.ServerTickEvent;

/** Recovered two-mode melee abilities with server-synchronized launch transitions. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ModeSwitchMelee {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private static final Map<UUID, Float> PENDING_LAUNCHES = new HashMap<>();
    private record Rule(ResourceLocation item, String modeTag, int divisor, double targetYMin,
        double attackRadius, float launchY, double launchRadius, boolean launchAttacker) {{}}

    private ModeSwitchMelee() {{}}

    private static void launch(LivingEntity entity, float velocityY) {{
        entity.setDeltaMovement(0.0D, velocityY, 0.0D);
        entity.hasImpulse = true;
        if (entity instanceof ServerPlayer serverPlayer) {{
            serverPlayer.connection.send(new ClientboundSetEntityMotionPacket(serverPlayer));
        }}
    }}

    @SubscribeEvent
    public static void preserveLaunchThroughVanillaKnockback(LivingKnockBackEvent event) {{
        Float velocityY = PENDING_LAUNCHES.remove(event.getEntity().getUUID());
        if (velocityY == null) return;
        // AttackEntityEvent runs before Player.attack applies vanilla knockback.
        // Cancel that later impulse and re-apply the blade's upward launch here.
        event.setCanceled(true);
        launch(event.getEntity(), velocityY);
    }}

    @SubscribeEvent
    public static void clearPendingLaunches(ServerTickEvent.Post event) {{
        // A target that is immune or otherwise never receives knockback keeps the
        // immediate launch, but must not inherit it on a later unrelated hit.
        PENDING_LAUNCHES.clear();
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        Entity entity = event.getTarget();
        if (!(entity instanceof LivingEntity directTarget)) return;
        ItemStack stack = player.getMainHandItem();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            CompoundTag tag = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            boolean executionMode = tag.getBoolean(rule.modeTag());
            if (executionMode) {{
                if (rule.attackRadius() > 0.0D) {{
                    AABB bounds = player.getBoundingBox().inflate(rule.attackRadius());
                    for (LivingEntity target : player.level().getEntitiesOfClass(
                        LivingEntity.class, bounds,
                        candidate -> candidate != player && candidate.getY() > rule.targetYMin()
                    )) {{
                        CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), 1.0F);
                    }}
                }} else if (directTarget.getY() > rule.targetYMin()) {{
                    CombatDamage.dealMaxHealthDamage(player, directTarget, rule.divisor(), 1.0F);
                }}
            }} else {{
                if (rule.launchAttacker()) launch(player, rule.launchY());
                // Remember the direct target so vanilla's subsequent knockback cannot
                // replace its vertical launch with a horizontal hit impulse.
                PENDING_LAUNCHES.put(directTarget.getUUID(), rule.launchY());
                launch(directTarget, rule.launchY());
                if (rule.launchRadius() > 0.0D) {{
                    AABB bounds = player.getBoundingBox().inflate(rule.launchRadius());
                    for (LivingEntity target : player.level().getEntitiesOfClass(
                        LivingEntity.class, bounds,
                        candidate -> candidate != player && candidate != directTarget
                    )) {{
                        launch(target, rule.launchY());
                    }}
                }}
            }}
            boolean nextMode = !executionMode;
            tag.putBoolean(rule.modeTag(), nextMode);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode ? 1 : 0));
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed two-mode melee abilities were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_right_click_max_health_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickMaxHealthRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let tag = rule.required_stack_boolean_tag.as_deref().unwrap_or("")
            .replace('"', "").replace('\\', "");
        let mode_value = rule.required_stack_boolean_value
            .map(|value| value.to_string()).unwrap_or_else(|| "null".to_owned());
        let condition = &rule.health_conditions;
        let nullable_float = |value: Option<f32>| value.map(java_float_literal)
            .unwrap_or_else(|| "null".to_owned());
        let name_prefix_group_tag = rule.name_prefix_group_tag.as_deref()
            .map(java_string_literal).unwrap_or_else(|| "\"\"".to_owned());
        let name_prefix_patterns = rule.name_prefix_patterns.iter()
            .map(|value| java_string_literal(value)).collect::<Vec<_>>().join(", ");
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), {}, {}, {}, {}, {}, {}, {}D, {}, \"{}\", {}, {}, {}D, {}, {}, {}, {}D, {}, {}, {}, {}, {}, {}, {}, List.of({}), {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.divisor, java_float_literal(rule.damage_multiplier),
            nullable_float(condition.attacker_health_min_fraction),
            nullable_float(condition.attacker_health_max_fraction),
            nullable_float(condition.target_health_min_fraction),
            nullable_float(condition.target_health_max_fraction),
            rule.range, rule.cooldown_ticks, tag, mode_value,
            rule.target_effect_count_multiplier, rule.chain_radius, rule.chain_extra_targets,
            rule.require_not_sneaking, rule.require_block_target, rule.area_radius,
            rule.target_effect.as_ref().map(|value| java_string_literal(value)).unwrap_or_else(|| "null".to_owned()),
            rule.effect_level_offset.unwrap_or(0),
            rule.effect_base_level.unwrap_or(1),
            rule.apply_target_effect_duration.unwrap_or(0),
            rule.apply_effect_level_from_multiplier,
            rule.require_bar_hidden,
            name_prefix_group_tag,
            name_prefix_patterns,
            rule.target_lives_to_remove.unwrap_or(0)
        )
    }).collect::<Vec<_>>().join(",\n");
    let multi_life_support = if rules.iter().any(|rule| {
        rule.target_lives_to_remove.is_some_and(|count| count > 0)
    }) {
        "if (selectionHit.didSuccessfulHit() && rule.targetLivesToRemove() > 0) { MultiLifeEvents.removeLives(target, rule.targetLivesToRemove()); }".to_owned()
    } else {
        String::new()
    };
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import {package}.combat.CombatDamage;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Registry-driven potion-scaled direct and chained ray attacks. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class RightClickMaxHealth {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, int divisor, float multiplier,
        Float attackerMin, Float attackerMax, Float targetMin, Float targetMax,
        double range, int cooldownTicks, String modeTag, Boolean modeValue,
        boolean effectCountMultiplier, double chainRadius, int chainExtraTargets,
        boolean requireNotSneaking, boolean requireBlockTarget, double areaRadius,
        String targetEffect, int effectLevelOffset, int effectBaseLevel,
        int applyTargetEffectDuration, boolean applyEffectLevelFromMultiplier,
        boolean requireBarHidden, String namePrefixGroupTag, List<String> namePrefixPatterns,
        int targetLivesToRemove) {{}}

    private RightClickMaxHealth() {{}}

    private static void renderTrace(Player player, Vec3 from, Vec3 to,
            net.minecraft.core.particles.ParticleOptions particle) {{
        if (!(player.level() instanceof net.minecraft.server.level.ServerLevel serverLevel)) return;
        Vec3 delta = to.subtract(from);
        int steps = Math.max(2, Math.min(160, (int)Math.ceil(delta.length() * 3.0D)));
        for (int step = 0; step <= steps; step++) {{
            Vec3 point = from.add(delta.scale(step / (double)steps));
            serverLevel.sendParticles(particle, point.x, point.y, point.z,
                1, 0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    private static boolean healthCondition(Rule rule, Player attacker, LivingEntity target) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F ? 0.0F : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F ? 0.0F : target.getHealth() / target.getMaxHealth();
        return (rule.attackerMin() == null || attackerRatio >= rule.attackerMin())
            && (rule.attackerMax() == null || attackerRatio <= rule.attackerMax())
            && (rule.targetMin() == null || targetRatio >= rule.targetMin())
            && (rule.targetMax() == null || targetRatio <= rule.targetMax());
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (event.isCanceled() || player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (player.isShiftKeyDown() && (rule.requireNotSneaking() || !rule.modeTag().isEmpty()
                || !rule.namePrefixGroupTag().isEmpty())) return;
            if (rule.modeValue() != null) {{
                CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (data.getBoolean(rule.modeTag()) != rule.modeValue()) return;
            }}
            if (rule.requireBarHidden() && (player.getCooldowns().isOnCooldown(stack.getItem())
                || stack.getItem().isBarVisible(stack))) return;
            if (rule.requireBlockTarget()) {{
                Vec3 blockStart = player.getEyePosition();
                Vec3 blockEnd = blockStart.add(player.getLookAngle().scale(rule.range()));
                BlockHitResult blockHit = player.level().clip(new ClipContext(
                    blockStart, blockEnd, ClipContext.Block.OUTLINE, ClipContext.Fluid.ANY, player
                ));
                if (blockHit.getType() != HitResult.Type.BLOCK) return;
                event.setCanceled(true);
                if (rule.cooldownTicks() > 0) {{
                    player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
                }}
                AABB area = new AABB(blockHit.getBlockPos()).inflate(rule.areaRadius());
                for (LivingEntity target : player.level().getEntitiesOfClass(
                    LivingEntity.class, area, candidate -> candidate != player
                )) {{
                    if (healthCondition(rule, player, target)) {{
                        CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier());
                    }}
                }}
                return;
            }}
            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) {{
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}
            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB search = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(1.0D);
            LivingEntity first = null;
            double firstDistance = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, search, target -> target != player
            )) {{
                if (candidate.getBoundingBox().inflate(0.3D).clip(start, end).isEmpty()) continue;
                double distance = candidate.distanceToSqr(player);
                if (distance < firstDistance) {{
                    firstDistance = distance;
                    first = candidate;
                }}
            }}
            if (first == null) return;

            List<LivingEntity> targets = new ArrayList<>();
            targets.add(first);
            for (int step = 0; step < rule.chainExtraTargets(); step++) {{
                LivingEntity from = targets.get(targets.size() - 1);
                AABB chainBounds = from.getBoundingBox().inflate(rule.chainRadius());
                LivingEntity closest = null;
                double closestDistance = Double.MAX_VALUE;
                for (LivingEntity candidate : player.level().getEntitiesOfClass(
                    LivingEntity.class, chainBounds,
                    target -> target != player && !targets.contains(target)
                )) {{
                    double distance = candidate.distanceToSqr(from);
                    if (distance < closestDistance) {{
                        closestDistance = distance;
                        closest = candidate;
                    }}
                }}
                if (closest == null) break;
                targets.add(closest);
            }}

            renderTrace(player, start, first.getEyePosition(), net.minecraft.core.particles.ParticleTypes.SMOKE);
            for (int link = 1; link < targets.size(); link++) {{
                renderTrace(player, targets.get(link - 1).getEyePosition(),
                    targets.get(link).getEyePosition(), net.minecraft.core.particles.ParticleTypes.CRIT);
            }}
            for (LivingEntity target : targets) {{
                if (!healthCondition(rule, player, target)) continue;
                if (!rule.namePrefixGroupTag().isEmpty()) {{
                    CompoundTag selectionData = stack.getOrDefault(
                        DataComponents.CUSTOM_DATA, CustomData.EMPTY
                    ).copyTag();
                    int selectedGroup = selectionData.contains(rule.namePrefixGroupTag())
                        ? selectionData.getInt(rule.namePrefixGroupTag()) : 0;
                    String targetName = target.getName().getString().toLowerCase(Locale.ROOT);
                    if (selectedGroup < 0 || selectedGroup >= rule.namePrefixPatterns().size()
                        || targetName.isEmpty()
                        || !targetName.substring(0, 1).matches(rule.namePrefixPatterns().get(selectedGroup))) continue;
                    DamageResult selectionHit = CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier());
                    {multi_life_support}
                    continue;
                }}
                if (rule.targetEffect() != null) {{
                    var effectHolder = net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.getHolder(
                        net.minecraft.resources.ResourceLocation.parse(rule.targetEffect())
                    );
                    if (effectHolder.isEmpty()) continue;
                    var activeEffect = target.getEffect(effectHolder.get());
                    float multiplier = activeEffect == null
                        ? rule.effectBaseLevel()
                        : activeEffect.getAmplifier() + rule.effectLevelOffset();
                    var damageResult = CombatDamage.dealMaxHealthDamage(
                        player, target, rule.divisor(), multiplier
                    );
                    if (damageResult.didSuccessfulHit()
                        && rule.applyTargetEffectDuration() > 0
                        && rule.applyEffectLevelFromMultiplier()) {{
                        target.addEffect(new net.minecraft.world.effect.MobEffectInstance(
                            effectHolder.get(), rule.applyTargetEffectDuration(),
                            Math.max(0, Math.round(multiplier))
                        ));
                    }}
                    continue;
                }}
                int effectCount = target.getActiveEffects().size();
                if (effectCount <= 0) continue;
                float multiplier = rule.effectCountMultiplier()
                    ? effectCount * rule.multiplier() : rule.multiplier();
                CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), multiplier);
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed potion-scaled ray attacks were identified.".to_owned()
        } else {
            entries
        },
        multi_life_support=multi_life_support
    )
}

/// Generate the offhand-gated low-health execute recovered from the legacy
/// Hyper Knuckle right-click hook. The generated handler performs the teleport,
/// true-damage execution, and full heal as one server-side action.

pub fn generate_legacy_particle_registry_java(package: &str, mod_id: &str) -> String {
    generate_legacy_particle_registry_java_with_laser_fizzle(package, mod_id, false)
}

pub fn generate_legacy_particle_registry_java_with_laser_fizzle(
    package: &str, mod_id: &str, include_laser_fizzle: bool
) -> String {
    let laser_fizzle = if include_laser_fizzle {
        r#"    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> LASER_FIZZLE =
        PARTICLES.register("laser_fizzle", () -> new SimpleParticleType(true));
"#
    } else {
        ""
    };
    format!(r#"package {package}.combat;

import net.minecraft.core.particles.ParticleType;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.core.registries.BuiltInRegistries;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** Particle types recovered from legacy custom particle calls. */
public final class LegacyParticleRegistry {{
    private static final DeferredRegister<ParticleType<?>> PARTICLES =
        DeferredRegister.create(BuiltInRegistries.PARTICLE_TYPE, "{mod_id}");
    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> CLAW_MARKS =
        PARTICLES.register("claw_marks", () -> new SimpleParticleType(true));
    public static final DeferredHolder<ParticleType<?>, SimpleParticleType> QUANTUM_MARK =
        PARTICLES.register("quantum_mark", () -> new SimpleParticleType(true));
{laser_fizzle}
    private LegacyParticleRegistry() {{}}

    public static void register(IEventBus modEventBus) {{
        PARTICLES.register(modEventBus);
    }}
}}
"#, laser_fizzle = laser_fizzle)
}

pub fn generate_legacy_claw_marks_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** Client renderer for the legacy CLAW_MARKS sprite particle. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyClawMarksParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyClawMarksParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.CLAW_MARKS.get(), LegacyClawMarksParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new ClawMarks(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class ClawMarks extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private ClawMarks(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed;
            this.zd = 0.5D - random.nextDouble();
            this.yd *= 0.2D;
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.quadSize = random.nextFloat();
            this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D));
            this.gravity = -0.002F;
            this.friction = 0.96F;
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            if (this.lifetime - this.age < 8) {{
                if (this.quadSize > 0.5F) this.quadSize -= 0.5F;
            }} else if (this.quadSize < 3.0F) {{
                this.quadSize += 0.2F;
            }}
            this.setSpriteFromAge(this.sprites);
            super.tick();
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}


pub fn generate_legacy_quantum_mark_particle_java(package: &str) -> String {
    generate_legacy_claw_marks_particle_java(package)
        .replace("LegacyClawMarksParticle", "LegacyQuantumMarkParticle")
        .replace("CLAW_MARKS", "QUANTUM_MARK")
        .replace("ClawMarks", "QuantumMark")
}

pub fn generate_legacy_laser_fizzle_particle_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.particle.ParticleProvider;
import net.minecraft.client.particle.ParticleRenderType;
import net.minecraft.client.particle.SpriteSet;
import net.minecraft.client.particle.TextureSheetParticle;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.util.RandomSource;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterParticleProvidersEvent;
import net.neoforged.bus.api.SubscribeEvent;
import {package}.NeoForgeMod;

/** NeoForge recreation of the legacy ParticleLaserFizzle. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID,
    bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class LegacyLaserFizzleParticle implements ParticleProvider<SimpleParticleType> {{
    private final SpriteSet sprites;

    public LegacyLaserFizzleParticle(SpriteSet sprites) {{
        this.sprites = sprites;
    }}

    @SubscribeEvent
    public static void registerProviders(RegisterParticleProvidersEvent event) {{
        event.registerSpriteSet(LegacyParticleRegistry.LASER_FIZZLE.get(), LegacyLaserFizzleParticle::new);
    }}

    @Override
    public Particle createParticle(SimpleParticleType type, ClientLevel level,
        double x, double y, double z, double xSpeed, double ySpeed, double zSpeed) {{
        return new LaserFizzle(level, x, y, z, xSpeed, ySpeed, zSpeed, this.sprites);
    }}

    private static final class LaserFizzle extends TextureSheetParticle {{
        private final SpriteSet sprites;

        private LaserFizzle(ClientLevel level, double x, double y, double z,
            double xSpeed, double ySpeed, double zSpeed, SpriteSet sprites) {{
            super(level, x, y, z);
            this.sprites = sprites;
            RandomSource random = RandomSource.create();
            this.xd = 0.5D - random.nextDouble();
            this.yd = ySpeed * 0.2D;
            this.zd = 0.5D - random.nextDouble();
            if (xSpeed == 0.0D && zSpeed == 0.0D) {{
                this.xd *= 0.1D;
                this.zd *= 0.1D;
            }}
            this.quadSize = random.nextFloat();
            this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D));
            this.hasPhysics = true;
            this.setSpriteFromAge(sprites);
        }}

        @Override
        public void tick() {{
            this.xo = this.x;
            this.yo = this.y;
            this.zo = this.z;
            if (this.lifetime - this.age < 8) {{
                if (this.quadSize > 0.5F) this.quadSize -= 0.5F;
            }} else if (this.quadSize < 3.0F) {{
                this.quadSize += 0.2F;
            }}
            if (this.age++ >= this.lifetime) this.remove();
            this.yd += 0.002D;
            this.move(this.xd, this.yd, this.zd);
            if (this.y == this.yo) {{
                this.xd *= 1.1D;
                this.zd *= 1.1D;
            }}
            this.xd *= 0.96D;
            this.yd *= 0.96D;
            this.zd *= 0.96D;
            if (this.onGround) {{
                this.xd *= 0.7D;
                this.zd *= 0.7D;
            }}
            this.setSpriteFromAge(this.sprites);
        }}

        @Override
        public ParticleRenderType getRenderType() {{
            return ParticleRenderType.PARTICLE_SHEET_TRANSLUCENT;
        }}
    }}
}}
"#)
}

pub fn generate_legacy_projectile_trails_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeProjectileTrailRule],
) -> String {
    let entries = rules.iter()
        .filter(|rule| rule.particle_registry_name == "laser_fizzle")
        .map(|rule| format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.projectile_registry_name),
            rule.particles_per_tick
        ))
        .collect::<Vec<_>>()
        .join(", ");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.entity.Entity;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.tick.EntityTickEvent;
import {package}.NeoForgeMod;

/** Replays source-backed legacy projectile particles on the client. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class LegacyProjectileTrails {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation projectile, int particlesPerTick) {{}}

    private LegacyProjectileTrails() {{}}

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {{
        Entity entity = event.getEntity();
        if (!(entity.level() instanceof ClientLevel level)) return;
        ResourceLocation entityId = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        if (entityId == null) return;
        for (Rule rule : RULES) {{
            if (!rule.projectile().equals(entityId)) continue;
            RandomSource random = entity.getRandom();
            for (int i = 0; i < rule.particlesPerTick(); i++) {{
                level.addParticle(LegacyParticleRegistry.LASER_FIZZLE.get(),
                    entity.getX() + (random.nextDouble() - 0.5D) * entity.getBbWidth(),
                    entity.getY() + random.nextDouble() * entity.getBbHeight() - 0.25D,
                    entity.getZ() + (random.nextDouble() - 0.5D) * entity.getBbWidth(),
                    (random.nextDouble() - 0.5D) * 2.0D,
                    -random.nextDouble(),
                    (random.nextDouble() - 0.5D) * 2.0D);
            }}
            return;
        }}
    }}
}}
"#, entries = if entries.is_empty() {
        "        // No supported projectile trail rules were recovered.".to_owned()
    } else {
        entries
    })
}

pub fn generate_hyper_knuckle_execute_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHyperKnuckleExecuteRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let offhand = rule.offhand_item_registry_names.iter().map(|id| {
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(id))
        }).collect::<Vec<_>>().join(", ");
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let particle = rule.particle_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), List.of({}), {}D, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}D, {}D, {}D, {}, {})",
            java_string_literal(mod_id), java_string_literal(&rule.registry_name), offhand,
            rule.range, rule.cooldown_ticks, java_float_literal(rule.target_health_fraction),
            java_float_literal(rule.current_health_damage_multiplier),
            rule.teleport_to_target, rule.heal_to_full, sound, rule.sound_category,
            java_float_literal(rule.sound_volume), java_float_literal(rule.sound_pitch_base),
            java_float_literal(rule.sound_pitch_random_range), particle,
            rule.particle_spread[0], rule.particle_spread[1], rule.particle_spread[2],
            rule.particle_count, rule.particle_ignore_range
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered secondary execute ability. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class HyperKnuckleExecuteAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, List<ResourceLocation> offhandItems,
        double range, int cooldownTicks, float targetHealthFraction,
        float currentHealthMultiplier, boolean teleport, boolean healToFull,
        ResourceLocation sound, SoundSource soundCategory, float soundVolume,
        float soundPitchBase, float soundPitchRandomRange, ResourceLocation particle,
        double particleSpreadX, double particleSpreadY, double particleSpreadZ,
        int particleCount, boolean particleIgnoreRange) {{}}

    private HyperKnuckleExecuteAbility() {{}}

    @SubscribeEvent
    public static void onRightClick(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide() || event.getHand() != net.minecraft.world.InteractionHand.MAIN_HAND) return;
        ItemStack mainHand = player.getMainHandItem();
        if (mainHand.isEmpty()) return;
        ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(mainHand.getItem());
        if (heldId == null) return;
        for (Rule rule : RULES) {{
            if (!heldId.equals(rule.item())) continue;
            if (player.getCooldowns().isOnCooldown(mainHand.getItem())) return;
            ItemStack offhand = player.getOffhandItem();
            ResourceLocation offhandId = offhand.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(offhand.getItem());
            if (offhandId == null || !rule.offhandItems().contains(offhandId)) return;

            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB bounds = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(0.3D);
            LivingEntity selected = null;
            double closest = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, bounds, target -> target != player
            )) {{
                var hit = candidate.getBoundingBox().inflate(0.3D).clip(start, end);
                if (hit.isEmpty()) continue;
                double distance = start.distanceToSqr(hit.get());
                if (distance < closest) {{
                    closest = distance;
                    selected = candidate;
                }}
            }}
            if (selected == null || selected.getMaxHealth() <= 0.0F
                || selected.getHealth() >= selected.getMaxHealth() * rule.targetHealthFraction()) return;

            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) player.getCooldowns().addCooldown(mainHand.getItem(), rule.cooldownTicks());
            if (rule.teleport()) player.teleportTo(selected.getX(), selected.getY(), selected.getZ());
            if (rule.healToFull()) player.setHealth(player.getMaxHealth());
            CombatDamage.dealTrueDamage(player, selected, selected.getHealth() * rule.currentHealthMultiplier());
            net.minecraft.core.BlockPos selectedPosition = selected.blockPosition();

            if (rule.sound() != null) {{
                BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                    player.level().playSound(null, selectedPosition, sound,
                        rule.soundCategory(), rule.soundVolume(),
                        rule.soundPitchBase() + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
                );
            }}
            if (rule.particle() != null
                && rule.particle().equals(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "claw_marks"))
                && player.level() instanceof ServerLevel level) {{
                double particleY = selected.getY() + selected.getBbHeight() / 2.0D;
                for (ServerPlayer recipient : level.players()) {{
                    level.sendParticles(recipient, LegacyParticleRegistry.CLAW_MARKS.get(),
                        rule.particleIgnoreRange(), selected.getX(), particleY, selected.getZ(),
                        rule.particleCount(), rule.particleSpreadX(), rule.particleSpreadY(),
                        rule.particleSpreadZ(), 0.0D);
                }}
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No complete source-backed execute abilities were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_right_click_true_damage_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let ghost_entity = rule.ghost_entity_registry_name.as_deref().map(|id| {
            let path = id.rsplit(':').next().unwrap_or(id);
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", {})", java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), {}F, {}D, {}F, {}, {}, {}, {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.max_health_multiplier, rule.range, rule.ray_tolerance, rule.cooldown_ticks,
            rule.target_players_only, rule.track_players_while_held, ghost_entity
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered ranged true-damage item abilities. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class RightClickTrueDamage {{
    public interface MultiversalGhostOwner {{ void initializeMultiversalOwner(String ownerId, int pose); }}
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, float multiplier, double range,
        float tolerance, int cooldownTicks, boolean targetPlayersOnly,
        boolean trackPlayersWhileHeld, ResourceLocation ghostEntity) {{}}

    private RightClickTrueDamage() {{}}

    private static void renderTrace(Player player, Vec3 from, Vec3 to) {{
        if (!(player.level() instanceof net.minecraft.server.level.ServerLevel serverLevel)) return;
        Vec3 delta = to.subtract(from);
        int steps = Math.max(2, Math.min(200, (int)Math.ceil(delta.length() * 3.0D)));
        for (int step = 0; step <= steps; step++) {{
            Vec3 point = from.add(delta.scale(step / (double)steps));
            serverLevel.sendParticles(net.minecraft.core.particles.ParticleTypes.END_ROD,
                point.x, point.y, point.z, 1, 0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (rule.cooldownTicks() > 0) {{
                if (player.getCooldowns().isOnCooldown(stack.getItem())) return;
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}
            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB searchBounds = player.getBoundingBox()
                .expandTowards(end.subtract(start)).inflate(rule.tolerance());
            LivingEntity selectedTarget = null;
            double closestHitDistance = Double.MAX_VALUE;
            for (LivingEntity target : player.level().getEntitiesOfClass(
                LivingEntity.class, searchBounds,
                candidate -> candidate != player
                    && (!rule.targetPlayersOnly() || candidate instanceof Player)
            )) {{
                var intersection = target.getBoundingBox().inflate(rule.tolerance()).clip(start, end);
                if (intersection.isPresent()) {{
                    double hitDistance = start.distanceToSqr(intersection.get());
                    if (hitDistance < closestHitDistance) {{
                        closestHitDistance = hitDistance;
                        selectedTarget = target;
                    }}
                }}
            }}
            net.minecraft.world.entity.Entity ghost = rule.ghostEntity() == null ? null
                : BuiltInRegistries.ENTITY_TYPE.get(rule.ghostEntity()).create(player.level());
            boolean spawnedGhost = ghost instanceof net.minecraft.world.entity.Mob;
            if (ghost instanceof net.minecraft.world.entity.Mob ghostMob) {{
                if (ghostMob instanceof MultiversalGhostOwner ghostOwner) {{
                    ghostOwner.initializeMultiversalOwner(player.getStringUUID(), player.getRandom().nextInt(3));
                }}
                Vec3 side = new Vec3(-player.getLookAngle().z, 0.0D, player.getLookAngle().x)
                    .scale(player.getRandom().nextBoolean() ? 2.5D : -2.5D);
                Vec3 spawn = player.position().add(side).add(0.0D, -0.5D, 0.0D);
                Vec3 destination = selectedTarget == null ? end
                    : selectedTarget.position().add(0.0D, 1.5D, 0.0D);
                Vec3 motion = destination.subtract(spawn).normalize().scale(0.1D);
                ghost.getPersistentData().putString("modport_multiversal_owner", player.getStringUUID());
                ghost.getPersistentData().putDouble("modport_multiversal_motion_x", motion.x);
                ghost.getPersistentData().putDouble("modport_multiversal_motion_y", motion.y);
                ghost.getPersistentData().putDouble("modport_multiversal_motion_z", motion.z);
                ghost.moveTo(spawn.x, spawn.y, spawn.z, player.getYRot(), 0.0F);
                ghostMob.setItemSlot(net.minecraft.world.entity.EquipmentSlot.MAINHAND, stack.copy());
                player.level().addFreshEntity(ghost);
            }}
            if (!spawnedGhost && selectedTarget != null) {{
                renderTrace(player, start, selectedTarget.getEyePosition());
                CombatDamage.dealTrueDamage(
                    player, selectedTarget, selectedTarget.getMaxHealth() * rule.multiplier()
                );
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed right-click true-damage attacks were identified.".to_owned()
        } else {
            entries
        }
    )
}

pub fn generate_headhunter_tracker_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let items = rules.iter().filter(|rule| rule.track_players_while_held)
        .map(|rule| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name)
        ))
        .collect::<Vec<_>>().join(", ");
    format!(r#"package {package}.combat;

import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import io.netty.buffer.ByteBuf;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.network.PacketDistributor;
import net.neoforged.neoforge.network.handling.IPayloadContext;
import net.neoforged.neoforge.network.registration.PayloadRegistrar;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import {package}.NeoForgeMod;

/** Server-side location feed for source-detected held player trackers. */
public final class HeadHunterTracker {{
    private static final java.util.List<ResourceLocation> TRACKER_ITEMS = java.util.List.of(
        {items}
    );
    private static final Map<UUID, Marker> POSITIONS = new ConcurrentHashMap<>();

    public record Marker(String name, double x, double y, double z) {{}}

    public record PositionPayload(String playerUuid, String playerName,
        double x, double y, double z, boolean clear) implements CustomPacketPayload {{
        public static final CustomPacketPayload.Type<PositionPayload> TYPE =
            new CustomPacketPayload.Type<>(ResourceLocation.fromNamespaceAndPath(
                "{mod_id}", "headhunter_position"
            ));
        public static final StreamCodec<ByteBuf, PositionPayload> STREAM_CODEC =
            StreamCodec.composite(
                ByteBufCodecs.STRING_UTF8, PositionPayload::playerUuid,
                ByteBufCodecs.STRING_UTF8, PositionPayload::playerName,
                ByteBufCodecs.DOUBLE, PositionPayload::x,
                ByteBufCodecs.DOUBLE, PositionPayload::y,
                ByteBufCodecs.DOUBLE, PositionPayload::z,
                ByteBufCodecs.BOOL, PositionPayload::clear,
                PositionPayload::new
            );

        @Override
        public CustomPacketPayload.Type<? extends CustomPacketPayload> type() {{
            return TYPE;
        }}
    }}

    private HeadHunterTracker() {{}}

    public static Map<UUID, Marker> positions() {{
        return Map.copyOf(POSITIONS);
    }}

    public static void handle(PositionPayload payload, IPayloadContext context) {{
        context.enqueueWork(() -> {{
            if (payload.clear()) {{
                POSITIONS.clear();
            }} else {{
                try {{
                    POSITIONS.put(UUID.fromString(payload.playerUuid()),
                        new Marker(payload.playerName(), payload.x(), payload.y(), payload.z()));
                }} catch (IllegalArgumentException ignored) {{
                    // Ignore malformed or stale player identifiers.
                }}
            }}
        }});
    }}

    private static boolean holdsTracker(Player player) {{
        return isTracker(player.getMainHandItem()) || isTracker(player.getOffhandItem());
    }}

    private static boolean isTracker(ItemStack stack) {{
        if (stack.isEmpty()) return false;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        return id != null && TRACKER_ITEMS.contains(id);
    }}

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
    public static final class PayloadRegistration {{
        private PayloadRegistration() {{}}

        @SubscribeEvent
        public static void register(RegisterPayloadHandlersEvent event) {{
            PayloadRegistrar registrar = event.registrar("1");
            registrar.playToClient(PositionPayload.TYPE, PositionPayload.STREAM_CODEC,
                HeadHunterTracker::handle);
        }}
    }}

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
    public static final class ServerEvents {{
        private ServerEvents() {{}}

        @SubscribeEvent
        public static void onPlayerTick(PlayerTickEvent.Post event) {{
            if (!(event.getEntity() instanceof ServerPlayer viewer) || !holdsTracker(viewer)) return;
            if (viewer.tickCount % 4 != 0 || viewer.getServer() == null) return;
            PacketDistributor.sendToPlayer(viewer,
                new PositionPayload("", "", 0.0D, 0.0D, 0.0D, true));
            for (ServerPlayer target : viewer.getServer().getPlayerList().getPlayers()) {{
                if (target == viewer) continue;
                PacketDistributor.sendToPlayer(viewer, new PositionPayload(
                    target.getUUID().toString(), target.getGameProfile().getName(),
                    target.getX(), target.getY(), target.getZ(), false
                ));
            }}
        }}
    }}
}}
"#,
        items=if items.is_empty() { "        // No tracked items.".to_owned() } else { items }
    )
}

pub fn generate_headhunter_tracker_client_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let items = rules.iter().filter(|rule| rule.track_players_while_held)
        .map(|rule| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name)
        ))
        .collect::<Vec<_>>().join(", ");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RenderGuiEvent;
import {package}.NeoForgeMod;

/** Compact directional HUD for players reported by the held tracker. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class HeadHunterTrackerClient {{
    private static final List<ResourceLocation> TRACKER_ITEMS = List.of(
        {items}
    );

    private HeadHunterTrackerClient() {{}}

    private static boolean holdsTracker(Player player) {{
        return isTracker(player.getMainHandItem()) || isTracker(player.getOffhandItem());
    }}

    private static boolean isTracker(ItemStack stack) {{
        if (stack.isEmpty()) return false;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        return id != null && TRACKER_ITEMS.contains(id);
    }}

    @SubscribeEvent
    public static void render(RenderGuiEvent.Post event) {{
        Minecraft minecraft = Minecraft.getInstance();
        Player viewer = minecraft.player;
        if (viewer == null) return;
        if (!holdsTracker(viewer)) return;

        var graphics = event.getGuiGraphics();
        int width = graphics.guiWidth();
        int height = graphics.guiHeight();
        int centerX = width / 2;
        int centerY = height / 2;
        int index = 0;
        for (HeadHunterTracker.Marker marker : HeadHunterTracker.positions().values()) {{
            double dx = marker.x() - viewer.getX();
            double dy = marker.y() + 1.0D - viewer.getEyeY();
            double dz = marker.z() - viewer.getZ();
            double horizontal = Math.sqrt(dx * dx + dz * dz);
            double distance = Math.sqrt(horizontal * horizontal + dy * dy);
            float bearing = (float)Math.toDegrees(Math.atan2(-dx, dz));
            float relativeYaw = Mth.wrapDegrees(bearing - viewer.getYRot());
            float elevation = (float)Math.toDegrees(Math.atan2(dy, Math.max(0.001D, horizontal)));
            float relativePitch = Mth.wrapDegrees(elevation - viewer.getXRot());
            int x = centerX + (int)(Math.sin(Math.toRadians(relativeYaw)) * (width * 0.44D));
            int y = centerY - (int)(Math.sin(Math.toRadians(relativePitch)) * (height * 0.38D));
            String label = "◎ " + marker.name() + "  " + Math.round(distance) + "m";
            x = Mth.clamp(x, 2, Math.max(2, width - minecraft.font.width(label) - 2));
            y = Mth.clamp(y + index++ * 9, 2, Math.max(2, height - 10));
            graphics.drawString(minecraft.font, label, x, y, 0xFFFF5555, true);
        }}
    }}
}}
"#,
        items=if items.is_empty() { "        // No tracked items.".to_owned() } else { items }
    )
}

pub fn generate_phantom_blade_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePhantomBladeRule],
) -> String {
    let entries = rules.iter().map(|rule| format!(
        r#"        new Rule(ResourceLocation.fromNamespaceAndPath("{mod_id}", "{}"), {}D, {}, {}, {})"#,
        rule.registry_name.replace('\\', "").replace('"', ""),
        rule.range, java_float_literal(rule.ray_tolerance), rule.cooldown_ticks, rule.damage_divisor
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectCategory;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered teleport, harmful-effect transfer and max-health damage ability. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class PhantomBladeAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, double range, float tolerance,
        int cooldownTicks, int damageDivisor) {{}}

    private PhantomBladeAbility() {{}}

    private static boolean isNegativeEffect(MobEffectInstance effect) {{
        MobEffect type = effect.getEffect().value();
        if (type.getCategory() == MobEffectCategory.HARMFUL) return true;
        // PotionBasic subclasses retained their source-specific negative flag
        // because their vanilla Potion category was always beneficial.
        try {{
            return Boolean.TRUE.equals(type.getClass().getMethod("negativeLostEffect").invoke(type));
        }} catch (ReflectiveOperationException | SecurityException ignored) {{
            return false;
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (player.getCooldowns().isOnCooldown(stack.getItem())) return;

            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) {{
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}

            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB search = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(rule.tolerance());
            LivingEntity traced = null;
            double nearest = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, search, target -> target != player
            )) {{
                if (candidate.getBoundingBox().inflate(rule.tolerance()).clip(start, end).isEmpty()) continue;
                double distance = candidate.distanceToSqr(player);
                if (distance < nearest) {{
                    nearest = distance;
                    traced = candidate;
                }}
            }}
            if (traced == null) return;

            player.teleportTo(traced.getX(), traced.getY(), traced.getZ());
            List<MobEffectInstance> transfer = new ArrayList<>();
            for (MobEffectInstance effect : player.getActiveEffects()) {{
                if (isNegativeEffect(effect)) {{
                    transfer.add(effect);
                }}
            }}
            if (!transfer.isEmpty()) {{
                DamageResult result = CombatDamage.dealMaxHealthDamage(
                    player, traced, rule.damageDivisor(), (float)transfer.size()
                );
                if (result.didSuccessfulHit()) {{
                    for (MobEffectInstance effect : transfer) {{
                        traced.addEffect(new MobEffectInstance(effect));
                    }}
                }}
            }}
            // The original item clears the user's full potion list after a valid
            // teleport, even when there were no harmful effects to transfer.
            player.removeAllEffects();
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed teleport-and-effect-transfer abilities were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_item_mode_toggle_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMaxHealthAttackItemRule],
) -> String {
    let entries = rules.iter().filter_map(|rule| {
        let tag = rule.mode_toggle_tag.as_ref()?;
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let tag = tag.replace('"', "").replace('\\', "");
        Some(format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\"), \"{tag}\")"
        ))
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Registry-driven NBT mode toggles recovered from legacy item source. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ItemModeToggle {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String tag) {{}}

    private ItemModeToggle() {{}}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (!player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (!player.level().isClientSide()) {{
                CompoundTag tag = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                boolean nextMode = !tag.getBoolean(rule.tag());
                tag.putBoolean(rule.tag(), nextMode);
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
                stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode ? 1 : 0));
            }}
            event.setCanceled(true);
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed item mode toggles were identified.".to_owned()
        } else {
            entries
        }
    )
}



/// Emit item hit-hook behavior that is discovered from source/bytecode rather than
/// special-casing a weapon name. This covers percentage-health exchange, potion-scaled
/// melee damage, conditional hit effects, and source-derived post-hit effects.
pub fn generate_melee_max_health_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMaxHealthAttackItemRule],
) -> String {
    let entries = rules.iter().filter(|rule| rule.health_exchange || rule.divisor > 0).map(|rule| {
        let tag = rule.required_stack_boolean_tag.as_deref().unwrap_or("")
            .replace('"', "").replace('\\', "");
        let effects = rule.post_hit_effects.iter().map(|effect| {
            let (namespace, path) = effect.effect_registry_name.split_once(':')
                .unwrap_or(("minecraft", effect.effect_registry_name.as_str()));
            let maximum = effect.maximum_amplifier
                .map(|value| value.min(i32::MAX as u32).to_string())
                .unwrap_or_else(|| "2147483647".to_owned());
            format!(
                "new PostEffect(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {})",
                java_string_literal(namespace), java_string_literal(path),
                effect.duration_ticks, effect.increment_existing, maximum
            )
        }).collect::<Vec<_>>().join(", ");
        let condition = &rule.health_conditions;
        let nullable_float = |value: Option<f32>| value.map(java_float_literal)
            .unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}F, {}, {}, {}, {}, {}, {}, {}, {}, {}, List.of({}), {}, {}L, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            rule.divisor,
            java_float_literal(rule.multiplier).trim_end_matches('F'),
            rule.health_exchange,
            rule.health_exchange_target_players_only,
            java_string_literal(&tag),
            rule.target_effect_count_multiplier,
            nullable_float(condition.attacker_health_min_fraction),
            nullable_float(condition.attacker_health_max_fraction),
            nullable_float(condition.target_health_min_fraction),
            nullable_float(condition.target_health_max_fraction),
            rule.lifesteal_on_hit,
            effects,
            rule.cooldown_true_damage.as_ref()
                .map(|branch| java_string_literal(&branch.last_use_tag))
                .unwrap_or_else(|| java_string_literal("")),
            rule.cooldown_true_damage.as_ref().map(|branch| branch.window_millis).unwrap_or(0),
            rule.cooldown_true_damage.as_ref().map(|branch| java_float_literal(branch.multiplier))
                .unwrap_or_else(|| "0.0F".to_owned())
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;

/** Generic item hit abilities recovered from legacy item source. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class MeleeMaxHealthAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record PostEffect(ResourceLocation effect, int durationTicks,
        boolean incrementExisting, int maximumAmplifier) {{}}
    private record Rule(ResourceLocation item, int divisor, float multiplier,
        boolean healthExchange, boolean exchangePlayersOnly, String requiredStackBooleanTag,
        boolean targetEffectCountMultiplier, Float attackerMin, Float attackerMax,
        Float targetMin, Float targetMax, boolean lifestealOnHit,
        List<PostEffect> postHitEffects, String cooldownTrueDamageLastUseTag,
        long cooldownTrueDamageWindowMillis, float cooldownTrueDamageMultiplier) {{}}

    private MeleeMaxHealthAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    private static boolean passesHealthConditions(Rule rule, Player attacker, LivingEntity target) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F
            ? 0.0F : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F
            ? 0.0F : target.getHealth() / target.getMaxHealth();
        return (rule.attackerMin() == null || attackerRatio >= rule.attackerMin())
            && (rule.attackerMax() == null || attackerRatio <= rule.attackerMax())
            && (rule.targetMin() == null || targetRatio >= rule.targetMin())
            && (rule.targetMax() == null || targetRatio <= rule.targetMax());
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        Player attacker = event.getEntity();
        if (attacker.level().isClientSide() || !(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack stack = attacker.getMainHandItem();
        Rule rule = matchingRule(stack);
        if (rule == null) return;

        if (!rule.requiredStackBooleanTag().isEmpty()) {{
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!data.getBoolean(rule.requiredStackBooleanTag())) return;
        }}
        if (!passesHealthConditions(rule, attacker, target)) return;

        if (rule.cooldownTrueDamageWindowMillis() > 0L) {{
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            long lastUse = data.getLong(rule.cooldownTrueDamageLastUseTag());
            long elapsedSinceUse = System.currentTimeMillis() - lastUse;
            if (lastUse > 0L && elapsedSinceUse >= 0L
                && elapsedSinceUse <= rule.cooldownTrueDamageWindowMillis()) {{
                CombatDamage.dealTrueDamage(attacker, target,
                    target.getMaxHealth() * rule.cooldownTrueDamageMultiplier());
                return;
            }}
        }}

        if (rule.healthExchange()) {{
            if (rule.exchangePlayersOnly() && !(target instanceof Player)) return;
            if (attacker.getMaxHealth() <= 0.0F || target.getMaxHealth() <= 0.0F) return;
            int attackerPercent = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F);
            int targetPercent = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F);
            target.setHealth(target.getMaxHealth() * attackerPercent / 100.0F);
            attacker.setHealth(attacker.getMaxHealth() * targetPercent / 100.0F);
            return;
        }}

        if (rule.divisor() <= 0) return;
        float multiplier = rule.multiplier();
        if (rule.targetEffectCountMultiplier()) {{
            int effectCount = target.getActiveEffects().size();
            if (effectCount <= 0) return;
            multiplier *= effectCount;
        }}
        DamageResult result = CombatDamage.dealMaxHealthDamage(
            attacker, target, rule.divisor(), multiplier
        );
        if (!result.didSuccessfulHit()) return;
        if (rule.lifestealOnHit()) attacker.heal(result.getDamageDealt());
        for (PostEffect post : rule.postHitEffects()) {{
            Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(post.effect()).orElse(null);
            if (effect == null) continue;
            MobEffectInstance existing = target.getEffect(effect);
            int amplifier = 0;
            int duration = post.durationTicks();
            if (post.incrementExisting() && existing != null) {{
                amplifier = Math.min(post.maximumAmplifier(), existing.getAmplifier() + 1);
                duration = Math.max(duration, existing.getDuration());
            }}
            target.addEffect(new MobEffectInstance(effect, duration, amplifier));
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed melee max-health or health-exchange weapons were identified.".to_owned()
        } else { entries }
    )
}


/// Generate a normal damage side-effect adapter for effects applied by legacy
/// item hit hooks, without requiring IMaxAttack or a special weapon identifier.
pub fn generate_max_attack_item_hit_reactions_java(
    package: &str,
    mod_id: &str,
    projectile_rules: &[NativeProjectileWardHitReactionRule],
    cooldown_rules: &[NativeCooldownAccelerationHitReactionRule],
) -> String {
    let item_location = |id: &str| format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string_literal(mod_id), java_string_literal(id)
    );
    let projectile_entries = projectile_rules.iter().map(|rule| format!(
        "        new ProjectileWardRule({}, {}, {}, {}, {}D, {}D, {}D)",
        item_location(&rule.registry_name),
        item_location(&rule.paired_item_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.required_mode,
        rule.radius_x, rule.radius_y, rule.radius_z
    )).collect::<Vec<_>>().join(",\n");
    let cooldown_entries = cooldown_rules.iter().map(|rule| {
        let cooldown_items = rule.cooldown_items.iter().map(|item| format!(
            "            new CooldownItemRule({}, {}L, {})",
            item_location(&item.registry_name), item.cooldown_millis, item.complex_cooldown
        )).collect::<Vec<_>>().join(",\n");
        format!(
            "        new CooldownAccelerationRule({}, {}, List.of(\n{}\n        ))",
            item_location(&rule.registry_name), java_float_literal(rule.acceleration_fraction),
            if cooldown_items.is_empty() { "            // No ICooldown items were recovered.".to_owned() } else { cooldown_items }
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import {package}.NeoForgeMod;

/** Source-backed IHitReactive behavior recovered from legacy held items. */
public final class LegacyMaxAttackCallbacks {{
    private static final List<ProjectileWardRule> PROJECTILE_WARDS = List.of(
{projectile_entries}
    );
    private static final List<CooldownAccelerationRule> COOLDOWN_ACCELERATIONS = List.of(
{cooldown_entries}
    );

    private record ProjectileWardRule(ResourceLocation item, ResourceLocation pairedItem,
        String modeTag, int requiredMode, double radiusX, double radiusY, double radiusZ) {{}}
    private record CooldownItemRule(ResourceLocation item, long cooldownMillis, boolean complexCooldown) {{}}
    private record CooldownAccelerationRule(ResourceLocation item, float fraction,
        List<CooldownItemRule> cooldownItems) {{}}

    private LegacyMaxAttackCallbacks() {{}}

    public static void onMaxHealthHit(Player player, Entity attacker, float damage) {{
        if (player == null || player.level().isClientSide || damage <= 0.0F) return;
        ItemStack main = player.getMainHandItem();
        ItemStack off = player.getOffhandItem();
        ResourceLocation mainId = main.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(main.getItem());
        ResourceLocation offId = off.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(off.getItem());

        for (ProjectileWardRule rule : PROJECTILE_WARDS) {{
            if (!rule.item().equals(offId) || !rule.pairedItem().equals(mainId)) continue;
            CompoundTag data = off.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (data.getInt(rule.modeTag()) != rule.requiredMode()) continue;
            for (Projectile projectile : player.level().getEntitiesOfClass(
                Projectile.class, player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())
            )) {{
                if (projectile != attacker) projectile.discard();
            }}
        }}

        if (COOLDOWN_ACCELERATIONS.isEmpty()) return;
        List<ItemStack> hotbar = player.getInventory().items;
        long now = System.currentTimeMillis();
        for (CooldownAccelerationRule rule : COOLDOWN_ACCELERATIONS) {{
            if (!rule.item().equals(mainId) && !rule.item().equals(offId)) continue;
            for (int slot = 0; slot < Math.min(9, hotbar.size()); slot++) {{
                ItemStack cooldownStack = hotbar.get(slot);
                if (cooldownStack.isEmpty()) continue;
                ResourceLocation id = BuiltInRegistries.ITEM.getKey(cooldownStack.getItem());
                for (CooldownItemRule cooldown : rule.cooldownItems()) {{
                    if (!cooldown.item().equals(id)) continue;
                    CompoundTag data = cooldownStack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    if (!data.contains("lastUse")) break;
                    long maxDelay = cooldown.complexCooldown()
                        ? data.getInt("ComplexCooldown") : cooldown.cooldownMillis();
                    long storedTime = data.getLong("lastUse");
                    long passedTime = now - storedTime;
                    if (maxDelay <= 0L || passedTime <= 0L || passedTime > maxDelay) break;
                    long cooldownReduction = (long)Math.floor(maxDelay * (double)rule.fraction());
                    if (cooldownReduction <= 0L) break;
                    data.putLong("lastUse", storedTime - cooldownReduction);
                    cooldownStack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                    break;
                }}
            }}
        }}
    }}
}}
"#,
        projectile_entries=if projectile_entries.is_empty() {
            "        // No source-backed projectile ward callback was identified.".to_owned()
        } else { projectile_entries },
        cooldown_entries=if cooldown_entries.is_empty() {
            "        // No source-backed hotbar cooldown acceleration callback was identified.".to_owned()
        } else { cooldown_entries },
    )
}

pub fn generate_legacy_damage_routing_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeDamageRedirectRule],
) -> String {
    let entries = rules.iter().map(|rule| format!(
        "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, {})",
        java_string_literal(mod_id),
        java_string_literal(&rule.registry_name),
        java_string_literal(&rule.entity_class),
        rule.is_mount,
        rule.is_relay,
        rule.relay_target_registry_name.as_deref().map(|id| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id), java_string_literal(id)
        )).unwrap_or_else(|| "null".to_owned()),
        rule.driver_cancels_hit,
        rule.driver_consumes_life,
        rule.driver_maximum_lives
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import {package}.NeoForgeMod;

/** Relay and mount damage routing recovered from legacy IMaxAttack. */
public final class LegacyDamageRouting {{
    private static final String RELAY_TARGET_TAG = "modport_legacy_relay_target";
    private static final String LIVES_USED_TAG = "modport_lives_used";
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation entity, String entityClass, boolean mount, boolean relay,
        ResourceLocation relayTarget, boolean driverCancels, boolean driverConsumesLife, int driverMaximumLives) {{}}

    private LegacyDamageRouting() {{}}

    /** Generated multipart/controller adapters can bind a relay part to its true damage target. */
    public static void bindRelay(Entity part, Entity controller) {{
        if (part == null || controller == null || part.level() != controller.level()) return;
        part.getPersistentData().putUUID(RELAY_TARGET_TAG, controller.getUUID());
    }}

    public static LivingEntity redirectTarget(LivingEntity target, DamageResult result) {{
        if (target == null) return null;
        Entity vehicle = target.getVehicle();
        if (vehicle instanceof LivingEntity mount && isMount(mount)) {{
            result.redirectTarget(mount);
            invokeDriverDamage(mount, target, result);
            return mount;
        }}
        if (isRelay(target)) {{
            CompoundTag data = target.getPersistentData();
            if (data.hasUUID(RELAY_TARGET_TAG)) {{
                java.util.UUID relayId = data.getUUID(RELAY_TARGET_TAG);
                Entity linked = target.level().getEntitiesOfClass(
                    Entity.class, target.getBoundingBox().inflate(256.0D),
                    candidate -> candidate.getUUID().equals(relayId)
                ).stream().findFirst().orElse(null);
                if (linked instanceof LivingEntity living) {{
                    result.redirectTarget(living);
                    return living;
                }}
            }}
            Rule relayRule = RULES.stream().filter(rule -> rule.relay()
                && rule.entity().equals(BuiltInRegistries.ENTITY_TYPE.getKey(target.getType())))
                .findFirst().orElse(null);
            if (relayRule != null && relayRule.relayTarget() != null) {{
                EntityType<?> targetType = BuiltInRegistries.ENTITY_TYPE.get(relayRule.relayTarget());
                if (targetType != null) {{
                    LivingEntity controller = target.level().getEntitiesOfClass(
                        LivingEntity.class, target.getBoundingBox().inflate(256.0D),
                        candidate -> candidate != target && candidate.getType() == targetType
                    ).stream().min(java.util.Comparator.comparingDouble(candidate ->
                        candidate.distanceToSqr(target)
                    )).orElse(null);
                    if (controller != null) {{
                        result.redirectTarget(controller);
                        return controller;
                    }}
                }}
            }}
        }}
        return target;
    }}

    private static boolean isMount(Entity entity) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        return RULES.stream().anyMatch(rule -> rule.mount() && rule.entity().equals(id));
    }}

    private static boolean isRelay(Entity entity) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        return RULES.stream().anyMatch(rule -> rule.relay() && rule.entity().equals(id));
    }}

    private static void invokeDriverDamage(LivingEntity mount, Entity driver, DamageResult result) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(mount.getType());
        for (Rule rule : RULES) {{
            if (!rule.mount() || !rule.entity().equals(id)) continue;
            if (rule.driverConsumesLife()) {{
                CompoundTag data = mount.getPersistentData();
                int livesUsed = data.getInt(LIVES_USED_TAG) + 1;
                data.putInt(LIVES_USED_TAG, livesUsed);
                if (livesUsed >= rule.driverMaximumLives()) mount.discard();
                result.markMissed();
            }} else if (rule.driverCancels()) {{
                result.markMissed();
            }}
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed IRelay or EntityMultipleLivesMount registrations were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_owner_reactive_minion_hooks_java(
    package: &str,
    mod_id: &str,
    minion_rules: &[NativeOwnerReactiveMinionRule],
    summon_rules: &[NativeMinionSummonRule],
    hotbar_target_rules: &[NativeHotbarMinionTargetRule],
) -> String {
    let item_location = |id: &str| format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string_literal(mod_id), java_string_literal(id)
    );
    let entity_location = |id: &str| {
        let (namespace, path) = id.split_once(':').unwrap_or((mod_id, id));
        format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(namespace), java_string_literal(path)
        )
    };
    let owner_entries = minion_rules.iter().map(|rule| {
        let mode_tag = rule.mode_tag.as_deref().map(java_string_literal)
            .unwrap_or_else(|| "null".to_owned());
        let damage_classes = rule.attack_damage_classes.iter().map(|value| java_string_literal(value))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new OwnerRule({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}L, {}D, {}D, List.of({}))",
            item_location(&rule.registry_name),
            java_string_literal(&rule.entity_class),
            rule.owner_reactive,
            rule.max_health_reactive,
            rule.maximum_lives,
            rule.initial_lives,
            rule.follows_owner,
            mode_tag,
            rule.standby_mode,
            rule.reactive_mode,
            rule.target_mode,
            rule.genocide_mode,
            rule.pose_count,
            rule.attack_divisor,
            rule.attack_cooldown_millis,
            rule.attack_speed,
            rule.genocide_radius,
            damage_classes
        )
    }).collect::<Vec<_>>().join(",\n");
    let summon_entries = summon_rules.iter().map(|rule| format!(
        "        new SummonRule({}, {}, {}, {}, {}, {}L, {}, {}, {}, {}, {}, {})",
        item_location(&rule.item_registry_name),
        entity_location(&rule.entity_registry_name),
        rule.maximum_lives,
        rule.initial_lives,
        rule.added_lives,
        rule.cooldown_millis,
        rule.despawn_previous,
        rule.spawn_count,
        rule.sets_pose,
        rule.tracks_item_stack,
        rule.sets_hand,
        rule.sets_last_slot
    )).collect::<Vec<_>>().join(",\n");
    let target_entries = hotbar_target_rules.iter().map(|rule| format!(
        "        new HotbarTargetRule({}, {}, {}, {}, {})",
        item_location(&rule.item_registry_name),
        item_location(&rule.minion_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.reactive_mode,
        rule.unwrap_projectile_owner
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.OwnableEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class LegacyMinionHooks {{
    private static final String OWNER_TAG = "modport_legacy_minion_owner";
    private static final String LIVES_TAG = "modport_legacy_minion_lives";
    private static final String TRACKED_ITEM_TAG = "modport_legacy_minion_item";
    private static final String TRACKED_SLOT_TAG = "modport_legacy_minion_slot";
    private static final String POSE_TAG = "modport_legacy_minion_pose";
    private static final String TARGET_TAG = "modport_legacy_minion_target";
    private static final String LAST_ATTACK_TAG = "modport_legacy_minion_last_attack";
    private static final List<OwnerRule> OWNER_RULES = List.of(
{owner_entries}
    );
    private static final List<SummonRule> SUMMON_RULES = List.of(
{summon_entries}
    );
    private static final List<HotbarTargetRule> HOTBAR_TARGET_RULES = List.of(
{target_entries}
    );

    private record OwnerRule(ResourceLocation entity, String entityClass, boolean ownerReactive,
        boolean maxHealthReactive, int maximumLives, int initialLives, boolean followsOwner, String modeTag,
        int standbyMode, int reactiveMode, int targetMode, int genocideMode, int poseCount,
        int attackDivisor, long attackCooldownMillis, double attackSpeed, double genocideRadius,
        List<String> damageClasses) {{}}
    private record SummonRule(ResourceLocation item, ResourceLocation entityType,
        int maximumLives, int initialLives, int addedLives, long cooldownMillis, boolean despawnPrevious,
        int spawnCount, boolean setsPose, boolean tracksItemStack, boolean setsHand, boolean setsLastSlot) {{}}
    private record HotbarTargetRule(ResourceLocation item, ResourceLocation minion,
        String modeTag, int reactiveMode, boolean unwrapProjectileOwner) {{}}

    private LegacyMinionHooks() {{}}

    @SubscribeEvent
    public static void onSummonItemUse(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        ItemStack stack = event.getItemStack();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (SummonRule rule : SUMMON_RULES) {{
            if (!rule.item().equals(itemId)) continue;
            event.setCanceled(true);
            // Resolve the entity only during gameplay, after NeoForge has completed registration.
            if (!BuiltInRegistries.ENTITY_TYPE.containsKey(rule.entityType())) return;
            EntityType<?> entityType = BuiltInRegistries.ENTITY_TYPE.get(rule.entityType());
            if (entityType == null) return;
            long now = System.currentTimeMillis();
            CompoundTag itemData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (now - itemData.getLong("lastUse") <= rule.cooldownMillis()) return;

            List<Entity> owned = allOwnedMinions(player);
            if (rule.despawnPrevious()) {{
                for (Entity previous : owned) previous.discard();
                owned.clear();
            }}
            Entity existing = null;
            if (rule.spawnCount() <= 1 && !rule.despawnPrevious()) {{
                for (Entity minion : owned) {{
                    if (minion.getType() == entityType) {{
                        existing = minion;
                        break;
                    }}
                }}
            }}
            if (existing != null) {{
                CompoundTag minionData = existing.getPersistentData();
                int lives = minionData.contains(LIVES_TAG) ? minionData.getInt(LIVES_TAG) : rule.initialLives();
                minionData.putInt(LIVES_TAG, Math.min(rule.maximumLives(), lives + rule.addedLives()));
            }} else {{
                int spawnCount = Math.max(1, rule.spawnCount());
                for (int spawnIndex = 0; spawnIndex < spawnCount; spawnIndex++) {{
                    Entity minion = entityType.create(player.level());
                    if (minion == null) continue;
                    minion.setPos(player.getX(), player.getY(), player.getZ());
                    CompoundTag minionData = minion.getPersistentData();
                    minionData.putUUID(OWNER_TAG, player.getUUID());
                    minionData.putInt(LIVES_TAG, rule.initialLives());
                    if (rule.tracksItemStack()) minionData.putString(TRACKED_ITEM_TAG, itemId.toString());
                    if (rule.setsLastSlot()) minionData.putInt(TRACKED_SLOT_TAG, player.getInventory().selected);
                    if (rule.setsHand()) minionData.putInt("modport_legacy_minion_hand", event.getHand().ordinal());
                    if (rule.setsPose()) minionData.putInt(POSE_TAG, spawnIndex);
                    player.level().addFreshEntity(minion);
                }}
            }}
            itemData.putLong("lastUse", now);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(itemData));
            return;
        }}
    }}

    @SubscribeEvent
    public static void onOwnerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        for (OwnerRule rule : OWNER_RULES) {{
            for (Entity minion : ownedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag minionData = minion.getPersistentData();
                if (minionData.contains(TRACKED_ITEM_TAG) && findTrackedStack(player, minion).isEmpty()) {{
                    minion.discard();
                    continue;
                }}
                if (rule.modeTag() != null && rule.poseCount() > 1 && rule.attackDivisor() > 0) {{
                    tickCommandMinion(player, minion, rule);
                }} else if (rule.followsOwner()) {{
                    minion.setPos(player.getX(), player.getY() + 1.0D, player.getZ());
                    minion.setYRot(0.0F);
                    minion.setXRot(0.0F);
                }}
            }}
        }}
    }}

    private static ItemStack findTrackedStack(Player player, Entity minion) {{
        CompoundTag data = minion.getPersistentData();
        if (!data.contains(TRACKED_ITEM_TAG)) return ItemStack.EMPTY;
        String tracked = data.getString(TRACKED_ITEM_TAG);
        int rememberedSlot = data.getInt(TRACKED_SLOT_TAG);
        if (rememberedSlot >= 0 && rememberedSlot < player.getInventory().items.size()) {{
            ItemStack candidate = player.getInventory().items.get(rememberedSlot);
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        for (ItemStack candidate : player.getInventory().items) {{
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        for (ItemStack candidate : player.getInventory().offhand) {{
            if (!candidate.isEmpty() && tracked.equals(BuiltInRegistries.ITEM.getKey(candidate.getItem()).toString())) return candidate;
        }}
        return ItemStack.EMPTY;
    }}

    private static void tickCommandMinion(Player owner, Entity minion, OwnerRule rule) {{
        ItemStack tracked = findTrackedStack(owner, minion);
        if (tracked.isEmpty()) {{
            minion.discard();
            return;
        }}
        CompoundTag stackData = tracked.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        CompoundTag minionData = minion.getPersistentData();
        int mode = stackData.getInt(rule.modeTag());
        int pose = Math.floorMod(minionData.getInt(POSE_TAG), Math.max(1, rule.poseCount()));
        LivingEntity target = null;

        if (mode == rule.standbyMode()) {{
            minionData.remove(TARGET_TAG);
            positionAtPose(owner, minion, pose);
            minion.setDeltaMovement(Vec3.ZERO);
            return;
        }}
        if (mode == rule.targetMode() && owner.tickCount % 20 == 0) {{
            LivingEntity ownerTarget = owner.getLastHurtMob();
            if (ownerTarget != null && ownerTarget.isAlive()) minionData.putUUID(TARGET_TAG, ownerTarget.getUUID());
            else minionData.remove(TARGET_TAG);
        }}
        if (mode == rule.genocideMode() && owner.tickCount % 20 == 0) {{
            LivingEntity nearest = owner.level().getEntitiesOfClass(
                LivingEntity.class, owner.getBoundingBox().inflate(rule.genocideRadius()),
                candidate -> isValidMinionTarget(owner, candidate)
            ).stream().min((left, right) -> Double.compare(
                left.distanceToSqr(owner), right.distanceToSqr(owner)
            )).orElse(null);
            if (nearest != null) minionData.putUUID(TARGET_TAG, nearest.getUUID());
            else minionData.remove(TARGET_TAG);
        }}
        if (minionData.hasUUID(TARGET_TAG)) {{
            java.util.UUID targetId = minionData.getUUID(TARGET_TAG);
            target = owner.level().getEntitiesOfClass(
                LivingEntity.class, owner.getBoundingBox().inflate(128.0D),
                candidate -> candidate.getUUID().equals(targetId)
            ).stream().findFirst().orElse(null);
        }}
        if (!isValidMinionTarget(owner, target)) {{
            minionData.remove(TARGET_TAG);
            positionAtPose(owner, minion, pose);
            minion.setDeltaMovement(Vec3.ZERO);
            return;
        }}

        Vec3 destination = new Vec3(target.getX(), target.getY() + target.getBbHeight() * 0.5D, target.getZ());
        Vec3 motion = destination.subtract(minion.position());
        if (motion.lengthSqr() > 0.0001D) {{
            minion.setDeltaMovement(motion.normalize().scale(rule.attackSpeed()));
            minion.hasImpulse = true;
        }}
        if (minion.getBoundingBox().inflate(0.35D).intersects(target.getBoundingBox())) {{
            long now = System.currentTimeMillis();
            long previous = minionData.getLong(LAST_ATTACK_TAG);
            if (now - previous >= rule.attackCooldownMillis()) {{
                Vec3 targetMotion = target.getDeltaMovement();
                var hit = CombatDamage.dealMaxHealthDamage(
                    owner, target, rule.attackDivisor(), 1.0F, rule.damageClasses()
                );
                if (hit.didSuccessfulHit() && hit.targetHealthChanged()) {{
                    target.setDeltaMovement(targetMotion);
                }}
                minionData.putLong(LAST_ATTACK_TAG, now);
            }}
        }}
    }}

    private static boolean isValidMinionTarget(Player owner, LivingEntity candidate) {{
        if (candidate == null || candidate == owner || !candidate.isAlive() || candidate.isRemoved()) return false;
        if (candidate instanceof Player player && (player.isCreative() || player.isSpectator())) return false;
        CompoundTag data = candidate.getPersistentData();
        if (data.getBoolean("modport_legacy_imax_attack_immune")) return false;
        if (candidate instanceof OwnableEntity ownable
            && owner.getUUID().equals(ownable.getOwnerUUID())) return false;
        return !data.hasUUID(OWNER_TAG);
    }}

    private static void positionAtPose(Player owner, Entity minion, int pose) {{
        double[][] offsets = {{
            {{0.25D, 1.0D, -0.5D}}, {{0.5D, 1.1D, -0.55D}}, {{0.75D, 1.2D, -0.6D}},
            {{-0.25D, 1.0D, -0.5D}}, {{-0.5D, 1.1D, -0.55D}}, {{-0.75D, 1.2D, -0.6D}}
        }};
        double[] offset = offsets[Math.floorMod(pose, offsets.length)];
        float yaw = owner.getYRot();
        double radians = Math.toRadians(yaw);
        double x = offset[0] * Math.cos(radians) - offset[2] * Math.sin(radians);
        double z = offset[0] * Math.sin(radians) + offset[2] * Math.cos(radians);
        minion.setPos(owner.getX() + x, owner.getY() + offset[1], owner.getZ() + z);
        minion.setYRot(yaw);
        minion.setXRot(0.0F);
    }}

    public static void onMaxHealthHit(Player player, Entity attacker) {{
        if (player == null || player.level().isClientSide || attacker == null || HOTBAR_TARGET_RULES.isEmpty()) return;
        Entity resolved = attacker;
        if (resolved instanceof Projectile projectile && projectile.getOwner() != null) resolved = projectile.getOwner();
        if (!(resolved instanceof LivingEntity livingAttacker)) return;
        for (HotbarTargetRule rule : HOTBAR_TARGET_RULES) {{
            boolean modeActive = false;
            for (int slot = 0; slot < Math.min(9, player.getInventory().items.size()); slot++) {{
                ItemStack stack = player.getInventory().items.get(slot);
                if (stack.isEmpty() || !rule.item().equals(BuiltInRegistries.ITEM.getKey(stack.getItem()))) continue;
                CompoundTag itemData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (itemData.getInt(rule.modeTag()) == rule.reactiveMode()) modeActive = true;
                if (modeActive) break;
            }}
            if (!modeActive) continue;
            for (Entity minion : ownedMinions(player)) {{
                if (rule.minion().equals(BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()))) {{
                    minion.getPersistentData().putUUID(TARGET_TAG, livingAttacker.getUUID());
                }}
            }}
        }}
    }}

    public static void applyMaxHealthOwnerReactions(Player player, DamageResult result) {{
        if (player == null || player.level().isClientSide || OWNER_RULES.isEmpty()) return;
        for (OwnerRule rule : OWNER_RULES) {{
            if (!rule.maxHealthReactive()) continue;
            for (Entity minion : allOwnedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag data = minion.getPersistentData();
                int currentLives = data.contains(LIVES_TAG) ? data.getInt(LIVES_TAG) : rule.initialLives();
                int remainingLives = Math.max(0, currentLives - 1);
                data.putInt(LIVES_TAG, remainingLives);
                result.markMissed();
                if (remainingLives <= 0) minion.discard();
            }}
        }}
    }}

    public static void applyTrueDamageOwnerReactions(LivingEntity target, DamageResult result) {{
        if (!(target instanceof Player player) || player.level().isClientSide || OWNER_RULES.isEmpty()) return;
        for (OwnerRule rule : OWNER_RULES) {{
            if (!rule.ownerReactive()) continue;
            for (Entity minion : allOwnedMinions(player)) {{
                if (!BuiltInRegistries.ENTITY_TYPE.getKey(minion.getType()).equals(rule.entity())) continue;
                CompoundTag data = minion.getPersistentData();
                int currentLives = data.contains(LIVES_TAG) ? data.getInt(LIVES_TAG) : rule.initialLives();
                int remainingLives = Math.max(0, currentLives - 1);
                data.putInt(LIVES_TAG, remainingLives);
                result.markMissed();
                if (remainingLives <= 0) minion.discard();
            }}
        }}
    }}

    /** Loaded owner-linked entities are tracked independently of player distance. */
    private static List<Entity> allOwnedMinions(Player player) {{
        if (!(player.level() instanceof ServerLevel serverLevel)) return List.of();
        List<Entity> owned = new ArrayList<>();
        for (Entity candidate : serverLevel.getAllEntities()) {{
            CompoundTag data = candidate.getPersistentData();
            if (data.hasUUID(OWNER_TAG) && player.getUUID().equals(data.getUUID(OWNER_TAG))) {{
                owned.add(candidate);
            }}
        }}
        return owned;
    }}

    private static List<Entity> ownedMinions(Player player) {{
        List<Entity> owned = new ArrayList<>();
        for (Entity candidate : player.level().getEntitiesOfClass(
            Entity.class, player.getBoundingBox().inflate(128.0D)
        )) {{
            CompoundTag data = candidate.getPersistentData();
            if (data.hasUUID(OWNER_TAG) && player.getUUID().equals(data.getUUID(OWNER_TAG))) {{
                owned.add(candidate);
            }}
        }}
        return owned;
    }}
}}
"#,
        owner_entries=if owner_entries.is_empty() {
            "        // No source-backed owner-linked minions were identified.".to_owned()
        } else { owner_entries },
        summon_entries=if summon_entries.is_empty() {
            "        // No source-backed ISummon item creates a minion.".to_owned()
        } else { summon_entries },
        target_entries=if target_entries.is_empty() {
            "        // No source-backed IHotbarHit minion target callbacks were identified.".to_owned()
        } else { target_entries },
    )
}


pub fn generate_melee_potion_effects_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMeleePotionEffectRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let (namespace, path) = rule.effect_registry_name.split_once(':')
            .unwrap_or((mod_id, rule.effect_registry_name.as_str()));
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_string_literal(namespace),
            java_string_literal(path),
            rule.duration_ticks,
            rule.amplifier,
            rule.consumes_effect,
            rule.true_damage_per_effect_level.map(java_float_literal).unwrap_or_else(|| "null".to_owned())
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;

/** Potion side effects recovered from registered legacy melee hit hooks. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MeleePotionEffects {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, ResourceLocation effect,
        int durationTicks, int amplifier, boolean consumesEffect,
        Float trueDamagePerEffectLevel) {{}}

    private MeleePotionEffects() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onLivingDamage(LivingDamageEvent.Post event) {{
        if (event.getNewDamage() <= 0.0F) return;
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player attacker) || event.getSource().getDirectEntity() != attacker) return;
        Rule rule = matchingRule(attacker.getMainHandItem());
        if (rule == null) return;
        Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(rule.effect()).orElse(null);
        if (effect != null) {{
            if (rule.consumesEffect()) {{
                MobEffectInstance active = target.getEffect(effect);
                if (active == null || rule.trueDamagePerEffectLevel() == null) return;
                target.removeEffect(effect);
                CombatDamage.dealTrueDamage(attacker, target,
                    target.getMaxHealth() * rule.trueDamagePerEffectLevel() * (active.getAmplifier() + 1));
            }} else {{
                target.addEffect(new MobEffectInstance(effect, rule.durationTicks(), rule.amplifier()));
            }}
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No directly-applied melee potion effects were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_melee_true_damage_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMeleeTrueDamageRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let classes = rule.damage_classes.iter().map(|value| java_string_literal(value))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}F, List.of({}), {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_float_literal(rule.max_health_multiplier).trim_end_matches('F'),
            classes,
            rule.lifesteal_on_hit,
            rule.cleanse_negative_effects_on_kill,
            rule.reduce_negative_effect_amplifiers,
            rule.heal_to_full_on_kill
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;

/** Source-recovered true-damage, lifesteal, and kill-reward melee effects. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MeleeTrueDamageAbility {{
    private static final String ACTIVE_KEY = "modport_melee_true_damage_active";
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, float maxHealthMultiplier,
        List<String> damageClasses, boolean lifesteal, boolean cleanseNegativeEffects,
        boolean reduceNegativeAmplifiers, boolean healToFullOnKill) {{}}

    private MeleeTrueDamageAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onLivingDamage(LivingDamageEvent.Post event) {{
        if (event.getNewDamage() <= 0.0F) return;
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide || target.getPersistentData().getBoolean(ACTIVE_KEY)) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player attacker) || event.getSource().getDirectEntity() != attacker) return;
        Rule rule = matchingRule(attacker.getMainHandItem());
        if (rule == null) return;

        target.getPersistentData().putBoolean(ACTIVE_KEY, true);
        try {{
            DamageResult result = CombatDamage.dealTrueDamage(
                attacker, target, target.getMaxHealth() * rule.maxHealthMultiplier(),
                rule.damageClasses()
            );
            if (result.wasTargetKilled()) {{
                grantKillReward(attacker, rule);
            }} else if (result.didSuccessfulHit() && rule.lifesteal()) {{
                attacker.heal(result.getDamageDealt());
            }}
        }} finally {{
            target.getPersistentData().remove(ACTIVE_KEY);
        }}
    }}

    private static void grantKillReward(Player player, Rule rule) {{
        if (rule.cleanseNegativeEffects() || rule.reduceNegativeAmplifiers()) {{
            List<MobEffectInstance> retained = new ArrayList<>();
            for (MobEffectInstance effect : player.getActiveEffects()) {{
                boolean harmful = !effect.getEffect().value().isBeneficial();
                if (!harmful || !rule.cleanseNegativeEffects()) {{
                    retained.add(new MobEffectInstance(effect));
                    continue;
                }}
                if (rule.reduceNegativeAmplifiers()) {{
                    int amplifier = effect.getAmplifier() - 1;
                    if (amplifier >= 0) {{
                        retained.add(new MobEffectInstance(
                            effect.getEffect(), effect.getDuration(), amplifier,
                            effect.isAmbient(), effect.isVisible(), effect.showIcon()
                        ));
                    }}
                }}
            }}
            player.removeAllEffects();
            for (MobEffectInstance effect : retained) player.addEffect(effect);
        }}
        if (rule.healToFullOnKill()) player.setHealth(player.getMaxHealth());
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed true-damage melee rewards were identified.".to_owned()
        } else {
            entries
        }
    )
}

fn native_combat_item_field_name(value: &str) -> String {
    let registry_path = value.rsplit(':').next().unwrap_or(value);
    let mut name = String::new();
    let mut word_start = true;
    for ch in registry_path.chars() {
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
    format!("ITEM_{name}")
}

fn generate_mining_bonus_drop_events_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMiningBonusDropRule],
) -> String {
    let mut java = format!(r#"package {package}.combat;

import {package}.NeoForgeMod;
import {package}.registry.ModItems;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.item.ItemStack;
import net.minecraft.core.registries.BuiltInRegistries;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.level.BlockDropsEvent;

/** Adds source-recovered bonus drops for the matching tool and block. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MiningBonusDrops {{
    private MiningBonusDrops() {{}}

    @SubscribeEvent
    public static void onBlockDrops(BlockDropsEvent event) {{
        if (event.getBreaker() == null || event.getTool().isEmpty()) return;
        String toolId = BuiltInRegistries.ITEM.getKey(event.getTool().getItem()).toString();
        String blockId = BuiltInRegistries.BLOCK.getKey(event.getState().getBlock()).toString();
"#);
    for rule in rules {
        let block_condition = rule.block_registry_names.iter()
            .map(|name| format!("\"{}\".equals(blockId)", name.replace('\\', "\\\\").replace('"', "\\\"")))
            .collect::<Vec<_>>().join(" || ");
        let item_field = native_combat_item_field_name(&rule.drop_registry_name);
        java.push_str(&format!(
            r#"        if ("{mod_id}:{tool}".equals(toolId) && ({block_condition})
                && event.getLevel().getRandom().nextInt({denominator}) == {numerator}) {{
            event.getDrops().add(new ItemEntity(event.getLevel(),
                event.getPos().getX() + 0.5D, event.getPos().getY() + 0.5D, event.getPos().getZ() + 0.5D,
                new ItemStack(ModItems.{item_field}.get(), {quantity})));
        }}
"#,
            mod_id = mod_id,
            tool = rule.tool_registry_name.replace('\\', "\\\\").replace('"', "\\\""),
            block_condition = block_condition,
            denominator = rule.chance_denominator,
            numerator = rule.chance_numerator,
            quantity = rule.quantity,
        ));
    }
    java.push_str("    }\n}\n");
    java
}

/// Write the shared runtime classes and its armor-bypassing damage type.
pub fn write_native_combat(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeCombatPlan,
) -> Result<(Vec<String>, Vec<String>)> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("CombatDamage.java"), generate_combat_damage_java(package, mod_id))?;
    let avaritia_mixin_java = crate::targets::neoforge::v1_21_1::runtime::avaritia_mixins::write_avaritia_mixins(output_root, resources_root, package, mod_id)?;
    fs::write(java_root.join("DamageResult.java"), generate_damage_result_java(package))?;
    fs::write(
        java_root.join("DamagePolicyRegistry.java"),
        generate_damage_policy_registry_java(package, mod_id, &plan.effect_damage_rules),
    )?;
    fs::write(
        java_root.join("EquipmentDamageReduction.java"),
        generate_equipment_damage_reduction_java(package, mod_id, plan.equipment_reduction.as_ref()),
    )?;
    fs::write(
        java_root.join("HotbarDamageCharge.java"),
        generate_hotbar_damage_charge_java(package, mod_id, &plan.hotbar_damage_charge_items),
    )?;

    fs::write(
        java_root.join("RightClickTrueDamage.java"),
        generate_right_click_true_damage_java(package, mod_id, &plan.right_click_true_damage_items),
    )?;

    if plan.right_click_true_damage_items.iter().any(|rule| rule.track_players_while_held) {
        fs::write(
            java_root.join("HeadHunterTracker.java"),
            generate_headhunter_tracker_java(package, mod_id, &plan.right_click_true_damage_items),
        )?;
        fs::write(
            java_root.join("HeadHunterTrackerClient.java"),
            generate_headhunter_tracker_client_java(package, mod_id, &plan.right_click_true_damage_items),
        )?;
    }

    fs::write(
        java_root.join("HyperKnuckleExecuteAbility.java"),
        generate_hyper_knuckle_execute_java(package, mod_id, &plan.hyper_knuckle_execute_items),
    )?;
    fs::write(
        java_root.join("LegacyParticleRegistry.java"),
        generate_legacy_particle_registry_java_with_laser_fizzle(
            package, mod_id,
            plan.projectile_trails.iter().any(|rule| rule.particle_registry_name == "laser_fizzle")
        ),
    )?;
    fs::write(
        java_root.join("LegacyClawMarksParticle.java"),
        generate_legacy_claw_marks_particle_java(package),
    )?;
    fs::write(
        java_root.join("LegacyQuantumMarkParticle.java"),
        generate_legacy_quantum_mark_particle_java(package),
    )?;
    if !plan.projectile_trails.is_empty() {
        fs::write(
            java_root.join("LegacyLaserFizzleParticle.java"),
            generate_legacy_laser_fizzle_particle_java(package),
        )?;
        fs::write(
            java_root.join("LegacyProjectileTrails.java"),
            generate_legacy_projectile_trails_java(package, mod_id, &plan.projectile_trails),
        )?;
    }
    if plan.forbidden_blade_area_items.iter()
        .any(|rule| rule.particle_registry_name.as_deref() == Some("quantum_mark")) {
        let particle_dir = output_root.join("src/main/resources/assets")
            .join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        fs::write(
            particle_dir.join("quantum_mark.json"),
            format!(r#"{{"textures":["{mod_id}:quantum_mark"]}}"#),
        )?;
    }

    if plan.hyper_knuckle_execute_items.iter()
        .any(|rule| rule.particle_registry_name.as_deref() == Some("claw_marks")) {
        let particle_dir = output_root.join("src/main/resources/assets")
            .join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        fs::write(
            particle_dir.join("claw_marks.json"),
            format!(r#"{{"textures":["{mod_id}:claw_marks"]}}"#),
        )?;
    }

    fs::write(
        java_root.join("HotbarDeathSave.java"),
        generate_hotbar_death_save_java(package, mod_id, &plan.hotbar_death_save_items),
    )?;
    fs::write(
        java_root.join("LegacyMinionHooks.java"),
        generate_owner_reactive_minion_hooks_java(
            package, mod_id, &plan.owner_reactive_minions, &plan.minion_summon_rules,
            &plan.hotbar_minion_target_reactions
        ),
    )?;
    fs::write(
        java_root.join("LegacyDamageRouting.java"),
        generate_legacy_damage_routing_java(package, mod_id, &plan.damage_redirect_rules),
    )?;
    fs::write(
        java_root.join("LegacyMaxAttackCallbacks.java"),
        generate_max_attack_item_hit_reactions_java(
            package, mod_id, &plan.projectile_ward_hit_reactions,
            &plan.cooldown_acceleration_hit_reactions
        ),
    )?;

    fs::write(
        java_root.join("RightClickMaxHealth.java"),
        generate_right_click_max_health_java(package, mod_id, &plan.right_click_max_health_items),
    )?;

    fs::write(
        java_root.join("ModeSwitchMelee.java"),
        generate_mode_switch_melee_java(package, mod_id, &plan.mode_switch_melee_items),
    )?;
    if !plan.forbidden_blade_area_items.is_empty() {
        fs::write(
            java_root.join("ForbiddenBladeAreaAbility.java"),
            generate_forbidden_blade_area_java(package, mod_id, &plan.forbidden_blade_area_items),
        )?;
    }

    fs::write(
        java_root.join("NameSelectionAbility.java"),
        generate_name_selection_ability_java(package, mod_id, &plan.name_selection_items),
    )?;

    fs::write(
        java_root.join("PhantomBladeAbility.java"),
        generate_phantom_blade_ability_java(package, mod_id, &plan.phantom_blade_items),
    )?;

    if !plan.mining_bonus_drops.is_empty() {
        fs::write(
            java_root.join("MiningBonusDrops.java"),
            generate_mining_bonus_drop_events_java(package, mod_id, &plan.mining_bonus_drops),
        )?;
    }

    fs::write(
        java_root.join("ItemModeToggle.java"),
        generate_item_mode_toggle_java(package, mod_id, &plan.max_health_attack_items),
    )?;
    fs::write(
        java_root.join("MeleeMaxHealthAbility.java"),
        generate_melee_max_health_ability_java(package, mod_id, &plan.max_health_attack_items),
    )?;

    if !plan.melee_potion_effect_items.is_empty() {
        fs::write(
            java_root.join("MeleePotionEffects.java"),
            generate_melee_potion_effects_java(package, mod_id, &plan.melee_potion_effect_items),
        )?;
    }

    if !plan.melee_true_damage_items.is_empty() {
        fs::write(
            java_root.join("MeleeTrueDamageAbility.java"),
            generate_melee_true_damage_ability_java(package, mod_id, &plan.melee_true_damage_items),
        )?;
    }

    if !plan.biome_damage_classes.is_empty() {
        fs::write(
            java_root.join("DamagePolicyBootstrap.java"),
            generate_damage_policy_bootstrap_java(package, mod_id, &plan.biome_damage_classes),
        )?;
    }

    let mut generated_java = vec![
        format!("src/main/java/{}/combat/CombatDamage.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/DamageResult.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/DamagePolicyRegistry.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/EquipmentDamageReduction.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HotbarDamageCharge.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/RightClickTrueDamage.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/RightClickMaxHealth.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HyperKnuckleExecuteAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HotbarDeathSave.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/LegacyMaxAttackCallbacks.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/ModeSwitchMelee.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/NameSelectionAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/ItemModeToggle.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/MeleeMaxHealthAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/PhantomBladeAbility.java", package.replace('.', "/")),
    ];
    generated_java.extend(avaritia_mixin_java);
    if !plan.projectile_trails.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/LegacyLaserFizzleParticle.java", package.replace('.', "/")));
        generated_java.push(format!("src/main/java/{}/combat/LegacyProjectileTrails.java", package.replace('.', "/")));
    }
    if !plan.forbidden_blade_area_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/ForbiddenBladeAreaAbility.java", package.replace('.', "/")));
    }
    if !plan.melee_potion_effect_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MeleePotionEffects.java", package.replace('.', "/")));
    }
    generated_java.push(format!("src/main/java/{}/combat/LegacyMinionHooks.java", package.replace('.', "/")));
    generated_java.push(format!("src/main/java/{}/combat/LegacyDamageRouting.java", package.replace('.', "/")));
    if !plan.melee_true_damage_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MeleeTrueDamageAbility.java", package.replace('.', "/")));
    }
    if !plan.mining_bonus_drops.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MiningBonusDrops.java", package.replace('.', "/")));
    }
    if plan.right_click_true_damage_items.iter().any(|rule| rule.track_players_while_held) {
        generated_java.push(format!("src/main/java/{}/combat/HeadHunterTracker.java", package.replace('.', "/")));
        generated_java.push(format!("src/main/java/{}/combat/HeadHunterTrackerClient.java", package.replace('.', "/")));
    }
    if !plan.biome_damage_classes.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/DamagePolicyBootstrap.java", package.replace('.', "/")));
    }

    let mut generated_resources = vec![format!("{mod_id}.mixins.json")];
    if plan.projectile_trails.iter().any(|rule| rule.particle_registry_name == "laser_fizzle") {
        let particle_dir = resources_root.join("assets").join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        fs::write(
            particle_dir.join("laser_fizzle.json"),
            format!(r#"{{"textures":["{mod_id}:laser_fizzle"]}}"#),
        )?;
        generated_resources.push(format!("assets/{mod_id}/particles/laser_fizzle.json"));
    }
    let true_damage_enabled = true; // CombatDamage always exposes the fixed true-damage API.
    if true_damage_enabled {
        let damage_type = resources_root.join("data").join(mod_id).join("damage_type/true_damage.json");
        if let Some(parent) = damage_type.parent() { fs::create_dir_all(parent)?; }
        fs::write(&damage_type, format!("{}\n", serde_json::to_string_pretty(&json!({
            "message_id": format!("{mod_id}.true_damage"),
            "exhaustion": 0.0,
            "scaling": "never"
        }))?))?;

        // True damage deliberately skips armor, shields, potion/enchantment
        // mitigation and the vanilla hurt cooldown, but still respects immunity.
        // These are all 1.21.1 damage-type tags, not custom damage JSON fields.
        for tag in [
            "bypasses_armor",
            "bypasses_shield",
            "bypasses_cooldown",
            "bypasses_effects",
            "bypasses_resistance",
            "bypasses_enchantments",
            "bypasses_wolf_armor",
        ] {
            let relative = format!("data/minecraft/tags/damage_type/{tag}.json");
            let damage_tag = resources_root.join(&relative);
            if let Some(parent) = damage_tag.parent() { fs::create_dir_all(parent)?; }
            let mut tag_values = vec![json!(format!("{mod_id}:true_damage"))];
            if damage_tag.is_file() {
                if let Ok(existing) = serde_json::from_slice::<Value>(&fs::read(&damage_tag)?) {
                    if let Some(values) = existing.get("values").and_then(Value::as_array) {
                        tag_values.extend(values.iter().cloned());
                    }
                }
            }
            let mut unique = Vec::<Value>::new();
            for value in tag_values {
                if !unique.contains(&value) { unique.push(value); }
            }
            fs::write(&damage_tag, format!("{}\n", serde_json::to_string_pretty(&json!({
                "replace": false,
                "values": unique
            }))?))?;
            generated_resources.push(relative);
        }
        generated_resources.push(format!("data/{mod_id}/damage_type/true_damage.json"));
    }

    let lang = resources_root.join("assets").join(mod_id).join("lang/en_us.json");
    if !plan.damage_types.is_empty() || true_damage_enabled {
        if let Some(parent) = lang.parent() { fs::create_dir_all(parent)?; }
        let mut entries = if lang.is_file() {
            serde_json::from_slice::<Value>(&fs::read(&lang)?).ok()
                .and_then(|value| value.as_object().cloned()).unwrap_or_default()
        } else { Map::new() };

        if true_damage_enabled {
            entries.insert(format!("death.attack.{mod_id}.true_damage"), json!("%1$s was struck by true damage"));
            entries.insert(format!("death.attack.{mod_id}.true_damage.player"), json!("%1$s was struck by true damage while fighting %2$s"));
        }

        for damage in &plan.damage_types {
            let damage_path = format!("data/{mod_id}/damage_type/{}.json", damage.registry_name);
            let damage_file = resources_root.join(&damage_path);
            if let Some(parent) = damage_file.parent() { fs::create_dir_all(parent)?; }
            fs::write(&damage_file, format!("{}\n", serde_json::to_string_pretty(&json!({
                "message_id": format!("{mod_id}.{}", damage.registry_name),
                "exhaustion": 0.0,
                "scaling": "never"
            }))?))?;
            entries.insert(
                format!("death.attack.{mod_id}.{}", damage.registry_name),
                json!(damage.base_message)
            );
            entries.insert(
                format!("death.attack.{mod_id}.{}.player", damage.registry_name),
                json!(damage.player_message)
            );
            generated_resources.push(damage_path);
        }
        fs::write(&lang, format!("{}\n", serde_json::to_string_pretty(&Value::Object(entries))?))?;
        generated_resources.push(format!("assets/{mod_id}/lang/en_us.json"));
    }

    Ok((generated_java, generated_resources))
}


pub fn generate_damage_policy_registry_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePotionDamageRule],
) -> String {
    let effect_registrations = rules.iter().map(|rule| {
        let method = if rule.applies_to_attacker {
            "registerAttackerEffectPolicy"
        } else {
            "registerTargetEffectPolicy"
        };
        let path = rule.effect_registry_name.replace('"', "").replace('\\', "");
        let key = format!(
            "ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"
        );
        let channel = match rule.damage_channel.as_str() {
            "potion_damage" => "potion_damage",
            "true_damage" => "true_damage",
            _ => "max_health_damage",
        };
        let channel_guard = format!(
            "            if (!\"{channel}\".equals(context.damageType())) return DamageDecision.allow(context.amount());\n"
        );
        if let Some(base_chance) = rule.random_block_chance {
            let per_level = rule.random_block_per_level.unwrap_or(0.0);
            let chance = format!(
                "Math.min(100.0F, {} + {} * effect.getAmplifier())",
                java_float_literal(base_chance),
                java_float_literal(per_level)
            );
            let required_effect = rule.required_attacker_effect.as_ref().map(|required| {
                let required = required.replace('"', "").replace('\\', "");
                format!(
                    "            var prerequisite = BuiltInRegistries.MOB_EFFECT.getHolder(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{required}\"));\n            if (!(context.attacker() instanceof LivingEntity livingAttacker) || prerequisite.isEmpty() || !livingAttacker.hasEffect(prerequisite.get())) return DamageDecision.allow(context.amount());\n"
                )
            }).unwrap_or_default();
            let required_class = rule.required_damage_class.as_ref().map(|required| {
                format!(
                    "            if (context.classifications().contains(\"{}\")) return DamageDecision.allow(context.amount());\n",
                    required.replace('"', "").replace('\\', "")
                )
            }).unwrap_or_default();
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}{required_class}{required_effect}            float chance = {chance};\n            if (context.target().getRandom().nextFloat() * 100.0F < chance) return DamageDecision.deny(\"randomly blocked by recovered effect policy\");\n            return DamageDecision.allow(context.amount());\n        }});"
            )
        } else if rule.lethal_guard {
            let multiplier = java_float_literal(rule.base_multiplier);
            let duration = rule.lethal_guard_duration_ticks.unwrap_or(72_000);
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}            LivingEntity target = context.target();\n            if (context.amount() * {multiplier} > target.getHealth() && effect.getAmplifier() > 0) {{\n                target.setHealth(target.getMaxHealth());\n                target.removeEffect(effect.getEffect());\n                target.addEffect(new MobEffectInstance(effect.getEffect(), {duration}, effect.getAmplifier() - 1));\n                return DamageDecision.deny(\"lethal hit absorbed by recovered effect charge\");\n            }}\n            return DamageDecision.scale(context, {multiplier});\n        }});"
            )
        } else if rule.deny_damage {
            let consume = if rule.consume_effect {
                if rule.applies_to_attacker {
                    "            if (context.attacker() instanceof LivingEntity living) living.removeEffect(effect.getEffect());\n"
                } else {
                    "            context.target().removeEffect(effect.getEffect());\n"
                }
            } else { "" };
            let required_class = rule.required_damage_class.as_ref().map(|required| {
                format!(
                    "            if (context.classifications().contains(\"{}\")) return DamageDecision.allow(context.amount());\n",
                    required.replace('"', "").replace('\\', "")
                )
            }).unwrap_or_default();
            let secondary = match (rule.secondary_true_damage_base, rule.secondary_true_damage_per_level) {
                (Some(base), Some(per_level)) => format!(
                    "            float secondaryMultiplier = {} + {} * effect.getAmplifier();\n            CombatDamage.dealTrueDamage(context.attacker(), context.target(), context.amount() * secondaryMultiplier);",
                    java_float_literal(base),
                    java_float_literal(per_level)
                ),
                _ => String::new(),
            };
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}{required_class}{consume}{secondary}\n            return DamageDecision.deny(\"blocked by recovered effect policy\");\n        }});"
            )
        } else {
            let level_operator = if rule.per_level_multiplier < 0.0 { "-" } else { "+" };
            let expression = format!(
                "{} {} {} * (effect.getAmplifier() + {})",
                java_float_literal(rule.base_multiplier),
                level_operator,
                java_float_literal(rule.per_level_multiplier.abs()),
                java_float_literal(rule.effect_level_offset)
            );
            let expression = rule.minimum_multiplier
                .map(|minimum| format!("Math.max({}, {})", java_float_literal(minimum), expression))
                .unwrap_or(expression);
            let decision = if rule.absolute_amount {
                format!("DamageDecision.replace(context, {expression})")
            } else {
                format!("DamageDecision.scale(context, {expression})")
            };
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}            return {decision};\n        }});"
            )
        }
    }).collect::<Vec<_>>().join("\n");

    format!(r#"package {package}.combat;

import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.LinkedHashSet;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;

/** Runtime policies for conditional targets and biome damage-class allowlists. */
public final class DamagePolicyRegistry {{
    public record DamageContext(
        LivingEntity target, Entity attacker, String damageType, Set<String> classifications, float amount
    ) {{}}

    public record DamageDecision(
        boolean allowed, float amount, String reason, float reductionAmount, float amplificationAmount
    ) {{
        public static DamageDecision allow(float amount) {{
            return new DamageDecision(amount > 0.0F, Math.max(0.0F, amount), "", 0.0F, 0.0F);
        }}
        public static DamageDecision deny(String reason) {{
            return new DamageDecision(false, 0.0F, reason == null ? "blocked by policy" : reason, 0.0F, 0.0F);
        }}
        /** Scale the amount while recording how much was reduced or amplified. */
        public static DamageDecision scale(DamageContext context, float multiplier) {{
            if (context == null || !Float.isFinite(multiplier) || multiplier < 0.0F) {{
                return deny("invalid damage multiplier");
            }}
            float before = Math.max(0.0F, context.amount());
            float after = Math.max(0.0F, before * multiplier);
            return new DamageDecision(after > 0.0F, after, after > 0.0F ? "" : "damage reduced to zero",
                Math.max(0.0F, before - after), Math.max(0.0F, after - before));
        }}
        /** Replace the input with an absolute amount computed from the active effect. */
        public static DamageDecision replace(DamageContext context, float amount) {{
            if (context == null || !Float.isFinite(amount)) return deny("invalid replacement damage");
            float before = Math.max(0.0F, context.amount());
            float after = Math.max(0.0F, amount);
            return new DamageDecision(after > 0.0F, after, after > 0.0F ? "" : "damage replaced with zero",
                Math.max(0.0F, before - after), Math.max(0.0F, after - before));
        }}
    }}

    @FunctionalInterface
    public interface DamagePolicy {{
        DamageDecision evaluate(DamageContext context);
    }}

    @FunctionalInterface
    public interface EffectDamagePolicy {{
        DamageDecision evaluate(DamageContext context, MobEffectInstance effect);
    }}

    private static final List<DamagePolicy> GLOBAL_POLICIES = new CopyOnWriteArrayList<>();
    private static final Map<String, List<DamagePolicy>> DAMAGE_TYPE_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<DamagePolicy>> ATTACKER_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<EffectDamagePolicy>> ATTACKER_EFFECT_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<DamagePolicy>> ENTITY_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<EffectDamagePolicy>> TARGET_EFFECT_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, Set<String>> BIOME_ALLOWLISTS = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, List<DamagePolicy>> ATTACKER_BIOME_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, List<DamagePolicy>> BIOME_POLICIES = new ConcurrentHashMap<>();

    private DamagePolicyRegistry() {{}}

    static {{
        registerRecoveredEffectPolicies();
    }}

    private static void registerRecoveredEffectPolicies() {{
{effect_registrations}
    }}

    /** Apply a modifier or validation rule to every custom damage application. */
    public static void registerGlobalPolicy(DamagePolicy policy) {{
        GLOBAL_POLICIES.add(policy);
    }}

    /** Apply a modifier or validation rule only to the named damage type. */
    public static void registerDamageTypePolicy(String damageType, DamagePolicy policy) {{
        DAMAGE_TYPE_POLICIES.computeIfAbsent(damageType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Apply rules based on the attacking entity (equipment, effects or source state). */
    public static void registerAttackerPolicy(ResourceLocation entityType, DamagePolicy policy) {{
        ATTACKER_POLICIES.computeIfAbsent(entityType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Register a modifier that runs for each active effect on a living attacker. */
    public static void registerAttackerEffectPolicy(ResourceLocation effectId, EffectDamagePolicy policy) {{
        ATTACKER_EFFECT_POLICIES.computeIfAbsent(effectId, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Apply rules based on the entity receiving damage. */
    public static void registerEntityPolicy(ResourceLocation entityType, DamagePolicy policy) {{
        ENTITY_POLICIES.computeIfAbsent(entityType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Register a modifier that runs for each active effect on the target. */
    public static void registerTargetEffectPolicy(ResourceLocation effectId, EffectDamagePolicy policy) {{
        TARGET_EFFECT_POLICIES.computeIfAbsent(effectId, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerAttackerBiomePolicy(ResourceKey<Biome> biome, DamagePolicy policy) {{
        ATTACKER_BIOME_POLICIES.computeIfAbsent(biome, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerBiomePolicy(ResourceKey<Biome> biome, DamagePolicy policy) {{
        BIOME_POLICIES.computeIfAbsent(biome, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerBiomeDamageClasses(ResourceKey<Biome> biome, Collection<String> allowedClasses) {{
        BIOME_ALLOWLISTS.put(biome, Set.copyOf(allowedClasses));
    }}

    public static boolean isBiomeDamageAllowed(Level level, BlockPos position, Collection<String> classifications) {{
        if (level == null || position == null) return true;
        ResourceKey<Biome> biomeKey = level.getBiome(position).unwrapKey().orElse(null);
        if (biomeKey == null) return true;
        Set<String> allowed = BIOME_ALLOWLISTS.get(biomeKey);
        if (allowed == null) return true;
        Set<String> classificationSet = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        return !Collections.disjoint(allowed, classificationSet);
    }}

    public static DamageDecision evaluate(
        LivingEntity target, Entity attacker, String damageType,
        Collection<String> classifications, float intendedDamage
    ) {{
        if (target == null) return DamageDecision.deny("missing damage target");
        Set<String> classificationSet = classifications == null
            ? Set.of() : new LinkedHashSet<>(classifications);
        Set<String> kinds = new LinkedHashSet<>(classificationSet);
        if (damageType != null && !damageType.isBlank()) kinds.add(damageType);

        ResourceKey<Biome> biomeKey = target.level().getBiome(target.blockPosition()).unwrapKey().orElse(null);
        if (biomeKey != null) {{
            Set<String> allowed = BIOME_ALLOWLISTS.get(biomeKey);
            if (allowed != null && Collections.disjoint(allowed, classificationSet)) {{
                return DamageDecision.deny("damage class is not allowed in this biome");
            }}
        }}

        DamageContext context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), intendedDamage);
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        DamageDecision decision = apply(GLOBAL_POLICIES, context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        totalReduction += decision.reductionAmount();
        totalAmplification += decision.amplificationAmount();
        context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

        if (damageType != null) {{
            decision = apply(DAMAGE_TYPE_POLICIES.get(damageType), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
        }}

        if (attacker != null) {{
            ResourceKey<Biome> originBiome = attacker.level()
                .getBiome(attacker.blockPosition()).unwrapKey().orElse(null);
            if (originBiome != null) {{
                decision = apply(ATTACKER_BIOME_POLICIES.get(originBiome), context);
                if (!decision.allowed()) return decision;
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
            }}
            ResourceLocation attackerId = BuiltInRegistries.ENTITY_TYPE.getKey(attacker.getType());
            decision = apply(ATTACKER_POLICIES.get(attackerId), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

            if (attacker instanceof LivingEntity livingAttacker && !"true_damage".equals(damageType)) {{
                decision = applyEffectPolicies(ATTACKER_EFFECT_POLICIES, livingAttacker, context);
                if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
            }}
        }}

        if (biomeKey != null) {{
            decision = apply(BIOME_POLICIES.get(biomeKey), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
        }}

        ResourceLocation entityId = BuiltInRegistries.ENTITY_TYPE.getKey(target.getType());
        decision = apply(ENTITY_POLICIES.get(entityId), context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        totalReduction += decision.reductionAmount();
        totalAmplification += decision.amplificationAmount();
        context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

        decision = applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        return new DamageDecision(true, decision.amount(), "",
            totalReduction + decision.reductionAmount(), totalAmplification + decision.amplificationAmount());
    }}

    private static DamageDecision applyEffectPolicies(
        Map<ResourceLocation, List<EffectDamagePolicy>> effectPolicies,
        LivingEntity entity, DamageContext context
    ) {{
        float amount = context.amount();
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        boolean allowed = true;
        String reason = "";
        // Snapshot because a recovered policy can consume its own active effect.
        for (MobEffectInstance instance : List.copyOf(entity.getActiveEffects())) {{
            ResourceLocation effectId = instance.getEffect().unwrapKey()
                .map(ResourceKey::location).orElse(null);
            if (effectId == null) continue;
            List<EffectDamagePolicy> policies = effectPolicies.get(effectId);
            if (policies == null) continue;
            for (EffectDamagePolicy policy : policies) {{
                DamageDecision decision = policy.evaluate(new DamageContext(
                    context.target(), context.attacker(), context.damageType(), context.classifications(), amount
                ), instance);
                if (decision == null) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = "effect damage policy returned no decision";
                    continue;
                }}
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                if (!decision.allowed()) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = decision.reason();
                    amount = Math.max(0.0F, decision.amount());
                    break;
                }}
                amount = Math.max(0.0F, decision.amount());
                if (amount <= 0.0F) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = "damage reduced to zero by effect policy";
                    break;
                }}
            }}
        }}
        return new DamageDecision(allowed, amount, reason, totalReduction, totalAmplification);
    }}

    /** Potion-specific effect policies are evaluated before the true-damage pipeline. */
    public static DamageDecision evaluatePotionEffects(
        LivingEntity target, Entity attacker, Collection<String> classifications, float amount
    ) {{
        if (target == null) return DamageDecision.deny("missing target");
        Set<String> kinds = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        DamageContext context = new DamageContext(target, attacker, "potion_damage", Set.copyOf(kinds), amount);
        return applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
    }}

    /** Target effects run before attacker effects for max-health damage. */
    public static DamageDecision evaluateMaxHealthEffects(
        LivingEntity target, Entity attacker, Collection<String> classifications, float amount
    ) {{
        if (target == null) return DamageDecision.deny("missing target");
        Set<String> kinds = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        DamageContext context = new DamageContext(target, attacker, "max_health_damage", Set.copyOf(kinds), amount);
        float reductions = 0.0F;
        float amplifications = 0.0F;

        DamageDecision targetDecision = applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
        reductions += targetDecision.reductionAmount();
        amplifications += targetDecision.amplificationAmount();
        float currentAmount = targetDecision.amount();
        boolean allowed = targetDecision.allowed();
        String reason = targetDecision.reason();
        context = new DamageContext(target, attacker, "max_health_damage", Set.copyOf(kinds), currentAmount);

        if (attacker instanceof LivingEntity livingAttacker) {{
            DamageDecision attackerDecision = applyEffectPolicies(ATTACKER_EFFECT_POLICIES, livingAttacker, context);
            reductions += attackerDecision.reductionAmount();
            amplifications += attackerDecision.amplificationAmount();
            if (!attackerDecision.allowed()) {{
                allowed = false;
                if (reason == null || reason.isEmpty()) reason = attackerDecision.reason();
            }}
            currentAmount = attackerDecision.amount();
        }}
        return new DamageDecision(allowed, currentAmount, reason == null ? "" : reason, reductions, amplifications);
    }}

    private static DamageDecision withTotals(
        DamageDecision decision, float reduction, float amplification
    ) {{
        return new DamageDecision(
            false, decision.amount(), decision.reason(),
            reduction + decision.reductionAmount(), amplification + decision.amplificationAmount()
        );
    }}

    private static DamageDecision apply(List<DamagePolicy> policies, DamageContext context) {{
        float amount = context.amount();
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        if (policies == null) return DamageDecision.allow(amount);
        for (DamagePolicy policy : policies) {{
            DamageDecision decision = policy.evaluate(new DamageContext(
                context.target(), context.attacker(), context.damageType(), context.classifications(), amount
            ));
            if (decision == null) {{
                return new DamageDecision(false, 0.0F, "damage policy returned no decision", totalReduction, totalAmplification);
            }}
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            if (!decision.allowed()) {{
                return new DamageDecision(false, decision.amount(), decision.reason(), totalReduction, totalAmplification);
            }}
            amount = decision.amount();
            if (amount <= 0.0F) {{
                return new DamageDecision(false, 0.0F, "damage reduced to zero by policy", totalReduction, totalAmplification);
            }}
        }}
        return new DamageDecision(true, amount, "", totalReduction, totalAmplification);
    }}
}}
"#, effect_registrations=effect_registrations)
}

pub fn generate_hotbar_damage_charge_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHotbarDamageChargeRule],
) -> String {
    let handlers = rules.iter().map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let per_health = java_float_literal(rule.charge_per_max_health_percent);
        let binding = rule.bound_target_tag.as_ref().map(|tag| {
            let tag = tag.replace('"', "").replace('\\', "");
            format!(r#"            if (tag.hasUUID("{tag}")) {{
                if (player.level() instanceof ServerLevel serverLevel) {{
                    ServerPlayer bound = serverLevel.getServer().getPlayerList().getPlayer(tag.getUUID("{tag}"));
                    if (bound != null && !bound.isRemoved()) {{
                        if (bound.getHealth() - effectiveDamage <= 0.0F) tag.remove("{tag}");
                        saveCustomData(stack, tag);
                        CombatDamage.dealTrueDamage(player, bound, effectiveDamage);
                        return true;
                    }}
                }}
                tag.remove("{tag}");
                saveCustomData(stack, tag);
                return false;
            }}
"#)
        }).unwrap_or_default();
        format!(r#"            if (itemId.equals(ResourceLocation.fromNamespaceAndPath("{mod_id}", "{id}"))) {{
                CompoundTag tag = copyCustomData(stack);
                float charge = tag.getFloat("{charge_tag}");
                if (charge >= {maximum}) return false;
{binding}                float increment = effectiveDamage / player.getMaxHealth() * {per_health};
                tag.putFloat("{charge_tag}", Math.min({maximum}, charge + increment));
                saveCustomData(stack, tag);
                return false;
            }}
"#)
    }).collect::<Vec<_>>().join("\n");


    let use_handlers = rules.iter().filter(|rule| {
        rule.heal_to_full_on_use || (
            rule.area_attack_divisor.is_some()
                && rule.area_attack_multiplier.is_some()
                && rule.area_radius.is_some()
        )
    }).map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let area = match (
            rule.area_attack_divisor,
            rule.area_attack_multiplier,
            rule.area_radius,
        ) {
            (Some(divisor), Some(multiplier), Some([x, y, z])) => format!(
                "        if (player.isShiftKeyDown()) {{\n            if (!player.level().isClientSide) {{\n                for (LivingEntity victim : player.level().getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate({}, {}, {}), victim -> victim != player)) {{\n                    CombatDamage.dealMaxHealthDamage(player, victim, {}, {});\n                }}\n                tag.putFloat(\"{}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            cancel.run();\n            return;\n        }}\n",
                java_float_literal(x), java_float_literal(y), java_float_literal(z),
                divisor, java_float_literal(multiplier), charge_tag
            ),
            _ => String::new(),
        };
        let heal = if rule.heal_to_full_on_use {
            format!(
                "        if (!player.isShiftKeyDown() && player.getHealth() < player.getMaxHealth()) {{\n            if (!player.level().isClientSide) {{\n                player.setHealth(player.getMaxHealth());\n                tag.putFloat(\"{}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            cancel.run();\n            return;\n        }}\n",
                charge_tag
            )
        } else {
            String::new()
        };
        format!(
            "    if (itemId.equals(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\")) && tag.getFloat(\"{charge_tag}\") >= {maximum}) {{\n{area}{heal}    }}\n"
        )
    }).collect::<Vec<_>>().join("\n");

    let bind_handlers = rules.iter().filter(|rule| rule.bind_target_on_attack).map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let bound_tag = rule.bound_target_tag.as_deref().unwrap_or("bound_target")
            .replace('"', "").replace('\\', "");
        let name_tag = rule.bound_target_name_tag.as_ref().map(|tag| {
            format!("            tag.putString(\"{}\", bound.getName().getString());\n", tag.replace('"', "").replace('\\', ""))
        }).unwrap_or_default();
        format!(
            "    if (itemId.equals(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\")) && target instanceof Player bound) {{\n        if (!tag.hasUUID(\"{bound_tag}\") && tag.getFloat(\"{charge_tag}\") >= {maximum}) {{\n            if (!player.level().isClientSide) {{\n                tag.putUUID(\"{bound_tag}\", bound.getUUID());\n{name_tag}                tag.putFloat(\"{charge_tag}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            event.setCanceled(true);\n            return;\n        }}\n    }}\n"
        )
    }).collect::<Vec<_>>().join("\n");

    format!(r#"package {package}.combat;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered hotbar charge hooks for max-health-scaled damage. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class HotbarDamageCharge {{
    private HotbarDamageCharge() {{}}

    /** Copy custom stack data without relying on the removed legacy ItemStack NBT API. */
    private static CompoundTag copyCustomData(ItemStack stack) {{
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }}

    /** Persist the changed custom payload into the stack's data component. */
    private static void saveCustomData(ItemStack stack, CompoundTag tag) {{
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
    }}

    /**
     * @return true when this hit was redirected to a bound player and should not
     *         also damage the player holding the charged item.
     */
    private static void processChargedItemUse(Player player, InteractionHand hand, Runnable cancel) {{
        ItemStack stack = player.getItemInHand(hand);
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        CompoundTag tag = copyCustomData(stack);
{use_handlers}    }}

    @SubscribeEvent
    public static void onChargedItemUse(PlayerInteractEvent.RightClickItem event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseBlock(PlayerInteractEvent.RightClickBlock event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseEntity(PlayerInteractEvent.EntityInteract event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseEntitySpecific(PlayerInteractEvent.EntityInteractSpecific event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemAttack(AttackEntityEvent event) {{
        Player player = event.getEntity();
        ItemStack stack = player.getMainHandItem();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        Entity target = event.getTarget();
        CompoundTag tag = copyCustomData(stack);
{bind_handlers}    }}

    public static boolean apply(LivingEntity target, float effectiveDamage) {{
        if (!(target instanceof Player player) || player.level().isClientSide
                || effectiveDamage <= 0.0F || player.getMaxHealth() <= 0.0F) return false;
        for (int slot = 0; slot < Math.min(9, player.getInventory().getContainerSize()); slot++) {{
            ItemStack stack = player.getInventory().getItem(slot);
            if (stack.isEmpty()) continue;
            ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (itemId == null) continue;
{handlers}        }}
        return false;
    }}
}}
"#)
}


pub fn generate_hotbar_death_save_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHotbarDeathSaveRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let effect = rule.potion_effect_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}L, {}, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.last_use_tag.replace('"', "").replace('\\', "")),
            rule.cooldown_millis,
            rule.heal_to_full,
            rule.damage_stack_tag.as_deref().map(|tag| java_string_literal(tag)).unwrap_or_else(|| "null".to_owned()),
            rule.damage_stack_divisor.unwrap_or(0),
            rule.damage_stack_maximum.unwrap_or(0),
            rule.potion_duration_ticks.unwrap_or(0),
            effect,
            sound,
            rule.sound_category.as_deref().unwrap_or("MASTER"),
            java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch)
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;

/** Recreates legacy IHotbarDeath saves before max-health damage is committed. */
public final class HotbarDeathSave {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String lastUseTag, long cooldownMillis,
        boolean healToFull, String damageStackTag, int damageStackDivisor,
        int damageStackMaximum, int potionDurationTicks, ResourceLocation potionEffect,
        ResourceLocation sound, SoundSource soundCategory, float soundVolume,
        float soundPitch) {{}}

    private HotbarDeathSave() {{}}

    public static boolean trySave(Player player, Entity attacker, float damageDealt) {{
        if (player == null || player.level().isClientSide()) return false;
        List<ItemStack> hotbar = player.getInventory().items;
        long now = System.currentTimeMillis();
        for (int slot = 0; slot < Math.min(9, hotbar.size()); slot++) {{
            ItemStack stack = hotbar.get(slot);
            if (stack.isEmpty()) continue;
            ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (id == null) continue;
            for (Rule rule : RULES) {{
                if (!id.equals(rule.item())) continue;
                CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (now - data.getLong(rule.lastUseTag()) <= rule.cooldownMillis()) break;

                data.putLong(rule.lastUseTag(), now);
                if (rule.damageStackTag() != null && rule.damageStackDivisor() > 0
                    && rule.damageStackMaximum() > 0 && player.getMaxHealth() > 0.0F) {{
                    float cappedDamage = Math.min(Math.max(0.0F, damageDealt), player.getMaxHealth());
                    float oneStackDamage = player.getMaxHealth() / (float)rule.damageStackDivisor();
                    int stacksToAdd = oneStackDamage <= 0.0F ? 0
                        : (int)Math.floor(cappedDamage / oneStackDamage);
                    data.putInt(rule.damageStackTag(), Math.min(rule.damageStackMaximum(),
                        data.getInt(rule.damageStackTag()) + stacksToAdd));
                }}
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                if (rule.healToFull()) player.setHealth(player.getMaxHealth());
                if (rule.potionEffect() != null) {{
                    Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(rule.potionEffect()).orElse(null);
                    if (effect != null) player.addEffect(new MobEffectInstance(effect, rule.potionDurationTicks()));
                }}
                if (rule.sound() != null) {{
                    BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                        player.level().playSound(null, player.blockPosition(), sound,
                            rule.soundCategory(), rule.soundVolume(), rule.soundPitch())
                    );
                }}
                return true;
            }}
        }}
        return false;
    }}

}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed hotbar death saves were identified.".to_owned()
        } else { entries }
    )
}

pub fn generate_combat_damage_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.combat;

import java.util.Collection;
import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.damagesource.DamageType;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import {package}.NeoForgeMod;

public final class CombatDamage {{
    private static final ResourceKey<DamageType> TRUE_DAMAGE = ResourceKey.create(
        Registries.DAMAGE_TYPE,
        ResourceLocation.fromNamespaceAndPath("{mod_id}", "true_damage")
    );

    private CombatDamage() {{}}

    /** Deal an amount derived from the target's maximum health. */
    public static DamageResult dealMaxHealthDamage(Entity attacker, LivingEntity target, int divisor) {{
        return dealMaxHealthDamage(attacker, target, divisor, 1.0F, List.of());
    }}

    public static DamageResult dealMaxHealthDamage(Entity attacker, LivingEntity target, int divisor, float multiplier) {{
        return dealMaxHealthDamage(attacker, target, divisor, multiplier, List.of());
    }}

    public static DamageResult dealMaxHealthDamage(
        Entity attacker, LivingEntity target, int divisor, float multiplier, Collection<String> damageClasses
    ) {{
        if (divisor <= 0) throw new IllegalArgumentException("divisor must be positive");
        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            DamageResult invalid = new DamageResult(attacker, target, 0.0F, damageClasses);
            invalid.markInvalid();
            return invalid;
        }}
        float amount = (float)(target.getMaxHealth() / (double)divisor) * multiplier;
        DamageResult result = new DamageResult(attacker, target, amount, damageClasses);
        if (attacker != null && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}
        if (target.level().isClientSide) return result;
        if (target instanceof Player player) {{
            LegacyMinionHooks.applyMaxHealthOwnerReactions(player, result);
            if (result.wasHitMissed()) return result;
        }}
        if (attacker != null && !DamagePolicyRegistry.isBiomeDamageAllowed(
            attacker.level(), attacker.blockPosition(), damageClasses
        )) {{
            result.markMissed();
            return result;
        }}
        amount = EquipmentDamageReduction.apply(target, amount, result);
        if (!result.wasHitValid()) return result;
        amount = PlayerLifeEvents.applyMaxHealthMitigation(target, amount);
        float blightcystStoredBonus = PlayerLifeEvents.peekBlightcystStoredDamage(attacker);
        if (blightcystStoredBonus > 0.0F) amount += blightcystStoredBonus;
        DamagePolicyRegistry.DamageDecision effects =
            DamagePolicyRegistry.evaluateMaxHealthEffects(target, attacker, damageClasses, amount);
        if (effects.reductionAmount() > 0.0F) result.addReduction(effects.reductionAmount());
        if (effects.amplificationAmount() > 0.0F) result.addAmplification(effects.amplificationAmount());
        if (!effects.allowed()) {{
            result.markMissed();
            return result;
        }}
        amount = effects.amount();
        if (attacker != null) {{
            net.minecraft.sounds.SoundEvent hitSound =
                {package}.registry.LegacySounds.vanilla("ENTITY_PLAYER_ATTACK_CRIT");
            if (hitSound != null) attacker.playSound(hitSound, 2.0F, 3.0F);
        }}
        if (target instanceof Player player) {{
            LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount);
            LegacyMinionHooks.onMaxHealthHit(player, attacker);
        }}
        if (HotbarDamageCharge.apply(target, amount)) {{
            result.markMissed();
            return result;
        }}
        if (target instanceof Player player && target.getHealth() - amount <= 0.0F
            && HotbarDeathSave.trySave(player, attacker, amount)) {{
            result.markMissed();
            return result;
        }}
        DamageResult applied = dealTrueDamage(result, attacker, target, amount, damageClasses);
        if (applied.didSuccessfulHit()) {{
            PlayerLifeEvents.onMaxHealthDamage(target, applied.getDamageDealt());
            PlayerLifeEvents.chargeLifeVessel(target);
            PlayerLifeEvents.onSuccessfulMaxHealthAttack(attacker, blightcystStoredBonus);
        }}
        return applied;
    }}

    /** Deal a fixed health-point amount using a damage type tagged to bypass armor. */
    public static DamageResult dealTrueDamage(Entity attacker, LivingEntity target, float amount) {{
        return dealTrueDamage(attacker, target, amount, List.of());
    }}

    public static DamageResult dealTrueDamage(
        Entity attacker, LivingEntity target, float amount, Collection<String> damageClasses
    ) {{
        return dealTrueDamage(new DamageResult(attacker, target, amount, damageClasses), attacker, target, amount, damageClasses);
    }}

    private static DamageResult dealTrueDamage(
        DamageResult result, Entity attacker, LivingEntity target, float amount, Collection<String> damageClasses
    ) {{
        if (target != null && attacker != null
            && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}
        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (attacker != null && target.getPersistentData().getBoolean("modport_legacy_conditional_damage_immune"))
            || target.level().isClientSide || amount <= 0.0F
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            result.markInvalid();
            return result;
        }}

        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, "true_damage", damageClasses, amount
        );
        if (decision.reductionAmount() > 0.0F) result.addReduction(decision.reductionAmount());
        if (decision.amplificationAmount() > 0.0F) result.addAmplification(decision.amplificationAmount());
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}
        amount = decision.amount();
        if (attacker instanceof LivingEntity
            && (target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                || target.getPersistentData().contains("modport_legacy_hit_effect_additive"))) {{
            float beforeReaction = amount;
            float multiplier = target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_multiplier") : 1.0F;
            float additive = target.getPersistentData().contains("modport_legacy_hit_effect_additive")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_additive") : 0.0F;
            amount = amount * multiplier + additive;
            if (amount < beforeReaction) result.addReduction(beforeReaction - amount);
            else if (amount > beforeReaction) result.addAmplification(amount - beforeReaction);
        }}
        amount = EquipmentDamageReduction.applyTrueDamage(target, amount, result);
        target = LegacyDamageRouting.redirectTarget(target, result);
        LegacyMinionHooks.applyTrueDamageOwnerReactions(target, result);
        if (result.wasHitMissed() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}

        Holder<DamageType> type = target.level().registryAccess()
            .registryOrThrow(Registries.DAMAGE_TYPE)
            .getHolderOrThrow(TRUE_DAMAGE);
        DamageSource source = new DamageSource(type, attacker, attacker);
        float before = target.getHealth();
        net.minecraft.world.phys.Vec3 movementBefore = target.getDeltaMovement();
        boolean accepted = target.hurt(source, amount);
        result.finish(before, target.getHealth(), accepted, amount);
        if (attacker != null && result.didSuccessfulHit() && result.targetHealthChanged()) {{
            net.minecraft.world.phys.Vec3 attackerMovement = attacker.getDeltaMovement();
            double resistance = target.getPersistentData().contains("modport_legacy_knockback_resistance")
                ? target.getPersistentData().getFloat("modport_legacy_knockback_resistance") : 0.0D;
            double x = Math.max(-0.1D, Math.min(0.1D, attackerMovement.x * 0.5D)) * (1.0D - resistance);
            double y = 0.1D * (1.0D - resistance);
            double z = Math.max(-0.1D, Math.min(0.1D, attackerMovement.z * 0.5D)) * (1.0D - resistance);
            target.setDeltaMovement(x, y, z);
            target.hasImpulse = true;
        }}
        return result;
    }}


    @FunctionalInterface
    public interface ExternalDamageApplier {{
        boolean apply(LivingEntity target, DamageSource source, float amount);
    }}

    /**
     * Routes external true damage through LIS's defensive pipeline before the
     * original source is applied. The overload preserves special hit shapes such
     * as Ender Dragon part damage without bypassing LIS mitigation.
     */
    public static DamageResult dealExternalDamage(
        Entity attacker, LivingEntity target, DamageSource source, float incomingAmount, String damageTypePath
    ) {{
        return dealExternalDamage(attacker, target, source, incomingAmount, damageTypePath,
            (victim, damageSource, amount) -> victim.hurt(damageSource, amount));
    }}

    public static DamageResult dealExternalDamage(
        Entity attacker, LivingEntity target, DamageSource source, float incomingAmount,
        String damageTypePath, ExternalDamageApplier damageApplier
    ) {{
        List<String> classifications = damageTypePath == null || damageTypePath.isBlank()
            ? List.of("external")
            : "infinity".equals(damageTypePath)
                ? List.of("infinity", "true_damage") : List.of(damageTypePath);
        float safeMaximum = Float.MAX_VALUE / 1024.0F;
        float intended = Float.isFinite(incomingAmount)
            ? Math.min(safeMaximum, Math.max(0.0F, incomingAmount))
            : incomingAmount > 0.0F ? safeMaximum : 0.0F;
        DamageResult result = new DamageResult(attacker, target, intended, classifications);

        if (attacker != null && target != null
            && target.getPersistentData().contains("modport_legacy_conditional_damage_owner_only")) {{
            if (!target.getPersistentData().hasUUID("modport_legacy_conditional_owner")) {{
                for (Entity passenger : target.getPassengers()) {{
                    if (passenger instanceof Player) {{
                        target.getPersistentData().putUUID(
                            "modport_legacy_conditional_owner", passenger.getUUID()
                        );
                        break;
                    }}
                }}
            }}
            boolean sameOwner = target.getPersistentData().hasUUID("modport_legacy_conditional_owner")
                ? target.getPersistentData().getUUID("modport_legacy_conditional_owner").equals(attacker.getUUID())
                : target.getPassengers().contains(attacker);
            if (target.getPersistentData().getBoolean("modport_legacy_conditional_damage_owner_only") != sameOwner) {{
                result.markMissed();
                return result;
            }}
        }}

        if (target == null || target.isRemoved() || !target.isAlive()
            || target.getPersistentData().getBoolean("modport_legacy_imax_attack_immune")
            || (attacker != null && target.getPersistentData().getBoolean("modport_legacy_conditional_damage_immune"))
            || target.level().isClientSide || source == null || damageApplier == null || intended <= 0.0F
            || (target instanceof Player player && (player.isCreative() || player.isSpectator()))) {{
            result.markInvalid();
            return result;
        }}

        String policyDamageType = "infinity".equals(damageTypePath) ? "true_damage" : damageTypePath;
        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, policyDamageType == null ? "external" : policyDamageType,
            classifications, intended
        );
        if (decision.reductionAmount() > 0.0F) result.addReduction(decision.reductionAmount());
        if (decision.amplificationAmount() > 0.0F) result.addAmplification(decision.amplificationAmount());
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}

        float amount = EquipmentDamageReduction.apply(target, decision.amount(), result);
        if (!result.wasHitValid() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}
        if (attacker instanceof LivingEntity
            && (target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                || target.getPersistentData().contains("modport_legacy_hit_effect_additive"))) {{
            float beforeReaction = amount;
            float multiplier = target.getPersistentData().contains("modport_legacy_hit_effect_multiplier")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_multiplier") : 1.0F;
            float additive = target.getPersistentData().contains("modport_legacy_hit_effect_additive")
                ? target.getPersistentData().getFloat("modport_legacy_hit_effect_additive") : 0.0F;
            amount = amount * multiplier + additive;
            if (amount < beforeReaction) result.addReduction(beforeReaction - amount);
            else if (amount > beforeReaction) result.addAmplification(amount - beforeReaction);
        }}

        amount = EquipmentDamageReduction.applyTrueDamage(target, amount, result);
        if (!result.wasHitValid() || amount <= 0.0F) {{
            result.markMissed();
            return result;
        }}

        target = LegacyDamageRouting.redirectTarget(target, result);
        if (target == null || target.isRemoved() || !target.isAlive()) {{
            result.markMissed();
            return result;
        }}
        LegacyMinionHooks.applyTrueDamageOwnerReactions(target, result);
        if (result.wasHitMissed()) return result;

        if (HotbarDamageCharge.apply(target, amount)) {{
            result.markMissed();
            return result;
        }}
        if (target instanceof Player player && target.getHealth() - amount <= 0.0F
            && HotbarDeathSave.trySave(player, attacker, amount)) {{
            result.markMissed();
            return result;
        }}

        float before = target.getHealth();
        boolean accepted = damageApplier.apply(target, source, amount);
        result.finish(before, target.getHealth(), accepted, amount);
        return result;
    }}

    public static DamageResult dealDamageWithType(
        Entity attacker, LivingEntity target, float amount, String damageTypePath
    ) {{
        DamageResult result = new DamageResult(attacker, target, amount, List.of(damageTypePath));
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) {{
            result.markInvalid();
            return result;
        }}
        DamagePolicyRegistry.DamageDecision decision = DamagePolicyRegistry.evaluate(
            target, attacker, damageTypePath, List.of(damageTypePath), amount
        );
        if (!decision.allowed()) {{
            result.markMissed();
            return result;
        }}
        result.addReduction(decision.reductionAmount());
        result.addAmplification(decision.amplificationAmount());
        amount = decision.amount();
        ResourceKey<DamageType> key = ResourceKey.create(
            Registries.DAMAGE_TYPE,
            ResourceLocation.fromNamespaceAndPath("{mod_id}", damageTypePath)
        );
        Holder<DamageType> type = target.level().registryAccess()
            .registryOrThrow(Registries.DAMAGE_TYPE)
            .getHolderOrThrow(key);
        DamageSource source = new DamageSource(type, attacker, attacker);
        float before = target.getHealth();
        boolean accepted = target.hurt(source, amount);
        result.finish(before, target.getHealth(), accepted, amount);
        return result;
    }}

    /** Potion-driven fixed damage uses the same true-damage channel by default. */
    public static DamageResult dealPotionDamage(LivingEntity target, float amount) {{
        return dealPotionDamage(null, target, amount, List.of());
    }}

    /** Apply potion-only reductions, then pass the result through true-damage defenses. */
    public static DamageResult dealPotionDamage(
        Entity attacker, LivingEntity target, float amount, Collection<String> classifications
    ) {{
        DamageResult result = new DamageResult(attacker, target, amount, classifications);
        if (target == null || target.isRemoved() || target.level().isClientSide || amount <= 0.0F) {{
            result.markInvalid();
            return result;
        }}
        DamagePolicyRegistry.DamageDecision potionDecision =
            DamagePolicyRegistry.evaluatePotionEffects(target, attacker, classifications, amount);
        if (potionDecision.reductionAmount() > 0.0F) result.addReduction(potionDecision.reductionAmount());
        if (potionDecision.amplificationAmount() > 0.0F) result.addAmplification(potionDecision.amplificationAmount());
        if (!potionDecision.allowed()) {{
            result.markMissed();
            return result;
        }}
        return dealTrueDamage(result, attacker, target, potionDecision.amount(), classifications);
    }}
}}
"#)
}

pub fn generate_damage_result_java(package: &str) -> String {
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;

/** A compact, inspectable result record for a custom damage application. */
public final class DamageResult {{
    private LivingEntity target;
    private final Entity attacker;
    private final float intendedDamage;
    private float initialTargetHealth;
    private int initialLivesUsed;
    private float postTargetHealth;
    private float damageDealt;
    private boolean validHit = true;
    private boolean missedHit;
    private boolean successfulHit;
    private boolean targetLifeTaken;
    private boolean targetKilled;
    private final List<Float> damageReductions = new ArrayList<>();
    private final List<Float> damageAmplifications = new ArrayList<>();
    private final List<String> damageClassifications = new ArrayList<>();

    public DamageResult(Entity attacker, LivingEntity target, float intendedDamage, Collection<String> classes) {{
        this.attacker = attacker;
        this.target = target;
        this.intendedDamage = Math.max(0.0F, intendedDamage);
        this.initialTargetHealth = target == null ? 0.0F : target.getHealth();
        this.initialLivesUsed = target == null ? 0 : target.getPersistentData().getInt("modport_lives_used");
        this.postTargetHealth = this.initialTargetHealth;
        if (classes != null) this.damageClassifications.addAll(classes);
    }}

    public void markInvalid() {{ this.validHit = false; }}
    public void markMissed() {{ this.missedHit = true; this.successfulHit = false; }}
    public void redirectTarget(LivingEntity target) {{
        this.target = target;
        this.initialTargetHealth = target == null ? 0.0F : target.getHealth();
        this.initialLivesUsed = target == null ? 0 : target.getPersistentData().getInt("modport_lives_used");
        this.postTargetHealth = this.initialTargetHealth;
    }}
    public void addReduction(float amount) {{ this.damageReductions.add(amount); }}
    public void addAmplification(float amount) {{ this.damageAmplifications.add(amount); }}

    public void finish(float before, float after, boolean accepted, float appliedAmount) {{
        this.postTargetHealth = after;
        int livesUsed = this.target == null ? this.initialLivesUsed : this.target.getPersistentData().getInt("modport_lives_used");
        boolean consumedLife = livesUsed > this.initialLivesUsed;
        this.damageDealt = !accepted ? 0.0F : consumedLife
            ? Math.max(0.0F, Math.min(appliedAmount, before))
            : Math.max(0.0F, before - after);
        this.successfulHit = this.validHit && !this.missedHit && accepted
            && (this.damageDealt > 0.0F || consumedLife);
        this.targetLifeTaken = consumedLife || (before > 0.0F && after <= 0.0F);
        // A final multi-life death also advances the counter; the zero-health
        // state, not the counter delta, distinguishes it from a revived life.
        this.targetKilled = before > 0.0F && after <= 0.0F;
    }}

    public LivingEntity getDamageTarget() {{ return this.target; }}
    public Entity getAttacker() {{ return this.attacker; }}
    public boolean didSuccessfulHit() {{ return this.successfulHit && this.validHit; }}
    public boolean wasHitValid() {{ return this.validHit; }}
    public boolean wasHitMissed() {{ return this.missedHit; }}
    public boolean hitBlockedOrDodged() {{ return this.validHit && !this.didSuccessfulHit(); }}
    public boolean didTargetLoseLife() {{ return this.targetLifeTaken; }}
    public boolean wasTargetKilled() {{ return this.targetKilled; }}
    public float getIntendedDamage() {{ return this.intendedDamage; }}
    public float getInitialTargetHealth() {{ return this.initialTargetHealth; }}
    public float getTargetEndHealth() {{ return this.postTargetHealth; }}
    public float getDamageDealt() {{ return this.damageDealt; }}
    public boolean targetHealthChanged() {{ return this.initialTargetHealth != this.postTargetHealth; }}
    public int numberOfReductions() {{ return this.damageReductions.size(); }}
    public int numberOfAmplifications() {{ return this.damageAmplifications.size(); }}
    public float extraDamageDealt() {{ return (float)this.damageAmplifications.stream().mapToDouble(Float::doubleValue).sum(); }}
    public float damageReduced() {{ return this.damageReductions.stream().reduce(0.0F, Float::sum); }}
    public List<String> getDamageClassifications() {{ return List.copyOf(this.damageClassifications); }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_test_icon_atlas(path: &Path, blue: u8) {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).unwrap(); }
        let mut pixels = Vec::with_capacity(256 * 256 * 4);
        for y in 0..256u32 {
            for x in 0..256u32 {
                pixels.extend_from_slice(&[x as u8, y as u8, blue, 255]);
            }
        }
        let file = fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 256, 256);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }

    fn class_u1(out: &mut Vec<u8>, value: u8) { out.push(value); }
    fn class_u2(out: &mut Vec<u8>, value: u16) { out.extend(value.to_be_bytes()); }
    fn class_u4(out: &mut Vec<u8>, value: u32) { out.extend(value.to_be_bytes()); }
    fn class_utf8(out: &mut Vec<u8>, value: &str) {
        class_u1(out, 1);
        class_u2(out, value.len() as u16);
        out.extend(value.as_bytes());
    }

    fn compiled_potion_initializer_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 21);
        class_utf8(&mut out, "PotionInit");                 // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);       // 2 Class
        class_utf8(&mut out, "java/lang/Object");           // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);       // 4 Class
        class_utf8(&mut out, "<clinit>");                   // 5
        class_utf8(&mut out, "()V");                        // 6
        class_utf8(&mut out, "Code");                       // 7
        class_utf8(&mut out, "example/StatusDefinition"); // 8
        class_u1(&mut out, 7); class_u2(&mut out, 8);       // 9 Class
        class_utf8(&mut out, "blood_toxin");                // 10
        class_u1(&mut out, 8); class_u2(&mut out, 10);      // 11 String
        class_utf8(&mut out, "<init>");                     // 12
        class_utf8(&mut out, "(Ljava/lang/String;ZIII)V");  // 13
        class_u1(&mut out, 12); class_u2(&mut out, 12); class_u2(&mut out, 13); // 14 NameAndType
        class_u1(&mut out, 10); class_u2(&mut out, 9); class_u2(&mut out, 14); // 15 Methodref
        class_utf8(&mut out, "BLOOD_TOXIN");                // 16
        class_utf8(&mut out, "Lnet/minecraft/world/effect/MobEffect;"); // 17
        class_u1(&mut out, 12); class_u2(&mut out, 16); class_u2(&mut out, 17); // 18 NameAndType
        class_u1(&mut out, 9); class_u2(&mut out, 2); class_u2(&mut out, 18); // 19 Fieldref
        class_u1(&mut out, 3); class_u4(&mut out, 16_711_757); // 20 Integer

        class_u2(&mut out, 0x0021); // public + super
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 0); // interfaces
        class_u2(&mut out, 0); // fields
        class_u2(&mut out, 1); // methods
        class_u2(&mut out, 0x0008); // static
        class_u2(&mut out, 5);
        class_u2(&mut out, 6);
        class_u2(&mut out, 1); // Code attribute
        class_u2(&mut out, 7);
        class_u4(&mut out, 30); // attribute length
        class_u2(&mut out, 7); // max stack
        class_u2(&mut out, 0); // max locals
        let code = [
            0xbb, 0x00, 0x09, // new PotionBasic
            0x59,             // dup
            0x12, 0x0b,       // ldc "blood_toxin"
            0x04,             // iconst_1 (negative)
            0x12, 0x14,       // ldc liquid color
            0x03, 0x03,       // iconst_0, iconst_0 (icon x/y)
            0xb7, 0x00, 0x0f, // invokespecial PotionBasic.<init>
            0xb3, 0x00, 0x13, // putstatic PotionInit.BLOOD_TOXIN
            0xb1,             // return
        ];
        class_u4(&mut out, code.len() as u32);
        out.extend(code);
        class_u2(&mut out, 0); // exception handlers
        class_u2(&mut out, 0); // nested attributes
        class_u2(&mut out, 0); // class attributes
        out
    }

    fn append_code_method(
        out: &mut Vec<u8>,
        name_index: u16,
        descriptor_index: u16,
        code_name_index: u16,
        code: &[u8],
        max_stack: u16,
        max_locals: u16,
    ) {
        class_u2(out, 0x0001);
        class_u2(out, name_index);
        class_u2(out, descriptor_index);
        class_u2(out, 1);
        class_u2(out, code_name_index);
        class_u4(out, (12 + code.len()) as u32);
        class_u2(out, max_stack);
        class_u2(out, max_locals);
        class_u4(out, code.len() as u32);
        out.extend(code);
        class_u2(out, 0);
        class_u2(out, 0);
    }

    fn compiled_owner_reactive_minion_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 31);
        class_utf8(&mut out, "EntityGuardian");                 // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);            // 2 Class
        class_utf8(&mut out, "xol/lostinfinity/EntityMinion");   // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);            // 4 Class
        class_utf8(&mut out, "xol/lostinfinity/IOwnerReactive");// 5
        class_u1(&mut out, 7); class_u2(&mut out, 5);            // 6 Class
        class_utf8(&mut out, "trueDamageEffect");                // 7
        class_utf8(&mut out, "(Lxol/lostinfinity/CustomDamageResult;)V"); // 8
        class_utf8(&mut out, "Code");                            // 9
        class_utf8(&mut out, "setHitMissed");                    // 10
        class_utf8(&mut out, "()V");                             // 11
        class_u1(&mut out, 12); class_u2(&mut out, 10); class_u2(&mut out, 11); // 12 NT
        class_utf8(&mut out, "xol/lostinfinity/CustomDamageResult"); // 13
        class_u1(&mut out, 7); class_u2(&mut out, 13);            // 14 Class
        class_u1(&mut out, 10); class_u2(&mut out, 14); class_u2(&mut out, 12); // 15 Methodref
        class_utf8(&mut out, "removeLives");                      // 16
        class_utf8(&mut out, "(I)V");                             // 17
        class_u1(&mut out, 12); class_u2(&mut out, 16); class_u2(&mut out, 17); // 18 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 18); // 19 Methodref
        class_utf8(&mut out, "getLives");                         // 20
        class_utf8(&mut out, "()I");                              // 21
        class_u1(&mut out, 12); class_u2(&mut out, 20); class_u2(&mut out, 21); // 22 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 22); // 23 Methodref
        class_utf8(&mut out, "setDead");                          // 24
        class_u1(&mut out, 12); class_u2(&mut out, 24); class_u2(&mut out, 11); // 25 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 25); // 26 Methodref
        class_utf8(&mut out, "MAX_LIVES");                        // 27
        class_utf8(&mut out, "I");                                // 28
        class_utf8(&mut out, "ConstantValue");                    // 29
        class_u1(&mut out, 3); class_u4(&mut out, 6);              // 30 Integer

        class_u2(&mut out, 0x0021);
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 1);
        class_u2(&mut out, 6); // IOwnerReactive
        class_u2(&mut out, 1); // fields
        class_u2(&mut out, 0x0019);
        class_u2(&mut out, 27);
        class_u2(&mut out, 28);
        class_u2(&mut out, 1);
        class_u2(&mut out, 29);
        class_u4(&mut out, 2);
        class_u2(&mut out, 30);
        class_u2(&mut out, 1); // methods
        let method = [
            0x2b,                         // aload_1
            0xb6, 0x00, 0x0f,             // setHitMissed
            0x2a, 0x04,                   // aload_0, iconst_1
            0xb6, 0x00, 0x13,             // removeLives(1)
            0x2a, 0xb6, 0x00, 0x17, 0x57, // getLives, pop
            0x2a, 0xb6, 0x00, 0x1a,       // setDead
            0xb1,                         // return
        ];
        append_code_method(&mut out, 7, 8, 9, &method, 2, 2);
        class_u2(&mut out, 0); // class attributes
        out
    }

    fn compiled_owner_reactive_summon_item_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 35);
        class_utf8(&mut out, "ItemGuardianToken");              // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);            // 2 Class
        class_utf8(&mut out, "net/minecraft/world/item/Item");  // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);            // 4 Class
        class_utf8(&mut out, "xol/lostinfinity/ISummon");       // 5
        class_u1(&mut out, 7); class_u2(&mut out, 5);            // 6 Class
        class_utf8(&mut out, "onItemRightClick");                // 7
        class_utf8(&mut out, "()V");                             // 8
        class_utf8(&mut out, "Code");                            // 9
        class_utf8(&mut out, "EntityGuardian");                 // 10
        class_u1(&mut out, 7); class_u2(&mut out, 10);           // 11 Class
        class_utf8(&mut out, "<init>");                         // 12
        class_u1(&mut out, 12); class_u2(&mut out, 12); class_u2(&mut out, 8); // 13 NT
        class_u1(&mut out, 10); class_u2(&mut out, 11); class_u2(&mut out, 13); // 14 Methodref
        class_utf8(&mut out, "setOwner");                        // 15
        class_utf8(&mut out, "(Lxol/lostinfinity/EntityPlayer;)V"); // 16
        class_u1(&mut out, 12); class_u2(&mut out, 15); class_u2(&mut out, 16); // 17 NT
        class_utf8(&mut out, "xol/lostinfinity/Entity");         // 18
        class_u1(&mut out, 7); class_u2(&mut out, 18);           // 19 Class
        class_u1(&mut out, 10); class_u2(&mut out, 19); class_u2(&mut out, 17); // 20 Methodref
        class_utf8(&mut out, "setLives");                        // 21
        class_utf8(&mut out, "(I)V");                            // 22
        class_u1(&mut out, 12); class_u2(&mut out, 21); class_u2(&mut out, 22); // 23 NT
        class_u1(&mut out, 10); class_u2(&mut out, 11); class_u2(&mut out, 23); // 24 Methodref
        class_utf8(&mut out, "spawnEntity");                     // 25
        class_utf8(&mut out, "(Lxol/lostinfinity/Entity;)V");    // 26
        class_u1(&mut out, 12); class_u2(&mut out, 25); class_u2(&mut out, 26); // 27 NT
        class_utf8(&mut out, "xol/lostinfinity/World");          // 28
        class_u1(&mut out, 7); class_u2(&mut out, 28);           // 29 Class
        class_u1(&mut out, 10); class_u2(&mut out, 29); class_u2(&mut out, 27); // 30 Methodref
        class_utf8(&mut out, "getCooldown");                     // 31
        class_utf8(&mut out, "()I");                             // 32
        class_utf8(&mut out, "Unused");                          // 33
        class_u1(&mut out, 1); class_u2(&mut out, 1); out.extend(b" "); // 34 Utf8, unused sentinel

        class_u2(&mut out, 0x0021);
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 1);
        class_u2(&mut out, 6); // ISummon
        class_u2(&mut out, 0); // fields
        class_u2(&mut out, 2); // methods
        let use_method = [
            0xbb, 0x00, 0x0b,             // new EntityGuardian
            0x59,                         // dup
            0xb7, 0x00, 0x0e,             // invokespecial <init>
            0x4c,                         // astore_1
            0x2b, 0x2a, 0xb6, 0x00, 0x14, // setOwner
            0x2b, 0x05, 0xb6, 0x00, 0x18, // setLives(2)
            0x2a, 0x2b, 0xb6, 0x00, 0x1e, // spawnEntity
            0xb1,                         // return
        ];
        append_code_method(&mut out, 7, 8, 9, &use_method, 3, 2);
        let cooldown = [0x10, 0x28, 0xac]; // bipush 40; ireturn
        append_code_method(&mut out, 31, 32, 9, &cooldown, 1, 1);
        class_u2(&mut out, 0); // class attributes
        out
    }

    #[test]
    fn compiled_damage_source_ids_use_semantics_not_mod_specific_names() {
        assert_eq!(
            normalize_compiled_damage_identifier(Some("legacy:acidicGel"), "UnusedSource"),
            "acidic_gel"
        );
        assert_eq!(
            normalize_compiled_damage_identifier(None, "ConcentratedAcidSource"),
            "concentrated_acid"
        );
        assert!(!is_damage_identifier_candidate("%1$s was burned"));
    }

    #[test]
    fn detects_max_fraction_and_true_damage_without_legacy_names() {
        let dir = tempdir().unwrap();
        let source = r#"
            class StatDamageProcessor {
                float percent(LivingEntity target, int divisor) {
                    return target.getMaxHealth() / (float) divisor;
                }
                void rawHit(LivingEntity target, float amount) {
                    float after = target.getHealth() - amount;
                    target.setHealth(after);
                }
                void remember() { float postTargetHealth = 0; }
            }
        "#;
        fs::write(dir.path().join("StatDamageProcessor.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(plan.source_class, "StatDamageProcessor");
        assert!(plan.max_health_fraction);
        assert!(plan.fixed_true_damage);
        assert!(plan.result_tracking);
    }

    #[test]
    fn registers_true_damage_even_for_named_damage_only_ports() {
        let output = tempdir().unwrap();
        let resources = output.path().join("resources");
        let plan = NativeCombatPlan {
            source_class: "DamageSourceAdapter".to_owned(),
            source_path: "DamageSourceAdapter.java".to_owned(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),

            damage_types: vec![NativeDamageTypePlan {
                registry_name: "elemental_burn".to_owned(),
                source_class: "SourcedDamage".to_owned(),
                base_message: "%1$s burned".to_owned(),
                player_message: "%1$s burned by %2$s".to_owned(),
            }],
        };
        let (java, generated) = write_native_combat(
            output.path(), &resources, "com.example.ported", "ported", &plan
        ).unwrap();
        assert!(java.iter().any(|path| path.ends_with("/DamagePolicyRegistry.java")));
        assert!(java.iter().any(|path| path.ends_with("/EquipmentDamageReduction.java")));
        assert!(generated.iter().any(|path| path == "data/ported/damage_type/true_damage.json"));
        for tag in [
            "bypasses_armor", "bypasses_shield", "bypasses_cooldown",
            "bypasses_effects", "bypasses_resistance", "bypasses_enchantments", "bypasses_wolf_armor",
        ] {
            let path = format!("data/minecraft/tags/damage_type/{tag}.json");
            assert!(generated.iter().any(|generated_path| generated_path == &path));
            let tag_json: Value = serde_json::from_slice(
                &fs::read(resources.join(&path)).unwrap()
            ).unwrap();
            assert!(tag_json["values"].as_array().unwrap().contains(&json!("ported:true_damage")));
        }
        assert!(resources.join("data/ported/damage_type/true_damage.json").is_file());
        assert!(resources.join("data/ported/damage_type/elemental_burn.json").is_file());
    }

    #[test]
    fn detects_true_damage_when_health_is_read_before_the_subtraction() {
        let dir = tempdir().unwrap();
        let source = r#"
            class GenericVitalDamage {
                void apply(LivingEntity target, float reducedDamage) {
                    float oldHealth = target.getHealth();
                    float newHealth = oldHealth - reducedDamage;
                    target.setHealth(newHealth);
                }
            }
        "#;
        fs::write(dir.path().join("GenericVitalDamage.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert!(plan.fixed_true_damage);
    }

    #[test]
    fn recovers_biome_damage_allowlists_without_mod_specific_names() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("AquaticBiome.java"), r#"
            class AquaticBiome extends Biome {
                public String allowedTypes() { return "Aquatic"; }
            }
        "#).unwrap();
        let biomes = vec![crate::legacy_biome::LegacyBiome {
            slug: "coastal_wastes".to_owned(),
            class_name: "AquaticBiome".to_owned(),
            display_name: "Coastal Wastes".to_owned(),
            temperature: 0.7,
            rainfall: 0.2,
        }];
        let plans = discover_biome_damage_classes(&[dir.path().to_path_buf()], &biomes);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].biome_slug, "coastal_wastes");
        assert_eq!(plans[0].allowed_classes, vec!["Aquatic"]);
        let java = generate_damage_policy_bootstrap_java("com.example.ported", "ported", &plans);
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"coastal_wastes\")"));
        assert!(java.contains("Set.of(\"Aquatic\")"));
    }

    #[test]
    fn ignores_normal_health_comparisons() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("HealthMath.java"),
            "class HealthMath { float compare(LivingEntity e) { return e.getHealth() - e.getMaxHealth(); } }").unwrap();
        assert!(discover_combat_system(&[dir.path().to_path_buf()]).is_none());
    }

    #[test]
    fn recovers_custom_damage_sources_and_death_messages() {
        let dir = tempdir().unwrap();
        let source = r#"
            class SourcedDamage extends DamageSource {
                SourcedDamage(String path) {
                    super("sample." + path);
                }
                String deathMessage() {
                    String baseMsg = "%l$s was scorched";
                    return baseMsg + ", while fleeing %2$s";
                }
            }
            class DamageCatalog {
                Object first = new SourcedDamage("acid_burn");
                Object second = new SourcedDamage("void_touch");
            }
        "#;
        fs::write(dir.path().join("DamageCatalog.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(plan.damage_types.len(), 2);
        assert_eq!(plan.damage_types[0].registry_name, "acid_burn");
        assert_eq!(plan.damage_types[0].base_message, "%1$s was scorched");
        assert_eq!(plan.damage_types[0].player_message, "%1$s was scorched, while fleeing %2$s");
        assert_eq!(plan.damage_types[1].registry_name, "void_touch");
    }

    #[test]
    fn biome_damage_policy_checks_origin_and_target_independently() {
        let registry = generate_damage_policy_registry_java("com.example.ported", "ported", &[]);
        let damage = generate_combat_damage_java("com.example.ported", "ported");
        assert!(registry.contains("isBiomeDamageAllowed(Level level, BlockPos position"));
        assert!(registry.contains("Collections.disjoint(allowed, classificationSet)"));
        assert!(registry.contains("BIOME_ALLOWLISTS.get(biomeKey)"));
        assert!(damage.contains("attacker.level(), attacker.blockPosition(), damageClasses"));
        assert!(registry.contains("target.level().getBiome(target.blockPosition())"));
        assert!(damage.contains("result.markMissed();"));
    }

    #[test]
    fn generated_combat_runtime_applies_affine_legacy_hit_effects() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("modport_legacy_hit_effect_multiplier"));
        assert!(java.contains("modport_legacy_hit_effect_additive"));
        assert!(java.contains("float multiplier = target.getPersistentData().contains"));
        assert!(java.contains("float additive = target.getPersistentData().contains"));
        assert!(java.contains("amount = amount * multiplier + additive;"));
        assert!(java.contains("result.addReduction(beforeReaction - amount)"));
        assert!(java.contains("result.addAmplification(amount - beforeReaction)"));
    }

    #[test]
    fn minion_targets_exclude_immaterial_entities_and_same_owner_pets() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let validator = java.split("private static boolean isValidMinionTarget")
            .nth(1).unwrap()
            .split("private static void positionAtPose").next().unwrap();
        assert!(validator.contains("modport_legacy_imax_attack_immune"));
        assert!(validator.contains("candidate instanceof OwnableEntity ownable"));
        assert!(validator.contains("owner.getUUID().equals(ownable.getOwnerUUID())"));
        assert!(validator.contains("player.isCreative() || player.isSpectator()"));
    }

    #[test]
    fn owner_tick_despawns_tracked_minions_when_their_item_is_lost() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let owner_tick = java.split("public static void onOwnerTick").nth(1).unwrap()
            .split("private static ItemStack findTrackedStack").next().unwrap();
        assert!(owner_tick.contains("minionData.contains(TRACKED_ITEM_TAG)"));
        assert!(owner_tick.contains("findTrackedStack(player, minion).isEmpty()"));
        assert!(owner_tick.contains("minion.discard()"));
    }

    #[test]
    fn owner_reactive_damage_checks_minions_beyond_the_local_radius() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let true_damage = java.split("public static void applyTrueDamageOwnerReactions")
            .nth(1).unwrap()
            .split("public static void applyMaxHealthOwnerReactions").next().unwrap();
        let max_health = java.split("public static void applyMaxHealthOwnerReactions")
            .nth(1).unwrap()
            .split("private static List<Entity> allOwnedMinions").next().unwrap();

        assert!(java.contains("import net.minecraft.server.level.ServerLevel;"));
        let summon = java.split("public static void onSummonItemUse").nth(1).unwrap()
            .split("public static void onOwnerTick").next().unwrap();
        assert!(summon.contains("allOwnedMinions(player)"));
        assert!(true_damage.contains("allOwnedMinions(player)"));
        assert!(max_health.contains("allOwnedMinions(player)"));
        assert!(java.contains("serverLevel.getAllEntities()"));
        // The per-tick follower path keeps its local lookup to avoid scanning
        // every loaded entity for each player tick.
        let owner_tick = java.split("public static void onOwnerTick").nth(1).unwrap()
            .split("private static ItemStack findTrackedStack").next().unwrap();
        assert!(owner_tick.contains("ownedMinions(player)"));
        assert!(!owner_tick.contains("allOwnedMinions(player)"));
    }

    #[test]
    fn discovers_generic_vampyreon_style_player_drain_aura() {
        let source = r#"
            class ItemDrainArmor {
                protected void handleSpecialArmorBonus(EntityPlayer player) {
                    World world = player.world;
                    if (!world.isClientSide && player.ticksExisted % 10 == 0) {
                        int leeched = 0;
                        for (EntityPlayer target : world.getEntitiesWithinAABB(
                            EntityPlayer.class, player.getBoundingBox().inflate(4.0D, 4.0D, 4.0D))) {
                            if (target != player) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, 20);
                            }
                        }
                        if (leeched > 0) {
                            player.heal(Math.min((float)leeched * (player.getMaxHealth() / 50.0F),
                                player.getMaxHealth() / 10.0F));
                        }
                    }
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["drain_helmet".into(),"drain_chest".into(),"drain_legs".into(),"drain_boots".into()],
            source_texts: vec![source.to_owned()],
        };
        let rules = discover_armor_set_auras(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert!(rule.target_players_only);
        assert_eq!(rule.interval_ticks,10);
        assert_eq!((rule.radius_x,rule.radius_y,rule.radius_z),(4.0,4.0,4.0));
        assert_eq!(rule.damage_divisor_above_threshold,20);
        assert_eq!(rule.health_threshold_fraction,None);
        assert_eq!(rule.heal_per_target_above_fraction,0.02);
        assert_eq!(rule.heal_cap_above_fraction,0.1);
    }

    #[test]
    fn discovers_prime_style_health_scaled_living_entity_drain_aura() {
        let source = r#"
            class ItemEnhancedDrainArmor {
                protected void handleSpecialArmorBonus(Player player) {
                    if (!player.level.isClientSide && player.tickCount % 10 == 0) {
                        boolean belowHalf = player.getHealth() <= player.getMaxHealth() / 2.0F;
                        int leeched = 0;
                        for (LivingEntity target : player.level.getEntitiesOfClass(
                            LivingEntity.class, player.getBoundingBox().inflate(25.0D, 15.0D, 25.0D))) {
                            if (target != player) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, belowHalf ? 4 : 8);
                            }
                        }
                        if (leeched > 0) {
                            float healing = Math.min(leeched * (player.getMaxHealth() / (float)(belowHalf ? 20 : 50)),
                                player.getMaxHealth() / (float)(belowHalf ? 2 : 4));
                            player.heal(healing);
                        }
                    }
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["prime_helmet".into(),"prime_chest".into(),"prime_legs".into(),"prime_boots".into()],
            source_texts: vec![source.to_owned()],
        };
        let rules = discover_armor_set_auras(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert!(!rule.target_players_only);
        assert_eq!((rule.radius_x,rule.radius_y,rule.radius_z),(25.0,15.0,25.0));
        assert_eq!(rule.damage_divisor_above_threshold,8);
        assert_eq!(rule.damage_divisor_below_threshold,Some(4));
        assert_eq!(rule.health_threshold_fraction,Some(0.5));
        assert_eq!(rule.heal_per_target_above_fraction,0.02);
        assert_eq!(rule.heal_per_target_below_fraction,Some(0.05));
        assert_eq!(rule.heal_cap_above_fraction,0.25);
        assert_eq!(rule.heal_cap_below_fraction,Some(0.5));
    }

    #[test]
    fn recovers_equipment_reduction_and_full_set_bonuses_from_generic_source() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("VitalityResolver.java"), r#"
            abstract class LegacyArmorPiece {
                public abstract boolean isPrimeSet();
            }
            class VitalityResolver {
                float scaleIncomingStrike(Player target, float damage) {
                    float multiplier = 1.0F;
                    boolean hasPrime = false;
                    for (ItemStack stack : target.getArmorInventoryList()) {
                        if (stack.getItem() instanceof LegacyArmorPiece) {
                            multiplier -= 0.02F;
                            if (((LegacyArmorPiece) stack.getItem()).isPrimeSet()) {
                                hasPrime = true;
                            }
                        }
                    }
                    if (ArmorCatalog.hasCompleteSet(target)) {
                        if (hasPrime) multiplier -= 0.22F;
                        else multiplier -= 0.07F;
                    }
                    multiplier = Math.max(multiplier, 0.2F);
                    return damage * multiplier;
                }
            }
            class EnhancedArmorPiece extends LegacyArmorPiece {
                public boolean isPrimeSet() { return true; }
            }
            class StandardArmorPiece extends LegacyArmorPiece {
                public boolean isPrimeSet() { return false; }
            }
            class FiltrationMask extends VanillaArmor {
                public boolean isPrimeSet() { return false; }
            }
        "#).unwrap();

        let sets = vec![
            NativeArmorSetReductionInput {
                registry_names: vec![
                    "enhanced_helmet".into(), "enhanced_chestplate".into(),
                    "enhanced_leggings".into(), "enhanced_boots".into(),
                ],
                piece_classes: vec!["EnhancedArmorPiece".into(); 4],
            },
            NativeArmorSetReductionInput {
                registry_names: vec![
                    "standard_helmet".into(), "standard_chestplate".into(),
                    "standard_leggings".into(), "standard_boots".into(),
                ],
                piece_classes: vec!["StandardArmorPiece".into(); 4],
            },
            NativeArmorSetReductionInput {
                registry_names: vec!["partial_helmet".into(), "partial_boots".into()],
                piece_classes: vec!["StandardArmorPiece".into(); 2],
            },
            NativeArmorSetReductionInput {
                registry_names: vec!["filtration_mask".into()],
                piece_classes: vec!["FiltrationMask".into()],
            },
        ];
        let plan = discover_equipment_damage_reduction(&[dir.path().to_path_buf()], &BTreeMap::new(), &sets)
            .expect("source-backed armor reducer should be discovered");
        assert!((plan.per_piece_reduction - 0.02).abs() < 0.00001);
        assert!((plan.normal_set_bonus - 0.07).abs() < 0.00001);
        assert!((plan.enhanced_set_bonus - 0.22).abs() < 0.00001);
        assert!((plan.minimum_multiplier - 0.2).abs() < 0.00001);
        assert_eq!(plan.armor_piece_ids.len(), 10);
        assert!(!plan.armor_piece_ids.contains(&"filtration_mask".to_owned()));
        assert!(plan.enhanced_piece_ids.contains(&"enhanced_helmet".to_owned()));
        assert_eq!(plan.armor_sets.len(), 2);
        assert!(plan.armor_sets.iter().all(|set| set.registry_names.len() == 4));

        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("PER_PIECE = 0.02F"));
        assert!(java.contains("NORMAL_SET_BONUS = 0.07F"));
        assert!(java.contains("ENHANCED_SET_BONUS = 0.22F"));
        assert!(java.contains("MINIMUM_MULTIPLIER = 0.2F"));
        assert!(java.contains("worn.stream().anyMatch(ENHANCED_PIECES::contains)"));
        assert!(java.contains("worn.containsAll(rule.pieces())"));
    }

    #[test]
    fn discovers_health_dependent_held_item_reducers_without_item_name_rules() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "quantum_shield".into(),
                class_name: "ItemQuantumShield".into(),
                source_text: r#"
                    public class ItemQuantumShield extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti;
                            if (player.getHealth() > player.getMaxHealth() / 2.0F) {
                                newMulti = reductionMultiplier - 0.2F;
                            } else {
                                newMulti = reductionMultiplier - 0.5F;
                            }
                            return newMulti;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "sonic_shield".into(),
                class_name: "ItemSonicShield".into(),
                source_text: r#"
                    public class ItemSonicShield extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti;
                            if (player.getHealth() > player.getMaxHealth() / 3.0F) {
                                newMulti = reductionMultiplier - 0.1F;
                            } else {
                                newMulti = reductionMultiplier - 0.5F;
                            }
                            return newMulti;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "iron_tower".into(),
                class_name: "ItemIronTower".into(),
                source_text: r#"
                    public class ItemIronTower extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            return reductionMultiplier - 0.3F;
                        }
                        public float trueReduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            return reductionMultiplier - 0.15F;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "arc_of_the_forbidden".into(),
                class_name: "ItemArcOfTheForbidden".into(),
                source_text: r#"
                    public class ItemArcOfTheForbidden extends ItemCooldown implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti = reductionMultiplier;
                            if (this.showDurabilityBar(stack)) newMulti = reductionMultiplier - 0.25F;
                            return newMulti;
                        }
                    }
                "#.into(),
            },
        ];
        let rules = discover_held_item_reductions(&items);
        assert_eq!(rules.len(), 3);
        let quantum = rules.iter().find(|rule| rule.registry_name == "quantum_shield").unwrap();
        assert!((quantum.health_threshold_fraction.unwrap() - 0.5).abs() < 0.00001);
        assert!((quantum.above_threshold_reduction - 0.2).abs() < 0.00001);
        assert!((quantum.at_or_below_threshold_reduction - 0.5).abs() < 0.00001);
        let sonic = rules.iter().find(|rule| rule.registry_name == "sonic_shield").unwrap();
        assert!((sonic.health_threshold_fraction.unwrap() - (1.0 / 3.0)).abs() < 0.00001);
        let tower = rules.iter().find(|rule| rule.registry_name == "iron_tower").unwrap();
        assert!(tower.health_threshold_fraction.is_none());
        assert!((tower.above_threshold_reduction - 0.3).abs() < 0.00001);
        assert!((tower.true_damage_reduction.unwrap() - 0.15).abs() < 0.00001);
        assert!(!rules.iter().any(|rule| rule.registry_name == "arc_of_the_forbidden"));
    }

    #[test]
    fn discovers_reflected_mitigation_from_nullable_item_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "field_reflector".to_owned(),
                class_name: "ItemFieldReflector".to_owned(),
                source_text: r#"
                    class ItemFieldReflector extends Item implements IMaxNullable {
                        public float nullableReaction(Player player, boolean isMainHand,
                            float originalDamage, float newDamage, ItemStack stack) {
                            float mitigated_damage = originalDamage - newDamage;
                            for (LivingEntity creature : player.level().getEntitiesOfClass(
                                LivingEntity.class, player.getBoundingBox().inflate(18.0))) {
                                if (!creature.getUUID().equals(player.getUUID())) {
                                    CombatDamage.dealTrueDamage(player, creature, mitigated_damage);
                                }
                            }
                            return newDamage;
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "stored_damage_guard".to_owned(),
                class_name: "ItemStoredDamageGuard".to_owned(),
                source_text: r#"
                    class ItemStoredDamageGuard extends Item implements IMaxNullable {
                        public float nullableReaction(Player player, boolean isMainHand,
                            float originalDamage, float newDamage, ItemStack stack) {
                            float stored = stack.getTag().getFloat("stored_damage");
                            return Math.max(0.0F, newDamage - stored);
                        }
                    }
                "#.to_owned(),
            },
        ];
        let rules = discover_held_item_reactions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "field_reflector");
        assert!((rules[0].reflected_damage_radius - 18.0).abs() < 0.00001);
        let plan = merge_held_item_reactions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("ReactionRule"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, false)"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, true)"));
        assert!(java.contains("player.getBoundingBox().inflate(radius)"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, nearby, mitigatedDamage)"));
        assert!(java.contains("public static float applyTrueDamage"));
    }

    #[test]
    fn recovers_true_nullable_reflection_as_a_separate_true_damage_callback() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "true_reflector".to_owned(),
            class_name: "ItemTrueReflector".to_owned(),
            source_text: r#"
                class ItemTrueReflector extends Item implements IMaxNullable {
                    public float trueNullableReaction(Player player, boolean isMainHand,
                        float originalDamage, float newDamage, ItemStack stack, DamageResult result) {
                        float mitigated = originalDamage - newDamage;
                        for (LivingEntity nearby : player.level().getEntitiesOfClass(
                            LivingEntity.class, player.getBoundingBox().inflate(12.0D))) {
                            if (!nearby.getUUID().equals(player.getUUID())) {
                                CombatDamage.dealTrueDamage(player, nearby, mitigated);
                            }
                        }
                        return newDamage;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_held_item_reactions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "true_reflector");
        assert_eq!(rules[0].reflected_damage_radius, 0.0);
        assert_eq!(rules[0].true_damage_reflected_damage_radius, Some(12.0));

        let plan = merge_held_item_reactions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("new ReactionRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"true_reflector\"), 0.0F, 12.0F)"));
        assert!(java.contains("rule.trueDamageRadius()"));
        assert!(java.contains("if (trueDamage && rule.trueDamageRadius() > 0.0F)"));
        assert!(java.contains("if (rule.radius() > 0.0F)"));
        assert!(java.contains("reflectMitigatedDamage(player, mitigatedDamage, rule.radius())"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, true)"));
    }

    #[test]
    fn discovers_expiring_bound_attacker_restrictions_from_item_storage() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:bound_seal".to_owned(),
            class_name: "ItemBoundSeal".to_owned(),
            source_text: r#"
                class ItemBoundSeal extends Item {
                    void onKill(Entity killed) {
                        int killedId = killed.func_145782_y();
                    }
                    void bind(Entity entity, ItemStack stack) {
                        int id = entity.func_145782_y();
                        NBTTagCompound compound = stack.getTag();
                        compound.func_74768_a("id1", id);
                        compound.func_74772_a("time1", System.currentTimeMillis());
                        compound.func_74768_a("id2", id);
                        compound.func_74772_a("time2", System.currentTimeMillis());
                        compound.func_74768_a("id3", id);
                        compound.func_74772_a("time3", System.currentTimeMillis());
                    }
                    boolean blocks(Entity attacker, NBTTagCompound compound) {
                        int attackerId = attacker.func_145782_y();
                        return attackerId == compound.func_74762_e("id1")
                            && System.currentTimeMillis() < compound.func_74763_f("time1") + 30000L;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_bound_target_damage_restrictions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "bound_seal");
        assert_eq!(rules[0].entity_id_tags, vec!["id1", "id2", "id3"]);
        assert_eq!(rules[0].timestamp_tags, vec!["time1", "time2", "time3"]);
        assert_eq!(rules[0].expiry_millis, 30_000);

        let plan = merge_bound_target_damage_restrictions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("BOUND_TARGET_RESTRICTIONS = List.of("));
        assert!(java.contains("attacker.getId()"));
        assert!(java.contains("now < data.getLong(rule.timestampTags().get(pair)) + rule.windowMillis()"));
        assert!(java.contains("result.markInvalid()"));
    }

    #[test]
    fn recovers_dusk_style_offhand_paired_projectile_ward_from_i_hit_reactive() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "dusk_of_eternity".to_owned(),
                class_name: "ItemDuskOfEternity".to_owned(),
                source_text: r#"
                    class ItemDuskOfEternity extends Item implements IHitReactive {
                        void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
                            if (!player.world.isRemote) {
                                if (player.getHeldItemOffhand() == stack) {
                                    if (this.getMode(stack) == 1) {
                                        if (this.isPaired(player, EnumHand.MAIN_HAND)) {
                                            for (Entity entity : player.world.getEntities(
                                                Entity.class, player.getBoundingBox().grow(10.0D, 5.0D, 10.0D))) {
                                                if (this.isProjectile(entity) && entity != attacker) entity.func_70106_y();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        int getMode(ItemStack stack) { return stack.getTagCompound().getInteger("mode_data"); }
                        boolean isProjectile(Entity entity) {
                            return entity instanceof EntityThrowable || entity instanceof EntityArrow
                                || entity instanceof EntityFireball || entity instanceof EntityShulkerBullet;
                        }
                        boolean isPaired(EntityLivingBase player, EnumHand other) {
                            return player.getHeldItem(other).getItem() instanceof ItemDawnOfEternity;
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "dawn_of_eternity".to_owned(),
                class_name: "ItemDawnOfEternity".to_owned(),
                source_text: "class ItemDawnOfEternity extends Item {}".to_owned(),
            },
        ];
        let (projectiles, cooldowns, warnings) = discover_max_attack_item_hit_reactions(&items);
        assert_eq!(projectiles.len(), 1);
        assert_eq!(projectiles[0].registry_name, "dusk_of_eternity");
        assert_eq!(projectiles[0].paired_item_registry_name, "dawn_of_eternity");
        assert_eq!(projectiles[0].mode_tag, "mode_data");
        assert_eq!(projectiles[0].required_mode, 1);
        assert_eq!((projectiles[0].radius_x, projectiles[0].radius_y, projectiles[0].radius_z), (10.0, 5.0, 10.0));
        let java = generate_max_attack_item_hit_reactions_java("com.example", "ported", &projectiles, &cooldowns);
        assert!(java.contains("player.getOffhandItem()"));
        assert!(java.contains("player.getMainHandItem()"));
        assert!(java.contains("new ProjectileWardRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"dusk_of_eternity\"), ResourceLocation.fromNamespaceAndPath(\"ported\", \"dawn_of_eternity\"), \"mode_data\", 1, 10D, 5D, 10D)"));
        assert!(java.contains("Projectile.class, player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("projectile != attacker"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn recovers_iron_tower_style_hotbar_cooldown_acceleration() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "iron_tower".to_owned(),
                class_name: "ItemIronTower".to_owned(),
                source_text: r#"
                    class ItemIronTower extends Item implements IHitReactive {
                        void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
                            if (damage > 0.0F) {
                                for (int i = 0; i <= 8; ++i) {
                                    ItemStack hotbar = player.inventory.getStackInSlot(i);
                                    if (hotbar.getItem() instanceof ICooldown) {
                                        Item item = hotbar.getItem();
                                        if (item.showDurabilityBar(hotbar)) {
                                            long storedTime = hotbar.getTagCompound().getLong("lastUse");
                                            long currentTime = System.currentTimeMillis();
                                            double barProgress = 1.0F - item.getDurabilityForDisplay(hotbar);
                                            long passedTime = currentTime - storedTime;
                                            int originalCD = (int)((double)passedTime / barProgress);
                                            int cooldownReduction = (int)((double)originalCD * 0.3);
                                            long replaceLong = storedTime - (long)cooldownReduction;
                                            hotbar.getTagCompound().putLong("lastUse", replaceLong);
                                        }
                                    }
                                }
                            }
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "cool_blade".to_owned(),
                class_name: "CoolBlade".to_owned(),
                source_text: r#"
                    class CoolBlade extends ItemCooldown {
                        protected int getCooldown() { return 4000; }
                    }
                "#.to_owned(),
            },
        ];
        let (projectiles, cooldowns, warnings) = discover_max_attack_item_hit_reactions(&items);
        assert!(projectiles.is_empty());
        assert_eq!(cooldowns.len(), 1);
        assert_eq!(cooldowns[0].registry_name, "iron_tower");
        assert_eq!(cooldowns[0].acceleration_fraction, 0.3f32);
        assert_eq!(cooldowns[0].cooldown_items.len(), 1);
        assert_eq!(cooldowns[0].cooldown_items[0].registry_name, "cool_blade");
        assert_eq!(cooldowns[0].cooldown_items[0].cooldown_millis, 4000);
        let java = generate_max_attack_item_hit_reactions_java("com.example", "ported", &projectiles, &cooldowns);
        assert!(java.contains("new CooldownItemRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"cool_blade\"), 4000L, false)"));
        assert!(java.contains("Math.floor(maxDelay * (double)rule.fraction())"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn recovers_owner_reactive_minions_and_summon_links_from_compiled_classes() {
        let temp = tempdir().unwrap();
        let minion_path = temp.path().join("EntityGuardian.class");
        let item_path = temp.path().join("ItemGuardianToken.class");
        fs::write(&minion_path, compiled_owner_reactive_minion_fixture()).unwrap();
        fs::write(&item_path, compiled_owner_reactive_summon_item_fixture()).unwrap();
        let class_files = BTreeMap::from([
            ("EntityGuardian".to_owned(), minion_path),
            ("ItemGuardianToken".to_owned(), item_path),
        ]);
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "entity_guardian".to_owned(),
            class_name: "EntityGuardian".to_owned(),
            source_text: String::new(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "guardian_token".to_owned(),
            class_name: "ItemGuardianToken".to_owned(),
            source_text: String::new(),
        }];

        let (minions, summons, warnings) = discover_owner_reactive_minions_with_classes(
            &[], &entities, &items, &class_files
        );
        assert_eq!(minions.len(), 1);
        assert!(minions[0].owner_reactive);
        assert_eq!(minions[0].maximum_lives, 6);
        assert_eq!(minions[0].initial_lives, 1);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].item_registry_name, "guardian_token");
        assert_eq!(summons[0].entity_registry_name, "entity_guardian");
        assert_eq!(summons[0].initial_lives, 2);
        assert_eq!(summons[0].cooldown_millis, 40);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn recovers_separate_max_health_owner_reactive_life_callback() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "owner_guard".to_owned(),
            class_name: "EntityOwnerGuard".to_owned(),
            source_text: r#"
                class EntityOwnerGuard extends EntityMinion implements IOwnerReactive {
                    private static final int MAX_LIVES = 4;
                    public void maxHealthDamageEffect(Entity attacker, CustomDamageResult result) {
                        result.setHitMissed();
                        this.removeLives(1);
                        if (this.getLives() <= 0) this.setDead();
                    }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &[]);
        assert_eq!(minions.len(), 1);
        assert!(!minions[0].owner_reactive);
        assert!(minions[0].max_health_reactive);
        assert_eq!(minions[0].maximum_lives, 4);
        assert!(summons.is_empty());
        assert!(warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &summons, &[]
        );
        assert!(java.contains("boolean maxHealthReactive"));
        assert!(java.contains("rule.maxHealthReactive()"));
        assert!(java.contains("applyMaxHealthOwnerReactions"));
        assert!(java.contains("result.markMissed()"));
    }

    #[test]
    fn owner_reactive_minion_loses_a_life_and_cancels_true_damage() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "aura_of_allegiance".to_owned(),
            class_name: "EntityAuraOfAllegiance".to_owned(),
            source_text: r#"
                class EntityAuraOfAllegiance extends EntityMinion implements IOwnerReactive {
                    private static final int MAX_LIVES = 6;
                    protected void livingUpdate() {
                        EntityPlayer owner = this.getOwner();
                        if (owner != null) this.updatePosition();
                    }
                    protected void updatePosition() {
                        this.setLocationAndAngles(this.owner.posX, this.owner.posY + 1.0F, this.owner.posZ, 0.0F, 0.0F);
                    }
                    public void setLives(int lives) { this.data.set(LIVES, MathHelper.clamp(lives, 0, 6)); }
                    public int getLives() { return this.data.get(LIVES); }
                    public void removeLives(int lives) { this.setLives(this.getLives() - lives); }
                    public void trueDamageEffect(Entity attacker, CustomDamageResult result) {
                        result.setHitMissed();
                        this.removeLives(1);
                        if (this.getLives() <= 0) this.setDead();
                    }
                    protected void entityInit() { this.data.set(LIVES, 1); }
                }
            "#.to_owned(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "aura_of_allegiance".to_owned(),
            class_name: "ItemAuraOfAllegiance".to_owned(),
            source_text: r#"
                class ItemAuraOfAllegiance extends ItemCooldown implements ISummon {
                    public ActionResult<ItemStack> onItemRightClick(World worldIn, EntityPlayer playerIn,
                        EnumHand handIn) {
                        ItemStack stack = playerIn.getHeldItem(handIn);
                        if (!worldIn.isRemote) {
                            EntityAuraOfAllegiance aura = new EntityAuraOfAllegiance(worldIn);
                            aura.setOwner(playerIn);
                            aura.setLives(2);
                            worldIn.spawnEntity(aura);
                        }
                        this.startCooldown(stack);
                        return super.onItemRightClick(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 4000; }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &items);
        assert_eq!(minions.len(), 1);
        assert_eq!(minions[0].maximum_lives, 6);
        assert_eq!(minions[0].initial_lives, 1);
        assert!(minions[0].follows_owner);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].entity_registry_name, "aura_of_allegiance");
        assert_eq!(summons[0].initial_lives, 2);
        assert_eq!(summons[0].cooldown_millis, 4000);
        assert!(warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java("com.example", "ported", &minions, &summons, &[]);
        assert!(java.contains("modport_legacy_minion_owner"));
        assert!(java.contains("result.markMissed()"));
        assert!(java.contains("Math.max(0, currentLives - 1)"));
        assert!(java.contains(r#"new SummonRule(ResourceLocation.fromNamespaceAndPath("ported", "aura_of_allegiance"), ResourceLocation.fromNamespaceAndPath("ported", "aura_of_allegiance"),"#));
        assert!(java.contains("itemData.putLong(\"lastUse\", now)"));
    }

    #[test]
    fn discovers_fireball_shooter_for_hotbar_minion_retargeting() {
        let minions = vec![NativeOwnerReactiveMinionRule {
            registry_name: "deviant_minion".into(),
            entity_class: "EntityDeviantMinion".into(),
            owner_reactive: false,
            max_health_reactive: false,
            maximum_lives: 1,
            initial_lives: 1,
            follows_owner: false,
            mode_tag: None,
            standby_mode: 0,
            reactive_mode: 0,
            target_mode: 0,
            genocide_mode: 0,
            pose_count: 0,
            attack_divisor: 0,
            attack_cooldown_millis: 0,
            attack_speed: 0.0,
            genocide_radius: 0.0,
            attack_damage_classes: Vec::new(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "reactive_command_blade".into(),
            class_name: "ItemReactiveCommandBlade".into(),
            source_text: r#"
                class ItemReactiveCommandBlade extends Item implements IHotbarHit {
                    int getMode(ItemStack stack) {
                        return stack.getTagCompound().getInteger("blade_mode");
                    }
                    void hitReaction(EntityPlayer player, Entity attacker,
                        CustomDamageResult result, ItemStack stack) {
                        if (this.getMode(stack) == BladeMode.REACTIVE) {
                            if (attacker instanceof EntityFireball) {
                                attacker = ((EntityFireball) attacker).shootingEntity;
                            }
                            if (attacker instanceof EntityLivingBase) {
                                EntityLivingBase living = (EntityLivingBase) attacker;
                                for (EntityMinion minion : this.getCurrentMinion(player)) {
                                    if (minion instanceof EntityDeviantMinion) {
                                        ((EntityDeviantMinion) minion).setTarget(living);
                                    }
                                }
                            }
                        }
                    }
                    enum BladeMode { STANDBY, REACTIVE, TARGET }
                }
            "#.into(),
        }];
        let (rules, warnings) = discover_hotbar_minion_target_reactions(&items, &minions);
        assert_eq!(rules.len(), 1, "{warnings:?}");
        assert_eq!(rules[0].item_registry_name, "reactive_command_blade");
        assert_eq!(rules[0].minion_registry_name, "deviant_minion");
        assert_eq!(rules[0].mode_tag, "blade_mode");
        assert_eq!(rules[0].reactive_mode, 1);
        assert!(rules[0].unwrap_projectile_owner);
        assert!(warnings.is_empty(), "{warnings:?}");
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &[], &rules
        );
        assert!(java.contains("resolved instanceof Projectile projectile"));
        assert!(java.contains("projectile.getOwner()"));
    }

    #[test]
    fn recovers_lost_blades_hotbar_reactive_target_and_six_minion_summon() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "lost_blade".to_owned(),
            class_name: "EntityLostBlade".to_owned(),
            source_text: r#"
                class EntityLostBlade extends EntityMinion {
                    private static final double VELOCITY = 2.0F;
                    private static final double ATTACK_COOLDOWN = 400.0F;
                    protected void livingUpdate() {
                        BladeMode bladeMode = this.getMode(this.trackedItemStack);
                        if (bladeMode == BladeMode.STANDBY) { this.setLocation(); return; }
                        switch (bladeMode) {
                            case GENOCIDE: this.findClosestTarget(); break;
                            case TARGET: this.target = owner.getLastAttackedEntity(); break;
                        }
                    }
                    private BladeMode getMode(ItemStack stack) {
                        return BladeMode.values()[stack.getTagCompound().getInteger("blade_mode")];
                    }
                    protected void func_82167_n(Entity entityIn) {
                        if (entityIn instanceof EntityLivingBase) {
                            IMaxAttack.dealMaxHealth(this.getOwner(), (EntityLivingBase)entityIn, 5, Arrays.asList("Aquatic"));
                        }
                    }
                    private void findClosestTarget() {
                        world.getEntitiesWithinAABB(EntityLivingBase.class, owner.getEntityBoundingBox().grow(24.0F));
                    }
                }
            "#.to_owned(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lost_blades_of_infinity".to_owned(),
            class_name: "ItemLostBladesOfInfinity".to_owned(),
            source_text: r#"
                class ItemLostBladesOfInfinity extends ItemCooldown implements IModeSelect, IHotbarHit, ISummon {
                    public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem(hand);
                        if (!world.isRemote) {
                            this.despawnPrevious(player);
                            for (int i = 0; i < 6; ++i) {
                                EntityLostBlade blade = new EntityLostBlade(world);
                                blade.setOwner(player);
                                blade.setHand(hand);
                                blade.setLastSlot(player.inventory.currentItem);
                                blade.setPose(i);
                                blade.setTrackedItemStack(stack);
                                world.spawnEntity(blade);
                            }
                        }
                        this.startCooldown(stack);
                        return super.onItemRightClick(world, player, hand);
                    }
                    public void hitReaction(EntityPlayer player, Entity attacker, CustomDamageResult result, ItemStack stack) {
                        if (this.getMode(stack) == BladeMode.REACTIVE) {
                            if (attacker instanceof EntityThrowable) attacker = ((EntityThrowable)attacker).getThrower();
                            if (attacker instanceof EntityArrow) attacker = ((EntityArrow)attacker).shootingEntity;
                            if (attacker instanceof EntityLivingBase) {
                                EntityLivingBase living = (EntityLivingBase)attacker;
                                for (EntityMinion minion : this.getCurrentMinion(player)) {
                                    if (minion instanceof EntityLostBlade) ((EntityLostBlade)minion).setTarget(living);
                                }
                            }
                        }
                    }
                    private BladeMode getMode(ItemStack stack) { return BladeMode.values()[stack.getTagCompound().getInteger("blade_mode")]; }
                    public enum BladeMode { STANDBY, REACTIVE, TARGET, GENOCIDE; }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &items);
        assert_eq!(minions.len(), 1);
        assert!(!minions[0].owner_reactive);
        assert_eq!(minions[0].mode_tag.as_deref(), Some("blade_mode"));
        assert_eq!(minions[0].attack_divisor, 5);
        assert_eq!(minions[0].attack_cooldown_millis, 400);
        assert_eq!(minions[0].attack_speed, 2.0);
        assert_eq!(minions[0].genocide_radius, 24.0);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].spawn_count, 6);
        assert!(summons[0].sets_pose);
        assert!(summons[0].tracks_item_stack);
        assert!(summons[0].sets_hand);
        assert!(summons[0].sets_last_slot);

        let (targets, target_warnings) = discover_hotbar_minion_target_reactions(&items, &minions);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].item_registry_name, "lost_blades_of_infinity");
        assert_eq!(targets[0].minion_registry_name, "lost_blade");
        assert_eq!(targets[0].mode_tag, "blade_mode");
        assert_eq!(targets[0].reactive_mode, 1);
        assert!(targets[0].unwrap_projectile_owner);
        assert!(warnings.is_empty());
        assert!(target_warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &summons, &targets
        );
        assert!(java.contains("int spawnCount = Math.max(1, rule.spawnCount());"));
        assert!(java.contains("spawnIndex < spawnCount"));
        assert!(java.contains("private record SummonRule(ResourceLocation item, ResourceLocation entityType,"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.containsKey(rule.entityType())"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.get(rule.entityType())"));
        assert!(java.contains("Entity minion = entityType.create(player.level());"));
        assert!(java.contains(r#"new SummonRule(ResourceLocation.fromNamespaceAndPath("ported", "lost_blades_of_infinity"), ResourceLocation.fromNamespaceAndPath("ported", "lost_blade"),"#));
        assert!(!java.contains("ModEntities."));
        assert!(java.contains(", true, 6, true, true, true, true)"));
        assert!(java.contains("minionData.putInt(POSE_TAG, spawnIndex)"));
        assert!(java.contains("tickCommandMinion(player, minion, rule)"));
        assert!(java.contains("projectile.getOwner()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
        assert!(java.contains("itemData.getInt(rule.modeTag()) == rule.reactiveMode()"));
    }

    #[test]
    fn missed_damage_callback_remains_missed_after_damage_finalization() {
        let java = generate_damage_result_java("com.example");
        assert!(java.contains("private boolean missedHit;"));
        assert!(java.contains("this.missedHit = true;"));
        assert!(java.contains("this.validHit && !this.missedHit && accepted"));
        assert!(java.contains("public boolean wasHitMissed()"));
    }

    #[test]
    fn discovers_post_hit_effects_only_after_successful_max_health_damage() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion BLOOD_TOXIN = new PotionBasic("blood_toxin", true);
            }
        "#).unwrap();
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "abyssal_curse".into(),
                class_name: "ItemAbyssalCurse".into(),
                source_text: r#"
                    class ItemAbyssalCurse extends ItemSword implements IMaxAttack {
                        public boolean hit(ItemStack stack, LivingEntity target, LivingEntity attacker) {
                            if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                                if (target.isPotionActive(PotionInit.BLOOD_TOXIN)) {
                                    int level = target.getActivePotionEffect(PotionInit.BLOOD_TOXIN).getAmplifier() + 1;
                                    target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200, Math.min(9, level)));
                                } else {
                                    target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                                }
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
        ];
        let rules = discover_max_health_attack_items(
            &items, &BTreeMap::new(), &[dir.path().to_path_buf()]
        );
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 1);
        assert_eq!(rules[0].post_hit_effects.len(), 1);
        let effect = &rules[0].post_hit_effects[0];
        assert_eq!(effect.effect_registry_name, "blood_toxin");
        assert_eq!(effect.duration_ticks, 200);
        assert!(effect.increment_existing);
        assert_eq!(effect.maximum_amplifier, Some(9));
    }

    #[test]
    fn writes_legacy_potion_registry_and_hooks_neoforge_entrypoint_idempotently() {
        let temp = tempdir().unwrap();
        let java_root = temp.path().join("src/main/java/com/example");
        let resources_root = temp.path().join("src/main/resources");
        let atlas_root = resources_root.join("assets/ported/textures/gui");
        fs::create_dir_all(&java_root).unwrap();
        write_test_icon_atlas(&atlas_root.join("potion_icons.png"), 10);
        write_test_icon_atlas(&atlas_root.join("potion_icons2.png"), 20);
        fs::write(
            java_root.join("NeoForgeMod.java"),
            "package com.example;\n\nimport net.neoforged.bus.api.IEventBus;\n\npublic class NeoForgeMod {\n    public NeoForgeMod(IEventBus modEventBus) {\n    }\n}\n",
        ).unwrap();
        let effects = vec![
            NativeLegacyPotionEffect {
                field_name: "BLOOD_TOXIN".to_owned(),
                registry_name: "blood_toxin".to_owned(),
                negative_lost_effect: true,
                liquid_color: 16_711_757,
                icon_x: 22,
                icon_y: 0,
            },
            NativeLegacyPotionEffect {
                field_name: "DISTORTION".to_owned(),
                registry_name: "distortion".to_owned(),
                negative_lost_effect: true,
                liquid_color: 16_711_757,
                icon_x: 24,
                icon_y: 0,
            },
        ];
        let (generated, generated_resources) = write_legacy_potion_effects(
            temp.path(), &resources_root, "com.example", "ported", &effects
        ).unwrap();
        assert_eq!(generated.len(), 2);
        assert_eq!(generated_resources.len(), 2);
        let blood_icon = resources_root.join("assets/ported/textures/mob_effect/blood_toxin.png");
        let (_, _, blood_pixels) = decode_png_rgba(&blood_icon).unwrap();
        assert_eq!(&blood_pixels[0..4], &[108, 36, 10, 255]);
        let distortion_icon = resources_root.join("assets/ported/textures/mob_effect/distortion.png");
        let (_, _, distortion_pixels) = decode_png_rgba(&distortion_icon).unwrap();
        assert_eq!(&distortion_pixels[0..4], &[0, 0, 20, 255]);
        assert!(temp.path().join("src/main/java/com/example/effect/LegacyMobEffect.java").is_file());
        let registry = fs::read_to_string(
            temp.path().join("src/main/java/com/example/registry/ModEffects.java")
        ).unwrap();
        assert!(registry.contains("EFFECTS.register(\"blood_toxin\""));
        assert!(registry.contains("Holder<MobEffect> EFFECT_BLOOD_TOXIN"));
        let entrypoint = java_root.join("NeoForgeMod.java");
        let source = fs::read_to_string(&entrypoint).unwrap();
        assert!(source.contains("import com.example.registry.ModEffects;"));
        assert!(source.contains("ModEffects.register(modEventBus);"));

        // Re-running the writer must not duplicate the entrypoint registration.
        let (java_files, resource_files) = write_legacy_potion_effects(
            temp.path(), &resources_root, "com.example", "ported", &effects
        ).unwrap();
        assert_eq!(java_files.len(), 2);
        assert_eq!(resource_files.len(), 2);
        let source = fs::read_to_string(entrypoint).unwrap();
        assert_eq!(source.matches("ModEffects.register(modEventBus);").count(), 1);
        assert_eq!(source.matches("import com.example.registry.ModEffects;").count(), 1);
    }

    #[test]
    fn discovers_legacy_potion_registry_fields_from_compiled_class_initializer() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("PotionInit.class");
        fs::write(&path, compiled_potion_initializer_fixture()).unwrap();
        let class_files = BTreeMap::from([("PotionInit".to_owned(), path)]);
        let effects = discover_legacy_potion_effects(&[], &class_files);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].field_name, "BLOOD_TOXIN");
        assert_eq!(effects[0].registry_name, "blood_toxin");
        assert!(effects[0].negative_lost_effect);
        assert_eq!(effects[0].liquid_color, 16_711_757);
        assert_eq!((effects[0].icon_x, effects[0].icon_y), (0, 0));

        let fields = discover_potion_field_registry_names(&[], &class_files);
        assert_eq!(fields.get("BLOOD_TOXIN").map(String::as_str), Some("blood_toxin"));
    }

    #[test]
    fn discovers_and_registers_generic_legacy_potion_definitions() {
        let dir = tempdir().unwrap();
        let source = r#"
            class PotionInit {
                public static final Potion BLOOD_TOXIN =
                    new PotionBasic("blood_toxin", true, 16711757, 22, 0);
                public static final Potion ADRENALINE =
                    new PotionBasic("adrenaline", false, 16711757, 2, 0);
            }
        "#;
        fs::write(dir.path().join("PotionInit.java"), source).unwrap();
        let effects = discover_legacy_potion_effects(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(effects.len(), 2);
        let blood = effects.iter().find(|effect| effect.registry_name == "blood_toxin").unwrap();
        assert_eq!(blood.field_name, "BLOOD_TOXIN");
        assert!(blood.negative_lost_effect);
        assert_eq!(blood.liquid_color, 16711757);
        assert_eq!(blood.icon_x, 22);
        let registry = generate_legacy_potion_effect_registry_java("com.example", "ported", &effects);
        assert!(registry.contains("EFFECTS.register(\"blood_toxin\", () -> new LegacyMobEffect(true, 16711757));"));
        assert!(registry.contains("DeferredRegister.create(Registries.MOB_EFFECT, \"ported\")"));
        let subclass = generate_legacy_mob_effect_java("com.example");
        assert!(subclass.contains("super(MobEffectCategory.BENEFICIAL, liquidColor);"));
        assert!(subclass.contains("negativeLostEffect()"));
        assert!(subclass.contains("fillEffectCures(Set<EffectCure> cures, MobEffectInstance effectInstance)"));
        assert!(subclass.contains("PotionBasic.getCurativeItems() returned an empty list."));
    }

    #[test]
    fn recovers_incrementing_capped_effect_from_nested_potion_check() {
        let fields = BTreeMap::from([(
            "BLOOD_TOXIN".to_owned(),
            "blood_toxin".to_owned(),
        )]);
        let body = r#"
            if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                if (target.func_70644_a(PotionInit.BLOOD_TOXIN)) {
                    int level = target.func_70660_b(PotionInit.BLOOD_TOXIN).func_76458_c() + 1;
                    target.func_70690_d(new PotionEffect(PotionInit.BLOOD_TOXIN, 200, Math.min(9, level)));
                } else {
                    target.func_70690_d(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                }
            }
            return true;
        "#;
        let effects = discover_successful_hit_effects(body, &fields);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].effect_registry_name, "blood_toxin");
        assert_eq!(effects[0].duration_ticks, 200);
        assert!(effects[0].increment_existing);
        assert_eq!(effects[0].maximum_amplifier, Some(9));
    }

    #[test]
    fn recovers_health_restoring_effect_charge_as_a_lethal_damage_guard() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static Potion SUPERCHARGED = new PotionBasic("supercharged", true, 0xFFFFFF, 0, 0);
            }
        "#).unwrap();
        fs::write(dir.path().join("Combat.java"), r#"
            class Combat {
                float performTrueReduction(Player playerIn, float damage) {
                    float newDamage = damage;
                    if (playerIn.func_70644_a(PotionInit.SUPERCHARGED)) {
                        int amp = playerIn.func_70660_b(PotionInit.SUPERCHARGED).func_76458_c();
                        if (damage / 2.0F > playerIn.func_110143_aJ() && amp > 0) {
                            newDamage = 0.0F;
                            playerIn.func_70606_j(playerIn.func_110138_aP());
                            playerIn.func_184589_d(PotionInit.SUPERCHARGED);
                            playerIn.func_70690_d(new PotionEffect(PotionInit.SUPERCHARGED, 72000, amp - 1));
                        } else {
                            newDamage = damage / 2.0F;
                        }
                    }
                    return newDamage;
                }
            }
        "#).unwrap();

        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.effect_registry_name, "supercharged");
        assert!(!rule.applies_to_attacker);
        assert!(rule.lethal_guard);
        assert!(!rule.deny_damage);
        assert_eq!(rule.base_multiplier, 0.5);
        assert_eq!(rule.lethal_guard_duration_ticks, Some(72000));

        let java = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(java.contains("context.amount() * 0.5F > target.getHealth()"));
        assert!(java.contains("target.setHealth(target.getMaxHealth())"));
        assert!(java.contains("target.removeEffect(effect.getEffect())"));
        assert!(java.contains("new MobEffectInstance(effect.getEffect(), 72000, effect.getAmplifier() - 1)"));
    }

    #[test]
    fn preserves_constant_true_hit_hook_return_while_gating_potion_effects_on_damage_success() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_text: r#"
                class ItemAbyssalCurse extends ItemSword implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                            target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].hit_return_value, Some(true));
    }

    #[test]
    fn discovers_generic_hotbar_damage_charge_and_bound_target_keys() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("CombatHooks.java"), r#"
            class CombatHooks {
                void onPlayerHit(Player targeted, float effective_damage) {
                    for (int slot = 0; slot <= 8; ++slot) {
                        ItemStack stack = targeted.inventory.getStackInSlot(slot);
                        if (stack.getItem().equals(ItemInit.echoVessel)) {
                            if (!stack.hasTagCompound()) stack.setTagCompound(new NBTTagCompound());
                            float charge = stack.getTagCompound().getFloat("stored_charge");
                            if (charge != 100.0F) {
                                if (stack.getTagCompound().hasUniqueId("bound_player")) {
                                    EntityPlayer bound = findPlayer(stack.getTagCompound().getUniqueId("bound_player"));
                                    if (bound != null) dealTrueDamage(targeted, bound, effective_damage);
                                } else {
                                    float gain = effective_damage / targeted.getMaxHealth() * 50.0F;
                                    gain += charge;
                                    if (gain >= 100.0F) gain = 100.0F;
                                    stack.getTagCompound().setFloat("stored_charge", gain);
                                }
                            }
                        }
                    }
                }
            }
        "#).unwrap();
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "echo_vessel".to_owned(),
            class_name: "ItemEchoVessel".to_owned(),
            source_text: r#"
                class ItemEchoVessel {
                    public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        if (player.getHeldItem(hand).getTagCompound().getFloat("stored_charge") == 100.0F) {
                            if (player.isSneaking()) {
                                for (EntityLivingBase found : world.getEntitiesWithinAABB(EntityLivingBase.class,
                                        player.getBoundingBox().inflate(20.0D, 10.0D, 20.0D))) {
                                    if (found != player) IMaxAttack.dealMaxHealth(player, found, 10, 7.0F);
                                }
                            } else player.setHealth(player.getMaxHealth());
                        }
                        return super.use(world, player, hand);
                    }
                    public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player, Entity entity) {
                        if (!stack.getTagCompound().func_186855_b("bound_player")
                                && stack.getTagCompound().getFloat("stored_charge") == 100.0F) {
                            stack.getTagCompound().func_186854_a("bound_player", entity.func_110124_au());
                            stack.getTagCompound().func_74778_a("bound_name", entity.getDisplayNameString());
                            stack.getTagCompound().putFloat("stored_charge", 0.0F);
                            return true;
                        }
                        return false;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_hotbar_damage_charge_items(&items, &[dir.path().to_path_buf()]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "echo_vessel");
        assert_eq!(rules[0].charge_tag, "stored_charge");
        assert_eq!(rules[0].maximum_charge, 100.0);
        assert_eq!(rules[0].charge_per_max_health_percent, 50.0);
        assert_eq!(rules[0].bound_target_tag.as_deref(), Some("bound_player"));
        assert_eq!(rules[0].bound_target_name_tag.as_deref(), Some("bound_name"));
        assert!(rules[0].heal_to_full_on_use);
        assert_eq!(rules[0].area_attack_divisor, Some(10));
        assert_eq!(rules[0].area_attack_multiplier, Some(7.0));
        assert_eq!(rules[0].area_radius, Some([20.0, 10.0, 20.0]));
        assert!(rules[0].bind_target_on_attack);

        let java = generate_hotbar_damage_charge_java("com.example.ported", "ported", &rules);
        assert!(java.contains("effectiveDamage / player.getMaxHealth() * 50.0F"));
        assert!(java.contains("tag.hasUUID(\"bound_player\")"));
        assert!(java.contains("DataComponents.CUSTOM_DATA"));
        assert!(java.contains("CustomData.of(tag)"));
        assert!(java.contains("saveCustomData(stack, tag)"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, bound, effectiveDamage)"));

        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(java.contains("PlayerInteractEvent.EntityInteract"));
        assert!(java.contains("PlayerInteractEvent.EntityInteractSpecific"));
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("player.getBoundingBox().inflate(20.0F, 10.0F, 20.0F)"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, victim, 10, 7.0F)"));
        assert!(java.contains("tag.putUUID(\"bound_player\", bound.getUUID())"));
    }

    #[test]
    fn discovers_max_health_item_attack_divisors_from_hit_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "fractional_blade".to_owned(),
                class_name: "ItemFractionalBlade".to_owned(),
                source_text: r#"
                    class ItemFractionalBlade extends ItemSword implements IMaxAttack {
                        public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                            CustomDamageResult result = IMaxAttack.dealMaxHealth(attacker, target, 4);
                            return result.didSuccessfulHit();
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "ordinary_blade".to_owned(),
                class_name: "ItemOrdinaryBlade".to_owned(),
                source_text: r#"
                    class ItemOrdinaryBlade extends ItemSword {
                        public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                            return target.attackEntityFrom(source, 5.0F);
                        }
                    }
                "#.to_owned(),
            },
        ];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "fractional_blade");
        assert_eq!(rules[0].divisor, 4);
        assert_eq!(rules[0].multiplier, 1.0);

        let scaled = vec![NativeHeldItemReductionInput {
            registry_name: "life_vessel".to_owned(),
            class_name: "ItemLifeVessel".to_owned(),
            source_text: r#"
                class ItemLifeVessel extends Item implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        return IMaxAttack.dealMaxHealth(attacker, target, 10, 7.0F).didSuccessfulHit();
                    }
                }
            "#.to_owned(),
        }];
        let scaled_rules = discover_max_health_attack_items(&scaled, &BTreeMap::new(), &[]);
        assert_eq!(scaled_rules.len(), 1);
        assert_eq!(scaled_rules[0].divisor, 10);
        assert!((scaled_rules[0].multiplier - 7.0).abs() < 0.0001);
    }

    #[test]
    fn discovers_effect_scaled_mode_gated_melee_ability_and_mode_toggle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms implements IModeSelect {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isBaneMode(stack)) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) {
                                IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                            }
                        }
                        return true;
                    }
                    private void toggleBaneMode(ItemStack stack) {
                        this.setBaneMode(stack, !this.isBaneMode(stack));
                    }
                    private void setBaneMode(ItemStack stack, boolean flag) {
                        stack.func_77978_p().func_74757_a("bane_mode", flag);
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.func_77978_p().func_74767_n("bane_mode");
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        this.toggleBaneMode(stack);
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 5);
        assert!(rules[0].target_effect_count_multiplier);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("bane_mode"));
    }

    #[test]
    fn recovers_health_gated_damage_and_tooltips_per_shared_registry_variant() {
        let shared = r#"
            class ItemGalaxyBlade extends ItemSword implements IMaxAttack {
                private String wep = "";
                public ItemGalaxyBlade(String regName) {
                    this.wep = regName;
                }
                public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    switch (this.wep) {
                        case "novacron_blade":
                            if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 4);
                            }
                            break;
                        case "aurorus_blade":
                            if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 4);
                            }
                            break;
                        case "moonglow_blade":
                            if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                IMaxAttack.dealMaxHealth(attacker, target, 3);
                            }
                            break;
                        case "starfire_blade":
                            if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 3);
                            }
                            break;
                    }
                    return true;
                }
            }
        "#;
        let items = ["novacron_blade", "aurorus_blade", "moonglow_blade", "starfire_blade"]
            .into_iter()
            .map(|registry_name| NativeHeldItemReductionInput {
                registry_name: registry_name.to_owned(),
                class_name: "ItemGalaxyBlade".to_owned(),
                source_text: shared.to_owned(),
            })
            .collect::<Vec<_>>();
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 4);

        let novacron = rules.iter().find(|rule| rule.registry_name == "novacron_blade").unwrap();
        assert_eq!(novacron.divisor, 4);
        assert_eq!(novacron.health_conditions.target_health_max_fraction, Some(0.5));

        let aurorus = rules.iter().find(|rule| rule.registry_name == "aurorus_blade").unwrap();
        assert_eq!(aurorus.divisor, 4);
        assert_eq!(aurorus.health_conditions.target_health_min_fraction, Some(0.5));

        let moonglow = rules.iter().find(|rule| rule.registry_name == "moonglow_blade").unwrap();
        assert_eq!(moonglow.divisor, 3);
        assert_eq!(moonglow.health_conditions.attacker_health_min_fraction, Some(0.8));

        let starfire = rules.iter().find(|rule| rule.registry_name == "starfire_blade").unwrap();
        assert_eq!(starfire.divisor, 3);
        assert_eq!(starfire.health_conditions.attacker_health_max_fraction, Some(0.2));
    }

    #[test]
    fn recognizes_effect_count_multiplier_with_legacy_float_cast() {
        let source = r#"
            class VenomBlade {
                boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    int potion_count = target.func_70651_bq().size();
                    if (potion_count > 0) {
                        IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                    }
                    return true;
                }
            }
        "#;
        assert!(source_max_health_attack_uses_target_effect_count(source));
    }

    #[test]
    fn discovers_direct_and_chained_potion_scaled_right_click_weapons() {
        let cane = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    ActionResult use(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.getHeldItem(handIn);
                        if (!this.showDurabilityBar(stack) && !this.isBaneMode(stack)) {
                            CustomRayTraceResult trace_result = this.standardFXTrace(
                                worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL, EntityLivingBase.class);
                            if (trace_result != null) {
                                EntityLivingBase target = (EntityLivingBase)trace_result.getResultEntity();
                                int potion_count = target.getActivePotionEffects().size();
                                if (potion_count > 0) {
                                    IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                                }
                            }
                        }
                        return super.use(worldIn, playerIn, handIn);
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.getTagCompound().getBoolean("bane_mode");
                    }
                    protected int getCooldown() { return 100; }
                }
            "#.into(),
        };
        let chain = NativeHeldItemReductionInput {
            registry_name: "chain_of_venoms".into(),
            class_name: "ItemChainOfVenoms".into(),
            source_text: r#"
                class ItemChainOfVenoms {
                    private ArrayList<EntityLivingBase> findChainEnemies(EntityLivingBase target, EntityPlayer player, World world) {
                        ArrayList<EntityLivingBase> hits = new ArrayList();
                        for (int count = 0; count < 4; ++count) {
                            AxisAlignedBB box = new AxisAlignedBB(pos.func_177982_a(-10,-10,-10), pos.func_177982_a(10,10,10));
                        }
                        return hits;
                    }
                    private void dealChainDamage(EntityPlayer player, ArrayList<EntityLivingBase> targets) {
                        for (EntityLivingBase target : targets) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) IMaxAttack.dealMaxHealth(player, target, 10, (float)potion_count);
                        }
                    }
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        if (!this.showDurabilityBar(stack) && !playerIn.func_70093_af()) {
                            CustomRayTraceResult trace = this.standardFXTrace(worldIn, playerIn, 45,
                                EnumParticleTypes.SMOKE_NORMAL, EntityLivingBase.class);
                            if (trace != null) {
                                ArrayList<EntityLivingBase> targets = this.findChainEnemies(trace.getResultEntity(), playerIn, worldIn);
                                this.dealChainDamage(playerIn, targets);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 300; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items(&[cane, chain]);
        assert_eq!(rules.len(), 2);
        let cane = rules.iter().find(|rule| rule.registry_name == "cane_of_venoms").unwrap();
        assert_eq!(cane.divisor, 10);
        assert_eq!(cane.range, 45.0);
        assert_eq!(cane.cooldown_ticks, 2);
        assert!(cane.target_effect_count_multiplier);
        assert_eq!(cane.required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(cane.required_stack_boolean_value, Some(false));
        assert!(cane.require_bar_hidden);
        assert_eq!(cane.chain_extra_targets, 0);

        let chain = rules.iter().find(|rule| rule.registry_name == "chain_of_venoms").unwrap();
        assert_eq!(chain.divisor, 10);
        assert_eq!(chain.range, 45.0);
        assert_eq!(chain.cooldown_ticks, 6);
        assert!(chain.target_effect_count_multiplier);
        assert!(chain.require_bar_hidden);
        assert_eq!(chain.chain_extra_targets, 4);
        assert_eq!(chain.chain_radius, 10.0);
        assert!(chain.require_not_sneaking);
    }

    #[test]
    fn discovers_phantom_style_teleport_and_negative_effect_transfer() {
        let source = r#"
            class PhaseDagger {
                ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    CustomRayTraceResult trace = complexTrace(world, player, 25,
                        null, 0, 0, false, EntityLivingBase.class, 1, 0.3F);
                    if (trace != null) {
                        EntityLivingBase target = trace.getResultEntity();
                        player.func_70634_a(target.posX, target.posY, target.posZ);
                        List<PotionEffect> effectsToAdd = new ArrayList();
                        for (PotionEffect effect : player.func_70651_bq()) {
                            Potion potion = effect.func_188419_a();
                            if (potion.func_76398_f()) effectsToAdd.add(effect);
                            else if (potion instanceof PotionBasic
                                && ((PotionBasic)potion).negativeLostEffect()) effectsToAdd.add(effect);
                        }
                        if (effectsToAdd.size() > 0 && IMaxAttack.dealMaxHealth(
                            player, target, 10, (float)effectsToAdd.size()).didSuccessfulHit()) {
                            for (PotionEffect effect : effectsToAdd) target.func_70690_d(effect);
                        }
                        player.func_70674_bp();
                    }
                    return super.func_77659_a(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "phase_dagger".into(),
            class_name: "PhaseDagger".into(),
            source_text: source.into(),
        };
        let rules = discover_phantom_blade_items(&[input]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "phase_dagger");
        assert_eq!(rules[0].range, 25.0);
        assert_eq!(rules[0].ray_tolerance, 0.3);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert_eq!(rules[0].damage_divisor, 10);
    }

    #[test]
    fn generates_registry_driven_teleport_and_effect_transfer_runtime() {
        let rules = vec![NativePhantomBladeRule {
            registry_name: "phase_dagger".into(),
            range: 25.0,
            ray_tolerance: 0.3,
            cooldown_ticks: 10,
            damage_divisor: 10,
        }];
        let java = generate_phantom_blade_ability_java("com.example", "example", &rules);
        assert!(java.contains("import net.minecraft.world.effect.MobEffect;"));
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.teleportTo(traced.getX(), traced.getY(), traced.getZ())"));
        assert!(java.contains("MobEffectCategory.HARMFUL"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage("));
        assert!(java.contains("(float)transfer.size()"));
        assert!(java.contains("traced.addEffect(new MobEffectInstance(effect))"));
        assert!(java.contains("phase_dagger"));
        assert!(java.contains("), 25D, 0.3F, 10, 10)"), "float literals must have exactly one Java suffix: {java}");
        assert!(!java.contains("0.3FF"), "generated Java must not duplicate float suffixes: {java}");
    }

    #[test]
    fn discovers_generic_long_range_player_ray_true_damage_weapon() {
        let source = r#"
            class ItemDimensionalRifle extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    Vec3d eye = player.func_174824_e(1.0F);
                    Vec3d dir = player.func_70040_Z();
                    for (EntityPlayer target : world.getPlayerList().getPlayers()) {
                        if (target != player) {
                            Vec3d delta = eye.subtract(target.func_174824_e(1.0F));
                            double lSqr = delta.lengthSquared();
                            if (!(lSqr > (double)250000.0F)) {
                                AxisAlignedBB box = target.getBoundingBox();
                                Vec3d tracePoint = eye.add(dir.scale(5.0D));
                                if (box.clip(tracePoint.x - 0.3, tracePoint.y - 0.3, tracePoint.z - 0.3)) {
                                    IMaxAttack.dealTrueDamage(player, target, player.getMaxHealth() * 2.0F);
                                }
                            }
                        }
                    }
                    return ActionResult.newResult(EnumActionResult.SUCCESS, stack);
                }
                protected int getCooldown() { return 1000; }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (!player.world.isRemote) {
                        for (EntityPlayer other : player.world.getPlayerList().getPlayers()) {
                            if (other != player) {
                                packetHandler.sendToPlayer(player, new PacketHeadHunterUpdate(other));
                            }
                        }
                    }
                }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "dimensional_rifle".into(),
            class_name: "ItemDimensionalRifle".into(),
            source_text: source.into(),
        };
        let rules = discover_right_click_true_damage_items(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name,"dimensional_rifle");
        assert_eq!(rule.max_health_multiplier,2.0);
        assert_eq!(rule.range,500.0);
        assert_eq!(rule.ray_tolerance,0.3);
        assert_eq!(rule.cooldown_ticks,20);
        assert!(rule.target_players_only);
        assert!(rule.track_players_while_held);

        let java = generate_right_click_true_damage_java("com.example","example",&rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks())"));
        assert!(java.contains("player.getEyePosition()"));
        assert!(java.contains("player.getLookAngle().scale(rule.range())"));
        assert!(java.contains("target.getBoundingBox().inflate(rule.tolerance()).clip(start, end)"));
        assert!(java.contains("selectedTarget.getMaxHealth() * rule.multiplier()"));
        assert!(java.contains("boolean trackPlayersWhileHeld"));
        let tracker = generate_headhunter_tracker_java("com.example", "example", &rules);
        assert!(tracker.contains("PositionPayload"));
        assert!(tracker.contains("PacketDistributor.sendToPlayer"));
        assert!(tracker.contains("PlayerTickEvent.Post"));
        assert!(tracker.contains("headhunter_position"));
        let client = generate_headhunter_tracker_client_java("com.example", "example", &rules);
        assert!(client.contains("RenderGuiEvent.Post"));
        assert!(client.contains("marker.name()"));
    }

    #[test]
    fn discovers_multiversal_ghost_strikes_as_living_entity_true_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "multiversal_blade".into(),
            class_name: "ItemMultiversalBlade".into(),
            source_text: r#"
                class ItemMultiversalBlade {
                    ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        CustomRayTraceResult trace = this.complexTrace(
                            world, player, 32, null, 0, 0, false, EntityLivingBase.class, 1, 0.3F);
                        if (trace != null) {
                            EntityMultiverseGhost ghost = new EntityMultiverseGhost(
                                world, trace.getResultVector());
                            ghost.setCopiedPlay(player);
                            world.spawnEntity(ghost);
                        }
                        return ActionResult.SUCCESS;
                    }
                    protected int getCooldown() { return 1000; }
                    void addTooltip(List<String> tooltip) {
                        tooltip.add("Your alternate self deals 75% Health True Damage");
                    }
                }
            "#.into(),
        };
        let rules = discover_right_click_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "multiversal_blade");
        assert!((rules[0].max_health_multiplier - 0.75).abs() < 0.001);
        assert_eq!(rules[0].range, 32.0);
        assert_eq!(rules[0].cooldown_ticks, 20);
        assert!(!rules[0].target_players_only);

        let java = generate_right_click_true_damage_java("com.example", "example", &rules);
        assert!(java.contains("LivingEntity.class, searchBounds"));
        assert!(java.contains("selectedTarget.getMaxHealth() * rule.multiplier()"));
        assert!(java.contains("boolean targetPlayersOnly"));
        assert!(java.contains("interface MultiversalGhostOwner"));
        assert!(java.contains("ghostOwner.initializeMultiversalOwner(player.getStringUUID(), player.getRandom().nextInt(3))"));
    }

    #[test]
    fn recognizes_player_health_percentage_exchange_without_item_name_checks() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "vital_exchange".to_owned(),
            class_name: "ItemVitalExchange".to_owned(),
            source_text: r#"
                class ItemVitalExchange {
                    public boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target instanceof EntityPlayer && !attacker.world.isClientSide()) {
                            int target_percentage = Math.round(
                                target.func_110143_aJ() / target.func_110138_aP() * 100.0F);
                            int attacker_percentage = Math.round(
                                attacker.func_110143_aJ() / attacker.func_110138_aP() * 100.0F);
                            target.func_70606_j(target.func_110138_aP() * attacker_percentage / 100.0F);
                            attacker.func_70606_j(attacker.func_110138_aP() * target_percentage / 100.0F);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert!(rules[0].health_exchange);
        assert!(rules[0].health_exchange_target_players_only);
        assert_eq!(rules[0].hit_return_value, Some(true));
    }

    #[test]
    fn discovers_avenger_style_true_damage_lifesteal_and_kill_reward() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:avenger".to_owned(),
            class_name: "ItemAvenger".to_owned(),
            source_text: r#"
                class ItemAvenger extends ItemSword implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        CustomDamageResult dr = IMaxAttack.dealTrueDamage(
                            attacker, target, target.getMaxHealth() * 0.5F, Arrays.asList("Aquatic")
                        );
                        float damageDealt = dr.getDamageDealt();
                        if (dr.wasTargetKilled()) {
                            this.killReward(attacker);
                        } else if (dr.didSuccessfulHit()) {
                            attacker.heal(damageDealt);
                        }
                        return true;
                    }
                    private void killReward(EntityLivingBase player) {
                        for (PotionEffect effect : player.getActivePotionEffects()) {
                            int amplifier = effect.getAmplifier() - 1;
                        }
                        player.removeAllEffects();
                        player.heal(player.getMaxHealth());
                    }
                }
            "#.to_owned(),
        };
        let rules = discover_melee_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "avenger");
        assert!((rules[0].max_health_multiplier - 0.5).abs() < 0.0001);
        assert_eq!(rules[0].damage_classes, vec!["Aquatic"]);
        assert!(rules[0].lifesteal_on_hit);
        assert!(rules[0].cleanse_negative_effects_on_kill);
        assert!(rules[0].reduce_negative_effect_amplifiers);
        assert!(rules[0].heal_to_full_on_kill);

        let java = generate_melee_true_damage_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("LivingDamageEvent.Post"));
        assert!(java.contains("event.getSource().getDirectEntity() != attacker"));
        assert!(java.contains("target.getMaxHealth() * rule.maxHealthMultiplier()"));
        assert!(java.contains("List.of(\"Aquatic\")"));
        assert!(java.contains("attacker.heal(result.getDamageDealt())"));
        assert!(java.contains("player.removeAllEffects()"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
    }

    #[test]
    fn discovers_percentage_true_damage_lifesteal_without_kill_reward() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:life_reaver".to_owned(),
            class_name: "ItemLifeReaver".to_owned(),
            source_text: r#"
                class ItemLifeReaver extends ItemSword {
                    public boolean hitEntity(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        CustomDamageResult result = IMaxAttack.dealTrueDamage(
                            attacker, target, target.getMaxHealth() / 4.0F
                        );
                        if (result.didSuccessfulHit()) attacker.heal(result.getDamageDealt());
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let rules = discover_melee_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "life_reaver");
        assert!((rules[0].max_health_multiplier - 0.25).abs() < 0.0001);
        assert!(rules[0].damage_classes.is_empty());
        assert!(rules[0].lifesteal_on_hit);
        assert!(!rules[0].heal_to_full_on_kill);
    }

    #[test]
    fn discovers_max_health_attack_from_compiled_lost_infinity_item_fixture() {
        let class_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemAbyssalCurse.class");
        assert!(class_path.is_file(), "compiled Lost Infinity item fixture must exist");
        let input = NativeHeldItemReductionInput {
            registry_name: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_text: String::new(),
        };
        let potion_dir = tempdir().unwrap();
        let potion_path = potion_dir.path().join("PotionInit.class");
        fs::write(&potion_path, compiled_potion_initializer_fixture()).unwrap();
        let class_files = BTreeMap::from([
            ("ItemAbyssalCurse".to_owned(), class_path),
            ("PotionInit".to_owned(), potion_path),
        ]);
        let rules = discover_max_health_attack_items(&[input], &class_files, &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "abyssal_curse");
        assert_eq!(rules[0].divisor, 1);
        assert_eq!(rules[0].hit_return_value, Some(true));
        assert_eq!(rules[0].post_hit_effects.len(), 1);
        assert_eq!(rules[0].post_hit_effects[0].effect_registry_name, "blood_toxin");
        assert_eq!(rules[0].post_hit_effects[0].duration_ticks, 200);
        assert!(rules[0].post_hit_effects[0].increment_existing);
        assert_eq!(rules[0].post_hit_effects[0].maximum_amplifier, Some(9));
    }

    #[test]
    fn preserves_held_item_mitigation_when_no_armor_set_is_discovered() {
        let rule = NativeHeldItemReductionRule {
            registry_name: "fractional_guard".to_owned(),
            health_threshold_fraction: Some(0.5),
            above_threshold_reduction: 0.2,
            at_or_below_threshold_reduction: 0.45,
            charge_tag: None,
            charge_maximum: 0,
            charge_per_max_health_percent: 0.0,
            charge_attack_threshold: 0,
            charge_player_target_divisor: 0,
            charge_other_target_divisor: 0,
            charge_multiplier_divisor: 0,
            true_damage_reduction: Some(0.15),
        };
        let plan = merge_held_item_reductions(None, vec![rule])
            .expect("held-item mitigation must create an equipment adapter by itself");
        assert!(plan.armor_piece_ids.is_empty());
        assert!(plan.armor_sets.is_empty());
        assert_eq!(plan.held_item_reductions.len(), 1);

        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("HELD_ITEM_RULES = List.of("));
        assert!(java.contains("fractional_guard"));
        assert!(java.contains("player.getHealth() > player.getMaxHealth() * rule.healthThreshold()"));
        assert!(java.contains("applyTrueDamage"));
        assert!(java.contains("TRUE_HELD_ITEM_RULES"));
    }


    #[test]
    fn discovers_and_generates_direct_melee_potion_effect_side_effects() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:venom_blade".into(),
            class_name: "ItemVenomBlade".into(),
            source_text: r#"
                class ItemVenomBlade extends ItemSword {
                    public boolean hitEntity(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                        return true;
                    }
                }
            "#.into(),
        }];
        let effects = BTreeMap::from([("VENOM".to_owned(), "venom".to_owned())]);
        let rules = discover_melee_potion_effect_items(&items, &effects);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "venom_blade");
        assert_eq!(rules[0].effect_registry_name, "venom");
        assert_eq!(rules[0].duration_ticks, 160);
        assert_eq!(rules[0].amplifier, 2);

        let java = generate_melee_potion_effects_java("com.example", "ported", &rules);
        assert!(java.contains("MeleePotionEffects"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"venom_blade\")"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"venom\")"));
        assert!(java.contains("new MobEffectInstance(effect, rule.durationTicks(), rule.amplifier())"));
        assert!(java.contains("LivingDamageEvent.Post"));
    }

    #[test]
    fn discovers_sword_of_reverberance_charge_and_release_generically() {
        let source = r#"
            class ItemResonantSword extends ItemSword implements IMaxAttack, IMaxReducible {
                public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    EntityPlayer player = (EntityPlayer)attacker;
                    int charge = stack.func_77978_p().func_74762_e("sword_charge");
                    if (charge >= 10) {
                        int percent_multi = Math.floorDiv(charge, 10);
                        int divBase = 10;
                        if (!(target instanceof EntityPlayer)) divBase = 30;
                        IMaxAttack.dealMaxHealth(player, target, divBase, (float)percent_multi);
                        stack.func_77978_p().func_74768_a("sword_charge", 0);
                    }
                    return false;
                }
                public float reduceMaxDamage(EntityPlayer player, boolean isMainHand, float damage, float reductionMultiplier, ItemStack stack) {
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74768_a("sword_charge", 0);
                    }
                    float newMulti = reductionMultiplier - 0.1F;
                    int chargeGained = Math.round(damage / player.func_110138_aP() * 100.0F);
                    int newChargeTotal = stack.func_77978_p().func_74762_e("sword_charge") + chargeGained;
                    if (newChargeTotal > 250) newChargeTotal = 250;
                    stack.func_77978_p().func_74768_a("sword_charge", newChargeTotal);
                    return newMulti;
                }
            }
        "#;
        let rules = discover_held_item_reductions(&[NativeHeldItemReductionInput {
            registry_name: "example:resonant_sword".into(),
            class_name: "ItemResonantSword".into(),
            source_text: source.into(),
        }]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert!((rule.above_threshold_reduction - 0.1).abs() < 0.001);
        assert_eq!(rule.charge_tag.as_deref(), Some("sword_charge"));
        assert_eq!(rule.charge_maximum, 250);
        assert!((rule.charge_per_max_health_percent - 100.0).abs() < 0.001);
        assert_eq!(rule.charge_attack_threshold, 10);
        assert_eq!(rule.charge_player_target_divisor, 10);
        assert_eq!(rule.charge_other_target_divisor, 30);
        assert_eq!(rule.charge_multiplier_divisor, 10);

        let plan = merge_held_item_reductions(None, rules).unwrap();
        let generated = generate_equipment_damage_reduction_java("com.example", "example", Some(&plan));
        assert!(generated.contains("chargeTag"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(player, target, divisor, multiplier)"));
        assert!(generated.contains("Math.floorDiv(charge, rule.chargeMultiplierDivisor())"));
        assert!(generated.contains("customData.putInt(rule.chargeTag(), updated)"));
    }

    #[test]
    fn discovers_target_and_attacker_effect_damage_rules_from_source() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion VULNERABILITY = new PotionBasic("vulnerability", false);
                static final Potion IRONHEART = new PotionBasic("ironheart", false);
                static final Potion ADRENALINE = new PotionBasic("adrenaline", false);
                static final Potion SHATTERED = new PotionBasic("shattered", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("CombatMath.java"), r#"
            class CombatMath {
                static float targetEffects(Entity attacker, EntityLivingBase target, float damage) {
                    float newDmg = damage;
                    if (target.hasEffect(PotionInit.VULNERABILITY)) {
                        int level = target.getEffect(PotionInit.VULNERABILITY).getAmplifier();
                        newDmg = damage * (1.2F + 0.2F * (float)level);
                    }
                    if (target.hasEffect(PotionInit.IRONHEART)) {
                        newDmg = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.SHATTERED)) {
                        newDmg = 0.0F;
                        int level = target.getEffect(PotionInit.SHATTERED).getAmplifier();
                        target.removeEffect(PotionInit.SHATTERED);
                        float multi = 1.0F + (float)level * 0.2F;
                        dealTrueDamage(attacker, target, damage * multi);
                    }
                    return newDmg;
                }
                static float attackerEffects(EntityLivingBase attacker, float damage) {
                    float newDmg = damage;
                    if (attacker.hasEffect(PotionInit.ADRENALINE)) {
                        int level = attacker.getEffect(PotionInit.ADRENALINE).getAmplifier();
                        newDmg = damage * (1.3F + 0.3F * (float)level);
                    }
                    return newDmg;
                }
            }
        "#).unwrap();
        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(rules.len(), 4);
        let vulnerability = rules.iter().find(|rule| rule.effect_registry_name == "vulnerability").unwrap();
        assert!(!vulnerability.applies_to_attacker);
        assert!((vulnerability.base_multiplier - 1.2).abs() < 0.00001);
        assert!((vulnerability.per_level_multiplier - 0.2).abs() < 0.00001);
        let ironheart = rules.iter().find(|rule| rule.effect_registry_name == "ironheart").unwrap();
        assert!(ironheart.deny_damage);
        let shattered = rules.iter().find(|rule| rule.effect_registry_name == "shattered").unwrap();
        assert!(shattered.deny_damage && shattered.consume_effect);
        assert!((shattered.secondary_true_damage_base.unwrap() - 1.0).abs() < 0.00001);
        assert!((shattered.secondary_true_damage_per_level.unwrap() - 0.2).abs() < 0.00001);
        let adrenaline = rules.iter().find(|rule| rule.effect_registry_name == "adrenaline").unwrap();
        assert!(adrenaline.applies_to_attacker);
        assert!((adrenaline.base_multiplier - 1.3).abs() < 0.00001);
        let java = generate_damage_policy_registry_java("com.example.ported", "ported", &rules);
        assert!(java.contains("registerTargetEffectPolicy"));
        assert!(java.contains("registerAttackerEffectPolicy"));
        assert!(java.contains("effect.getAmplifier()"));
        assert!(java.contains("removeEffect(effect.getEffect())"));
        assert!(java.contains("CombatDamage.dealTrueDamage"));
        assert!(java.contains("List.copyOf(entity.getActiveEffects())"));
        assert!(java.contains("boolean allowed = true"));
        assert!(java.contains("float currentAmount = targetDecision.amount()"));
    }

    #[test]
    fn discovers_affinity_chance_dodges_and_damage_class_gates_generically() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion AFFINITY = new PotionBasic("affinity", false);
                static final Potion PLANE_SPLIT = new PotionBasic("plane_split", false);
                static final Potion FEARED = new PotionBasic("feared", false);
                static final Potion TERRIFIED = new PotionBasic("terrified", false);
                static final Potion OTHERWORLDLY = new PotionBasic("otherworldly", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("CombatMath.java"), r#"
            class CombatMath {
                float applyEffects(Entity attacker, EntityLivingBase target, float damage, List<String> damageClass) {
                    float newDamage = damage;
                    if (target.hasEffect(PotionInit.AFFINITY)) {
                        int amp = target.getEffect(PotionInit.AFFINITY).getAmplifier();
                        newDamage = Math.max(0.0F, 0.9F - 0.1F * (float)amp);
                    }
                    if (target.hasEffect(PotionInit.PLANE_SPLIT)) {
                        int level = target.getEffect(PotionInit.PLANE_SPLIT).getAmplifier();
                        int roll = target.getRandom().nextInt(100);
                        if (roll <= 10 + 10 * level) postReducedDamage = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.FEARED) && attacker.hasEffect(PotionInit.TERRIFIED)
                            && target.getRandom().nextBoolean()) {
                        postReducedDamage = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.OTHERWORLDLY)
                            && (damageClass == null || !damageClass.contains("Darkborn"))) {
                        postReducedDamage = 0.0F;
                    }
                    return newDamage;
                }
            }
        "#).unwrap();
        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        let affinity = rules.iter().find(|rule| rule.effect_registry_name == "affinity").unwrap();
        assert!((affinity.base_multiplier - 0.9).abs() < 0.0001);
        assert!((affinity.per_level_multiplier + 0.1).abs() < 0.0001);
        assert_eq!(affinity.minimum_multiplier, Some(0.0));
        assert!(affinity.absolute_amount);

        let plane_split = rules.iter().find(|rule| rule.effect_registry_name == "plane_split").unwrap();
        assert!((plane_split.random_block_chance.unwrap() - 11.0).abs() < 0.0001);
        assert!((plane_split.random_block_per_level.unwrap() - 10.0).abs() < 0.0001);

        let feared = rules.iter().find(|rule| rule.effect_registry_name == "feared").unwrap();
        assert_eq!(feared.random_block_chance, Some(50.0));
        assert_eq!(feared.required_attacker_effect.as_deref(), Some("terrified"));

        let otherworldly = rules.iter().find(|rule| rule.effect_registry_name == "otherworldly").unwrap();
        assert!(otherworldly.deny_damage);
        assert_eq!(otherworldly.required_damage_class.as_deref(), Some("Darkborn"));

        let java = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(java.contains("context.target().getRandom().nextFloat()"));
        assert!(java.contains("DamageDecision.replace(context, Math.max(0.0F, 0.9F - 0.1F * (effect.getAmplifier() + 0.0F)))"));
        assert!(java.contains("livingAttacker.hasEffect(prerequisite.get())"));
        assert!(java.contains("context.classifications().contains(\"Darkborn\")"));
    }

    #[test]
    fn keeps_potion_true_and_max_health_effects_in_their_original_pipelines() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion AFFINITY = new PotionBasic("affinity", false);
                static final Potion PROTECTED = new PotionBasic("protected", false);
                static final Potion VULNERABILITY = new PotionBasic("vulnerability", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("Combat.java"), r#"
            class Combat {
                float dealPotionDamage(EntityLivingBase target, float damage) {
                    float newDamage = damage;
                    if (target.hasEffect(PotionInit.AFFINITY)) {
                        int amp = target.getEffect(PotionInit.AFFINITY).getAmplifier();
                        newDamage = Math.max(0.0F, 0.9F - 0.1F * (float)amp);
                    }
                    return newDamage;
                }
                float dealTrueDamage(Entity attacker, EntityLivingBase target, float damage) {
                    float postReducedDamage = damage;
                    if (target.hasEffect(PotionInit.PROTECTED)) {
                        postReducedDamage = 0.0F;
                    }
                    return postReducedDamage;
                }
                float performTargetPotionChecks(Entity attacker, EntityLivingBase target, float damage) {
                    float newDmg = damage;
                    if (target.hasEffect(PotionInit.VULNERABILITY)) {
                        int level = target.getEffect(PotionInit.VULNERABILITY).getAmplifier();
                        newDmg = damage * (1.2F + 0.2F * (float)level);
                    }
                    return newDmg;
                }
            }
        "#).unwrap();

        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        let affinity = rules.iter().find(|rule| rule.effect_registry_name == "affinity").unwrap();
        let protected = rules.iter().find(|rule| rule.effect_registry_name == "protected").unwrap();
        let vulnerability = rules.iter().find(|rule| rule.effect_registry_name == "vulnerability").unwrap();
        assert_eq!(affinity.damage_channel, "potion_damage");
        assert_eq!(protected.damage_channel, "true_damage");
        assert_eq!(vulnerability.damage_channel, "max_health_damage");

        let policies = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(policies.contains(r#"if (!"potion_damage".equals(context.damageType()))"#));
        assert!(policies.contains(r#"if (!"true_damage".equals(context.damageType()))"#));
        assert!(policies.contains(r#"if (!"max_health_damage".equals(context.damageType()))"#));
        assert!(policies.contains("evaluatePotionEffects"));
    }

    #[test]
    fn discovers_sword_of_selection_style_name_group_cycle_and_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "sword_of_selection".into(),
            class_name: "ItemSwordOfSelection".into(),
            source_text: r#"
                class ItemSwordOfSelection {
                    private static Pattern pattern_ah = Pattern.compile("[a-h]");
                    private static Pattern pattern_io = Pattern.compile("[i-o]");
                    private static Pattern pattern_pz = Pattern.compile("[p-z]");
                    private static Pattern pattern_09 = Pattern.compile("[0-9]");
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!stack.hasTagCompound()) {
                            stack.func_77982_d(new NBTTagCompound());
                            stack.func_77978_p().func_74757_a("cycling_style", true);
                            stack.func_77978_p().func_74768_a("characters_data", 0);
                        } else {
                            stack.func_77978_p().func_74757_a("cycling_style", !stack.func_77978_p().func_74767_n("cycling_style"));
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty() && this.regexMatch(stack.getTagCompound().getInteger("characters_data"), hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(attacker, target, 2, 3.0F);
                        }
                        return true;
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
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        if (stack.getTagCompound().hasKey("cycling_style") && player.ticksExisted % 5 == 0 && stack.getTagCompound().getBoolean("cycling_style")) {
                            int data = stack.getTagCompound().getInteger("characters_data");
                            if (data < 3) ++data; else data = 0;
                            stack.getTagCompound().setInteger("characters_data", data);
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_name_selection_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sword_of_selection");
        assert_eq!(rule.group_tag, "characters_data");
        assert_eq!(rule.cycling_tag, "cycling_style");
        assert_eq!(rule.cycle_interval_ticks, 5);
        assert_eq!(rule.damage_divisor, 2);
        assert_eq!(rule.damage_multiplier, 3.0);
        assert_eq!(rule.group_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);

        let java = generate_name_selection_ability_java("com.example", "example", &rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(!java.contains("PlayerTickEvent.Post"));
        assert!(java.contains("ServerTickEvent.Post"));
        assert!(java.contains("player.tickCount % rule.interval() != 0"));
        assert!(java.contains("int selected = Math.floorMod(data.getInt(rule.groupTag()) + 1, rule.patterns().size())"));
        assert!(java.contains("if (!data.getBoolean(rule.cyclingTag())) return;"));
        assert!(java.contains("new CustomModelData(selected)"));
        // Attack filtering/damage is emitted by the max-health item adapter;
        // this listener owns only the mode toggle and five-tick cycling.
        assert!(!java.contains("AttackEntityEvent"));

        let mut multiple_rules = rules.clone();
        let mut second_rule = rule.clone();
        second_rule.registry_name = "sniper_of_selection".to_owned();
        multiple_rules.push(second_rule);
        let multiple_java = generate_name_selection_ability_java(
            "com.example", "example", &multiple_rules
        );
        assert!(multiple_java.contains("),\n        new Rule("));
        assert!(!multiple_java.contains("),\\n        new Rule("));
    }

    #[test]
    fn discovers_mode_switch_melee_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:bladesofduality".into(),
            class_name: "ItemBladesOfDuality".into(),
            source_text: r#"
                class ItemBladesOfDuality {
                    boolean hit(ItemStack heldStack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(heldStack)) {
                            if (target.field_70163_u > (double)100.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 1);
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            target.field_70181_x = (double)4.0F;
                            attacker.field_70181_x = (double)4.0F;
                        }
                        this.toggleMode(heldStack);
                        return true;
                    }
                    private void toggleMode(ItemStack modeStack) {
                        this.setMode(modeStack, !this.isMode(modeStack));
                    }
                    private void setMode(ItemStack itemIn, boolean enabled) {
                        itemIn.func_77978_p().func_74757_a("mode", enabled);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.func_77978_p().func_74767_n("mode");
                    }
                }
            "#.into(),
        };

        let rules = discover_mode_switch_melee_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "bladesofduality");
        assert_eq!(rule.mode_tag, "mode");
        assert_eq!(rule.max_health_divisor, 1);
        assert_eq!(rule.launch_velocity_y, 4.0);
        assert!(rule.launch_attacker);

        let java = generate_mode_switch_melee_java("com.example", "lostinfinity", &rules);
        // Both player and direct target use the shared synchronized launch helper.
        assert!(java.contains("if (rule.launchAttacker()) launch(player, rule.launchY());"));
        assert!(java.contains("launch(directTarget, rule.launchY());"));
        assert!(java.contains("entity.setDeltaMovement(0.0D, velocityY, 0.0D);"));
        assert!(java.contains("serverPlayer.connection.send(new ClientboundSetEntityMotionPacket(serverPlayer))"));
        assert!(java.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"bladesofduality\")"));
    }

    #[test]
    fn discovers_right_click_mode_gates_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:venom_ray".into(),
            class_name: "ItemVenomRay".into(),
            source_text: r#"
                class ItemVenomRay {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack heldStack = playerIn.getHeldItem(handIn);
                        if (this.isMode(heldStack)) {
                            CustomRayTraceResult result = this.entityTrace(
                                worldIn, playerIn, 45, EntityLivingBase.class);
                            if (result != null && result.getResultEntity() instanceof EntityLivingBase) {
                                EntityLivingBase hitEntity = (EntityLivingBase)result.getResultEntity();
                                IMaxAttack.dealMaxHealth(playerIn, hitEntity, 10);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.getTagCompound().getBoolean("mode");
                    }
                }
            "#.into(),
        };
        let rule = source_right_click_max_health_rule(&item, &BTreeMap::new()).unwrap();
        assert_eq!(rule.registry_name, "venom_ray");
        assert_eq!(rule.required_stack_boolean_tag.as_deref(), Some("mode"));
        assert_eq!(rule.required_stack_boolean_value, Some(true));
        assert_eq!(rule.divisor, 10);
    }

    #[test]
    fn discovers_mode_update_helpers_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:mode_blade".into(),
            class_name: "ItemModeBlade".into(),
            source_text: r#"
                class ItemModeBlade {
                    boolean func_77644_a(ItemStack heldStack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(heldStack)) {
                            IMaxAttack.dealMaxHealth(attacker, target, 5);
                        }
                        return true;
                    }
                    public void modeUpdate(ItemStack heldStack) {
                        this.toggleMode(heldStack);
                    }
                    private void toggleMode(ItemStack modeStack) {
                        this.setMode(modeStack, !this.isMode(modeStack));
                    }
                    private void setMode(ItemStack itemIn, boolean enabled) {
                        itemIn.getTagCompound().setBoolean("mode", enabled);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.getTagCompound().getBoolean("mode");
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("mode"));
    }

    #[test]
    fn discovers_duality_and_convergence_style_mode_switch_melee() {
        let duality = NativeHeldItemReductionInput {
            registry_name: "blade_of_duality".into(),
            class_name: "ItemBladesOfDuality".into(),
            source_text: r#"
                class ItemBladesOfDuality {
                    boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(stack)) {
                            if (target.field_70163_u > (double)100.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 1);
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            target.field_70181_x = (double)4.0F;
                            attacker.field_70181_x = (double)4.0F;
                        }
                        this.toggleMode(stack);
                        return true;
                    }
                    private void toggleMode(ItemStack stack) { this.setMode(stack, !this.isMode(stack)); }
                    private void setMode(ItemStack stack, boolean flag) { stack.func_77978_p().func_74757_a("mode", flag); }
                    private boolean isMode(ItemStack stack) { return stack.func_77978_p().func_74767_n("mode"); }
                }
            "#.into(),
        };
        let convergence = NativeHeldItemReductionInput {
            registry_name: "blade_of_convergence".into(),
            class_name: "ItemBladesOfConvergence".into(),
            source_text: r#"
                class ItemBladesOfConvergence {
                    boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(stack)) {
                            for (EntityLivingBase nearPl : attacker.getEntitiesWithinAABB(
                                attacker.func_174813_aQ().func_72314_b((double)15.0F,(double)15.0F,(double)15.0F))) {
                                if (nearPl.field_70163_u > (double)100.0F) {
                                    IMaxAttack.dealMaxHealth(attacker, nearPl, 1);
                                }
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            attacker.field_70181_x = (double)4.0F;
                            for (EntityLivingBase nearPl : attacker.getEntitiesWithinAABB(
                                attacker.func_174813_aQ().func_72314_b(15.0D,15.0D,15.0D))) {
                                nearPl.field_70181_x = (double)4.0F;
                            }
                        }
                        this.toggleMode(stack);
                        return true;
                    }
                    private void toggleMode(ItemStack stack) { this.setMode(stack, !this.isMode(stack)); }
                    private void setMode(ItemStack stack, boolean flag) { stack.func_77978_p().func_74757_a("mode", flag); }
                    private boolean isMode(ItemStack stack) { return stack.func_77978_p().func_74767_n("mode"); }
                }
            "#.into(),
        };
        let rules = discover_mode_switch_melee_items(&[duality, convergence]);
        assert_eq!(rules.len(), 2);
        let duality = rules.iter().find(|rule| rule.registry_name == "blade_of_duality").unwrap();
        assert_eq!(duality.mode_tag, "mode");
        assert_eq!(duality.max_health_divisor, 1);
        assert_eq!(duality.target_y_min, Some(100.0));
        assert_eq!(duality.area_radius, None);
        assert_eq!(duality.launch_velocity_y, 4.0);
        assert_eq!(duality.launch_area_radius, None);
        assert!(duality.launch_attacker);

        let convergence = rules.iter().find(|rule| rule.registry_name == "blade_of_convergence").unwrap();
        assert_eq!(convergence.area_radius, Some(15.0));
        assert_eq!(convergence.launch_area_radius, Some(15.0));
        assert_eq!(convergence.target_y_min, Some(100.0));
    }

    #[test]
    fn generates_registry_driven_duality_mode_switch_runtime() {
        let java = generate_mode_switch_melee_java("com.example", "example", &[
            NativeModeSwitchMeleeRule {
                registry_name: "blade_of_convergence".into(),
                mode_tag: "mode".into(),
                max_health_divisor: 1,
                target_y_min: Some(100.0),
                area_radius: Some(15.0),
                launch_velocity_y: 4.0,
                launch_area_radius: Some(15.0),
                launch_attacker: true,
            }
        ]);
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("LivingKnockBackEvent"));
        assert!(java.contains("preserveLaunchThroughVanillaKnockback"));
        assert!(java.contains("PENDING_LAUNCHES.put(directTarget.getUUID(), rule.launchY())"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("ClientboundSetEntityMotionPacket(serverPlayer)"));
        assert!(java.contains("ServerTickEvent.Post"));
        assert!(java.contains("candidate.getY() > rule.targetYMin()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), 1.0F)"));
        assert!(java.contains("launch(directTarget, rule.launchY())"));
        assert!(java.contains("tag.putBoolean(rule.modeTag(), nextMode)"));
        assert!(java.contains("candidate != player && candidate != directTarget"));
        assert!(java.contains("new CustomModelData(nextMode ? 1 : 0)"));
    }

    #[test]
    fn generates_registry_driven_potion_scaled_chain_ray_runtime() {
        let rules = vec![NativeRightClickMaxHealthRule {
            registry_name: "chain_of_venoms".into(),
            divisor: 10,
            damage_multiplier: 1.0,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: 45.0,
            cooldown_ticks: 6,
            target_effect_count_multiplier: true,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 4,
            chain_radius: 10.0,
            require_not_sneaking: true,
            require_block_target: false,
            require_bar_hidden: false,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: None,
            name_prefix_patterns: Vec::new(),
            target_lives_to_remove: None,
        }];
        let java = generate_right_click_max_health_java("com.example", "example", &rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.getLookAngle().scale(rule.range())"));
        assert!(java.contains("for (int step = 0; step < rule.chainExtraTargets(); step++)"));
        assert!(java.contains("from.getBoundingBox().inflate(rule.chainRadius())"));
        assert!(java.contains("rule.requireBlockTarget()"));
        assert!(java.contains("ClipContext.Fluid.ANY"));
        assert!(java.contains("new AABB(blockHit.getBlockPos()).inflate(rule.areaRadius())"));
        assert!(java.contains("player.getCooldowns().isOnCooldown(stack.getItem())") && java.contains("stack.getItem().isBarVisible(stack)"));
        assert!(java.contains("target.getActiveEffects().size()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), multiplier)"));
        assert!(java.contains("chain_of_venoms"));
    }

    #[test]
    fn discovers_effect_level_scaled_ray_weapon_and_successful_stack_growth() {
        let source = r#"
            class ArcZapper {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    CustomRayTraceResult result = this.entityTrace(worldIn, playerIn, 45, EntityLivingBase.class);
                    if (result != null && result.getResultEntity() != null) {
                        EntityLivingBase hit_entity = (EntityLivingBase)result.getResultEntity();
                        int level = 1;
                        if (hit_entity.func_70644_a(PotionInit.SHOCKED)) {
                            level = hit_entity.func_70660_b(PotionInit.SHOCKED).func_76458_c() + 1;
                        }
                        if (IMaxAttack.dealMaxHealth(playerIn, hit_entity, 10, (float)level).didSuccessfulHit()) {
                            hit_entity.func_70690_d(new PotionEffect(PotionInit.SHOCKED, 80, level));
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 100; }
            }
        "#;
        let item = NativeHeldItemReductionInput {
            registry_name: "lis:arc_zapper".into(),
            class_name: "ItemArcZapper".into(),
            source_text: source.into(),
        };
        let effects = BTreeMap::from([
            ("SHOCKED".to_owned(), "shocked".to_owned()),
        ]);
        let rule = source_right_click_max_health_rule(&item, &effects).unwrap();
        assert_eq!(rule.registry_name, "arc_zapper");
        assert_eq!(rule.divisor, 10);
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.cooldown_ticks, 2);
        assert_eq!(rule.target_effect.as_deref(), Some("shocked"));
        assert_eq!(rule.effect_level_offset, Some(1));
        assert_eq!(rule.effect_base_level, Some(1));
        assert_eq!(rule.apply_target_effect_duration, Some(80));
        assert!(rule.apply_effect_level_from_multiplier);

        let java = generate_right_click_max_health_java("com.example", "lis", &[rule]);
        assert!(java.contains("target.getEffect(effectHolder.get())"));
        assert!(java.contains("activeEffect.getAmplifier() + rule.effectLevelOffset()"));
        assert!(java.contains("new net.minecraft.world.effect.MobEffectInstance("));
        assert!(java.contains("applyTargetEffectDuration() > 0"));
        assert!(java.contains("arc_zapper"));
    }

    #[test]
    fn discovers_block_aimed_area_max_health_weapon() {
        let source = r#"
            class AreaStaff {
                ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.getHeldItem(handIn);
                    if (!this.showDurabilityBar(stack)) {
                        RayTraceResult hit = this.func_77621_a(worldIn, playerIn, true);
                        if (hit == null || hit.typeOfHit != Type.BLOCK) return ActionResult.PASS;
                        BlockPos result = hit.getBlockPos();
                        AxisAlignedBB area = new AxisAlignedBB(
                            result.func_177982_a(-5, -5, -5), result.func_177982_a(5, 5, 5));
                        for (EntityLivingBase target : worldIn.getEntitiesWithinAABB(
                            EntityLivingBase.class, area)) {
                            IMaxAttack.dealMaxHealth(playerIn, target, 8);
                        }
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected RayTraceResult func_77621_a(World worldIn, EntityPlayer playerIn, boolean useLiquids) {
                    double distance = (double)40.0F;
                    Vec3d end = playerIn.getLook(1.0F).scale(distance);
                    return worldIn.rayTraceBlocks(start, end, useLiquids, !useLiquids, false);
                }
                public boolean showDurabilityBar(ItemStack stack) {
                    long maxDelay = TimeUnit.SECONDS.toMillis(3L);
                    return System.currentTimeMillis() - stack.getTagCompound().getLong("lastUse") <= maxDelay;
                }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "moonglow_wand".into(),
            class_name: "AreaStaff".into(),
            source_text: source.into(),
        };
        let rules = discover_right_click_max_health_items(&[input]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "moonglow_wand");
        assert_eq!(rules[0].divisor, 8);
        assert_eq!(rules[0].range, 40.0);
        assert_eq!(rules[0].cooldown_ticks, 60);
        assert!(rules[0].require_block_target);
        assert_eq!(rules[0].area_radius, 5.0);
    }

    #[test]
    fn generates_shift_right_click_mode_toggle_for_item_nbt_flag() {
        let mut rule = NativeMaxHealthAttackItemRule {
            registry_name: "cane_of_venoms".into(),
            divisor: 5,
            multiplier: 1.0,
            hit_return_value: Some(true),
            post_hit_effects: Vec::new(),
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier: true,
            required_stack_boolean_tag: Some("bane_mode".into()),
            mode_toggle_tag: Some("bane_mode".into()),
            lifesteal_on_hit: false,
            cooldown_true_damage: None,
        };
        let java = generate_item_mode_toggle_java("com.example", "example", &[rule.clone()]);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(java.contains("boolean nextMode = !tag.getBoolean(rule.tag())"));
        assert!(java.contains("tag.putBoolean(rule.tag(), nextMode)"));
        assert!(java.contains("CustomData.of(tag)"));
        assert!(java.contains("cane_of_venoms"));
        rule.mode_toggle_tag = None;
        let empty = generate_item_mode_toggle_java("com.example", "example", &[rule]);
        assert!(empty.contains("No source-backed item mode toggles"));
    }

    #[test]
    fn generates_full_set_armor_aura_tick_handler() {
        let mut plan = NativeEquipmentReductionPlan::default();
        plan.armor_set_auras.push(NativeArmorSetAuraRule {
            registry_names: vec![
                "drain_helmet".into(), "drain_chest".into(), "drain_legs".into(), "drain_boots".into()
            ],
            interval_ticks: 10,
            radius_x: 4.0, radius_y: 4.0, radius_z: 4.0,
            target_players_only: true,
            damage_divisor_above_threshold: 20,
            damage_divisor_below_threshold: None,
            health_threshold_fraction: None,
            heal_per_target_above_fraction: 0.02,
            heal_per_target_below_fraction: None,
            heal_cap_above_fraction: 0.1,
            heal_cap_below_fraction: None,
        });
        let java = generate_equipment_damage_reduction_java("com.example", "example", Some(&plan));
        assert!(java.contains("@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)"));
        assert!(java.contains("PlayerTickEvent.Post"));
        assert!(java.contains("worn.containsAll(rule.pieces())"));
        assert!(java.contains("player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("getEntitiesOfClass(Player.class"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, divisor, 1.0F)"));
        assert!(java.contains("drained * player.getMaxHealth() * perTarget"));
    }

    #[test]
    fn generates_separate_fixed_and_max_health_apis() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("dealMaxHealthDamage"));
        assert!(java.contains("target.getMaxHealth() / (double)divisor"));
        assert!(java.contains("dealTrueDamage"));
        assert!(java.contains("EquipmentDamageReduction.apply(target, amount, result)"));
        let reduction = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", None
        );
        assert!(reduction.contains("return apply(target, result == null ? null : result.getAttacker(), damage, result);"));
        assert!(java.contains("if (!result.wasHitValid()) return result;"));
        assert!(java.contains("dealTrueDamage(new DamageResult(attacker, target, amount, damageClasses)"));
        assert!(java.contains("new DamageSource(type, attacker, attacker)"));
        let result = generate_damage_result_java("com.example.ported");
        assert!(result.contains("getInitialTargetHealth"));
        assert!(result.contains("getTargetEndHealth"));
        assert!(result.contains("damageClassifications"));
        assert!(java.contains("DamagePolicyRegistry.evaluate"));
        assert!(java.contains("DamagePolicyRegistry.evaluatePotionEffects"));
        let policies = generate_damage_policy_registry_java("com.example.ported", "ported", &[]);
        assert!(policies.contains("DamageDecision scale(DamageContext context, float multiplier)"));
        assert!(policies.contains("totalReduction += decision.reductionAmount()"));
        assert!(java.contains("result.addReduction(decision.reductionAmount())"));
        assert!(java.contains("result.addAmplification(decision.amplificationAmount())"));
        assert!(policies.contains("registerGlobalPolicy"));
        assert!(policies.contains("registerDamageTypePolicy"));
        assert!(policies.contains("registerAttackerPolicy"));
        assert!(policies.contains("registerAttackerEffectPolicy"));
        assert!(policies.contains("registerEntityPolicy"));
        assert!(policies.contains("registerTargetEffectPolicy"));
        assert!(policies.contains("applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context)"));
        assert!(policies.contains("instance.getEffect().unwrapKey()"));
        assert!(policies.contains("registerAttackerBiomePolicy"));
        assert!(policies.contains("registerBiomeDamageClasses"));
        assert!(policies.contains("Collections.disjoint"));
        assert!(result.contains("before - after"));
        assert!(result.contains("Math.min(appliedAmount, before)"));
        assert!(java.contains("result.finish(before, target.getHealth(), accepted, amount);"));
        assert!(result.contains("consumedLife"));
        assert!(result.contains("targetLifeTaken = consumedLife"));
        assert!(result.contains("targetKilled = before > 0.0F && after <= 0.0F;"));
    }

    #[test]
    fn recovers_generic_mining_bonus_drops_from_harvest_events() {
        let dir = tempdir().unwrap();
        let source = r#"
            class HarvestHooks {
                void onHarvestBlock(BlockEvent.HarvestDropsEvent event) {
                    if (event.getState().func_177230_c() == Blocks.field_150482_ag) {
                        Item held = player.getHeldItem();
                        if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(25) == 1) {
                            event.getDrops().add(new ItemStack(ItemInit.celestialDiamond));
                        }
                    } else if (event.getState().func_177230_c() == Blocks.field_150412_bA) {
                        if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(15) == 1) {
                            event.getDrops().add(new ItemStack(ItemInit.celestialEmerald));
                        }
                    } else if (event.getState().func_177230_c() != Blocks.field_150450_ax
                            && event.getState().func_177230_c() != Blocks.field_150439_ay) {
                        if (event.getState().func_177230_c() == Blocks.field_150449_bY) {
                            if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(35) == 1) {
                                event.getDrops().add(new ItemStack(ItemInit.celestialQuartz));
                            }
                        } else if (event.getState().func_177230_c() == Blocks.field_150366_p) {
                            if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(25) == 1) {
                                event.getDrops().add(new ItemStack(ItemInit.celestialIron));
                            }
                        }
                    } else if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(35) == 1) {
                        event.getDrops().add(new ItemStack(ItemInit.celestialRedstone));
                    }
                }
            }
        "#;
        fs::write(dir.path().join("HarvestHooks.java"), source).unwrap();
        let registered_items = vec![
            NativeHeldItemReductionInput { registry_name: "lostinfinity:celestial_miners_pickaxe".into(), class_name: "ItemCelestialMinersPickaxe".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_diamond".into(), class_name: "ItemCelestialDiamond".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_emerald".into(), class_name: "ItemCelestialEmerald".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_quartz".into(), class_name: "ItemCelestialQuartz".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_iron".into(), class_name: "ItemCelestialIron".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_redstone".into(), class_name: "ItemCelestialRedstone".into(), source_text: String::new() },
        ];
        let rules = discover_mining_bonus_drops(&[dir.path().to_path_buf()], &registered_items);
        assert_eq!(rules.len(), 5);
        let lookup = |id: &str| rules.iter().find(|rule| rule.drop_registry_name == id).unwrap();
        assert_eq!(lookup("celestial_diamond").block_registry_names, vec!["minecraft:diamond_ore"]);
        assert_eq!(lookup("celestial_diamond").chance_denominator, 25);
        assert_eq!(lookup("celestial_emerald").block_registry_names, vec!["minecraft:emerald_ore"]);
        assert_eq!(lookup("celestial_emerald").chance_denominator, 15);
        assert_eq!(lookup("celestial_quartz").block_registry_names, vec!["minecraft:nether_quartz_ore"]);
        assert_eq!(lookup("celestial_iron").block_registry_names, vec!["minecraft:iron_ore"]);
        assert_eq!(lookup("celestial_redstone").block_registry_names, vec!["minecraft:redstone_ore"]);
        assert_eq!(lookup("celestial_redstone").chance_denominator, 35);

        let java = generate_mining_bonus_drop_events_java("com.example", "example", &rules);
        assert!(java.contains("BlockDropsEvent"));
        assert!(java.contains("BuiltInRegistries.ITEM.getKey(event.getTool().getItem())"));
        assert!(java.contains("BuiltInRegistries.BLOCK.getKey(event.getState().getBlock())"));
        assert!(java.contains("new ItemEntity(event.getLevel()"));
        assert!(java.contains("event.getLevel().getRandom().nextInt(35) == 1"));
        assert!(java.contains("ModItems.ITEM_CELESTIAL_DIAMOND.get()"));
    }


    #[test]
    fn extracts_color_specific_tooltip_damage_thresholds_for_right_click_weapons() {
        let source = r#"
            class ItemGalaxyWand {
                private String wep = "";
                ItemGalaxyWand(String regName) { this.wep = regName; }
                void tooltip(List<String> tooltip) {
                    switch (this.wep) {
                        case "moonglow_wand":
                            tooltip.add("While Above 80% Life:");
                            tooltip.add("Deal 15% Max Health Damage");
                            break;
                        case "novacron_wand":
                            tooltip.add("To Targets Below 50% Health:");
                            tooltip.add("Deal 10% Max Health Damage");
                            break;
                        case "aurorus_wand":
                            tooltip.add("To Targets Above 50% Health:");
                            tooltip.add("Deal 10% Max Health Damage");
                            break;
                        case "starfire_wand":
                            tooltip.add("While Below 20% Life:");
                            tooltip.add("Deal 20% Max Health Damage");
                    }
                }
            }
        "#;
        let variants = [
            ("moonglow_wand", 15.0, Some(0.8), None, None, None),
            ("novacron_wand", 10.0, None, None, None, Some(0.5)),
            ("aurorus_wand", 10.0, None, None, Some(0.5), None),
            ("starfire_wand", 20.0, None, Some(0.2), None, None),
        ];
        for (id, percent, attacker_min, attacker_max, target_min, target_max) in variants {
            let filtered = crate::native_lore::filter_legacy_registry_variant(source, id).unwrap();
            let (damage, conditions) = source_tooltip_max_health_attack_profile(&filtered).unwrap();
            assert_eq!(damage, percent);
            assert_eq!(conditions.attacker_health_min_fraction, attacker_min);
            assert_eq!(conditions.attacker_health_max_fraction, attacker_max);
            assert_eq!(conditions.target_health_min_fraction, target_min);
            assert_eq!(conditions.target_health_max_fraction, target_max);
        }
    }


    #[test]
    fn discovers_vitalitus_style_health_exchange_from_actual_hit_hook_shape() {
        let item = NativeHeldItemReductionInput {
            registry_name: "vitalitus".into(),
            class_name: "ItemVitalitus".into(),
            source_text: r#"
                class ItemVitalitus {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target instanceof EntityPlayer && !attacker.world.isRemote) {
                            int target_percentage = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F);
                            int attacker_percentage = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F);
                            target.setHealth(target.getMaxHealth() * (float)attacker_percentage / 100.0F);
                            attacker.setHealth(attacker.getMaxHealth() * (float)target_percentage / 100.0F);
                        }
                        return true;
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert!(rules[0].health_exchange);
        assert!(rules[0].health_exchange_target_players_only);
    }

    #[test]
    fn discovers_bane_mode_potion_scaled_melee_hit_and_toggle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isBaneMode(stack)) {
                            int potion_count = target.getActiveEffects().size();
                            if (potion_count > 0) IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                        }
                        return true;
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.getTagCompound().getBoolean("bane_mode");
                    }
                    private void setBaneMode(ItemStack stack, boolean mode) {
                        stack.func_77978_p().func_74757_a("bane_mode", mode);
                    }
                    private void toggleBaneMode(ItemStack stack) {
                        this.setBaneMode(stack, !this.isBaneMode(stack));
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        this.toggleBaneMode(stack);
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 5);
        assert!(rules[0].target_effect_count_multiplier);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("bane_mode"));
    }

    #[test]
    fn generates_generic_melee_health_exchange_and_potion_scaled_damage_runtime() {
        let rules = vec![
            NativeMaxHealthAttackItemRule {
                registry_name: "vitalitus".into(),
                divisor: 1,
                multiplier: 0.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: true,
                health_exchange_target_players_only: true,
                target_effect_count_multiplier: false,
                required_stack_boolean_tag: None,
                mode_toggle_tag: None,
                lifesteal_on_hit: false,
                cooldown_true_damage: None,
            },
            NativeMaxHealthAttackItemRule {
                registry_name: "cane_of_venoms".into(),
                divisor: 5,
                multiplier: 1.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: false,
                health_exchange_target_players_only: false,
                target_effect_count_multiplier: true,
                required_stack_boolean_tag: Some("bane_mode".into()),
                lifesteal_on_hit: false,
                mode_toggle_tag: Some("bane_mode".into()),
                cooldown_true_damage: None,
            },
        ];
        let java = generate_melee_max_health_ability_java("com.example", "example", &rules);
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("attackerPercent = Math.round"));
        assert!(java.contains("target.setHealth(target.getMaxHealth() * attackerPercent / 100.0F)"));
        assert!(java.contains("attacker.setHealth(attacker.getMaxHealth() * targetPercent / 100.0F)"));
        assert!(java.contains("target.getActiveEffects().size()"));
        assert!(java.contains("rule.requiredStackBooleanTag()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
        assert!(java.contains("vitalitus"));
        assert!(java.contains("cane_of_venoms"));
    }


    #[test]
    fn discovers_rapier_of_revenge_cooldown_gated_true_damage_branch() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:rapier_of_revenge".into(),
            class_name: "ItemRapierOfRevenge".into(),
            source_text: r#"
                class ItemRapierOfRevenge {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (!this.isRevengeMode(attacker.getMainHandItem())) {
                            IMaxAttack.dealMaxHealth(attacker, target, 5, 4.0F);
                        } else {
                            IMaxAttack.dealTrueDamage(attacker, target, target.getMaxHealth() * 0.8F);
                        }
                        return true;
                    }
                    boolean isRevengeMode(ItemStack stack) {
                        long lastUse = stack.getTagCompound().getLong("lastUse");
                        long maxDelay = (long)(this.getCooldown() / 3);
                        return System.currentTimeMillis() - lastUse <= maxDelay;
                    }
                    protected int getCooldown() { return 33000; }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        let branch = rules[0].cooldown_true_damage.as_ref().unwrap();
        assert_eq!(branch.last_use_tag, "lastUse");
        assert_eq!(branch.window_millis, 11_000);
        assert!((branch.multiplier - 0.8).abs() < 0.0001);

        let java = generate_melee_max_health_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("rule.cooldownTrueDamageWindowMillis() > 0L"));
        assert!(java.contains("System.currentTimeMillis() - lastUse"));
        assert!(java.contains("target.getMaxHealth() * rule.cooldownTrueDamageMultiplier()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
    }

    #[test]
    fn discovers_cane_of_venoms_right_click_mode_and_potion_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack) && !this.isBaneMode(stack)) {
                            if (!worldIn.field_72995_K) {
                                CustomRayTraceResult result = this.standardFXTrace(
                                    worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL,
                                    EntityLivingBase.class);
                                if (result != null && result.getResultEntity() != null) {
                                    EntityLivingBase target = (EntityLivingBase)result.getResultEntity();
                                    int potion_count = target.func_70651_bq().size();
                                    if (potion_count > 0) {
                                        IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                                    }
                                }
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private boolean isBaneMode(ItemStack heldStack) {
                        return heldStack.func_77978_p().func_74767_n("bane_mode");
                    }
                    private void setBaneMode(ItemStack modeStack, boolean enabled) {
                        modeStack.func_77978_p().func_74757_a("bane_mode", enabled);
                    }
                    private void toggleBaneMode(ItemStack selectedStack) {
                        this.setBaneMode(selectedStack, !this.isBaneMode(selectedStack));
                    }
                    public void modeUpdate(ItemStack updateStack, EntityPlayer player) {
                        this.toggleBaneMode(updateStack);
                    }
                    protected int getCooldown() { return 100; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items_with_effects(&[item], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "cane_of_venoms");
        assert_eq!(rule.divisor, 10);
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.cooldown_ticks, 2);
        assert_eq!(rule.required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rule.required_stack_boolean_value, Some(false));
        assert!(!rule.require_not_sneaking);
        assert!(rule.require_bar_hidden);
    }

    #[test]
    fn discovers_chain_of_venoms_right_click_chain_and_damage_profile() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:chain_of_venoms".into(),
            class_name: "ItemChainOfVenoms".into(),
            source_text: r#"
                class ItemChainOfVenoms {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack) && !playerIn.func_70093_af()) {
                            CustomRayTraceResult trace = this.standardFXTrace(
                                worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL,
                                EntityLivingBase.class);
                            if (trace != null && trace.getResultEntity() != null) {
                                EntityLivingBase target = (EntityLivingBase)trace.getResultEntity();
                                ArrayList<EntityLivingBase> hits = this.findChainEnemies(target, playerIn, worldIn);
                                this.renderChains(worldIn, this.createChainRender(worldIn, playerIn, hits));
                                this.dealChainDamage(playerIn, hits);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private ArrayList<EntityLivingBase> findChainEnemies(EntityLivingBase target,
                        EntityPlayer playerIn, World worldIn) {
                        ArrayList<EntityLivingBase> entitiesHit = new ArrayList();
                        ArrayList<EntityLivingBase> entitiesVisited = new ArrayList();
                        entitiesVisited.add(playerIn);
                        entitiesVisited.add(target);
                        entitiesHit.add(target);
                        for (int count = 0; count < 4; ++count) {
                            EntityLivingBase chainFrom = entitiesHit.get(entitiesHit.size() - 1);
                            BlockPos pos = chainFrom.func_180425_c();
                            AxisAlignedBB checkBox = new AxisAlignedBB(
                                pos.func_177982_a(-10, -10, -10),
                                pos.func_177982_a(10, 10, 10));
                            EntityLivingBase closest = null;
                            double minDist = 1000.0D;
                            for (EntityLivingBase entity : worldIn.func_72872_a(EntityLivingBase.class, checkBox)) {
                                if (!entitiesVisited.contains(entity)) {
                                    double dist = entity.func_70032_d(chainFrom);
                                    if (dist <= minDist) {
                                        minDist = dist;
                                        closest = entity;
                                    }
                                }
                            }
                            if (closest != null) {
                                entitiesVisited.add(closest);
                                entitiesHit.add(closest);
                            }
                        }
                        return entitiesHit;
                    }
                    private void dealChainDamage(EntityPlayer playerIn, ArrayList<EntityLivingBase> hits) {
                        for (EntityLivingBase target : hits) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) {
                                IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                            }
                        }
                    }
                    protected int getCooldown() { return 300; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items_with_effects(&[item], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "chain_of_venoms");
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.divisor, 10);
        assert!(rule.target_effect_count_multiplier);
        assert_eq!(rule.chain_extra_targets, 4);
        assert_eq!(rule.chain_radius, 10.0);
        assert_eq!(rule.cooldown_ticks, 6);
        assert!(rule.require_not_sneaking);
        assert!(rule.require_bar_hidden);
    }

    #[test]
    fn discovers_phantom_blade_teleport_and_effect_transfer_profile() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:phantom_blade".into(),
            class_name: "ItemPhantomBlade".into(),
            source_text: r#"
                class ItemPhantomBlade {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack)) {
                            if (!worldIn.field_72995_K) {
                                CustomRayTraceResult result = this.complexTrace(
                                    worldIn, playerIn, 25, (EnumParticleTypes)null,
                                    0, 0, false, EntityLivingBase.class, 1, 0.3F);
                                if (result != null && result.getResultEntity() != null) {
                                    EntityLivingBase tracedEntity = (EntityLivingBase)result.getResultEntity();
                                    playerIn.func_70634_a(tracedEntity.field_70165_t,
                                        tracedEntity.field_70163_u, tracedEntity.field_70161_v);
                                    List<PotionEffect> effectsToAdd = new ArrayList();
                                    for (PotionEffect effect : playerIn.func_70651_bq()) {
                                        Potion effPot = effect.func_188419_a();
                                        if (effPot.func_76398_f()) {
                                            effectsToAdd.add(effect);
                                        } else if (effPot instanceof PotionBasic) {
                                            PotionBasic basicPot = (PotionBasic)effPot;
                                            if (basicPot.negativeLostEffect()) effectsToAdd.add(effect);
                                        }
                                    }
                                    if (effectsToAdd.size() > 0
                                        && IMaxAttack.dealMaxHealth(playerIn, tracedEntity, 10,
                                            (float)effectsToAdd.size()).didSuccessfulHit()) {
                                        for (PotionEffect effect : effectsToAdd) {
                                            tracedEntity.func_70690_d(effect);
                                        }
                                    }
                                    playerIn.func_70674_bp();
                                }
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 500; }
                }
            "#.into(),
        };
        let rules = discover_phantom_blade_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "phantom_blade");
        assert_eq!(rules[0].range, 25.0);
        assert_eq!(rules[0].ray_tolerance, 0.3);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert_eq!(rules[0].damage_divisor, 10);

        let java = generate_phantom_blade_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("player.removeAllEffects()"));
        assert!(java.contains("if (!transfer.isEmpty())"));
        assert!(java.contains("if (result.didSuccessfulHit())"));
        assert!(java.contains("isNegativeEffect(MobEffectInstance effect)"));
        assert!(java.contains("getMethod(\"negativeLostEffect\")"));
        assert!(java.contains("if (isNegativeEffect(effect))"));
        assert!(java.contains("traced.addEffect(new MobEffectInstance(effect))"));
    }

    #[test]
    fn discovers_headhunter_true_damage_and_held_player_tracker() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:head_hunter".into(),
            class_name: "ItemHeadHunter".into(),
            source_text: r#"
                class ItemHeadHunter {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        if (!this.showDurabilityBar(playerIn.func_184586_b(handIn))) {
                            if (!worldIn.field_72995_K) {
                                Vec3d eye = playerIn.func_174824_e(1.0F);
                                Vec3d dir = playerIn.func_70040_Z();
                                for (EntityPlayer other : worldIn.getOnlinePlayers()) {
                                    if (other != playerIn) {
                                        Vec3d delta = eye.func_178788_d(other.func_174824_e(1.0F));
                                        double lSqr = delta.func_189985_c();
                                        if (!(lSqr > (double)250000.0F)) {
                                            AxisAlignedBB closerBB = other.getEntityBoundingBox();
                                            double distance = lSqr * MathHelper.func_181161_i(lSqr);
                                            if (distance > (double)5.0F) {
                                                Vec3d closer = delta.func_186678_a((distance - (double)5.0F) / distance);
                                                closerBB = closerBB.func_191194_a(closer);
                                                distance = (double)5.0F;
                                            }
                                            Vec3d tracePoint = eye.func_178787_e(dir.func_186678_a(distance));
                                            if (closerBB.func_186668_a(tracePoint.field_72450_a - 0.3,
                                                tracePoint.field_72448_b - 0.3, tracePoint.field_72449_c - 0.3,
                                                tracePoint.field_72450_a + 0.3, tracePoint.field_72448_b + 0.3,
                                                tracePoint.field_72449_c + 0.3)) {
                                                IMaxAttack.dealTrueDamage(playerIn, other,
                                                    other.func_110138_aP() * 2.0F);
                                            }
                                        }
                                    }
                                }
                            }
                            this.startCooldown(playerIn.getHeldItem(handIn));
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        for (EntityPlayer other : worldIn.getOnlinePlayers()) {
                            if (other != player) {
                                packetHandler.sendToPlayer(player, new PacketHeadHunterUpdate(other));
                            }
                        }
                    }
                    protected int getCooldown() { return 1000; }
                }
            "#.into(),
        };
        let rules = discover_right_click_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "head_hunter");
        assert_eq!(rule.max_health_multiplier, 2.0);
        assert_eq!(rule.range, 500.0);
        assert_eq!(rule.ray_tolerance, 0.3);
        assert_eq!(rule.cooldown_ticks, 20);
        assert!(rule.track_players_while_held);

        let tracker = generate_headhunter_tracker_java("com.example", "lostinfinity", &rules);
        let client = generate_headhunter_tracker_client_java("com.example", "lostinfinity", &rules);
        let ray = generate_right_click_true_damage_java("com.example", "lostinfinity", &rules);
        assert!(tracker.contains("PacketDistributor.sendToPlayer(viewer"));
        assert!(tracker.contains("target.getX()"));
        assert!(client.contains("RenderGuiEvent.Post"));
        assert!(ray.contains("CombatDamage.dealTrueDamage"));
    }

    #[test]
    fn recovers_melee_effect_consumption_true_damage_per_effect_level() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "solar_spear".into(),
            class_name: "ItemSolarSpear".into(),
            source_text: r#"
                class ItemSolarSpear {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target.func_70644_a(PotionInit.SHOCKED)) {
                            int level = target.func_70660_b(PotionInit.SHOCKED).func_76458_c() + 1;
                            target.func_184589_d(PotionInit.SHOCKED);
                            IMaxAttack.dealTrueDamage(attacker, target,
                                (float)level * target.func_110138_aP() / 10.0F);
                        }
                        return true;
                    }
                }
            "#.into(),
        }];
        let effects = BTreeMap::from([("SHOCKED".to_owned(), "shocked".to_owned())]);
        let rules = discover_melee_potion_effect_items(&items, &effects);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "solar_spear");
        assert_eq!(rules[0].effect_registry_name, "shocked");
        assert!(rules[0].consumes_effect);
        assert!((rules[0].true_damage_per_effect_level.unwrap() - 0.1).abs() < 0.00001);
        let java = generate_melee_potion_effects_java("com.example", "ported", &rules);
        assert!(java.contains("target.removeEffect(effect)"));
        assert!(java.contains("active.getAmplifier() + 1"));
        assert!(java.contains("CombatDamage.dealTrueDamage(attacker, target"));
    }

    #[test]
    fn recovers_lifesteal_from_max_health_melee_damage_result() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "hyper_knuckle".into(),
            class_name: "ItemHyperKnuckle".into(),
            source_text: r#"
                class ItemHyperKnuckle {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        float damageDealt = IMaxAttack.dealMaxHealth(attacker, target, 4, 3.0F).getDamageDealt();
                        attacker.func_70691_i(damageDealt);
                        return true;
                    }
                }
            "#.into(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 4);
        assert!((rules[0].multiplier - 3.0).abs() < 0.00001);
        assert!(rules[0].lifesteal_on_hit);
        let java = generate_melee_max_health_ability_java("com.example", "ported", &rules);
        assert!(java.contains("rule.lifestealOnHit()"));
        assert!(java.contains("attacker.heal(result.getDamageDealt())"));
    }



    #[test]
    fn compiled_hyper_knuckle_secondary_execute_is_discovered_from_its_use_hook() {
        let directory = tempdir().unwrap();
        let class_path = directory.path().join("ItemHyperKnuckle.class");
        fs::write(
            &class_path,
            include_bytes!("../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemHyperKnuckle.class"),
        ).unwrap();
        let class_files = BTreeMap::from([("ItemHyperKnuckle".to_owned(), class_path)]);
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:hyper_knuckle".to_owned(),
                class_name: "ItemHyperKnuckle".to_owned(),
                source_text: String::new(),
            },
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:hypercron".to_owned(),
                class_name: "ItemHypercron".to_owned(),
                source_text: String::new(),
            },
        ];

        let rules = discover_hyper_knuckle_execute_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "hyper_knuckle");
        assert!(rules[0].offhand_item_registry_names.contains(&"hyper_knuckle".to_owned()));
        assert!(rules[0].offhand_item_registry_names.contains(&"hypercron".to_owned()));
        assert_eq!(rules[0].range, 10.0);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert!((rules[0].target_health_fraction - (1.0 / 3.0)).abs() < 0.0001);
        assert_eq!(rules[0].current_health_damage_multiplier, 2.0);
        assert!(rules[0].teleport_to_target);
        assert!(rules[0].heal_to_full);
        assert_eq!(rules[0].sound_registry_name.as_deref(), Some("execute_effect"));
        assert_eq!(rules[0].sound_category, "PLAYERS");
        assert!((rules[0].sound_volume - 1.0).abs() < 0.0001);
        assert!((rules[0].sound_pitch_base - 0.8).abs() < 0.0001);
        assert!((rules[0].sound_pitch_random_range - 0.4).abs() < 0.0001);
        assert_eq!(rules[0].particle_registry_name.as_deref(), Some("claw_marks"));
        assert_eq!(rules[0].particle_spread, [4.0, 1.0, 4.0]);
        assert_eq!(rules[0].particle_count, 8);
        assert!(rules[0].particle_ignore_range);
    }

    #[test]
    fn hyper_knuckle_execute_generator_emits_offhand_gate_and_execution_effects() {
        let java = generate_hyper_knuckle_execute_java("com.example", "lostinfinity", &[NativeHyperKnuckleExecuteRule {
            registry_name: "hyper_knuckle".to_owned(),
            offhand_item_registry_names: vec!["hyper_knuckle".to_owned(), "hypercron".to_owned()],
            range: 10.0,
            cooldown_ticks: 10,
            target_health_fraction: 1.0 / 3.0,
            current_health_damage_multiplier: 2.0,
            teleport_to_target: true,
            heal_to_full: true,
            sound_registry_name: Some("execute_effect".to_owned()),
            sound_category: "PLAYERS".to_owned(),
            sound_volume: 1.0,
            sound_pitch_base: 0.8,
            sound_pitch_random_range: 0.4,
            particle_registry_name: Some("claw_marks".to_owned()),
            particle_spread: [4.0, 1.0, 4.0],
            particle_count: 8,
            particle_ignore_range: true,
        }]);
        assert!(java.contains("player.getOffhandItem()"));
        assert!(java.contains("selected.getHealth() >= selected.getMaxHealth() *"));
        assert!(java.contains("player.teleportTo(selected.getX(), selected.getY(), selected.getZ())"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, selected, selected.getHealth() * rule.currentHealthMultiplier())"));
        assert!(java.contains("2.0F"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"execute_effect\")"));
        assert!(java.contains("SoundSource.PLAYERS"));
        assert!(java.contains("rule.soundPitchBase() + player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("LegacyParticleRegistry.CLAW_MARKS.get()"));
        assert!(java.contains("selected.getY() + selected.getBbHeight() / 2.0D"));
        assert!(java.contains("rule.particleSpreadX(), rule.particleSpreadY()"));
    }

    #[test]
    fn discovers_compiled_sniper_of_selection_prefix_shots() {
        let directory = tempdir().unwrap();
        let class_path = directory.path().join("ItemSniperOfSelection.class");
        fs::write(
            &class_path,
            include_bytes!("../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemSniperOfSelection.class"),
        ).unwrap();
        let class_files = BTreeMap::from([("ItemSniperOfSelection".to_owned(), class_path)]);
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".to_owned(),
            class_name: "ItemSniperOfSelection".to_owned(),
            source_text: String::new(),
        }];

        let rules = discover_compiled_sniper_selection_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sniper_of_selection");
        assert_eq!(rule.range, 100.0);
        assert_eq!(rule.divisor, 2);
        assert!((rule.damage_multiplier - 3.0).abs() < 0.0001);
        assert_eq!(rule.cooldown_ticks, 50);
        assert!(rule.require_bar_hidden);
        assert_eq!(rule.name_prefix_group_tag.as_deref(), Some("characters_data"));
        assert_eq!(rule.name_prefix_patterns, vec![
            "[a-h]".to_owned(), "[i-o]".to_owned(), "[p-z]".to_owned(), "[0-9]".to_owned()
        ]);
        assert_eq!(rule.target_lives_to_remove, Some(4));
    }

    #[test]
    fn right_click_max_health_generator_applies_compiled_name_prefix_selection() {
        let mut rule = NativeRightClickMaxHealthRule {
            registry_name: "sniper_of_selection".to_owned(),
            divisor: 2,
            damage_multiplier: 3.0,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: 100.0,
            cooldown_ticks: 50,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 0,
            chain_radius: 0.0,
            require_not_sneaking: false,
            require_block_target: false,
            require_bar_hidden: true,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: Some("characters_data".to_owned()),
            name_prefix_patterns: vec!["[a-h]".into(), "[i-o]".into(), "[p-z]".into(), "[0-9]".into()],
            target_lives_to_remove: Some(4),
        };
        let java = generate_right_click_max_health_java("com.example", "lostinfinity", &[rule.clone()]);
        assert!(java.contains("selectionData.getInt(rule.namePrefixGroupTag())"));
        assert!(java.contains("targetName.substring(0, 1).matches(rule.namePrefixPatterns().get(selectedGroup))"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier())"));
        assert!(java.contains("MultiLifeEvents.removeLives(target, rule.targetLivesToRemove())"));
        assert!(java.contains("rule.requireBarHidden()"));
        rule.name_prefix_group_tag = None;
        rule.name_prefix_patterns.clear();
        let ordinary = generate_right_click_max_health_java("com.example", "lostinfinity", &[rule]);
        assert!(ordinary.contains("List.of()"));
    }
}


#[cfg(test)]
mod hotbar_death_save_regression_tests {
    use super::*;

    #[test]
    fn recovers_sabre_and_rapier_hotbar_death_save_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:sabre_of_the_pickle_lord".into(),
                class_name: "ItemPickleSabre".into(),
                source_text: r#"
                    class ItemPickleSabre {
                        protected int getCooldown() { return 20000; }
                        public boolean playedKilled(ItemStack stack, EntityPlayer player,
                                Entity attacker, float damageDealt) {
                            if (!this.showDurabilityBar(stack)) {
                                stack.getTagCompound().func_74772_a("lastUse", System.currentTimeMillis());
                                if (!player.world.isRemote) {
                                    player.world.func_184133_a((EntityPlayer)null, player.func_180425_c(),
                                        SoundInit.MAGIC_WEAPON_14, SoundCategory.MASTER, 1.0F, 1.0F);
                                    player.func_70691_i(player.func_110138_aP());
                                    float cappedDamage = Math.min(damageDealt, player.func_110138_aP());
                                    int stacksToAdd = MathHelper.floor(
                                        cappedDamage / (player.func_110138_aP() / 20.0F));
                                    stack.getTagCompound().func_74768_a("PickleStacks",
                                        Math.min(stack.getTagCompound().func_74762_e("PickleStacks") + stacksToAdd, 20));
                                }
                                return false;
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:rapier_of_revenge".into(),
                class_name: "ItemRapierOfRevenge".into(),
                source_text: r#"
                    class ItemRapierOfRevenge {
                        protected int getCooldown() { return 33000; }
                        public boolean playedKilled(ItemStack stack, EntityPlayer player,
                                Entity attacker, float damageDealt) {
                            if (!this.showDurabilityBar(stack)) {
                                stack.getTagCompound().func_74772_a("lastUse", System.currentTimeMillis());
                                if (!player.world.isRemote) {
                                    player.world.func_184133_a((EntityPlayer)null, player.func_180425_c(),
                                        SoundInit.MAGIC_WEAPON_14, SoundCategory.MASTER, 1.0F, 1.0F);
                                    player.func_70691_i(player.func_110138_aP());
                                    player.addPotionEffect(new PotionEffect(PotionInit.RACING_HEART, 400));
                                }
                                return false;
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
        ];
        let effects = BTreeMap::from([
            ("RACING_HEART".to_owned(), "lostinfinity:racing_heart".to_owned())
        ]);
        let rules = discover_hotbar_death_save_items(&items, &effects);
        assert_eq!(rules.len(), 2);

        let sabre = rules.iter().find(|rule| rule.registry_name == "sabre_of_the_pickle_lord").unwrap();
        assert_eq!(sabre.cooldown_millis, 20_000);
        assert!(sabre.heal_to_full);
        assert_eq!(sabre.last_use_tag, "lastUse");
        assert_eq!(sabre.damage_stack_tag.as_deref(), Some("PickleStacks"));
        assert_eq!(sabre.damage_stack_divisor, Some(20));
        assert_eq!(sabre.damage_stack_maximum, Some(20));
        assert_eq!(sabre.sound_registry_name.as_deref(), Some("magic_weapon_14"));
        assert_eq!(sabre.sound_category.as_deref(), Some("MASTER"));
        assert!((sabre.sound_volume - 1.0).abs() < 0.0001);
        assert!((sabre.sound_pitch - 1.0).abs() < 0.0001);

        let rapier = rules.iter().find(|rule| rule.registry_name == "rapier_of_revenge").unwrap();
        assert_eq!(rapier.cooldown_millis, 33_000);
        assert!(rapier.heal_to_full);
        assert_eq!(rapier.potion_effect_registry_name.as_deref(),
            Some("lostinfinity:racing_heart"));
        assert_eq!(rapier.potion_duration_ticks, Some(400));
        assert_eq!(rapier.sound_registry_name.as_deref(), Some("magic_weapon_14"));

        let java = generate_hotbar_death_save_java("com.example", "lostinfinity", &rules);
        // This is a directly invoked utility, not an event-bus listener.
        assert!(!java.contains("EventBusSubscriber"));
        assert!(!java.contains("NeoForgeMod"));
        assert!(java.contains("PickleStacks"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("rule.potionDurationTicks()"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"magic_weapon_14\")"));
        assert!(java.contains("SoundSource.MASTER"));
        assert!(java.contains("player.level().playSound(null, player.blockPosition()"));
        assert!(java.contains("33000L"));
        assert!(generate_combat_damage_java("com.example", "lostinfinity")
            .contains("HotbarDeathSave.trySave(player, attacker, amount)"));
    }

    #[test]
    fn discovers_forbidden_blade_two_mode_area_health_rules() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:blade_of_the_forbidden".into(),
            class_name: "ItemBladeOfTheForbidden".into(),
            source_text: r#"
                class ItemBladeOfTheForbidden implements IModeSelect {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target,
                            EntityLivingBase attacker) {
                        if (!stack.func_77942_o()) stack.func_77982_d(new NBTTagCompound());
                        World world = attacker.field_70170_p;
                        int attack_style = stack.func_77978_p().func_74762_e("swordtype_data");
                        if (attack_style == 0) {
                            float lowestHP = attacker.func_110143_aJ();
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.field_70128_L
                                        && near_pl.func_110143_aJ() < lowestHP) {
                                    lowestHP = near_pl.func_110143_aJ();
                                }
                            }
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.func_110124_au().equals(attacker.func_110124_au())) {
                                    near_pl.func_70606_j(lowestHP);
                                    CustomParticleConfig config1 = new CustomParticleConfig();
                                    config1.createInstance().setParticle(ParticleInit.QUANTUM_MARK)
                                        .setSpread((double)2.0F, (double)1.0F, (double)2.0F)
                                        .setCount(10).setIgnoreRange(true);
                                    IParticleSpawner.spawnParticle(world, config1,
                                        near_pl.field_70165_t,
                                        near_pl.field_70163_u + (double)(near_pl.field_70131_O / 2.0F),
                                        near_pl.field_70161_v);
                                }
                            }
                            world.func_184133_a((EntityPlayer)null, attacker.func_180425_c(),
                                SoundInit.GENERIC_POP, SoundCategory.PLAYERS, 0.7F,
                                0.7F + attacker.field_70170_p.field_73012_v.nextFloat() * 0.6F);
                        } else {
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.func_110124_au().equals(attacker.func_110124_au())) {
                                    int healthLossMulti = MathHelper.func_76141_d(
                                        100.0F - 100.0F * (near_pl.func_110143_aJ()
                                            / near_pl.func_110138_aP()) / 5.0F);
                                    IMaxAttack.dealMaxHealth(attacker, near_pl, 10,
                                        (float)healthLossMulti);
                                }
                            }
                            world.func_184133_a((EntityPlayer)null, attacker.func_180425_c(),
                                SoundInit.GENERIC_WEAPON_7, SoundCategory.PLAYERS, 0.7F,
                                0.7F + attacker.field_70170_p.field_73012_v.nextFloat() * 0.6F);
                        }
                        return true;
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        if (!stack.func_77942_o()) stack.func_77982_d(new NBTTagCompound());
                        int attack_style = stack.func_77978_p().func_74762_e("swordtype_data");
                        if (attack_style == 0) {
                            stack.func_77978_p().func_74768_a("swordtype_data", 1);
                        } else {
                            stack.func_77978_p().func_74768_a("swordtype_data", 0);
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_forbidden_blade_area_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "blade_of_the_forbidden");
        assert_eq!(rule.mode_tag, "swordtype_data");
        assert_eq!([rule.radius_x, rule.radius_y, rule.radius_z], [25.0, 15.0, 25.0]);
        assert_eq!(rule.max_health_divisor, 10);
        assert_eq!(rule.missing_health_base, 100.0);
        assert_eq!(rule.missing_health_coefficient, 100.0);
        assert_eq!(rule.missing_health_divisor, 5.0);
        assert_eq!(rule.purple_sound_registry_name.as_deref(), Some("generic_pop"));
        assert_eq!(rule.red_sound_registry_name.as_deref(), Some("generic_weapon_7"));
        assert_eq!(rule.sound_category, "PLAYERS");
        assert!((rule.sound_volume - 0.7).abs() < 0.0001);
        assert!((rule.sound_pitch_base - 0.7).abs() < 0.0001);
        assert!((rule.sound_pitch_random_range - 0.6).abs() < 0.0001);
        assert_eq!(rule.particle_registry_name.as_deref(), Some("quantum_mark"));
        assert_eq!(rule.particle_spread, [2.0, 1.0, 2.0]);
        assert_eq!(rule.particle_count, 10);
        assert!(rule.particle_ignore_range);

        let java = generate_forbidden_blade_area_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("attacker.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("candidate.setHealth(lowestHealth)"));
        assert!(java.contains("Math.floor(rule.missingHealthBase()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(attacker, candidate, rule.damageDivisor(), multiplier)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_pop\")"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_7\")"));
        assert!(java.contains("rule.purpleSound()"));
        assert!(java.contains("rule.redSound()"));
        assert!(java.contains("rule.soundPitchBase()"));
        assert!(java.contains("player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("LegacyParticleRegistry.QUANTUM_MARK.get()"));
        assert!(java.contains("rule.particleSpreadX(), rule.particleSpreadY()"));
        assert!(java.contains("candidate.getY() + candidate.getBbHeight() / 2.0D"));
        assert!(java.contains("SoundSource.PLAYERS, 0.7F, 0.7F, 0.6F"));
        assert!(!java.contains("SoundSource.0.7F"));
    }

    #[test]
    fn discovers_sniper_selection_mode_key_and_five_tick_cycle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".into(),
            class_name: "ItemSniperOfSelection".into(),
            source_text: r#"
                class ItemSniperOfSelection implements IHeldTick, IModeSelect {
                    static Pattern pattern_ah = Pattern.compile("[a-h]");
                    static Pattern pattern_io = Pattern.compile("[i-o]");
                    static Pattern pattern_pz = Pattern.compile("[p-z]");
                    static Pattern pattern_09 = Pattern.compile("[0-9]");
                    ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem(hand);
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty()
                                && this.regexMatch(stack.getTagCompound().getInteger("characters_data"),
                                    hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(attacker, target, 2, 3.0F);
                        }
                        return true;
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
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        if (stack.hasTagCompound()
                                && player.ticksExisted % 5 == 0
                                && stack.getTagCompound().getBoolean("cycling_style")) {
                            int data = stack.getTagCompound().getInteger("characters_data");
                            if (data < 3) ++data; else data = 0;
                            stack.getTagCompound().setInteger("characters_data", data);
                        }
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        if (!stack.hasTagCompound()) {
                            stack.setTagCompound(new NBTTagCompound());
                            stack.getTagCompound().setBoolean("cycling_style", true);
                            stack.getTagCompound().setInteger("characters_data", 0);
                        } else {
                            stack.getTagCompound().setBoolean("cycling_style",
                                !stack.getTagCompound().getBoolean("cycling_style"));
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_name_selection_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "sniper_of_selection");
        assert_eq!(rules[0].group_tag, "characters_data");
        assert_eq!(rules[0].cycling_tag, "cycling_style");
        assert_eq!(rules[0].cycle_interval_ticks, 5);
        assert_eq!(rules[0].damage_divisor, 2);
        assert!((rules[0].damage_multiplier - 3.0).abs() < 0.0001);
        assert_eq!(rules[0].group_patterns, vec![
            "[a-h]".to_owned(), "[i-o]".to_owned(), "[p-z]".to_owned(), "[0-9]".to_owned()
        ]);
    }

    #[test]
    fn discovers_compiled_only_sniper_selection_mode_and_five_tick_cycle() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemSniperOfSelection.class"
        );
        assert!(class_path.is_file(), "compiled Sniper of Selection fixture must exist");
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".into(),
            class_name: "ItemSniperOfSelection".into(),
            source_text: String::new(),
        }];
        let class_files = BTreeMap::from([
            ("ItemSniperOfSelection".to_owned(), class_path),
        ]);
        let rules = discover_name_selection_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1, "compiled selection rule should be recovered");
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sniper_of_selection");
        assert_eq!(rule.group_tag, "characters_data");
        assert_eq!(rule.cycling_tag, "cycling_style");
        assert_eq!(rule.cycle_interval_ticks, 5);
        assert_eq!(rule.damage_divisor, 2);
        assert!((rule.damage_multiplier - 3.0).abs() < 0.001);
        assert_eq!(rule.group_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);
        let cycle_sound = rule.cycle_sound.as_ref().expect("selection cycle sound");
        assert_eq!(cycle_sound.registry_name, "generic_weapon_3");
        assert_eq!(cycle_sound.category, "MASTER");
        assert!((cycle_sound.volume - 1.5).abs() < 0.0001);
        assert!((cycle_sound.pitch_base - 0.9).abs() < 0.0001);
        assert!((cycle_sound.pitch_random_range - 0.2).abs() < 0.0001);
    }

    #[test]
    fn generates_laser_fizzle_projectile_trail_runtime_and_provider() {
        let rule = NativeProjectileTrailRule {
            projectile_registry_name: "selection_laser".into(),
            particle_registry_name: "laser_fizzle".into(),
            particles_per_tick: 4,
        };
        let java = generate_legacy_projectile_trails_java(
            "com.example", "lostinfinity", &[rule]
        );
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"selection_laser\")"));
        assert!(java.contains("LegacyParticleRegistry.LASER_FIZZLE.get()"));
        assert!(java.contains("for (int i = 0; i < rule.particlesPerTick(); i++)"));
        assert!(java.contains("entity.getBbWidth()"));
        assert!(java.contains("random.nextDouble() * entity.getBbHeight() - 0.25D"));
        let registry = generate_legacy_particle_registry_java_with_laser_fizzle("com.example", "lostinfinity", true);
        assert!(registry.contains("PARTICLES.register(\"laser_fizzle\""));
        let provider = generate_legacy_laser_fizzle_particle_java("com.example");
        assert!(provider.contains("LegacyParticleRegistry.LASER_FIZZLE.get()"));
        assert!(provider.contains("this.yd += 0.002D"));
        assert!(provider.contains("this.yd = ySpeed * 0.2D"));
        assert!(provider.contains("this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D))"));
        assert!(provider.contains("this.xd *= 0.7D"));
        assert!(provider.contains("this.quadSize -= 0.5F"));
    }

    #[test]
    fn name_selection_generator_cycles_groups_only_while_toggled() {
        let rule = NativeNameSelectionRule {
            registry_name: "sniper_of_selection".into(),
            group_tag: "characters_data".into(),
            cycling_tag: "cycling_style".into(),
            cycle_interval_ticks: 5,
            damage_divisor: 2,
            damage_multiplier: 3.0,
            group_patterns: vec![
                "[a-h]".into(), "[i-o]".into(), "[p-z]".into(), "[0-9]".into()
            ],
            cycle_sound: Some(NativeSelectionSoundCue {
                registry_name: "generic_weapon_3".into(),
                category: "MASTER".into(),
                volume: 1.5,
                pitch_base: 0.9,
                pitch_random_range: 0.2,
            }),
        };
        let java = generate_name_selection_ability_java("com.example", "lostinfinity", &[rule]);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(java.contains("ServerTickEvent.Post"));
        assert!(java.contains("player.tickCount % rule.interval()"));
        assert!(java.contains("Math.floorMod(data.getInt(rule.groupTag()) + 1"));
        assert!(java.contains("new CustomModelData(selected)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_3\")"));
        assert!(java.contains("SoundSource.MASTER"));
        assert!(java.contains("cue.pitchBase() + player.getRandom().nextFloat() * cue.pitchRandomRange()"));
    }
}
