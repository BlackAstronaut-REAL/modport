//! Compatibility facade for the original crate::native_life API.

pub use crate::mods::lost_infinity::player_life::*;
pub use crate::targets::neoforge::v1_21_1::runtime::player_life::{
    generate_player_life_events_java, write_player_life_events_java,
};
