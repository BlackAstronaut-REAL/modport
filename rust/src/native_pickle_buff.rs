//! Compatibility facade for the original crate::native_pickle_buff API.

pub use crate::mods::lost_infinity::pickle_buff::*;
pub use crate::targets::neoforge::v1_21_1::runtime::pickle_man_buff::{
    generate_pickle_man_buff_java, write_pickle_man_buff_java,
};
