//! Generic entity behavior and multi-life conversion facades.
//! Mixed interaction recovery remains here until its scanner, plans, and target writer are split in Phase 8.

pub mod legacy_interactions;
pub mod multilife;

pub use self::legacy_interactions as legacy_mob_interactions;
pub use self::multilife as native_multilife;
pub use crate::native_world_splitter;
