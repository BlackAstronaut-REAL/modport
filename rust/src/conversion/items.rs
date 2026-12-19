//! Item behavior plans, lore extraction, and compatibility exports.

pub mod lore;
pub mod recovery;
pub mod tool_recovery;

pub mod tool_charges;

pub use crate::{item_method_dictionary, source::forge::common::items::held_items as legacy_held_items, source::forge::common::items::actions as legacy_item_actions};
