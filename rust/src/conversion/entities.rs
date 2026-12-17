//! Entity conversion plans and compatibility facades.

pub mod legacy_interactions;
pub mod multilife;
pub mod player_life;

pub use self::legacy_interactions as legacy_mob_interactions;

/// Historical multi-life namespace retained with its original full public surface.
pub mod native_multilife {
    pub use super::multilife::*;
    pub use crate::targets::neoforge::v1_21_1::runtime::multilife::{
        generate_multi_life_events_java, write_multi_life_events_java,
    };
}

/// Historical player-life namespace retained with its original public surface.
pub mod native_life {
    pub use super::player_life::*;
    pub use crate::targets::neoforge::v1_21_1::runtime::player_life::{
        generate_player_life_events_java, write_player_life_events_java,
    };
}

pub use crate::native_world_splitter;
