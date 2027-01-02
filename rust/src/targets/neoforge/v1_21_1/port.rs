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

use crate::parsing::archive::extract_archive;
use crate::parsing::metadata::{infer_mod_metadata, ModMetadata};
use crate::discovery::mod_graph::{scan_mod_graph, AiTask, EntityMetadata};
use crate::targets::mcreator::elements::armor::{compiled_armor_stats, discover_armor_sources, source_armor_stats, ArmorSetSource};
use crate::targets::mcreator::elements::block::{
    discover_block_sources, is_plant_source, source_block_properties_with_registry_map, BlockSource,
};
use crate::targets::mcreator::elements::equipment::{compiled_tool_materials, discover_equipment_sources, source_tool_materials, EquipmentSource, ToolMaterialStats};
use crate::source::forge::common::items::actions::{
    scan_legacy_block_actions, scan_legacy_item_actions, LegacyBlockActionPlan,
    LegacyItemActionPlan, LegacyTeleportRoute,
};
use crate::source::forge::common::items::held_items::{LegacyEffectTickPlan, LegacyHeldItemPlan};
use crate::conversion::entities::legacy_interactions::{
    scan_legacy_mob_interactions_with_compiled, scan_legacy_specific_block_interactions,
    LegacyDeviantEntityInput, LegacyMobInteractionReport, LegacyMutationAttackBehavior,
};
use crate::mcreator_projectile::{discover_projectile_sources, ProjectileSource};
use crate::targets::neoforge::v1_21_1::docs::{default_docs_root, DocSearchResult, NeoForgeDocsIndex};
use crate::targets::neoforge::v1_21_1::resources::recipes::export_native_recipes;
use crate::targets::neoforge::v1_21_1::resources::recipes::NativeBrewingRecipe;
use crate::targets::neoforge::v1_21_1::resources::recipes::NativeRecipeReport;
use crate::conversion::blocks::block_entity::discover_block_entities;
use crate::conversion::blocks::fluid::discover_native_fluids;
use crate::targets::neoforge::v1_21_1::resources::fluid_textures::normalize_fluid_textures;
use crate::conversion::blocks::fluid::NativeFluidSource;
use crate::conversion::blocks::gui::discover_block_guis;
use crate::conversion::blocks::gui::NativeGuiPlan;
use crate::conversion::combat::health_overlay::NativeHealthOverlayPlan;
use crate::conversion::combat::plan::NativeCombatPlan;
use crate::conversion::entities::multilife::NativeMultiLifePlan;
use crate::conversion::recipes::machine_recipes::discover_compiled_native_machine_recipes;
use crate::conversion::recipes::machine_recipes::discover_native_machine_recipes;
use crate::targets::neoforge::v1_21_1::runtime::machine_recipes::write_machine_recipe_resources;
use crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::write_recipe_viewer_plugins;
use crate::conversion::recipes::machine_recipes::NativeMachineRecipePlan;
use crate::conversion::items::lore::{extract_legacy_lore, lore_component_expressions, LegacyLanguageLoreIndex};
use crate::conversion::items::recovery::*;
use crate::conversion::items::tool_recovery::*;
use crate::conversion::projectiles::*;
use crate::localization::{CreativeTabCatalog, CustomCreativeTab};
use crate::conversion::mappings::item_methods::{map_legacy_item_methods, ItemMethodMapping};
use crate::conversion::mappings::legacy_api::{map_legacy_api_methods, map_legacy_api_usages, LegacyApiMethodMapping};
use crate::source::version::detection::{detect_source_version, SourceVersionDetection};
use crate::targets::neoforge::v1_21_1::api::{target_api_dictionary, TargetApiMethod};
use crate::targets::neoforge::v1_21_1::project::{create_neoforge_project, NeoForgeProjectReport, DEFAULT_NEOFORGE_VERSION};
use crate::targets::neoforge::v1_21_1::resources::bridge::copy_source_resources;
use crate::discovery::project_scan::scan_project;

mod discovery_stage;
use discovery_stage::*;

mod entity_projectile_link_stage;
use entity_projectile_link_stage::*;

mod combat_recovery_stage;
use combat_recovery_stage::*;

