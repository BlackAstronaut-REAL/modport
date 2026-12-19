//! NeoForge 1.21.1 registry and resource-layout normalization.

#[path = "registry/data_layout.rs"]
pub mod data_layout_121;
pub use self::data_layout_121::normalize;

pub use crate::{native_block_entity, native_fluid};
