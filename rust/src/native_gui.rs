//! Compatibility façade for the original crate::native_gui API.

pub use crate::conversion::blocks::gui::{
    discover_block_guis, discover_compiled_block_guis, has_selection_sequence_buttons,
    NativeGuiButton, NativeGuiPlan, NativeGuiSlot,
};
