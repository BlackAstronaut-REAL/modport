//! Block conversion plans and compatibility namespaces.

pub mod block_entity;
pub use self::block_entity as native_block_entity;

pub mod fluid;
/// Historical mixed namespace retaining the original discovery and resource APIs.
pub mod native_fluid {
    pub use super::fluid::{discover_native_fluids, NativeFluidSource};
    pub use crate::targets::neoforge::v1_21_1::resources::fluid_textures::normalize_fluid_textures;
}

pub mod gui;
pub use self::gui as native_gui;

pub use crate::legacy_block_transparency;
