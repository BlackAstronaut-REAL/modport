//! Compatibility façade for the original crate::native_world_splitter API.

pub use crate::conversion::combat::world_splitter::{
    discover_compiled_world_splitters, NativeWorldSplitterRule,
};
pub use crate::targets::neoforge::v1_21_1::runtime::world_splitter::{
    generate_world_splitter_java, write_world_splitter_java,
};
