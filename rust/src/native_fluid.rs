//! Compatibility façade for the original crate::native_fluid API.

pub use crate::conversion::blocks::fluid::{discover_native_fluids, NativeFluidSource};
pub use crate::targets::neoforge::v1_21_1::resources::fluid_textures::normalize_fluid_textures;
