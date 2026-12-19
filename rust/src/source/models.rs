//! Model parsers exposed as a source-owned facade without changing existing paths.

pub use super::{legacy_model, model};
pub use crate::bytecode::{legacy_model as compiled_legacy, modern_model as compiled_modern};
