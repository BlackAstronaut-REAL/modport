//! Compatibility façade for the original crate::native_machine_recipes API.

pub use crate::conversion::recipes::machine_recipes::{
    discover_compiled_native_machine_recipes, discover_native_machine_recipes,
    NativeMachineIngredient, NativeMachineRecipePlan,
};
pub use crate::targets::neoforge::v1_21_1::runtime::machine_recipes::{
    generate_machine_recipe_runtime_java, write_machine_recipe_resources,
};
