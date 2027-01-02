//! Recovery stage for legacy mob, item, block, and potion behavior plans.
//!
//! This stage discovers normalized behavior plans and diagnostics only; the
//! corresponding NeoForge runtime output remains in the target emitters/stages.

use super::*;

pub(super) struct LegacyBehaviorRecoveryContext<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) equipment: &'a [EquipmentSource],
    pub(super) block_sources: &'a [BlockSource],
    pub(super) native_registry_fields: &'a BTreeMap<String, BTreeSet<String>> ,
    pub(super) native_entities: &'a [EntityMetadata],
    pub(super) graph: &'a crate::discovery::mod_graph::ModGraph,
    pub(super) item_records: &'a [ItemRecord],
    pub(super) native_projectile_records: &'a [crate::conversion::projectiles::ProjectileRecord],
    pub(super) source_mod_id: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) native_combat: &'a mut Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) struct LegacyBehaviorRecoveryStage {
    pub(super) legacy_mob_interactions: crate::conversion::entities::legacy_interactions::LegacyMobInteractionReport,
    pub(super) legacy_potion_effects: Vec<crate::conversion::combat::plan::NativeLegacyPotionEffect>,
    pub(super) legacy_held_items: Vec<crate::source::forge::common::items::held_items::LegacyHeldItemPlan>,
    pub(super) legacy_effect_ticks: Vec<crate::source::forge::common::items::held_items::LegacyEffectTickPlan>,
    pub(super) legacy_item_actions: Vec<crate::source::forge::common::items::actions::LegacyItemActionPlan>,
    pub(super) legacy_block_actions: Vec<crate::source::forge::common::items::actions::LegacyBlockActionPlan>,
}

