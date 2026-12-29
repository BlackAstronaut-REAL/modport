//! Final NeoForge port report and status-file writer.
//!
//! Receives the fully assembled report and emits the stable machine-readable
//! analysis/status artifacts without owning conversion or discovery decisions.

use super::*;

pub(super) fn write_port_report_files(
    output_root: &Path,
    target_mod_name: &str,
    target_package: &str,
    neoforge_version: &str,
    report: &NeoForgePortReport,
) -> Result<()> {
if let Some(parent) = report.analysis_file.parent() { fs::create_dir_all(parent)?; }
fs::write(&report.analysis_file, format!("{}\n", serde_json::to_string_pretty(&report)?))
    .with_context(|| format!("writing conversion analysis {}", report.analysis_file.display()))?;

let status = json!({
    "format_version": 1,
    "target": {
        "loader": "NeoForge",
        "minecraft_version": "1.21.1",
        "neoforge_version": neoforge_version,
        "java": 21
    },
    "source_mod_id": report.source_mod_id,
    "target_mod_id": report.target_mod_id,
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
        "jei_recipe_categories": report.recipe_viewers.jei_categories,
        "emi_recipe_categories": report.recipe_viewers.emi_categories,
        "machine_recipe_viewer_entries": report.recipe_viewers.machine_recipes_registered,
        "unsupported_machine_recipe_viewer_entries": report.recipe_viewers.unsupported_machine_recipes,
        "mob_drop_viewer_entries": report.recipe_viewers.mob_drop_entries,
        "block_drop_viewer_entries": report.recipe_viewers.block_drop_entries,
        "other_loot_viewer_entries": report.recipe_viewers.other_loot_entries,
        "acquisition_catalog": report.recipe_viewers.acquisition_catalog,
        "resource_files": report.resource_files_copied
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


    Ok(())
}
