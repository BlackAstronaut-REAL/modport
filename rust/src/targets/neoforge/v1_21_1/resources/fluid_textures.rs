//! NeoForge 1.21.1 fluid texture atlas normalization and resource copying.

use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::conversion::blocks::fluid::NativeFluidSource;

fn texture_key(value: &str) -> String {
    let mut value = value.trim().replace('\\', "/");
    if let Some((_, path)) = value.split_once(':') { value = path.to_owned(); }
    if let Some((_, path)) = value.rsplit_once("textures/") { value = path.to_owned(); }
    value = value.trim_start_matches('/').to_ascii_lowercase();
    if value.ends_with(".png") { value.truncate(value.len() - 4); }
    value
}

fn atlas_path(source_relative: &str) -> String {
    let lower = source_relative.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("blocks/") {
        format!("block/{rest}")
    } else if lower.starts_with("block/") {
        lower
    } else {
        format!("block/{lower}")
    }
}

fn find_texture_file(texture_root: &Path, source: &str) -> Option<(String, PathBuf)> {
    let key = texture_key(source);
    let mut candidates = vec![key.clone()];
    if let Some(rest) = key.strip_prefix("blocks/") {
        candidates.push(format!("block/{rest}"));
    } else if let Some(rest) = key.strip_prefix("block/") {
        candidates.push(format!("blocks/{rest}"));
    } else {
        candidates.push(format!("blocks/{key}"));
        candidates.push(format!("block/{key}"));
    }
    let mut files = BTreeMap::new();
    for entry in WalkDir::new(texture_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !entry.file_type().is_file()
            || !entry.path().extension().and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("png")) {
            continue;
        }
        if let Ok(relative) = entry.path().strip_prefix(texture_root) {
            files.entry(relative.to_string_lossy().replace('\\', "/").to_ascii_lowercase())
                .or_insert_with(|| entry.into_path());
        }
    }
    for candidate in candidates {
        if let Some(path) = files.get(&format!("{candidate}.png")) {
            return Some((candidate, path.clone()));
        }
    }
    None
}

/// Relocate fluid textures into the singular block atlas folder required by
/// Minecraft 1.21.1, retaining the original legacy files and animation sidecars.
/// Fluids without both source and flowing textures are not consumed, so they
/// safely fall back to the existing ordinary block exporter.
pub fn normalize_fluid_textures(
    resources_root: &Path,
    target_modid: &str,
    fluids: &mut Vec<NativeFluidSource>,
) -> Result<(Vec<String>, Vec<String>)> {
    let texture_root = resources_root.join("assets").join(target_modid).join("textures");
    let mut warnings = Vec::new();
    if !texture_root.is_dir() {
        for fluid in fluids.iter() {
            warnings.push(format!(
                "The '{}' fluid textures were not imported; the fluid block remains on the ordinary block path.",
                fluid.registry_name
            ));
        }
        fluids.clear();
        return Ok((Vec::new(), warnings));
    }

    let mut written = Vec::new();
    let mut retained = Vec::new();
    for mut fluid in std::mem::take(fluids) {
        let mut resolved = Vec::new();
        let mut valid = true;
        for texture in [&mut fluid.still_texture, &mut fluid.flowing_texture] {
            let Some((source_relative, source_path)) = find_texture_file(&texture_root, texture) else {
                valid = false;
                fluid.warnings.push(format!(
                    "The '{}' fluid texture '{}' was not found in imported assets; this fluid was left on the ordinary block path.",
                    fluid.registry_name, texture
                ));
                break;
            };
            let destination_relative = atlas_path(&source_relative);
            let destination_path = texture_root.join(format!("{destination_relative}.png"));
            if source_path != destination_path && !destination_path.is_file() {
                if let Some(parent) = destination_path.parent() { fs::create_dir_all(parent)?; }
                fs::copy(&source_path, &destination_path).with_context(|| {
                    format!("Copying fluid texture {} to {}", source_path.display(), destination_path.display())
                })?;
                written.push(format!(
                    "assets/{target_modid}/textures/{destination_relative}.png"
                ));
            }
            let source_meta = PathBuf::from(format!("{}.mcmeta", source_path.to_string_lossy()));
            let destination_meta = PathBuf::from(format!("{}.mcmeta", destination_path.to_string_lossy()));
            if source_meta.is_file() && source_meta != destination_meta && !destination_meta.is_file() {
                if let Some(parent) = destination_meta.parent() { fs::create_dir_all(parent)?; }
                fs::copy(&source_meta, &destination_meta)?;
                written.push(format!(
                    "assets/{target_modid}/textures/{destination_relative}.png.mcmeta"
                ));
            }
            resolved.push(destination_relative);
        }
        if !valid {
            warnings.extend(fluid.warnings.iter().cloned());
            continue;
        }
        fluid.still_texture = resolved.remove(0);
        fluid.flowing_texture = resolved.remove(0);
        if let Some(overlay) = fluid.overlay_texture.as_mut() {
            if let Some((source_relative, source_path)) = find_texture_file(&texture_root, overlay) {
                let destination_relative = atlas_path(&source_relative);
                let destination_path = texture_root.join(format!("{destination_relative}.png"));
                if source_path != destination_path && !destination_path.is_file() {
                    if let Some(parent) = destination_path.parent() { fs::create_dir_all(parent)?; }
                    fs::copy(&source_path, &destination_path)?;
                    written.push(format!("assets/{target_modid}/textures/{destination_relative}.png"));
                }
                let source_meta = PathBuf::from(format!("{}.mcmeta", source_path.to_string_lossy()));
                let destination_meta = PathBuf::from(format!("{}.mcmeta", destination_path.to_string_lossy()));
                if source_meta.is_file() && source_meta != destination_meta && !destination_meta.is_file() {
                    fs::copy(&source_meta, &destination_meta)?;
                    written.push(format!("assets/{target_modid}/textures/{destination_relative}.png.mcmeta"));
                }
                *overlay = destination_relative;
            } else {
                *overlay = String::new();
            }
        }
        if fluid.overlay_texture.as_deref() == Some("") {
            fluid.overlay_texture = None;
        }
        retained.push(fluid);
    }
    *fluids = retained;
    written.sort();
    written.dedup();
    warnings.sort();
    warnings.dedup();
    Ok((written, warnings))
}