mod legacy_behavior_recovery_stage;
use legacy_behavior_recovery_stage::*;

mod runtime_behavior_emit_stage;
use runtime_behavior_emit_stage::*;

mod legacy_spawn_eggs;
mod biome_lang;
mod random_spawn_block;
mod compiled_worldgen_stage;
use compiled_worldgen_stage::*;

mod resource_stage;
use resource_stage::*;

mod asset_recovery;
use asset_recovery::*;

mod model_recovery;
use model_recovery::*;

mod content_recovery;
use content_recovery::*;

mod resource_postprocess_stage;
use resource_postprocess_stage::*;

mod records;
use records::*;

mod report_types;
use report_types::{NativeArmorModelSource, NativeEntityModelSource, NativeProjectileModelSource};
pub use report_types::{
    NativeArmorPlan, NativeBlockEntityPlan, NativeBlockPlan, NativeEntityModelPlan, NativeEntityPlan,
    NativeFoodEffectPlan, NativeFoodPlan, NativeItemPlan, NativeProjectilePlan, NativeRawCubePickupPlan,
    NeoForgePortReport,
};

mod support;
use support::*;

mod plan_assembly_stage;
use plan_assembly_stage::*;

mod report_emit;
use report_emit::*;

mod content_localization_stage;
use content_localization_stage::*;

mod content_stage;
use content_stage::*;

mod projectile_emit;
use projectile_emit::*;

mod gui_emit;
use gui_emit::*;

mod entity_emit;
use entity_emit::*;

mod block_emit;
mod torch_block;
mod cake_block;
mod duplicator_log;
mod tint_block;
use block_emit::*;

mod item_emit;
use item_emit::*;

mod mod_emit;
use mod_emit::*;

mod creative_stage;
use creative_stage::*;

mod creative_emit;
use creative_emit::*;

mod legacy_behavior_emit;
use legacy_behavior_emit::*;

mod registry_emit;
use registry_emit::*;

mod resource_emit;
use resource_emit::*;

