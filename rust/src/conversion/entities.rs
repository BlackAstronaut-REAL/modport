//! Generic entity behavior and multi-life conversion facades.
//! Mixed interaction recovery remains here until its scanner, plans, and target writer are split in Phase 8.

pub mod legacy_interactions;
pub mod multilife;

pub use self::legacy_interactions as legacy_mob_interactions;

/// Historical conversion namespace retained with its original full public surface.
pub mod native_multilife {
    pub use super::multilife::*;
    pub use crate::targets::neoforge::v1_21_1::runtime::multilife::{
        generate_multi_life_events_java, write_multi_life_events_java,
    };
}

pub use crate::native_world_splitter;
