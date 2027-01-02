//! Entity and projectile model/resource association stage.
//!
//! Builds normalized entity/projectile plans, links source-backed model and
//! texture assets, associates generic item launchers, and enriches combat
//! with recovered projectile trail profiles.

use super::*;

pub(super) struct EntityProjectileLinkContext<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) prepared: &'a PreparedSources,
    pub(super) graph: &'a crate::discovery::mod_graph::ModGraph,
    pub(super) equipment: &'a [EquipmentSource],
    pub(super) item_records: &'a mut [ItemRecord],
    pub(super) projectile_sources: &'a [ProjectileSource],
    pub(super) projectile_effect_registry_names: &'a BTreeMap<String, String>,
    pub(super) source_mod_id: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) target_package: &'a str,
    pub(super) resources_root: &'a Path,
    pub(super) native_combat: &'a mut Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) struct EntityProjectileLinkStage {
    pub(super) native_entities: Vec<EntityMetadata>,
    pub(super) native_multi_life: Option<crate::conversion::entities::multilife::NativeMultiLifePlan>,
    pub(super) native_raw_cube_pickups: Vec<NativeRawCubePickupPlan>,
    pub(super) native_entity_model_sources: Vec<NativeEntityModelSource>,
    pub(super) native_entity_models: Vec<NativeEntityModelPlan>,
    pub(super) native_projectile_records: Vec<crate::conversion::projectiles::ProjectileRecord>,
    pub(super) native_projectile_models: Vec<NativeProjectileModelSource>,
}

pub(super) fn projectile_launcher_item_ids(
    item_records: &[ItemRecord],
    equipment: &[EquipmentSource],
) -> BTreeSet<String> {
    let mut ids = item_records.iter().map(|item| item.id.clone()).collect::<BTreeSet<_>>();
    ids.extend(
        equipment.iter()
            .filter(|source| source.tool_type.is_some())
            .map(|source| normalized_id(&source.registry_name))
            .filter(|registry_name| !registry_name.is_empty())
    );
    ids
}

