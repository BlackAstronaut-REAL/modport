//! Recipe discovery, normalization, and current target bridge facades.

pub mod machine_recipes;
pub mod java_recovery;
pub mod source_files;
pub use crate::{source::forge::v1_7_10::recipes as legacy_recipes, native_recipe_bridge, targets::mcreator::recipes as recipe_bridge};

/// Historical conversion namespace retained with its original public API.
pub mod native_machine_recipes {
    pub use super::machine_recipes::*;
    pub use crate::targets::neoforge::v1_21_1::runtime::machine_recipes::{
        generate_machine_recipe_runtime_java, write_machine_recipe_resources,
    };
}
