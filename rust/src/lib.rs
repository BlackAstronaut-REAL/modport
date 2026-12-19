#![recursion_limit = "512"]

//! MojModelBridge native engine.
//!
//! This is the active native Rust engine. It does not invoke or depend on a Python engine.

// Transitional architecture namespaces. These are re-exports only; the
// original module declarations below remain available for compatibility.
pub mod assets;
pub mod conversion;
pub mod models;
pub mod mods;
pub mod parsing;
pub mod registries;
pub mod targets;

// Source-compatible aliases; implementations live in their owning modules.
pub use crate::parsing::archive as archive;
pub use crate::source::forge::common::blocks::compiled_properties as compiled_block_properties;
pub use crate::discovery::compiled_registry as compiled_registry;
pub use crate::parsing::java::scalar as java_scalar;
pub use crate::parsing::metadata as metadata;
pub use crate::discovery::mod_graph as mod_graph;
pub use crate::parsing::regex_cache as regex_cache;
pub use crate::discovery::project_scan as scan;
pub use crate::source::version::detection as source_version;
pub use crate::mods::orespawn::entities::beaver_chop as legacy_beaver_chop;
pub use crate::source::forge::common::worldgen::biomes as legacy_biome;
pub use crate::source::forge::common::worldgen::biome_decoration as legacy_biome_decoration;
pub use crate::source::forge::v1_7_10::blocks::drops as legacy_block_drops;
pub use crate::source::forge::common::blocks::render_layer as legacy_block_render;
pub use crate::mods::orespawn::blocks::tints as legacy_block_tints;
pub use crate::mods::orespawn::entities::cages as legacy_cages;
pub use crate::mods::orespawn::worldgen::chaos_dimension as legacy_chaos_dimension;
pub use crate::source::forge::v1_7_10::worldgen::chest_loot as legacy_chest_loot;
pub use crate::mods::orespawn::worldgen::code_structures as legacy_code_structures;
pub use crate::mods::orespawn::worldgen::crystal_dungeon as legacy_crystal_dungeon;
pub use crate::source::forge::common::dimensions::compiled as legacy_bytecode_dimensions;
pub use crate::source::forge::common::dimensions::providers as legacy_dimension;
pub use crate::source::forge::common::dimensions::mirror as legacy_dimension_mirror;
pub use crate::source::forge::common::dimensions::travel as legacy_dimension_travel;
pub use crate::source::forge::v1_7_10::items::enchant_on_create as legacy_enchant_on_create;
pub use crate::source::forge::common::worldgen::fixed_placements as legacy_fixed_placements;
pub use crate::source::forge::common::entities::flying as legacy_flying;
pub use crate::mods::orespawn::items::food_effects as legacy_food_effects;
pub use crate::source::forge::common::worldgen::grid_bytecode as legacy_grid_bytecode;
pub use crate::source::forge::common::worldgen::grid_source as legacy_grid_worldgen;
pub use crate::source::forge::common::items::held_items as legacy_held_items;
pub use crate::source::forge::common::items::actions as legacy_item_actions;
pub use crate::mods::orespawn::items::uses as legacy_item_uses;
pub use crate::conversion::entities::legacy_interactions as legacy_mob_interactions;
pub use crate::mods::orespawn::entities::stats as legacy_mob_stats;
pub use crate::source::forge::common::worldgen::noise as legacy_noise_worldgen;
pub use crate::mods::orespawn::worldgen::ore_generation as legacy_ore_gen;
pub use crate::mods::orespawn::projectiles::hits as legacy_projectile_hits;
pub use crate::source::forge::v1_7_10::recipes as legacy_recipes;
pub use crate::mods::orespawn::worldgen::skylands as legacy_skylands;
pub use crate::source::forge::v1_12_2::audio::sound_events as legacy_sounds;
pub use crate::source::forge::common::entities::spawn as legacy_spawn;
pub use crate::mods::orespawn::entities::spawn_eggs as legacy_spawn_eggs;
pub use crate::mods::orespawn::entities::spawn_rules as legacy_spawn_rules;
pub use crate::mods::orespawn::items::sword_hits as legacy_sword_hits;
pub use crate::mods::orespawn::items::ultimate_bow as legacy_ultimate_bow;
pub use crate::mods::orespawn::blocks::vanilla_machines as legacy_vanilla_machines;
pub use crate::mods::orespawn::worldgen::veggies as legacy_veggies;
pub use crate::mods::orespawn::miners_dream as mod_specific;
pub mod legacy_mob_drops {
    pub use crate::source::forge::common::entities::drops::write_compiled;
    pub use crate::source::forge::v1_7_10::entities::drops::write;
}
pub mod legacy_block_transparency;

