//! Compatibility façade for Forge 1.7.10 code-defined recipes.

pub use crate::source::forge::v1_7_10::recipes::{clean_recipes, vanilla_item_for_field, write_recipes};
pub(crate) use crate::source::forge::v1_7_10::recipes::{build_resolver, registration_texts, Resolver};
