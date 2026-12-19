//! Shared Forge-era entity recovery. Mod-specific tables stay in adapters.

pub mod drops;
pub mod flying;
pub mod spawn;

pub use self::drops as legacy_mob_drops;
pub use self::flying as legacy_flying;
pub use self::spawn as legacy_spawn;
pub use crate::conversion::entities::legacy_interactions as legacy_mob_interactions;
pub use crate::legacy_translucent_mobs;
