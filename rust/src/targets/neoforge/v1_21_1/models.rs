//! NeoForge 1.21.1 model and animation Java generation.
//!
//! Public target-facing entrypoints are re-exported here for compatibility;
//! implementation details are grouped by Mojmap/animation, armor, and entity output.

use anyhow::{bail, Result};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use crate::model::{ParsedModel, Part};
use crate::models::java::{java_float, java_identifier, java_string, part_identifiers, McreatorAnimationRecord};

mod animation;
mod armor;
mod entity;

pub use animation::{generate_mojmap_model_java, GeneratedAnimationJava};
pub(crate) use animation::{animation_is_idle, animation_is_walking, generate_animation_definition_java};
pub use armor::{
    generate_neoforge_armor_model_sources, generate_neoforge_armor_model_sources_for_slot,
    inferred_armor_slot_for_part,
};
pub use entity::{
    generate_neoforge_entity_model_sources, generate_neoforge_static_entity_model_sources,
    generate_neoforge_entity_model_sources_with_motion, NeoForgeEntityModelExport,
};
pub(crate) use entity::{motion_role, motion_side, motion_tokens, procedural_motion_java, MotionRole};
