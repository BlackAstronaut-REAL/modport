//! Legacy model, renderer, and animation source recovery.

pub use crate::animation::{legacy as compiled_animation, source as java_animation};
pub use crate::bytecode::legacy_model as compiled_model;
pub use crate::conversion::items::models as legacy_item_models;
pub use crate::{targets::neoforge::v1_21_1::runtime::model_motion as legacy_model_motion};
