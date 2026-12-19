//! Registry discovery, property recovery, and shared block-id mapping.

pub mod block_ids;

pub use crate::{source::forge::common::blocks::compiled_properties as compiled_block_properties, discovery::compiled_registry as compiled_registry};

/// Target data-layout normalization used by generated registries and resources.
pub use crate::targets::neoforge::v1_21_1::registry::data_layout_121;
