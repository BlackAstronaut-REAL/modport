//! Recipe discovery, normalization, and current target bridge facades.

pub mod machine_recipes;
pub mod java_recovery;
pub mod source_files;
pub use crate::{source::forge::v1_7_10::recipes as legacy_recipes, targets::mcreator::recipes as recipe_bridge};

