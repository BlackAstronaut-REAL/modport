//! Source-to-target mapping catalogues. The target API contract is exposed from
//! targets::neoforge::v1_21_1 instead.

pub mod legacy_api;
pub mod item_methods;
pub use crate::source::version::detection as source_version;
