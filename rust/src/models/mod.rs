//! Shared model IR, animation, preview, and interchange formats.

pub use crate::{animation, blockbench, model, viewer};

pub mod java;

/// Source-side model parsers exposed separately from the normalized model IR.
pub mod source {
    pub use crate::bytecode::{legacy_model as compiled_legacy, modern_model as compiled_modern};
    pub use crate::source::{legacy_model, model};
}
