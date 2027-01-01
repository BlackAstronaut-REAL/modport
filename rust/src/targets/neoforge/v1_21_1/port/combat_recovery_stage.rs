//! Discovery and enrichment of normalized combat and item-ability plans.
//!
//! This stage interprets source/compiled item, armor, entity, and registry data;
//! all generated Java remains in the NeoForge runtime emitter modules.

use super::*;

pub(super) struct CombatRecoveryStageContext<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) prepared: &'a PreparedSources,
    pub(super) graph: &'a crate::discovery::mod_graph::ModGraph,
    pub(super) native_armors: &'a [ArmorSetRecord],
    pub(super) equipment: &'a [EquipmentSource],
    pub(super) item_records: &'a [ItemRecord],
    pub(super) tool_records: &'a [ToolRecord],
    pub(super) block_sources: &'a [BlockSource],
    pub(super) source_mod_id: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) target_package: &'a str,
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) struct CombatRecoveryStage {
    pub(super) native_combat: Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) native_tool_charge_systems: Vec<crate::conversion::items::tool_charges::NativeToolChargePlan>,
    pub(super) orespawn_adapter_active: bool,
    pub(super) lost_infinity_adapter_active: bool,
    pub(super) pickle_man_buff_items: Vec<crate::mods::lost_infinity::pickle_buff::NativePickleManBuffRule>,
    pub(super) world_splitter_items: Vec<crate::conversion::combat::world_splitter::NativeWorldSplitterRule>,
    pub(super) projectile_effect_registry_names: BTreeMap<String, String>,
}