// Report DTOs and target plan types are defined in report_types.rs.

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
    crate::timing::lap("discover_sources");
    let source_stage = discover_port_sources(
        input_roots,
        mod_id_override,
        mod_name_override,
        package_override,
        docs_root,
    )?;
    let PortSourceStage {
        prepared,
        scan,
        source_metadata,
        graph,
        source_version,
        equipment,
        block_sources,
        armor_sources,
        projectile_sources,
        source_mod_id,
        target_mod_id,
        target_mod_name,
        target_package,
        native_registry_fields,
        docs_guidance,
        detected_domains,
        mut warnings,
    } = source_stage;
    let roots = &prepared.roots;
    crate::timing::lap("create_project");
    let target_project = create_neoforge_project(
        output_root, &target_mod_id, &target_mod_name, &target_package,
        neoforge_version, overwrite
    )?;

    warnings.extend(target_project.warnings.iter().cloned());

    crate::timing::lap("prepare_resources");
    let resource_stage = prepare_target_resources(
        roots,
        &prepared,
        &block_sources,
        output_root,
        &source_mod_id,
        &target_mod_id,
        &mut warnings,
    )?;
    let PortResourceStage {
        resources_root,
        resource_files_copied,
        resource_fallbacks,
        mut native_fluids,
        fluid_texture_files,
        native_recipes,
    } = resource_stage;

    crate::timing::lap("discover_content");
    let content_stage = discover_target_content(
        roots,
        &prepared,
        &graph,
        &equipment,
        &block_sources,
        &armor_sources,
        &native_registry_fields,
        &source_mod_id,
        &target_mod_id,
        &target_package,
        &source_version,
        output_root,
        &resources_root,
        resource_fallbacks,
        native_fluids,
        resource_files_copied,
        &mut warnings,
    )?;
    let PortContentStage {
        tool_records,
        mut item_records,
        block_records,
        native_guis,
        native_block_entities,
        native_machine_recipes,
        native_armors,
        native_armor_models,
        native_health_overlay,
        health_overlay_texture,
        native_fluids,
        resource_files_copied,
    } = content_stage;

    let ore_block_ids = block_records.iter()
        .filter(|block| block.properties.get("generated_deepslate_ore")
            .and_then(Value::as_bool) != Some(true))
        .filter(|block| {
            block.id.to_ascii_lowercase().contains("ore")
                || block.properties.get("legacy_ore_texture").and_then(Value::as_bool) == Some(true)
        })
        .map(|block| block.id.clone())
        .collect::<Vec<_>>();
    let deepslate_ore_block_ids = block_records.iter()
        .filter(|block| block.properties.get("has_deepslate_ore_variant")
            .and_then(Value::as_bool) == Some(true))
        .map(|block| block.id.clone())
        .collect::<Vec<_>>();
    let food_item_ids = item_records.iter()
        .filter(|item| item.food.is_some())
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    let ore_recipe_resources = crate::conversion::ore_modernization::expand_cooking_recipes(
        &resources_root,
        &target_mod_id,
        &ore_block_ids,
        &deepslate_ore_block_ids,
        &food_item_ids,
    )?;
    if !ore_recipe_resources.is_empty() {
        warnings.push(format!(
            "Generated {} additional ore/food cooking recipe and unlock resource(s).",
            ore_recipe_resources.len()
        ));
    }

    crate::timing::lap("combat");
    let CombatRecoveryStage {
        mut native_combat,
        native_tool_charge_systems,
        orespawn_adapter_active,
        lost_infinity_adapter_active,
        pickle_man_buff_items,
        world_splitter_items,
        projectile_effect_registry_names,
    } = recover_combat_stage(CombatRecoveryStageContext {
        roots,
        prepared: &prepared,
        graph: &graph,
        native_armors: &native_armors,
        equipment: &equipment,
        item_records: &item_records,
        tool_records: &tool_records,
        block_sources: &block_sources,
        source_mod_id: &source_mod_id,
        target_mod_id: &target_mod_id,
        target_package: &target_package,
        warnings: &mut warnings,
    });

    crate::timing::lap("entity_projectile");
    let EntityProjectileLinkStage {
        native_entities,
        native_multi_life,
        native_raw_cube_pickups,
        native_entity_model_sources,
        native_entity_models,
        native_projectile_records,
        native_projectile_models,
    } = link_entity_projectile_assets(EntityProjectileLinkContext {
        roots,
        prepared: &prepared,
        graph: &graph,
        equipment: &equipment,
        item_records: &mut item_records,
        projectile_sources: &projectile_sources,
        projectile_effect_registry_names: &projectile_effect_registry_names,
        source_mod_id: &source_mod_id,
        target_mod_id: &target_mod_id,
        target_package: &target_package,
        resources_root: &resources_root,
        native_combat: &mut native_combat,
        warnings: &mut warnings,
    });

    crate::timing::lap("creative_tabs");
    let CreativeTabRecoveryStage { catalog: creative_tab_catalog, assignments: creative_tab_assignments } =
        discover_creative_tabs(
            roots, &item_records, &tool_records, &block_records, &native_armors,
            &equipment, &block_sources, &native_registry_fields, &mut warnings,
        );

    crate::timing::lap("legacy_behavior");
    let LegacyBehaviorRecoveryStage {
        legacy_mob_interactions,
        legacy_potion_effects,
        legacy_held_items,
        legacy_effect_ticks,
        legacy_item_actions,
        legacy_block_actions,
    } = recover_legacy_behavior_stage(LegacyBehaviorRecoveryContext {
        roots,
        equipment: &equipment,
        block_sources: &block_sources,
        native_registry_fields: &native_registry_fields,
        native_entities: &native_entities,
        graph: &graph,
        item_records: &item_records,
        native_projectile_records: &native_projectile_records,
        source_mod_id: &source_mod_id,
        target_mod_id: &target_mod_id,
        native_combat: &mut native_combat,
        warnings: &mut warnings,
    });

    crate::timing::lap("native_registries");
    let mut generated_java_files = write_native_registries(
        output_root,
        &resources_root,
        &target_package,
        &target_mod_id,
        &source_mod_id,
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
    crate::timing::lap("multi_life");
    emit_registry_dependent_multi_life_runtime(
        output_root, &target_package, native_multi_life.as_ref(), &native_block_entities, &mut generated_java_files
    )?;
    crate::timing::lap("native_resources");
    let mut generated_resource_files = write_native_resources(
        &resources_root, &target_mod_id, &item_records, &tool_records, &block_records, &native_armors, &native_fluids
    )?;
    generated_resource_files.extend(ore_recipe_resources);
    crate::timing::lap("armor_names");
    apply_recovered_armor_display_names(roots, &source_mod_id, &resources_root, &target_mod_id, &native_armors);
    crate::timing::lap("localization");
    let returning_projectile_model_items = native_projectile_records.iter()
        .filter(|projectile| projectile.impact.as_ref()
            .is_some_and(|impact| impact.return_behavior.is_some()))
        .flat_map(|projectile| projectile.bound_item.iter().chain(projectile.bound_items.iter()))
        .map(|item| normalized_id(item.as_str()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    complete_content_localization(ContentLocalizationContext {
        roots,
        source_mod_id: &source_mod_id,
        target_mod_id: &target_mod_id,
        resources_root: &resources_root,
        creative_tab_catalog: &creative_tab_catalog,
        native_guis: &native_guis,
        legacy_potion_effects: &legacy_potion_effects,
        legacy_held_items: &legacy_held_items,
        returning_projectile_model_items: &returning_projectile_model_items,
        native_combat: &native_combat,
        item_records: &item_records,
        tool_records: &tool_records,
        health_overlay_texture,
        generated_resource_files: &mut generated_resource_files,
    })?;

    crate::timing::lap("recipes_structures");
    prepare_recipe_and_structure_resources(
        &resources_root, &target_mod_id, fluid_texture_files, &native_machine_recipes,
        &mut generated_resource_files, &mut warnings,
    );

    crate::timing::lap("compiled_worldgen");
    run_compiled_worldgen_stage(CompiledWorldgenStageContext {
        input_roots,
        roots,
        graph: &graph,
        native_entities: &native_entities,
        native_combat: &mut native_combat,
        source_mod_id: &source_mod_id,
        target_mod_id: &target_mod_id,
        target_package: &target_package,
        output_root,
        resources_root: &resources_root,
        orespawn_adapter_active,
        generated_java_files: &mut generated_java_files,
        generated_resource_files: &mut generated_resource_files,
        warnings: &mut warnings,
    });

    match legacy_spawn_eggs::write(output_root, &resources_root, &target_package, &target_mod_id, &graph) {
        Ok(0) => {}
        Ok(count) => warnings.push(format!("Generated {count} colored spawn egg item(s) from the legacy entity registrations.")),
        Err(error) => warnings.push(format!("Could not generate spawn eggs: {error:#}")),
    }

    crate::timing::lap("runtime_behavior");
    emit_runtime_behavior_stage(RuntimeBehaviorEmitContext {
        output_root,
        resources_root: &resources_root,
        target_package: &target_package,
        target_mod_id: &target_mod_id,
        lost_infinity_adapter_active,
        native_combat: &mut native_combat,
        native_multi_life: &native_multi_life,
        pickle_man_buff_items: &pickle_man_buff_items,
        world_splitter_items: &world_splitter_items,
        native_tool_charge_systems: &native_tool_charge_systems,
        item_records: &item_records,
        block_records: &block_records,
        native_block_entities: &native_block_entities,
        tool_records: &tool_records,
        native_armors: &native_armors,
        native_entities: &native_entities,
        legacy_potion_effects: &legacy_potion_effects,
        generated_java_files: &mut generated_java_files,
        generated_resource_files: &mut generated_resource_files,
        warnings: &mut warnings,
    })?;

    crate::timing::lap("normalize_models");
    normalize_generated_model_resources(&resources_root, &source_mod_id, &target_mod_id, &mut warnings);

    crate::timing::lap("plan_assembly");
    let PortPlanAssembly {
        items,
        blocks,
        entities,
        armor_sets,
        projectiles,
        native_projectiles,
        detected_item_methods,
        detected_legacy_api_methods,
    } = assemble_port_plans(PortPlanAssemblyContext {
        roots,
        source_version: &source_version,
        item_records: &item_records,
        tool_records: &tool_records,
        block_records: &block_records,
        native_entities: &native_entities,
        native_armors: &native_armors,
        equipment: &equipment,
        projectile_sources: &projectile_sources,
        native_projectile_records: &native_projectile_records,
        native_fluids: &native_fluids,
        warnings: &mut warnings,
    });

    warnings.push("Unsupported custom Java methods, event handlers, networking, capabilities, custom goal implementations, block entities, and renderer/model behavior are not copied blindly; they require dedicated API-aware adapters.".to_owned());

    let source_file_counts = scan.root_scans.iter().flat_map(|root| root.file_counts.iter())
        .fold(BTreeMap::<String, usize>::new(), |mut counts, (extension, count)| {
            *counts.entry(extension.clone()).or_insert(0) += count;
            counts
        });
    crate::timing::lap("finalize_layout");
    finalize_target_resource_layout(output_root, &target_mod_id, &graph.java_files, &mut warnings);

    match biome_lang::write(&resources_root) {
        Ok(0) => {}
        Ok(count) => warnings.push(format!("Added {count} biome display name(s) to the language file.")),
        Err(error) => warnings.push(format!("Could not write biome names: {error:#}")),
    }

    crate::timing::lap("recipe_viewers");
    let mut recipe_viewer_content_candidates = BTreeMap::new();
    for item in &item_records {
        recipe_viewer_content_candidates.insert(
            format!("{source_mod_id}:{}", item.id),
            crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::registered_content_candidate_display(
                &item.source_text, &item.id
            ),
        );
    }
    for tool in &tool_records {
        recipe_viewer_content_candidates.insert(
            format!("{source_mod_id}:{}", tool.id),
            crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::registered_content_candidate_display(
                &tool.source_text, &tool.id
            ),
        );
    }
    for block in &block_records {
        recipe_viewer_content_candidates.insert(
            format!("{source_mod_id}:{}", block.id),
            crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::registered_content_candidate_display(
                &block.source_text, &block.id
            ),
        );
    }
    let recipe_viewer_blocks = block_records.iter().map(|block| {
        crate::targets::neoforge::v1_21_1::runtime::recipe_viewers::RecipeViewerBlock {
            id: block.id.clone(),
            destroy_tool: block.properties.get("destroy_tool").and_then(Value::as_str).map(str::to_owned),
            harvest_level: block.properties.get("harvest_level").and_then(Value::as_u64),
            requires_correct_tool: block.properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false),
        }
    }).collect::<Vec<_>>();
    let viewer_output = write_recipe_viewer_plugins(
        output_root,
        &resources_root,
        &target_package,
        &target_mod_id,
        &native_machine_recipes,
        &native_fluids,
        &recipe_viewer_content_candidates,
        &native_entities,
        &recipe_viewer_blocks,
        native_combat.as_ref().map(|combat| combat.mining_bonus_drops.as_slice()).unwrap_or(&[]),
        &legacy_mob_interactions,
        &legacy_item_actions.iter().filter_map(|action| serde_json::to_value(action).ok()).collect::<Vec<_>>(),
    )?;
    generated_java_files.extend(viewer_output.generated_java_files);
    generated_resource_files.extend(viewer_output.generated_resource_files);
    let recipe_viewers = viewer_output.report;
    if recipe_viewers.unsupported_machine_recipes > 0 {
        warnings.push(format!(
            "Excluded {} recovered custom machine recipe(s) from JEI/EMI because their runtime adapter is not yet supported.",
            recipe_viewers.unsupported_machine_recipes
        ));
    }

    crate::timing::lap("report");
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
        recipe_viewers,
        generated_java_files,
        generated_resource_files,
        detected_domains,
        docs_guidance,
        analysis_file: analysis_file.clone(),
        warnings,
    };

    write_port_report_files(output_root, &target_mod_name, &target_package, neoforge_version, &report)?;

    Ok(report)
}

// Source recovery helpers are grouped in content_recovery.rs.
// Creative-tab membership recovery is implemented in creative_stage.rs.

// Content-record deduplication lives in content_recovery.rs.

// Armor model recovery is implemented in model_recovery.rs.

// Entity and projectile visual recovery is implemented in model_recovery.rs.

// Source texture and icon recovery is implemented in asset_recovery.rs.




#[cfg(test)]
mod tests;
