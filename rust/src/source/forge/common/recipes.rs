//! Shared contracts for source-version recipe and item-expression recovery.

/// Resolves a source-language item expression into a target registry id, count, and tag flag.
pub trait ItemExpressionResolver {
    fn resolve_item_expression(&self, expression: &str) -> Option<(String, u32, bool)>;
}

pub use crate::targets::mcreator::recipes;
pub use crate::source::forge::v1_7_10::recipes as forge_v1_7_10;
