//! Registry discovery, property recovery, and shared block-id mapping.

pub mod block_ids;

pub use crate::{compiled_block_properties, compiled_registry};

/// Target data-layout normalization used by generated registries and resources.
pub use crate::data_layout_121;
