//! Compatibility facade for the NeoForge 1.21.1 project implementation.

pub use crate::targets::neoforge::v1_21_1::project::{
    create_neoforge_project, NeoForgeProjectReport, DEFAULT_GRADLE_VERSION,
    DEFAULT_NEOFORGE_VERSION, TARGET_MINECRAFT_VERSION,
};
pub(crate) use crate::targets::neoforge::v1_21_1::project::ensure_gradle_launcher;
