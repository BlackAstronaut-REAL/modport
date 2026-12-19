//! Compatibility façade for the original crate::native_multilife API.

pub use crate::conversion::entities::multilife::{
    discover_multi_life_entities, NativeFinalDeathChat, NativeFinalDeathParticle,
    NativeFinalDeathSpawn, NativeMultiLifeEntityPlan, NativeMultiLifePlan,
};
pub use crate::targets::neoforge::v1_21_1::runtime::multilife::{
    generate_multi_life_events_java, write_multi_life_events_java,
};
