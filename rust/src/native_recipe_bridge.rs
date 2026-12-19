//! Compatibility façade for the original crate::native_recipe_bridge API.

pub use crate::targets::neoforge::v1_21_1::resources::recipes::{
    export_native_recipes, NativeBrewingRecipe, NativeRecipeReport,
};
