//! Target resource-ingestion stage for NeoForge 1.21.1 ports.
//!
//! Copies source assets, normalizes model texture references, discovers
//! blockstate fallback/fluid candidates, and materializes source recipes.

use super::*;

pub(super) struct PortResourceStage {
    pub(super) resources_root: PathBuf,
    pub(super) resource_files_copied: usize,
    pub(super) resource_fallbacks: Vec<BlockSource>,
    pub(super) native_fluids: Vec<NativeFluidSource>,
    pub(super) fluid_texture_files: Vec<String>,
    pub(super) native_recipes: NativeRecipeReport,
}

pub(super) fn prepare_target_resources(
    roots: &[PathBuf],
    prepared: &PreparedSources,
    block_sources: &[BlockSource],
    output_root: &Path,
    source_mod_id: &str,
    target_mod_id: &str,
    warnings: &mut Vec<String>,
) -> Result<PortResourceStage> {
    let resources_root = output_root.join("src/main/resources");
    let mut resource_files_copied = 0usize;
    for root in roots {
        if !root.is_dir() { continue; }
        let metadata = infer_mod_metadata(root);
        let source_namespace = if !metadata.modid.trim().is_empty() {
            metadata.modid.trim().to_owned()
        } else {
            source_mod_id.to_owned()
        };
        match copy_source_resources(
            root, &resources_root,
            (!source_namespace.is_empty()).then_some(source_namespace.as_str()),
            Some(target_mod_id),
        ) {
            Ok(count) => resource_files_copied += count,
            Err(error) => warnings.push(format!("Resource import from {} failed: {error:#}", root.display())),
        }
    }

    match crate::targets::neoforge::v1_21_1::resources::bridge::normalize_blockstate_model_resources(
        &resources_root, target_mod_id
    ) {
        Ok(count) if count > 0 => warnings.push(format!(
            "Normalized {count} copied legacy blockstate model/default reference(s) for the 1.21 blockstate layout."
        )),
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not normalize copied blockstate model references: {error:#}")),
    }

    match crate::targets::neoforge::v1_21_1::resources::bridge::normalize_model_texture_references(
        &resources_root, source_mod_id, target_mod_id
    ) {
        Ok(count) if count > 0 => warnings.push(format!(
            "Normalized {} copied model JSON texture reference(s) against the actual target texture files.",
            count
        )),
        Ok(_) => {}
        Err(error) => warnings.push(format!("Could not normalize copied model texture references: {error:#}")),
    }

    let resource_fallbacks = discover_blockstate_fallbacks(roots, source_mod_id, warnings);
    let fluid_candidates: Vec<BlockSource> = block_sources.iter().chain(resource_fallbacks.iter()).cloned().collect();
    let (mut native_fluids, fluid_discovery_warnings) = discover_native_fluids(roots, &fluid_candidates)?;
    warnings.extend(fluid_discovery_warnings);
    let (fluid_texture_files, fluid_texture_warnings) =
        normalize_fluid_textures(&resources_root, target_mod_id, &mut native_fluids)?;
    warnings.extend(fluid_texture_warnings);
    for fluid in &mut native_fluids {
        fluid.source_path = prepared.display_source_path(&fluid.source_path);
    }
    warnings.extend(native_fluids.iter().flat_map(|fluid| fluid.warnings.iter().cloned()));
    if !native_fluids.is_empty() {
        warnings.push(format!(
            "Reconstructed {} legacy fluid(s) as native NeoForge source/flowing fluids, liquid blocks, buckets and client texture extensions.",
            native_fluids.len()
        ));
    }

    let native_recipes = export_native_recipes(roots, &resources_root, source_mod_id, target_mod_id)?;
    warnings.extend(native_recipes.warnings.iter().cloned());
    if !native_recipes.generated.is_empty() {
        warnings.push(format!("{} native datapack recipe(s) were materialized.", native_recipes.generated.len()));
    }

    Ok(PortResourceStage { resources_root, resource_files_copied, resource_fallbacks, native_fluids, fluid_texture_files, native_recipes })
}