pub(super) fn recover_legacy_behavior_stage(
    context: LegacyBehaviorRecoveryContext<'_>,
) -> LegacyBehaviorRecoveryStage {
    let LegacyBehaviorRecoveryContext {
        roots, equipment, block_sources, native_registry_fields, native_entities, graph,
        item_records, native_projectile_records, source_mod_id, target_mod_id,
        mut native_combat, mut warnings,
    } = context;

let mut legacy_mob_interactions = scan_legacy_mob_interactions_with_compiled(
    roots, &equipment, &native_registry_fields, &native_entities, &graph.class_files
);
let (mob_item_interactions, mob_item_warnings) =
    crate::conversion::entities::legacy_interactions::scan_legacy_specific_mob_interactions(
        roots, &native_entities, &native_registry_fields
    );
legacy_mob_interactions.mob_item_interactions = mob_item_interactions;
legacy_mob_interactions.warnings.extend(mob_item_warnings);

let projectile_block_drops =
    crate::conversion::entities::legacy_interactions::scan_legacy_projectile_block_drops_with_compiled(
        roots, target_mod_id, &native_registry_fields, native_projectile_records, &graph.class_files
    );
legacy_mob_interactions.projectile_block_drops.extend(projectile_block_drops);
legacy_mob_interactions.projectile_block_drops.sort_by(|left, right| (
    &left.projectile_registry_name,
    &left.required_block_registry_name,
    &left.drop_item_registry_name,
    left.drop_count,
    left.removes_block,
).cmp(&(
    &right.projectile_registry_name,
    &right.required_block_registry_name,
    &right.drop_item_registry_name,
    right.drop_count,
    right.removes_block,
)));
legacy_mob_interactions.projectile_block_drops.dedup_by(|left, right| {
    left.projectile_registry_name == right.projectile_registry_name
        && left.required_block_registry_name == right.required_block_registry_name
        && left.drop_item_registry_name == right.drop_item_registry_name
        && left.drop_count == right.drop_count
        && left.removes_block == right.removes_block
});
if native_combat.is_none()
    && legacy_mob_interactions.supermutation_ai.iter()
        .any(|behavior| behavior.ranged_projectile_damage_divisor.is_some())
{
    *native_combat = Some(crate::conversion::combat::plan::NativeCombatPlan {
        source_class: "LegacyRangedProjectileDamageAdapter".to_owned(),
        ..Default::default()
    });
}
let (block_interactions, block_interaction_warnings) =
    scan_legacy_specific_block_interactions(&block_sources, &native_registry_fields);
legacy_mob_interactions.block_interactions = block_interactions;
legacy_mob_interactions.warnings.extend(block_interaction_warnings);
let (special_harvests, special_harvest_warnings) =
    crate::conversion::entities::legacy_interactions::scan_legacy_special_harvests(&block_sources, &native_registry_fields);
legacy_mob_interactions.special_harvests = special_harvests;
legacy_mob_interactions.warnings.extend(special_harvest_warnings);
legacy_mob_interactions.warnings.sort();
legacy_mob_interactions.warnings.dedup();
if !legacy_mob_interactions.is_empty() {
    warnings.push(format!(
        "Recovered {} deviator item(s), {} mob analyzer charge sequence(s), {} species-specific deviant input/output trade(s), {} generic mob right-click interaction(s), {} simple block-use interaction(s), {} ISpecialHarvest block contract(s) ({} executable), and {} projectile block-impact reward branch(es).",
        legacy_mob_interactions.deviator_items.len(),
        legacy_mob_interactions.analyzers.len(),
        legacy_mob_interactions.deviant_entity_inputs.len(),
        legacy_mob_interactions.mob_item_interactions.len(),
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
        warnings.push(format!(
            "Supermutation supports synchronized mutation state and recovered stage textures, applies {movement_updates} mutation-scaled movement update(s), and emits {ranged_updates} mutation-scaled mutable ranged goal(s)."
        ));
    }
}
if !legacy_mob_interactions.mutation_attacks.is_empty() {
    let fixed = legacy_mob_interactions.mutation_attacks.iter()
        .filter(|attack| attack.divisor_per_mutation == 0.0)
        .count();
    let scaled = legacy_mob_interactions.mutation_attacks.len() - fixed;
    warnings.push(format!(
        "Recovered {fixed} fixed and {scaled} mutation-scaled max-health attack profile(s) from registered entity attack methods."
    ));
}
let legacy_potion_effects = crate::conversion::combat::potion_effects::discover_legacy_potion_effects(roots, &graph.class_files);
let legacy_effect_fields: BTreeSet<String> = legacy_potion_effects.iter()
    .filter(|effect| !effect.field_name.trim().is_empty())
    .map(|effect| effect.field_name.clone())
    .collect();
let mut legacy_held_items = crate::source::forge::common::items::held_items::scan_legacy_held_items_with_blocks(
    roots, &equipment, &legacy_effect_fields, &block_sources
);
legacy_held_items.retain(|plan| item_records.iter().any(|item| item.id == plan.registry_name)
    || (plan.mode_update.is_some() && equipment.iter().any(|tool| tool.element_type == "tool" && tool.registry_name == plan.registry_name)));

// Name-selection weapons are advanced by the dedicated selection runtime, which
// also synchronizes CustomModelData and plays the source cycle cue. Do not emit
// their generic heldTick adapter as well or the same characters_data state is
// advanced twice every five ticks.
let dedicated_selection_items = native_combat.as_ref()
    .map(|combat| combat.name_selection_items.iter()
        .map(|rule| rule.registry_name.clone())
        .collect::<BTreeSet<_>>())
    .unwrap_or_default();
for plan in &mut legacy_held_items {
    if dedicated_selection_items.contains(&plan.registry_name) {
        plan.held_state_tick = None;
    }
}
if !legacy_held_items.is_empty() {
    warnings.push(format!(
        "Recovered {} registered item interaction/lifecycle adapter(s), including {} held-tick sound(s), {} use-action adapter(s), {} block-placement hook(s), {} finish-use adapter(s), and {} inventory-state tick adapter(s).",
        legacy_held_items.len(),
        legacy_held_items.iter().filter(|plan| plan.held_sound_id.is_some()).count(),
        legacy_held_items.iter().filter(|plan| plan.use_sound_id.is_some() || plan.effect_field.is_some()
            || plan.use_toggle_boolean_tag.is_some() || plan.use_integer_mode_tag.is_some()
            || plan.use_consumes_item || plan.use_damage_amount > 0).count(),
        legacy_held_items.iter().filter(|plan| plan.use_on_block.is_some()).count(),
        legacy_held_items.iter().filter(|plan| plan.finish_effect_field.is_some() || plan.finish_consumes_item).count(),
        legacy_held_items.iter().filter(|plan| plan.inventory_tick.is_some()).count()
    ));
    let placement_items = legacy_held_items.iter()
        .filter(|plan| plan.use_on_block.is_some())
        .map(|plan| plan.registry_name.clone())
        .collect::<Vec<_>>();
    if !placement_items.is_empty() {
        warnings.push(format!(
            "Generic Item#useOn block placement adapter emitted for: {}.",
            placement_items.join(", ")
        ));
    }
    let finish_items = legacy_held_items.iter()
        .filter(|plan| plan.finish_effect_field.is_some() || plan.finish_consumes_item)
        .map(|plan| plan.registry_name.clone())
        .collect::<Vec<_>>();
    if !finish_items.is_empty() {
        warnings.push(format!(
            "Generic Item#finishUsingItem effect/consumption adapter emitted for: {}.",
            finish_items.join(", ")
        ));
    }
    let inventory_tick_items = legacy_held_items.iter()
        .filter(|plan| plan.inventory_tick.is_some())
        .map(|plan| plan.registry_name.clone())
        .collect::<Vec<_>>();
    if !inventory_tick_items.is_empty() {
        warnings.push(format!(
            "Generic Item#inventoryTick stack-state adapter emitted for: {}.",
            inventory_tick_items.join(", ")
        ));
    }
    warnings.extend(legacy_held_items.iter().flat_map(|plan| plan.warnings.iter().cloned()));
}
let available_projectiles: BTreeMap<String, String> = native_projectile_records.iter()
    .map(|projectile| (projectile.class_name.clone(), projectile.id.clone()))
    .collect();
let legacy_effect_ticks = crate::source::forge::common::items::held_items::scan_legacy_effect_tick_runtime_with_classes(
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

    LegacyBehaviorRecoveryStage {
        legacy_mob_interactions,
        legacy_potion_effects,
        legacy_held_items,
        legacy_effect_ticks,
        legacy_item_actions,
        legacy_block_actions,
    }
}
