//! NeoForge runtime emission for recovered combat, multi-life, and potion behavior.
//!
//! Plan discovery stays in the source/conversion stages. This stage only emits
//! the corresponding target runtime Java/resources and accumulates its report notes.

use super::*;

pub(super) struct RuntimeBehaviorEmitContext<'a> {
    pub(super) output_root: &'a Path,
    pub(super) resources_root: &'a Path,
    pub(super) target_package: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) lost_infinity_adapter_active: bool,
    pub(super) native_combat: &'a mut Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) native_multi_life: &'a Option<crate::conversion::entities::multilife::NativeMultiLifePlan>,
    pub(super) pickle_man_buff_items: &'a [crate::mods::lost_infinity::pickle_buff::NativePickleManBuffRule],
    pub(super) world_splitter_items: &'a [crate::conversion::combat::world_splitter::NativeWorldSplitterRule],
    pub(super) native_tool_charge_systems: &'a [crate::conversion::items::tool_charges::NativeToolChargePlan],
    pub(super) item_records: &'a [ItemRecord],
    pub(super) block_records: &'a [BlockRecord],
    pub(super) native_block_entities: &'a [NativeBlockEntityPlan],
    pub(super) tool_records: &'a [ToolRecord],
    pub(super) native_armors: &'a [ArmorSetRecord],
    pub(super) native_entities: &'a [EntityMetadata],
    pub(super) legacy_potion_effects: &'a [crate::conversion::combat::plan::NativeLegacyPotionEffect],
    pub(super) generated_java_files: &'a mut Vec<String>,
    pub(super) generated_resource_files: &'a mut Vec<String>,
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) fn emit_registry_dependent_multi_life_runtime(
    output_root: &Path,
    target_package: &str,
    native_multi_life: Option<&crate::conversion::entities::multilife::NativeMultiLifePlan>,
    block_entities: &[NativeBlockEntityPlan],
    generated_java_files: &mut Vec<String>,
) -> Result<()> {
    if let Some(life) = native_multi_life {
        generated_java_files.extend(crate::targets::neoforge::v1_21_1::runtime::multilife::write_multi_life_events_java(
            output_root, target_package, life, block_entities
        )?);
    }
    Ok(())
}

pub(super) fn emit_runtime_behavior_stage(context: RuntimeBehaviorEmitContext<'_>) -> Result<()> {
    let RuntimeBehaviorEmitContext {
        output_root, resources_root, target_package, target_mod_id, lost_infinity_adapter_active,
        mut native_combat, native_multi_life, pickle_man_buff_items, world_splitter_items,
        native_tool_charge_systems, item_records, block_records, native_block_entities, tool_records, native_armors, native_entities,
        legacy_potion_effects, generated_java_files, generated_resource_files, mut warnings,
    } = context;

if native_combat.is_none() && native_multi_life.is_some() {
    let mut baseline_combat = NativeCombatPlan::default();
    baseline_combat.source_class = "MultiLifeExternalCombatAdapter".to_owned();
    baseline_combat.source_path = "generated/multi-life-external-damage".to_owned();
    *native_combat = Some(baseline_combat);
    warnings.push(
        "Generated the shared external-damage bridge so optional combat integrations respect multi-life and equipment defenses.".to_owned()
    );
}

if let Some(combat) = native_combat.as_ref() {
    let (java_files, resource_files) = crate::targets::neoforge::v1_21_1::runtime::combat::write_native_combat_with_adapters(
        output_root, &resources_root, &target_package, &target_mod_id, combat,
        lost_infinity_adapter_active, lost_infinity_adapter_active,
    )?;
    generated_java_files.extend(java_files);
    generated_resource_files.extend(resource_files);
    warnings.push(format!(
        "Generated generic combat runtime for '{}' (max-health fractions: {}, fixed true damage: {}, hit-result tracking: {}).",
        combat.source_class, combat.max_health_fraction, combat.fixed_true_damage, combat.result_tracking
    ));
}

if lost_infinity_adapter_active {
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::legacy_armor_sets::write_legacy_armor_sets_java(
            output_root, &target_package, &target_mod_id
        )?
    );
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::lost_infinity_effects::write_lost_infinity_effects_java(
            output_root, &target_package, &target_mod_id
        )?
    );
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::lost_infinity_player_events::write_lost_infinity_player_events_java(
            output_root, &target_package, &target_mod_id
        )?
    );

    let progression_item_ids = item_records.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    let progression_block_ids = block_records.iter().map(|block| block.id.clone()).collect::<Vec<_>>();
    let progression_armor_sets = native_armors.iter().map(|armor| {
        armor.pieces.iter().map(|piece| piece.id.clone()).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    let progression_entities = native_entities.iter().map(|entity| {
        (entity.class_name.clone(), entity.registry_name.clone())
    }).collect::<Vec<_>>();
    if let Some(progression) = crate::mods::lost_infinity::progression::discover_lost_infinity_progression_plan(
        &progression_item_ids,
        &progression_block_ids,
        &progression_armor_sets,
        &progression_entities,
        &target_mod_id,
    ) {
        generated_java_files.extend(
            crate::targets::neoforge::v1_21_1::runtime::lost_infinity_progression::write_lost_infinity_progression_java(
                output_root, &target_package, &target_mod_id, &progression
            )?
        );
        warnings.push(format!(
            "Generated Lost Infinity progression runtime: {} ancient map(s), {} complex map(s), {} trial type(s), {} boss-token encounter(s), and {} element-stone conversion(s).",
            progression.ancient_maps.len(),
            progression.complex_maps.len(),
            progression.trial_items.len(),
            progression.boss_summons.len(),
            if progression.element_stone_unpowered.is_some() && progression.element_stone_powered.is_some() { 1 } else { 0 },
        ));
    }
}
if !pickle_man_buff_items.is_empty() {
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::pickle_man_buff::write_pickle_man_buff_java(
            output_root, &target_package, &target_mod_id, &pickle_man_buff_items
        )?
    );
}
if !world_splitter_items.is_empty() {
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::world_splitter::write_world_splitter_java(
            output_root, &target_package, &target_mod_id, &world_splitter_items
        )?
    );
}