pub(super) fn recover_combat_stage(context: CombatRecoveryStageContext<'_>) -> CombatRecoveryStage {
    let CombatRecoveryStageContext {
        roots, prepared, graph, native_armors, equipment, item_records, tool_records, block_sources,
        source_mod_id, target_mod_id, target_package, mut warnings,
    } = context;

let mut native_combat = crate::conversion::combat::recovery::discover_combat_system(roots)
    .or_else(|| crate::conversion::combat::recovery::discover_compiled_combat_system(&graph.class_files))
    .map(|mut plan| {
        plan.source_path = prepared.display_source_path(&plan.source_path);
        plan
    });
let armor_reduction_inputs = native_armors.iter().map(|armor| {
    crate::conversion::combat::plan::NativeArmorSetReductionInput {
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
    // Sets built reflectively (`ArmorSet(name, Class)`) never reach the equipment scan, so
    // read their piece classes straight from the decompiled source tree.
    for class in &classes {
        let simple = class.rsplit(['.', '/', '$']).next().unwrap_or(class);
        if let Some(text) = graph.java_files.iter()
            .find(|(name, _)| name.rsplit(['.', '/', '$']).next().unwrap_or(name) == simple)
            .and_then(|(_, path)| std::fs::read_to_string(path).ok())
        {
            source_texts.push(text);
        }
    }

    // Armor bases can own the active-set gate shared by all four pieces.
    // Walk source superclasses so effects such as Nullified suppress inherited auras.
    let extends = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*[^;{]*?\bextends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).unwrap();
    let mut pending = source_texts.clone();
    let mut visited = BTreeSet::new();
    for _ in 0..8 {
        let mut parents = BTreeSet::new();
        for source in &pending {
            for capture in extends.captures_iter(source) {
                if let Some(parent) = capture.get(1).map(|value| value.as_str()) {
                    parents.insert(parent.rsplit(['.', '/', '$']).next().unwrap_or(parent).to_owned());
                }
            }
        }
        let mut next_sources = Vec::new();
        for parent in parents {
            if !visited.insert(parent.clone()) { continue; }
            let source_path = graph.java_files.iter().find(|(class_name, _)| {
                class_name.rsplit(['.', '/', '$']).next().unwrap_or(class_name) == parent
            }).map(|(_, path)| path);
            let Some(source) = source_path.and_then(|path| std::fs::read_to_string(path).ok()) else {
                continue;
            };
            next_sources.push(source);
        }
        if next_sources.is_empty() { break; }
        source_texts.extend(next_sources.iter().cloned());
        pending = next_sources;
    }

    source_texts.sort();
    source_texts.dedup();
    crate::conversion::combat::plan::NativeArmorSetAuraInput {
        registry_names: armor.pieces.iter().map(|piece| piece.id.clone()).collect(),
        source_texts,
    }
}).collect::<Vec<_>>();
let held_item_reduction_inputs = item_records.iter().map(|item| {
    crate::conversion::combat::plan::NativeHeldItemReductionInput {
        registry_name: item.id.clone(),
        class_name: item.class_name.clone(),
        source_text: item.source_text.clone(),
    }
}).chain(tool_records.iter().map(|item| {
    crate::conversion::combat::plan::NativeHeldItemReductionInput {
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
    crate::conversion::combat::plan::NativeHeldItemReductionInput {
        registry_name: entity.registry_name.clone(),
        class_name: entity.class_name.clone(),
        source_text,
    }
}).collect::<Vec<_>>();
let tool_charge_item_inputs = held_item_reduction_inputs.iter().map(|item| {
    crate::conversion::items::tool_charges::NativeToolChargeItemInput {
        registry_name: item.registry_name.clone(),
        class_name: item.class_name.clone(),
    }
}).collect::<Vec<_>>();
let tool_charge_block_inputs = block_sources.iter().map(|block| {
    crate::conversion::items::tool_charges::NativeToolChargeBlockInput {
        registry_name: block.registry_name.clone(),
        class_name: block.class_name.clone(),
        source_text: block.source_text.clone(),
    }
}).collect::<Vec<_>>();
let native_tool_charge_systems =
    crate::conversion::items::tool_charges::discover_native_tool_charge_systems(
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
    crate::conversion::combat::potion_effects::discover_potion_field_registry_names(roots, &graph.class_files);
for registry_name in projectile_effect_registry_names.values_mut() {
    if !registry_name.contains(':') {
        *registry_name = format!("{target_mod_id}:{registry_name}");
    }
}
let melee_potion_effect_items =
    crate::conversion::combat::recovery::discover_melee_potion_effect_items(
        &held_item_reduction_inputs, &projectile_effect_registry_names
    );
let (projectile_ward_hit_reactions, cooldown_acceleration_hit_reactions, hit_reaction_warnings) =
    crate::conversion::combat::recovery::discover_max_attack_item_hit_reactions(&held_item_reduction_inputs);
let (potion_add_reactions, potion_add_reaction_warnings) =
    crate::conversion::combat::recovery::discover_potion_add_reactions(&held_item_reduction_inputs);
let (owner_reactive_minions, minion_summon_rules, owner_reactive_warnings) =
    crate::conversion::combat::recovery::discover_owner_reactive_minions_with_classes(
        roots, &owner_reactive_entity_inputs, &held_item_reduction_inputs, &graph.class_files
    );
let (damage_redirect_rules, damage_redirect_warnings) =
    crate::conversion::combat::recovery::discover_damage_redirect_rules(&owner_reactive_entity_inputs);
let (hotbar_minion_target_reactions, hotbar_minion_target_warnings) =
    crate::conversion::combat::recovery::discover_hotbar_minion_target_reactions(
        &held_item_reduction_inputs, &owner_reactive_minions
    );
let hotbar_death_save_items =
    crate::conversion::combat::hotbar_death_save::discover_hotbar_death_save_items(
        &held_item_reduction_inputs, &projectile_effect_registry_names
    );
let pickle_entity_registry_names = graph.entities.values().map(|entity| (
    entity.class_name.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(&entity.class_name).to_owned(),
    entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name).to_owned(),
)).collect::<std::collections::BTreeMap<_, _>>();
let orespawn_adapter_active = crate::mods::registry::is_adapter_active(
    "orespawn", &target_mod_id, &target_package,
);
let lost_infinity_adapter_active = crate::mods::registry::is_adapter_active(
    "lost_infinity", &target_mod_id, &target_package,
);
let pickle_man_buff_items = if lost_infinity_adapter_active {
    crate::mods::lost_infinity::pickle_buff::discover_compiled_pickle_man_buffs(
        &held_item_reduction_inputs, &graph.class_files, &pickle_entity_registry_names
    )
} else {
    Vec::new()
};
let world_splitter_items =
    crate::conversion::combat::world_splitter::discover_compiled_world_splitters(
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
    crate::conversion::combat::recovery::discover_forbidden_blade_area_items(&held_item_reduction_inputs);
let name_selection_items =
    crate::conversion::combat::recovery::discover_name_selection_items_with_classes(
        &held_item_reduction_inputs, &graph.class_files
    );
let paired_weapon_reactions =
    crate::conversion::combat::paired_weapons::discover_paired_weapon_rules(&held_item_reduction_inputs);
let temporal_rewind_items =
    crate::conversion::combat::temporal_rewind::discover_temporal_rewind_items(&held_item_reduction_inputs);
if native_combat.is_none()
    && (!melee_potion_effect_items.is_empty()
        || !hotbar_death_save_items.is_empty()
        || !forbidden_blade_area_items.is_empty()
        || !pickle_man_buff_items.is_empty()
        || !name_selection_items.is_empty()
        || !paired_weapon_reactions.is_empty()
        || !temporal_rewind_items.is_empty()
        || !projectile_ward_hit_reactions.is_empty()
        || !cooldown_acceleration_hit_reactions.is_empty()
        || !potion_add_reactions.is_empty()
        || !owner_reactive_minions.is_empty()
        || !minion_summon_rules.is_empty()
        || !hotbar_minion_target_reactions.is_empty()
        || !damage_redirect_rules.is_empty())
{
    native_combat = Some(crate::conversion::combat::plan::NativeCombatPlan {
        source_class: "ItemCombatAbilityAdapter".to_owned(),
        ..Default::default()
    });
}
let hyper_knuckle_execute_items =
    crate::conversion::combat::recovery::discover_hyper_knuckle_execute_items_with_classes(
        &held_item_reduction_inputs, &graph.class_files
    );
if native_combat.is_none() && !hyper_knuckle_execute_items.is_empty() {
    native_combat = Some(crate::conversion::combat::plan::NativeCombatPlan {
        source_class: "CompiledWeaponAbilityAdapter".to_owned(),
        ..Default::default()
    });
}
let armor_auras = crate::conversion::combat::recovery::discover_armor_set_auras_with_effect_fields(
    &armor_aura_inputs, &projectile_effect_registry_names
);
if native_combat.is_none() && !armor_auras.is_empty() {
    native_combat = Some(crate::conversion::combat::plan::NativeCombatPlan {
        source_class: "ArmorAuraAdapter".to_owned(),
        ..Default::default()
    });
}
if let Some(combat) = native_combat.as_mut() {
    combat.melee_potion_effect_items = melee_potion_effect_items;
    combat.projectile_ward_hit_reactions = projectile_ward_hit_reactions;
    combat.cooldown_acceleration_hit_reactions = cooldown_acceleration_hit_reactions;
    combat.potion_add_reactions = potion_add_reactions;
    if !combat.potion_add_reactions.is_empty() {
        warnings.push(format!(
            "Recovered {} source-backed paired offhand harmful-effect cleanup callback(s) from IPotionReactive.",
            combat.potion_add_reactions.len()
        ));
    }
    warnings.extend(potion_add_reaction_warnings);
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
    combat.temporal_rewind_items = temporal_rewind_items;
    combat.equipment_reduction = crate::conversion::combat::paired_weapons::merge_paired_weapon_reactions(
        combat.equipment_reduction.take(), paired_weapon_reactions
    );
    if !combat.temporal_rewind_items.is_empty() {
        warnings.push(format!("Recovered {} temporal rewind item(s).", combat.temporal_rewind_items.len()));
    }
    if combat.equipment_reduction.as_ref().is_some_and(|p| !p.paired_weapon_reactions.is_empty()) {
        warnings.push(format!("Recovered {} paired-mode weapon rule(s).",
            combat.equipment_reduction.as_ref().map(|p| p.paired_weapon_reactions.len()).unwrap_or(0)));
    }
    if !combat.name_selection_items.is_empty() {
        warnings.push(format!(
            "Recovered {} source-driven item selection-mode cycling rule(s), including timed held-item group rotation.",
            combat.name_selection_items.len()
        ));
    }
    combat.hotbar_damage_charge_items =
        crate::conversion::combat::hotbar_charge::discover_hotbar_damage_charge_items(&held_item_reduction_inputs, roots);
    if !combat.hotbar_damage_charge_items.is_empty() {
        warnings.push(format!(
            "Recovered {} generic hotbar max-health damage charge hook(s).",
            combat.hotbar_damage_charge_items.len()
        ));
    }
    combat.max_health_attack_items =
        crate::conversion::combat::recovery::discover_max_health_attack_items(&held_item_reduction_inputs, &graph.class_files, roots);
    if !combat.max_health_attack_items.is_empty() {
        warnings.push(format!(
            "Recovered {} item hit hook(s) that delegate to max-health damage.",
            combat.max_health_attack_items.len()
        ));
    }
    combat.melee_true_damage_items =
        crate::conversion::combat::recovery::discover_melee_true_damage_items(&held_item_reduction_inputs);
    if !combat.melee_true_damage_items.is_empty() {
        warnings.push(format!(
            "Recovered {} source-driven max-health true-damage melee weapon(s) with lifesteal and/or kill rewards.",
            combat.melee_true_damage_items.len()
        ));
    }
    combat.effect_damage_rules = crate::conversion::combat::potion_damage::discover_potion_damage_rules(roots, &graph.class_files);
    let right_click_attacks = crate::conversion::combat::recovery::discover_right_click_true_damage_items_with_classes(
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
    let mut right_click_max_health = crate::conversion::combat::recovery::discover_right_click_max_health_items_with_effects(
        &held_item_reduction_inputs, &projectile_effect_registry_names
    );
    right_click_max_health.extend(
        crate::conversion::combat::recovery::discover_compiled_sniper_selection_items_with_classes(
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
    combat.right_click_target_effect_items =
        crate::conversion::combat::recovery::discover_right_click_target_effect_items(
            &held_item_reduction_inputs, &projectile_effect_registry_names
        );
    if !combat.right_click_target_effect_items.is_empty() {
        warnings.push(format!(
            "Recovered {} right-click ray-traced target potion effect item(s).",
            combat.right_click_target_effect_items.len()
        ));
    }
    let mode_switch_melee = crate::conversion::combat::recovery::discover_mode_switch_melee_items(
        &held_item_reduction_inputs
    );
    if !mode_switch_melee.is_empty() {
        warnings.push(format!(
            "Recovered {} source-driven two-mode melee ability/abilities.",
            mode_switch_melee.len()
        ));
    }
    combat.mode_switch_melee_items = mode_switch_melee;
    let name_selection = crate::conversion::combat::recovery::discover_name_selection_items(
        &held_item_reduction_inputs
    );
    if !name_selection.is_empty() {
        warnings.push(format!(
            "Recovered {} dynamic name-group selection weapon ability/abilities.",
            name_selection.len()
        ));
    }
    combat.name_selection_items = name_selection;
    let phantom_blade_items = crate::conversion::combat::recovery::discover_phantom_blade_items(
        &held_item_reduction_inputs
    );
    if !phantom_blade_items.is_empty() {
        warnings.push(format!(
            "Recovered {} source-driven teleport-and-harmful-effect-transfer weapon ability/abilities.",
            phantom_blade_items.len()
        ));
    }
    combat.phantom_blade_items = phantom_blade_items;

    let registered_mining_blocks = block_sources.iter()
        .map(|block| (block.registry_name.clone(), block.class_name.clone()))
        .collect::<Vec<_>>();
    combat.mining_bonus_drops =
        crate::conversion::combat::recovery::discover_mining_bonus_drops(
            roots, &held_item_reduction_inputs, &registered_mining_blocks
        );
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
    let armor_reduction = crate::conversion::combat::recovery::discover_equipment_damage_reduction(
        roots, &graph.class_files, &armor_reduction_inputs
    );
    let held_item_reductions =
        crate::conversion::combat::recovery::discover_held_item_reductions(&held_item_reduction_inputs);
    let true_damage_reductions = held_item_reductions.iter()
        .filter(|rule| rule.true_damage_reduction.is_some())
        .collect::<Vec<_>>();
    if !true_damage_reductions.is_empty() {
        warnings.push(format!(
            "Recovered {} separate IMaxReducible.trueReduceMaxDamage hook(s) for true-damage hits.",
            true_damage_reductions.len()
        ));
    }
    combat.equipment_reduction = crate::conversion::combat::recovery::merge_held_item_reductions(
        armor_reduction, held_item_reductions
    );
    let held_item_reactions =
        crate::conversion::combat::recovery::discover_held_item_reactions(&held_item_reduction_inputs);
    if !held_item_reactions.is_empty() {
        warnings.push(format!(
            "Recovered {} held-item damage reaction hook(s).",
            held_item_reactions.len()
        ));
    }
    combat.equipment_reduction = crate::conversion::combat::recovery::merge_held_item_reactions(
        combat.equipment_reduction.take(), held_item_reactions
    );
    let entity_class_to_registry_name = graph.entities.values().map(|entity| {
        (
            entity.class_name.rsplit('.').next().unwrap_or(&entity.class_name).to_owned(),
            entity.registry_name.rsplit(':').next().unwrap_or(&entity.registry_name).to_ascii_lowercase(),
        )
    }).collect::<BTreeMap<_, _>>();
    let (nullable_projectile_reactions, nullable_reaction_warnings) =
        crate::conversion::combat::nullable_projectiles::discover_nullable_projectile_reactions(
            &held_item_reduction_inputs, &entity_class_to_registry_name
        );
    warnings.extend(nullable_reaction_warnings);
    if !nullable_projectile_reactions.is_empty() {
        warnings.push(format!(
            "Recovered {} generic IMaxNullable radial projectile reaction(s).",
            nullable_projectile_reactions.len()
        ));
    }
    combat.equipment_reduction = crate::conversion::combat::nullable_projectiles::merge_nullable_projectile_reactions(
        combat.equipment_reduction.take(), nullable_projectile_reactions
    );
    let bound_target_restrictions =
        crate::conversion::combat::recovery::discover_bound_target_damage_restrictions(&held_item_reduction_inputs);
    if !bound_target_restrictions.is_empty() {
        warnings.push(format!(
            "Recovered {} expiring entity-binding damage restriction rule(s) from held items.",
            bound_target_restrictions.len()
        ));
    }
    combat.equipment_reduction = crate::conversion::combat::recovery::merge_bound_target_damage_restrictions(
        combat.equipment_reduction.take(), bound_target_restrictions
    );
    if !armor_auras.is_empty() {
        warnings.push(format!(
            "Recovered {} generic full-set armor tick aura(s), including health-scaled life-drain behavior.",
            armor_auras.len()
        ));
    }
    combat.equipment_reduction = crate::conversion::combat::recovery::merge_armor_set_auras(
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


    CombatRecoveryStage {
        native_combat,
        native_tool_charge_systems,
        orespawn_adapter_active,
        lost_infinity_adapter_active,
        pickle_man_buff_items,
        world_splitter_items,
        projectile_effect_registry_names,
    }
}