pub(super) fn link_entity_projectile_assets(
    context: EntityProjectileLinkContext<'_>,
) -> EntityProjectileLinkStage {
    let EntityProjectileLinkContext {
        roots, prepared, graph, equipment, item_records, projectile_sources,
        projectile_effect_registry_names, source_mod_id, target_mod_id, target_package,
        resources_root, mut native_combat, mut warnings,
    } = context;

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
crate::timing::lap("e_registry_scan");
if let Ok(index) = crate::discovery::compiled_registry::scan_compiled_registrations(roots) {
    let flyers = crate::source::forge::common::entities::flying::flying_entity_classes(&index);
    let aquatic_mobs = crate::source::forge::common::entities::flying::water_entity_classes(&index);
    for entity in &mut native_entities {
        let simple = entity.class_name.rsplit(['.', '/']).next().unwrap_or(&entity.class_name);
        if flyers.contains(simple) { entity.flying_mob = true; }
        if aquatic_mobs.contains(simple) { entity.water_mob = true; }
    }
}
crate::timing::lap("e_multilife");
let mut native_multi_life = crate::conversion::entities::multilife::discover_multi_life_entities(&graph, &native_entities, target_mod_id);
if let Some(life) = native_multi_life.as_ref() {
    if !life.entities.is_empty() {
        warnings.push(format!(
            "Recovered persistent multi-life behavior for {} registered entity type(s) from {} source base class(es).",
            life.entities.len(), life.detected_base_classes.len()
        ));
    }
    if let Some(cthulhu) = life.cthulhu_boss.as_ref() {
        warnings.push(format!(
            "Recovered Cthulhu's three-phase 15,000-life encounter plan (registered boss: {}).",
            cthulhu.entity_registry_name
        ));
        if cthulhu.spawner_block_registry_name.is_none() {
            warnings.push("Cthulhu's Rift Generator block registration was not resolved; the dedicated boss AI will be emitted without the four-block summoning ritual.".to_owned());
        }
    }
    if let Some(droid_boss) = life.droid_boss.as_ref() {
        warnings.push(format!(
            "Recovered Droid Boss's form-0 death transition with {} fixed arena copies and its form-1 encounter transition.",
            droid_boss.clone_positions.len()
        ));
        if droid_boss.urogo_registry_name.is_none() {
            warnings.push(
                "Droid Boss's final Urogo spawn was not emitted because EntityUrogo has no resolved registry entry.".to_owned()
            );
        }
    }
    let protected_bosses = life.entities.iter()
        .filter(|entity| entity.minion_protection.is_some()).count();
    if protected_bosses > 0 {
        warnings.push(format!(
            "Recovered arena minion protection for {protected_bosses} entity type(s); the guard blocks converted true damage only while matching minions remain in the source arena."
        ));
    }
}

crate::timing::lap("e_raw_cubes");
let native_raw_cube_pickups = collect_native_raw_cube_pickups(
    &graph, &native_entities, &equipment, &item_records
);
for pickup in &native_raw_cube_pickups {
    warnings.extend(pickup.warnings.iter().cloned());
}
crate::timing::lap("e_entity_models");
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
// Include registered tiered tools as launcher candidates too. Their generated
// launcher subclasses retain the recovered TierItem constructor while supplying
// the source-backed projectile use hook.
crate::timing::lap("e_projectiles");
let launchable_item_ids = projectile_launcher_item_ids(item_records, equipment);
let mut native_projectile_records = collect_native_projectiles(
    &projectile_sources, &equipment, &launchable_item_ids,
    &projectile_effect_registry_names, &graph.class_files
);
for projectile in &native_projectile_records {
    let Some(profile) = projectile.impact.as_ref() else { continue; };
    if profile.child_spawns.is_empty() { continue; }
    let launchers = if projectile.bound_items.is_empty() {
        "unlinked launcher".to_owned()
    } else {
        projectile.bound_items.join(", ")
    };
    let children = profile.child_spawns.iter()
        .map(|child| child.child_registry_name.as_str())
        .collect::<Vec<_>>().join(", ");
    warnings.push(format!(
        "Recovered generic parent-tick child-projectile emission for '{}' from weapon item(s) [{}], spawning [{}].",
        projectile.id, launchers, children
    ));
        if profile.direct_hit_damage.is_some() || profile.kill_target_on_direct_hit {
            let item_ids = if projectile.bound_items.is_empty() {
                "unlinked launcher".to_owned()
            } else {
                projectile.bound_items.join(", ")
            };
            warnings.push(format!(
                "Generic direct-hit damage/kill adapter recovered for projectile '{}' from weapon item(s) [{}].",
                projectile.id, item_ids
            ));
        }
        if profile.area_radius.is_some() || !profile.area_effects.is_empty() {
            let item_ids = if projectile.bound_items.is_empty() {
                "unlinked launcher".to_owned()
            } else {
                projectile.bound_items.join(", ")
            };
            warnings.push(format!(
                "Generic area-impact adapter recovered for projectile '{}' from weapon item(s) [{}].",
                projectile.id, item_ids
            ));
        }
}
if let Some(ozor) = native_multi_life.as_mut().and_then(|plan| plan.ozor_boss.as_mut()) {
    if ozor.laser_projectile_registry_name.is_none() {
        ozor.laser_projectile_registry_name = native_projectile_records.iter()
            .find(|projectile| projectile.class_name.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(&projectile.class_name) == "EntityLaserBlast")
            .map(|projectile| projectile.id.clone());
    }
    if ozor.decoy_registry_name.is_none() {
        ozor.decoy_registry_name = graph.registry_names.iter()
            .find(|entry| entry.0.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(entry.0.as_str()) == "EntityOzorDecoy")
            .map(|entry| entry.1.clone())
            .or_else(|| native_entities.iter()
                .find(|entity| entity.class_name.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(&entity.class_name) == "EntityOzorDecoy")
                .map(|entity| entity.registry_name.clone()));
    }
    if ozor.protected_effect_registry_name.is_none() {
        ozor.protected_effect_registry_name = graph.field_registry.iter()
            .find(|entry| entry.0.ends_with("PotionInit#PROTECTED"))
            .map(|entry| entry.1.clone());
    }
    if ozor.laser_projectile_registry_name.is_none() {
        warnings.push("Ozor fire-mode timing was recovered, but EntityLaserBlast is not registered; projectile attacks cannot be emitted.".to_owned());
    }
    if ozor.decoy_registry_name.is_none() {
        warnings.push("Ozor illusion timing was recovered, but EntityOzorDecoy is not registered; decoys cannot be spawned.".to_owned());
    }
    if ozor.protected_effect_registry_name.is_none() {
        warnings.push("Ozor protected phase was recovered, but PotionInit.PROTECTED is not mapped to a registered MobEffect.".to_owned());
    }
}
for projectile in &mut native_projectile_records {
    projectile.source_path = prepared.display_source_path(&projectile.source_path);
}
if let Some(vycellia) = native_multi_life.as_mut().and_then(|plan| plan.vycellia_boss.as_mut()) {
    if vycellia.spider_blast_registry_name.is_none() {
        vycellia.spider_blast_registry_name = native_projectile_records.iter()
            .find(|projectile| projectile.class_name.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(&projectile.class_name) == "EntitySpiderBlast")
            .map(|projectile| projectile.id.clone());
    }
    if vycellia.gloom_spell_registry_name.is_none() {
        vycellia.gloom_spell_registry_name = native_projectile_records.iter()
            .find(|projectile| projectile.class_name.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(&projectile.class_name) == "EntityGloomSpell")
            .map(|projectile| projectile.id.clone());
    }
    if vycellia.deviant_spider_registry_name.is_none() {
        vycellia.deviant_spider_registry_name = graph.registry_names.iter()
            .find(|entry| entry.0.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(entry.0.as_str()) == "EntityDeviantSpider")
            .map(|entry| entry.1.clone());
    }
    if vycellia.deviant_cave_spider_registry_name.is_none() {
        vycellia.deviant_cave_spider_registry_name = graph.registry_names.iter()
            .find(|entry| entry.0.rsplit(|ch: char| !ch.is_ascii_alphanumeric()).next().unwrap_or(entry.0.as_str()) == "EntityDeviantCaveSpider")
            .map(|entry| entry.1.clone());
    }
    if vycellia.spider_blast_registry_name.is_none() || vycellia.gloom_spell_registry_name.is_none() {
        warnings.push("Vycellia's attack cadence was recovered, but one or more projectile registrations are missing; those attacks will be skipped.".to_owned());
    }
    if vycellia.deviant_spider_registry_name.is_none() || vycellia.deviant_cave_spider_registry_name.is_none() {
        warnings.push("Vycellia's timed minion waves were recovered, but one or more deviant spider registrations are missing; unavailable variants will be skipped.".to_owned());
    }
}
let native_projectile_models = collect_native_projectile_models(
    &graph, &native_projectile_records, roots, &resources_root,
    &source_mod_id, &target_mod_id, &target_package, &mut warnings
);
for item in item_records.iter_mut() {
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
        Some(crate::conversion::combat::plan::NativeProjectileTrailRule {
            projectile_registry_name: projectile.id.clone(),
            particle_registry_name: profile.0,
            particles_per_tick: profile.1,
        })
    })
    .collect::<Vec<_>>();
if !projectile_trails.is_empty() {
    if native_combat.is_none() {
        *native_combat = Some(crate::conversion::combat::plan::NativeCombatPlan {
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


    EntityProjectileLinkStage {
        native_entities,
        native_multi_life,
        native_raw_cube_pickups,
        native_entity_model_sources,
        native_entity_models,
        native_projectile_records,
        native_projectile_models,
    }
}