#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_fluid() -> NativeFluidSource {
        NativeFluidSource {
            registry_name: "concentrated_acid".into(),
            block_registry_name: "acid".into(),
            bucket_registry_name: "concentrated_acid_bucket".into(),
            source_class: "AcidFluidBlock".into(),
            source_path: "FluidInit.java".into(),
            still_texture: "blocks/concentrated_acid_still".into(),
            flowing_texture: "blocks/concentrated_acid_flow".into(),
            overlay_texture: Some("blocks/acid_overlay".into()),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn atlas_normalizes_fluid_textures_and_animation_sidecars() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let legacy_textures = resources.join("assets/smoke_mod/textures/blocks");
        fs::create_dir_all(&legacy_textures).unwrap();
        fs::write(legacy_textures.join("concentrated_acid_still.png"), b"still").unwrap();
        fs::write(legacy_textures.join("concentrated_acid_flow.png"), b"flow").unwrap();
        fs::write(legacy_textures.join("concentrated_acid_flow.png.mcmeta"), b"{\"animation\":{}}").unwrap();
        fs::write(legacy_textures.join("acid_overlay.png"), b"overlay").unwrap();

        let mut fluids = vec![sample_fluid()];
        let (written, warnings) = normalize_fluid_textures(&resources, "smoke_mod", &mut fluids).unwrap();

        assert!(warnings.is_empty());
        assert_eq!(fluids.len(), 1);
        assert_eq!(fluids[0].still_texture, "block/concentrated_acid_still");
        assert_eq!(fluids[0].flowing_texture, "block/concentrated_acid_flow");
        assert_eq!(fluids[0].overlay_texture.as_deref(), Some("block/acid_overlay"));
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_still.png").is_file());
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_flow.png").is_file());
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_flow.png.mcmeta").is_file());
        assert!(resources.join("assets/smoke_mod/textures/block/acid_overlay.png").is_file());
        assert_eq!(written.len(), 4);
    }

    #[test]
    fn rejects_fluid_when_texture_directory_is_missing() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let mut fluids = vec![sample_fluid()];

        let (written, warnings) = normalize_fluid_textures(&resources, "smoke_mod", &mut fluids).unwrap();

        assert!(written.is_empty());
        assert_eq!(fluids.len(), 0);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("fluid textures were not imported"));
    }

    #[test]
    fn rejects_fluid_when_required_texture_is_absent() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let texture_root = resources.join("assets/smoke_mod/textures");
        fs::create_dir_all(&texture_root).unwrap();
        let mut fluids = vec![sample_fluid()];

        let (written, warnings) = normalize_fluid_textures(&resources, "smoke_mod", &mut fluids).unwrap();

        assert!(written.is_empty());
        assert!(fluids.is_empty());
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("was not found in imported assets"));
    }
}
