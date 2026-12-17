//! Compatibility façade for the original crate::native_tool_charges API.

pub use crate::conversion::items::tool_charges::{
    discover_native_tool_charge_systems, NativeToolChargeBlockInput, NativeToolChargeItemInput,
    NativeToolChargeMaterial, NativeToolChargePlan,
};
pub use crate::targets::neoforge::v1_21_1::runtime::tool_charges::write_native_tool_charge_events_java;
