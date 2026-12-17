//! NeoForge resource migration facades and target-specific resource writers.

pub mod fluid_textures;
pub use self::fluid_textures::normalize_fluid_textures;

pub use crate::{resource_bridge, worldgen_bridge};
