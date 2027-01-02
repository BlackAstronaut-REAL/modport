//! Final target-resource post-processing passes.
//!
//! These passes normalize generated resources and apply the final legacy-to-1.21
//! resource layout adjustments after feature-specific generators have run.

use super::*;

pub(super) fn apply_recovered_armor_display_names(
    roots: &[PathBuf],
    source_mod_id: &str,
    resources_root: &Path,
    target_mod_id: &str,
    native_armors: &[ArmorSetRecord],
) {
    apply_source_armor_names(roots, source_mod_id, resources_root, target_mod_id, native_armors);
}

pub(super) fn prepare_recipe_and_structure_resources(
    resources_root: &Path,
    target_mod_id: &str,
    fluid_texture_files: Vec<String>,
    native_machine_recipes: &[NativeMachineRecipePlan],
    generated_resource_files: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    generated_resource_files.extend(fluid_texture_files);
    match write_machine_recipe_resources(resources_root, target_mod_id, native_machine_recipes) {
        Ok(files) => generated_resource_files.extend(files),
        Err(error) => warnings.push(format!("Could not write recovered machine recipe resources: {error:#}")),
    }
    match crate::source::forge::common::worldgen::biomes::relocate_structure_templates(resources_root) {
        Ok(files) if !files.is_empty() => {
            warnings.push(format!(
                "{} legacy structure template(s) were moved to data/<mod>/structure; placement call sites still require recovery unless emitted by a source-backed worldgen feature.",
                files.len()
            ));
            generated_resource_files.extend(files);
        }
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not relocate structure templates: {error:#}")),
    }
}

pub(super) fn normalize_generated_model_resources(
    resources_root: &Path,
    source_mod_id: &str,
    target_mod_id: &str,
    warnings: &mut Vec<String>,
) {
    // Revisit blockstates after feature generators have emitted new resources.
    match crate::targets::neoforge::v1_21_1::resources::bridge::normalize_blockstate_model_resources(
        resources_root, target_mod_id
    ) {
        Ok(count) if count > 0 => warnings.push(format!(
            "Normalized {count} generated legacy blockstate model/default reference(s) for the 1.21 blockstate layout."
        )),
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not normalize generated blockstate model references: {error:#}")),
    }

    // The first normalization pass only saw copied models. Generated block/item
    // models can still reference legacy `blocks/` and `items/` atlas folders.
    if let Err(error) = crate::targets::neoforge::v1_21_1::resources::bridge::normalize_model_texture_references(
        resources_root, source_mod_id, target_mod_id
    ) {
        warnings.push(format!("Could not normalize generated model texture references: {error:#}"));
    }
}

pub(super) fn finalize_target_resource_layout(
    output_root: &Path,
    target_mod_id: &str,
    java_files: &BTreeMap<String, PathBuf>,
    warnings: &mut Vec<String>,
) {
    let drops = crate::source::forge::v1_7_10::blocks::drops::write_block_drops(
        &output_root.join("src/main/resources"), target_mod_id, java_files
    );
    if drops > 0 {
        warnings.push(format!(
            "Custom block drops: {drops} loot table(s) rewritten from the original getItemDropped/quantityDropped overrides (ores, crops, spawner blocks)."
        ));
    }
    for (event, target) in crate::targets::neoforge::v1_21_1::resources::sound_aliases::alias_missing_events(output_root, target_mod_id) {
        warnings.push(format!("Sound event `{event}` was never defined in the original sounds.json; it now plays `{target}`, the evident intent."));
    }
    for note in crate::targets::neoforge::v1_21_1::registry::data_layout_121::normalize(output_root) {
        warnings.push(format!("Data folder renamed to the 1.21 layout: {note}"));
    }
}
