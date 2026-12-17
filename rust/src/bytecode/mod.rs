//! Compatibility façade retaining the original crate::bytecode API.

pub mod legacy_model;
pub mod modern_model;

pub use crate::parsing::bytecode::*;
