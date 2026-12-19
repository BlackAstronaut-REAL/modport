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
pub mod legacy_mob_drops {
    pub use crate::source::forge::common::entities::drops::write_compiled;
    pub use crate::source::forge::v1_7_10::entities::drops::write;
}
pub mod legacy_block_transparency;

pub mod animation;
pub mod blockbench;
pub mod bytecode;
pub mod legacy_item_models;
pub mod discovery;
pub mod item_method_dictionary;
pub mod legacy_api_dictionary;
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
pub mod localization;
pub mod model;
pub mod pipeline;
pub mod source;
pub mod texture;
pub mod viewer;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LEGACY_REFERENCE_VERSION: &str = "3.4.0-beta12";







pub(crate) use crate::targets::mcreator::projectile as mcreator_projectile_base;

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
        let visuals = crate::targets::mcreator::projectile_visuals::apply_projectile_visuals(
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
