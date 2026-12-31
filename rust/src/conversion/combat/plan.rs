//! Normalized combat behavior models recovered from legacy source and bytecode.
//!
//! These plans intentionally avoid generated Java and target-runtime APIs.

use serde::Serialize;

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
    pub right_click_target_effect_items: Vec<NativeRightClickTargetEffectRule>,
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
    pub potion_add_reactions: Vec<NativePotionAddReactionRule>,
    #[serde(default)]
    pub owner_reactive_minions: Vec<NativeOwnerReactiveMinionRule>,
    #[serde(default)]
    pub minion_summon_rules: Vec<NativeMinionSummonRule>,
    #[serde(default)]
    pub hotbar_minion_target_reactions: Vec<NativeHotbarMinionTargetRule>,
    #[serde(default)]
    pub damage_redirect_rules: Vec<NativeDamageRedirectRule>,
    #[serde(default)]
    pub temporal_rewind_items: Vec<NativeTemporalRewindRule>,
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

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeTemporalRewindRule {
    pub registry_name: String,
    pub rewind_millis: u64,
    pub cooldown_millis: u64,
    pub cooldown_tag: String,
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
    /// Whether the legacy item toggles automatic cycling on ordinary right-click.
    pub toggle_on_right_click: bool,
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
pub struct NativePotionAddReactionRule {
    pub registry_name: String,
    pub paired_item_registry_name: String,
    pub mode_tag: String,
    pub required_mode: i32,
    pub requires_offhand: bool,
    pub incoming_effect_must_be_negative: bool,
    pub remove_random_negative_effect: bool,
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
    /// Retain an existing same-type summon while removing other minion types.
    #[serde(default)]
    pub preserve_existing: bool,
    /// Source items may despawn their current summon from an else-if cooldown branch.
    #[serde(default)]
    pub despawn_on_cooldown: bool,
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
pub struct NativeRightClickTargetEffect {
    pub effect_registry_name: String,
    pub duration_ticks: u32,
    pub amplifier: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeRightClickTargetEffectRule {
    pub registry_name: String,
    pub range: f32,
    pub cooldown_ticks: u32,
    pub require_bar_hidden: bool,
    pub effects: Vec<NativeRightClickTargetEffect>,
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
    pub paired_weapon_reactions: Vec<NativePairedWeaponRule>,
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
    /// Legacy instanceof exclusions applied to each candidate before it is drained.
    #[serde(default)]
    pub excluded_entity_classes: Vec<String>,
    /// Effects which disable this aura according to the source armor-active gate.
    #[serde(default)]
    pub blocked_effect_registry_names: Vec<String>,
    /// Optional boolean on the equipped helmet that must be absent or true for the aura to run.
    #[serde(default)]
    pub required_helmet_boolean_tag: Option<String>,
    /// A bundle of particles emitted together for one eligible target at this chance.
    #[serde(default)]
    pub particle_chance_denominator: u32,
    #[serde(default)]
    pub particles: Vec<NativeArmorSetAuraParticleEffect>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeArmorSetAuraParticleEffect {
    pub registry_name: String,
    pub count: u32,
    pub spread_x: f64,
    pub spread_y: f64,
    pub spread_z: f64,
    pub target_height_offset_fraction: f64,
    pub ignore_range: bool,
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
pub struct NativePairedWeaponRule {
    pub registry_name: String,
    pub paired_item_registry_name: String,
    pub mode_tag: String,
    pub grounded_mode: i32,
    pub restoring_mode: i32,
    pub grounded_target_divisor: u32,
    pub grounded_target_multiplier: f32,
    pub airborne_target_multiplier: f32,
    pub restoring_target_multiplier: f32,
    pub normal_guard_mode: i32,
    pub normal_guard_chance: f32,
    pub normal_guard_heals_full: bool,
    pub true_guard_mode: i32,
    pub true_guard_chance: f32,
    pub true_guard_requires_airborne_attacker: bool,
    #[serde(default)]
    pub dusk_behavior: Option<NativePairedDuskBehavior>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativePairedDuskBehavior {
    pub hex_mode: i32,
    pub sentinum_mode: i32,
    pub hex_damage_multiplier: f32,
    pub sentinum_damage_multiplier: f32,
    pub sweep_damage_multiplier: f32,
    pub sweep_range: f32,
    pub sweep_vertical_range: f32,
    pub sweep_half_angle_degrees: f32,
    pub sweep_knockback: f32,
    pub copies_negative_effects: bool,
    pub destroys_projectiles_mode: Option<i32>,
    pub swaps_hands_after_hit: bool,
    #[serde(default)]
    pub sweep_particle_registry_name: Option<String>,
    #[serde(default)]
    pub sweep_particle_spread: [f64; 3],
    #[serde(default)]
    pub sweep_particle_ignore_range: bool,
    #[serde(default)]
    pub ward_particle_registry_name: Option<String>,
    #[serde(default)]
    pub ward_particle_ignore_range: bool,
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
    /// Additional reduction used only while the item's source cooldown bar is visible.
    #[serde(default)]
    pub cooldown_visible_reduction: Option<f32>,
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
    /// Damage type ids rejected by this held item, independent of max-health combat hooks.
    #[serde(default)]
    pub damage_type_immunities: Vec<String>,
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
