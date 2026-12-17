//! Compatibility façade for the original crate::native_life API.

pub use crate::conversion::entities::player_life::{
    discover_player_life_plan, NativePlayerLifePlan,
};
pub use crate::targets::neoforge::v1_21_1::runtime::player_life::{
    generate_player_life_events_java, write_player_life_events_java,
};
