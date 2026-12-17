//! NeoForge resource migration facades and target-specific resource writers.

pub mod fluid_textures;
pub use self::fluid_textures::normalize_fluid_textures;

pub mod recipes;
pub use self::recipes::{export_native_recipes, NativeBrewingRecipe, NativeRecipeReport};

pub use crate::{resource_bridge, worldgen_bridge};
