//! Version-neutral filesystem and compiled-source discovery APIs.

pub mod layout;
pub mod project_scan;
pub mod compiled_registry;
pub mod mod_graph;

pub use layout::{discover_mod_layout, ModLayout};
