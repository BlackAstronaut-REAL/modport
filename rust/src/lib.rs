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