pub mod animation;
pub mod blockbench;
pub use crate::targets::mcreator::blocks::model_bridge as block_model_bridge;
pub mod bytecode;
pub use crate::targets::neoforge::v1_21_1::registry::data_layout_121 as data_layout_121;
pub use crate::targets::neoforge::v1_21_1::runtime::translucent_mobs as legacy_translucent_mobs;
pub use crate::targets::neoforge::v1_21_1::resources::sound_aliases as sound_aliases;
pub mod legacy_item_models;
pub mod discovery;
pub use crate::targets::neoforge::v1_21_1::docs as neoforge_docs;
pub use crate::targets::neoforge::v1_21_1::project as neoforge_project;
pub use crate::targets::neoforge::v1_21_1::port as neoforge_port;
pub mod item_method_dictionary;
pub mod legacy_api_dictionary;
pub use crate::targets::neoforge::v1_21_1::api as target_api_dictionary;
pub mod native_recipe_bridge;
pub mod native_block_entity;
pub mod native_fluid;
pub mod native_gui;
pub mod native_health;
pub mod native_combat;
pub mod native_nullable;
pub mod native_tool_charges;
pub mod native_multilife;
pub mod native_avaritia;
pub mod native_pickle_buff;
pub mod native_world_splitter;
pub mod native_life;
pub mod native_machine_recipes;
pub mod native_lore;
pub use crate::targets::neoforge::v1_21_1::runtime::model_motion as legacy_model_motion;
pub mod localization;
pub use crate::targets::mcreator::models as mcreator_model;
pub use crate::targets::mcreator::elements::entity as mcreator_entity;
pub mod model;
pub mod pipeline;
pub use crate::targets::mcreator::recipes as recipe_bridge;
pub use crate::targets::neoforge::v1_21_1::resources::bridge as resource_bridge;
pub use crate::targets::mcreator::workspace::source_bridge as source_bridge;
pub mod source;
pub mod texture;
pub mod viewer;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LEGACY_REFERENCE_VERSION: &str = "3.4.0-beta12";

pub use crate::targets::mcreator::validation as workspace_validation;
pub use crate::targets::mcreator::worldgen_resources as worldgen_bridge;
pub use crate::targets::mcreator::workspace_export as mcreator_workspace;

pub use crate::targets::mcreator::elements::equipment as mcreator_equipment;

pub use crate::targets::mcreator::elements::armor as mcreator_armor;

pub use crate::targets::mcreator::elements::block as mcreator_block;

pub use crate::targets::mcreator::elements::plant as mcreator_plant;

pub use crate::targets::mcreator::elements::worldgen as mcreator_worldgen;

pub(crate) use crate::targets::mcreator::projectile as mcreator_projectile_base;
pub use crate::targets::mcreator::projectile_visuals as mcreator_projectile_visuals;

/// Public projectile exporter with the shared renderer/model visual pass applied.
pub mod mcreator_projectile {
    use std::path::Path;
    use std::path::PathBuf;

    pub use crate::mcreator_projectile_base::{
        discover_projectile_sources, ProjectileExportRecord, ProjectileSource,
        ProjectileWorkspaceExportReport,
    };

    pub fn export_projectiles_to_workspace(
        source_roots: &[PathBuf],
        workspace_root: &Path,
        source_modid: &str,
        imported_fv: i64,
    ) -> anyhow::Result<ProjectileWorkspaceExportReport> {
        let mut report = crate::mcreator_projectile_base::export_projectiles_to_workspace(
            source_roots, workspace_root, source_modid, imported_fv,
        )?;
        let visuals = crate::mcreator_projectile_visuals::apply_projectile_visuals(
            source_roots, workspace_root, source_modid,
        )?;
        report.warnings.extend(visuals.warnings);
        if visuals.updated > 0 {
            report.warnings.push(format!(
                "Projectile visuals: {} item-sprite, {} arrow, {} custom-model, and {} custom-sprite renderer(s) updated.",
                visuals.item_sprites, visuals.arrows, visuals.custom_models, visuals.custom_sprites,
            ));
        }
        Ok(report)
    }
}
pub use crate::targets::mcreator::pipeline as mcreator_pipeline;
pub use crate::targets::mcreator::compile as gradle_bridge;
