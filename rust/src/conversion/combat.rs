//! Combat conversion plans and runtime compatibility facades.
//! native_combat and native_health remain mixed while their plan/runtime boundary is split.

pub mod nullable_projectiles;

pub use crate::{native_combat, native_health};
pub use self::nullable_projectiles as native_nullable;
