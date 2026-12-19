//! Compatibility façade retaining the original crate::bytecode API.
//!
//! Low-level JVM decoding now lives in crate::parsing::bytecode. Legacy and
//! modern model interpreters remain in this module until the model migration.

pub mod legacy_model;
pub mod modern_model;

pub use crate::parsing::bytecode::*;
pub use legacy_model::parse_legacy_class_file;
pub use modern_model::{
    is_modern_model_class,
    parse_any_model_class,
    parse_modern_bytecode_class_file,
};
