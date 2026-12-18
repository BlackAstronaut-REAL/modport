//! Item behavior plans, lore extraction, and compatibility exports.

pub mod lore;
pub mod recovery;
pub mod tool_recovery;
pub use self::lore as native_lore;

pub mod tool_charges;

pub use crate::{item_method_dictionary, legacy_held_items, legacy_item_actions};
/// Historical conversion namespace retained with its former target writer export.
pub mod native_tool_charges {
    pub use super::tool_charges::{
        discover_native_tool_charge_systems, NativeToolChargeBlockInput, NativeToolChargeItemInput,
        NativeToolChargeMaterial, NativeToolChargePlan,
    };
    pub use crate::targets::neoforge::v1_21_1::runtime::tool_charges::write_native_tool_charge_events_java;
}
