//! Shared asset indexing and compatibility accessors.

pub use crate::texture;

/// Sound resource aliases are currently a resource-migration helper; this alias
/// keeps it discoverable without moving its NeoForge-facing writer yet.
pub use crate::targets::neoforge::v1_21_1::resources::sound_aliases;
