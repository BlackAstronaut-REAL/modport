//! Compatibility façade for the original crate::native_health API.

pub use crate::conversion::combat::health_overlay::{
    discover_compiled_health_overlay, discover_health_overlay, NativeHealthOverlayPlan,
};
pub use crate::targets::neoforge::v1_21_1::runtime::health_overlay::{
    copy_health_overlay_texture, generate_health_overlay_java,
};
