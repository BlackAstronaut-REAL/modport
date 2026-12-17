//! Current NeoForge runtime adapters. Discovery/plan code remains in these
//! mixed modules until the later conversion/target separation phase.

pub use crate::{
    native_combat, native_gui, native_health, native_machine_recipes, native_multilife,
    native_nullable, native_recipe_bridge, native_tool_charges,
};

/// NeoForge 1.21.1 target implementation for world-splitter runtime behavior.
pub mod world_splitter;
pub use self::world_splitter::{generate_world_splitter_java, write_world_splitter_java};

/// Historical runtime namespace retained for downstream callers.
pub mod native_world_splitter {
    pub use crate::conversion::combat::world_splitter::{
        discover_compiled_world_splitters, NativeWorldSplitterRule,
    };
    pub use super::world_splitter::{generate_world_splitter_java, write_world_splitter_java};
}
