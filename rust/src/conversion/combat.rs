//! Combat conversion plans and runtime compatibility facades.
//! native_combat remains mixed while its plan/runtime boundary is split.

pub mod nullable_projectiles;
pub mod health_overlay;
pub mod world_splitter;
pub mod plan;
pub mod biome_damage;
pub mod bytecode;
pub mod potion_effects;
pub mod java_source;
pub mod legacy_patterns;
pub mod hotbar_charge;
pub mod hotbar_death_save;
pub mod potion_damage;
pub use self::plan::*;

pub use crate::native_combat;
pub use self::nullable_projectiles as native_nullable;
pub use self::health_overlay as native_health;
pub use self::world_splitter as native_world_splitter;
