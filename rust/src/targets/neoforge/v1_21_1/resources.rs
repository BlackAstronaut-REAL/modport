//! NeoForge resource migration facades and target-specific resource writers.

pub mod fluid_textures;
pub use self::fluid_textures::normalize_fluid_textures;

pub mod recipes;
pub use self::recipes::{export_native_recipes, NativeBrewingRecipe, NativeRecipeReport};

/// NeoForge sounds.json repair and missing event alias writer.
pub mod sound_aliases;
pub use self::sound_aliases::alias_missing_events;

#[path = "resources/bridge.rs"]
pub mod bridge;
pub use self::bridge as resource_bridge;

// Resource-derived MCreator worldgen conversion remains available on the historical path.
pub use crate::targets::mcreator::worldgen_resources;
