//! Combat conversion plans and runtime compatibility facades.

pub mod nullable_projectiles;
pub mod health_overlay;
pub mod world_splitter;
pub mod plan;
pub mod biome_damage;
pub mod bytecode;
pub mod potion_effects;
pub mod java_source;
pub mod legacy_patterns;
pub mod recovery;
pub use self::recovery::*;
pub mod hotbar_charge;
pub mod hotbar_death_save;
pub mod potion_damage;
pub mod paired_weapons;
pub mod temporal_rewind;
pub use self::plan::*;

#[cfg(test)]
mod tests;