for charge_plan in native_tool_charge_systems {
    generated_java_files.extend(
        crate::targets::neoforge::v1_21_1::runtime::tool_charges::write_native_tool_charge_events_java(
            output_root, &target_package, &target_mod_id, charge_plan
        )?
    );
}

    if let Some(life) = native_multi_life.as_ref() {
    let files = crate::targets::neoforge::v1_21_1::runtime::multilife::write_multi_life_events_java(
        output_root, &target_package, life, native_block_entities
    )?;
    generated_java_files.extend(files);
    warnings.push(format!(
        "Generated persistent multi-life death handling for {} registered entity type(s).",
        life.entities.len()
    ));
}

if lost_infinity_adapter_active {
    let mut life_item_ids = item_records.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    life_item_ids.extend(tool_records.iter().map(|tool| tool.id.clone()));
    let armor_life_sets = native_armors.iter().map(|armor| (
        armor.source_prefix.clone(),
        armor.pieces.iter().map(|piece| piece.id.clone()).collect::<Vec<_>>()
    )).collect::<Vec<_>>();
    let life_entity_ids = native_entities.iter().map(|entity| entity.registry_name.clone()).collect::<Vec<_>>();
    let player_life_plan = crate::mods::lost_infinity::player_life::discover_player_life_plan(
        &life_item_ids, &armor_life_sets, &life_entity_ids
    );
    // The Life Vessel invokes max-health combat even when the source mod has no
    // separately discoverable damage utility. Emit the shared runtime dependency
    // in that case rather than generating a dangling CombatDamage reference.
    if player_life_plan.life_vessel_item.is_some() && native_combat.is_none() {
        let mut baseline_combat = NativeCombatPlan::default();
        baseline_combat.source_class = "LifeVesselCombatAdapter".to_owned();
        baseline_combat.source_path = "generated/life-vessel".to_owned();
        let (java_files, resource_files) = crate::targets::neoforge::v1_21_1::runtime::combat::write_native_combat_with_adapters(
            output_root, &resources_root, &target_package, &target_mod_id, &baseline_combat,
            lost_infinity_adapter_active, lost_infinity_adapter_active,
        )?;
        generated_java_files.extend(java_files);
        generated_resource_files.extend(resource_files);
    }
    let life_files = crate::targets::neoforge::v1_21_1::runtime::player_life::write_player_life_events_java(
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
}


if !legacy_potion_effects.is_empty() || lost_infinity_adapter_active {
    // LegacyArmorSets always references the five shared status effects below.
    // Emit their registry even when source recovery found no legacy Potion class,
    // so the generated combat adapter never imports a missing ModEffects class.
    let effects_to_register = if lost_infinity_adapter_active {
        crate::targets::neoforge::v1_21_1::runtime::legacy_armor_sets::with_required_runtime_effects(
            legacy_potion_effects
        )
    } else {
        legacy_potion_effects.to_vec()
    };
    let (java_files, resource_files) = crate::targets::neoforge::v1_21_1::runtime::potion_effects::write_legacy_potion_effects(
        output_root, &resources_root, &target_package, &target_mod_id, &effects_to_register
    )?;
    generated_java_files.extend(java_files);
    generated_resource_files.extend(resource_files);
    warnings.push(format!(
        "Registered {} custom legacy potion effect(s), including required armor-runtime effects, with recovered or fallback icons.",
        effects_to_register.len()
    ));
}

    Ok(())
}
