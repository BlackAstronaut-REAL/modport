use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::mcreator_block::BlockSource;

#[derive(Debug, Clone, Serialize)]
pub struct NativeFluidSource {
    pub registry_name: String,
    pub block_registry_name: String,
    pub bucket_registry_name: String,
    pub source_class: String,
    pub source_path: String,
    /// Texture ResourceLocation path relative to textures/, without .png.
    pub still_texture: String,
    /// Texture ResourceLocation path relative to textures/, without .png.
    pub flowing_texture: String,
    /// Optional contact/overlay texture path relative to textures/, without .png.
    pub overlay_texture: Option<String>,
    pub warnings: Vec<String>,
}

fn normalize_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    let value = value.split_once(':').map(|(_, path)| path).unwrap_or(value);
    let mut normalized = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '.' | '-') {
            normalized.push(ch.to_ascii_lowercase());
        } else if !normalized.ends_with('_') {
            normalized.push('_');
        }
    }
    normalized.trim_matches('/').replace('-', "_")
}

fn java_sources(roots: &[PathBuf]) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("java")) {
                paths.push(entry.into_path());
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths.into_iter().filter_map(|path| {
        let bytes = fs::read(&path).ok()?;
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        Some((path, source))
    }).collect()
}

fn java_string_literals(expression: &str) -> Vec<String> {
    let Ok(regex) = Regex::new(r#""((?:\\.|[^"\\])*)""#) else { return Vec::new() };
    regex.captures_iter(expression).filter_map(|capture| {
        capture.get(1).map(|value| {
            value.as_str().replace("\\\"", "\"").replace("\\\\", "\\")
        })
    }).collect()
}

fn resource_path_expression(expression: &str, fluid_id: &str) -> Option<String> {
    let literals = java_string_literals(expression);
    if literals.is_empty() { return None; }
    let path = if literals.len() > 1 {
        literals.join(fluid_id)
    } else if expression.contains('+') && literals[0].ends_with('/') {
        format!("{}{fluid_id}", literals[0])
    } else {
        literals[0].clone()
    };
    let path = path.replace('\\', "/");
    let path = path.rsplit_once("textures/").map(|(_, tail)| tail).unwrap_or(&path);
    let path = path.split_once(':').map(|(_, tail)| tail).unwrap_or(path);
    Some(path.trim_start_matches('/').trim_end_matches(".png").to_owned())
}

fn fluid_field_ids(sources: &[(PathBuf, String)]) -> BTreeMap<String, String> {
    // Match both the base type (Fluid) and namespaced/subclass variants
    // (net.minecraftforge.fluids.Fluid, FluidStack, BlockFluidClassic, etc.).
    let declaration = Regex::new(
        r"(?i)\b((?:[A-Za-z_$][A-Za-z0-9_$.]*)?fluid[A-Za-z0-9_$]*)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*|new\s+[A-Za-z_$][A-Za-z0-9_$.]*\s*)\("
    ).expect("static fluid declaration regex");
    let mut fields = BTreeMap::new();
    for (_, source) in sources {
        for capture in declaration.captures_iter(source) {
            let Some(field) = capture.get(2).map(|value| value.as_str()) else { continue };
            let Some(full) = capture.get(0) else { continue };
            let Some(open) = source[full.start()..full.end()].rfind('(').map(|offset| full.start() + offset) else { continue };
            let Ok((arguments, _)) = crate::source::java::extract_balanced(source, open, '(', ')') else { continue };
            let Some(id) = java_string_literals(crate::source::java::split_top_level(&arguments, ',').first().map(String::as_str).unwrap_or("")).first().cloned() else { continue };
            let id = normalize_id(&id);
            if !id.is_empty() {
                fields.entry(field.to_owned()).or_insert(id);
            }
        }
    }
    fields
}

fn fluid_texture_templates(sources: &[(PathBuf, String)], fluid_id: &str) -> (Option<String>, Option<String>, Option<String>) {
    let constructor = Regex::new(r"\bnew\s+ResourceLocation\s*\(").expect("static ResourceLocation regex");
    let mut still = None;
    let mut flowing = None;
    let mut overlay = None;
    for (_, source) in sources {
        for found in constructor.find_iter(source) {
            let open = found.end() - 1;
            let Ok((arguments, _)) = crate::source::java::extract_balanced(source, open, '(', ')') else { continue };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            if arguments.len() < 2 { continue; }
            let Some(path) = resource_path_expression(&arguments[1], fluid_id) else { continue };
            let lower = path.to_ascii_lowercase();
            if !lower.contains(&fluid_id.to_ascii_lowercase()) { continue; }
            if lower.contains("still") && still.is_none() {
                still = Some(path);
            } else if (lower.contains("flow") || lower.contains("moving")) && flowing.is_none() {
                flowing = Some(path);
            } else if lower.contains("overlay") && overlay.is_none() {
                overlay = Some(path);
            }
        }
    }
    (still, flowing, overlay)
}

fn is_legacy_fluid_block(block: &BlockSource) -> bool {
    let ancestry = format!("{} {}", block.superclass, block.source_text).to_ascii_lowercase();
    [
        "blockfluidclassic",
        "blockfluidbase",
        "blockfluid",
        "blockliquid",
        "flowingfluidblock",
        "liquidblock",
    ].iter().any(|marker| ancestry.contains(marker))
}

fn block_constructor_fluid_id(
    block: &BlockSource,
    sources: &[(PathBuf, String)],
    fluid_fields: &BTreeMap<String, String>,
) -> Option<String> {
    let pattern = Regex::new(&format!(r"\bnew\s+{}\s*\(", regex::escape(&block.class_name))).ok()?;
    let field_reference = Regex::new(r"\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\b").ok()?;
    let registry_lookup = Regex::new(r#"FluidRegistry\s*\.\s*getFluid\s*\(\s*"([^"]+)""#).ok()?;
    for (_, source) in sources {
        for found in pattern.find_iter(source) {
            let open = found.end() - 1;
            let Ok((arguments, _)) = crate::source::java::extract_balanced(source, open, '(', ')') else { continue };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            for argument in arguments.iter().skip(1) {
                if let Some(id) = registry_lookup.captures(argument)
                    .and_then(|capture| capture.get(1))
                    .map(|value| normalize_id(value.as_str())) {
                    if !id.is_empty() { return Some(id); }
                }
                for capture in field_reference.captures_iter(argument) {
                    if let Some(field) = capture.get(1) {
                        if let Some(id) = fluid_fields.get(field.as_str()) {
                            return Some(id.clone());
                        }
                    }
                }
            }
        }
    }
    let block_id = normalize_id(&block.registry_name);
    fluid_fields.values().find(|id| id.as_str() == block_id.as_str()).cloned()
}

/// 1.12 `forge:fluid` blockstates (`"custom": {"fluid": "<id>"}`) name their Fluid directly, which
/// is the only link available when the mod ships compiled and no Java source can be searched.
fn blockstate_fluid_id(block: &BlockSource) -> Option<String> {
    if !block.source_path.to_ascii_lowercase().ends_with(".json") { return None; }
    let text = std::fs::read_to_string(&block.source_path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let variants = value.get("variants")?.as_object()?;
    for variant in variants.values() {
        let variant = if let Some(array) = variant.as_array() { array.first()? } else { variant };
        if variant.get("model").and_then(|m| m.as_str()) != Some("forge:fluid") { continue; }
        let id = variant.get("custom")?.get("fluid")?.as_str()?;
        let id = normalize_id(id);
        if !id.is_empty() { return Some(id); }
    }
    None
}

/// Find registered legacy fluid blocks and link them to the Fluid field passed
/// to their constructor. This intentionally requires a recoverable fluid
/// registration and a fluid-block superclass; ordinary liquid-looking blocks
/// remain on the normal block conversion path.
pub fn discover_native_fluids(
    roots: &[PathBuf],
    blocks: &[BlockSource],
) -> Result<(Vec<NativeFluidSource>, Vec<String>)> {
    let sources = java_sources(roots);
    let fluid_fields = fluid_field_ids(&sources);
    let mut fluids = Vec::new();
    let mut warnings = Vec::new();

    for block in blocks.iter().filter(|block| is_legacy_fluid_block(block) || blockstate_fluid_id(block).is_some()) {
        let Some(fluid_id) = block_constructor_fluid_id(block, &sources, &fluid_fields)
            .or_else(|| blockstate_fluid_id(block)) else {
            warnings.push(format!(
                "Fluid block '{}' ({}) was detected but its Fluid registry field could not be linked; it was left on the ordinary block path.",
                block.registry_name, block.class_name
            ));
            continue;
        };
        let (still, flowing, overlay) = fluid_texture_templates(&sources, &fluid_id);
        let still_texture = still.unwrap_or_else(|| format!("blocks/{fluid_id}_still"));
        let flowing_texture = flowing.unwrap_or_else(|| format!("blocks/{fluid_id}_flow"));
        let bucket_registry_name = format!("{fluid_id}_bucket");
        fluids.push(NativeFluidSource {
            registry_name: fluid_id,
            block_registry_name: normalize_id(&block.registry_name),
            bucket_registry_name,
            source_class: block.class_name.clone(),
            source_path: block.source_path.clone(),
            still_texture,
            flowing_texture,
            overlay_texture: overlay.or_else(|| Some(format!("blocks/{}_overlay", normalize_id(&block.registry_name)))),
            warnings: vec![
                "Legacy fluid source/flowing registrations, liquid block and bucket are reconstructed natively. Custom entity collision damage, fill restrictions and mod-specific fluid interactions still require dedicated adapters.".to_owned()
            ],
        });
    }

    fluids.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    fluids.dedup_by(|left, right| left.registry_name == right.registry_name);
    Ok((fluids, warnings))
}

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

    #[test]
    fn recovers_and_atlas_normalizes_legacy_source_and_flowing_fluids() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("src");
        let resources = temp.path().join("resources");
        fs::create_dir_all(&root).unwrap();
        let fluid_init = r#"
            public class FluidInit {
                public static Fluid concentratedAcid = registerLiquid("concentrated_acid");
                private static Fluid registerLiquid(String regName) {
                    return new FluidLiquid(regName,
                        new ResourceLocation("smoke_mod", "blocks/" + regName + "_still"),
                        new ResourceLocation("smoke_mod", "blocks/" + regName + "_flow"));
                }
            }
            class FluidLiquid extends Fluid { }
            class BlockBasicFluid extends BlockFluidClassic {
                BlockBasicFluid(String name, Fluid fluid, Material material) { super(fluid, material); }
            }
            class AcidFluidBlock extends BlockBasicFluid {
                AcidFluidBlock(String name, Fluid fluid, Material material) { super(name, fluid, material); }
            }
            class BlockInit {
                static Block acid = new AcidFluidBlock("acid", FluidInit.concentratedAcid, Material.water);
            }
        "#;
        fs::write(root.join("FluidInit.java"), fluid_init).unwrap();
        let block = BlockSource {
            class_name: "AcidFluidBlock".to_owned(),
            superclass: "BlockBasicFluid".to_owned(),
            registry_name: "acid".to_owned(),
            source_path: root.join("FluidInit.java").to_string_lossy().to_string(),
            source_text: "class AcidFluidBlock extends BlockBasicFluid { } class BlockBasicFluid extends BlockFluidClassic { }".to_owned(),
        };
        let (mut fluids, warnings) = discover_native_fluids(&[root.clone()], &[block]).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(fluids.len(), 1);
        assert_eq!(fluids[0].registry_name, "concentrated_acid");
        assert_eq!(fluids[0].still_texture, "blocks/concentrated_acid_still");
        assert_eq!(fluids[0].flowing_texture, "blocks/concentrated_acid_flow");

        let legacy_textures = resources.join("assets/smoke_mod/textures/blocks");
        fs::create_dir_all(&legacy_textures).unwrap();
        fs::write(legacy_textures.join("concentrated_acid_still.png"), b"still").unwrap();
        fs::write(legacy_textures.join("concentrated_acid_flow.png"), b"flow").unwrap();
        fs::write(legacy_textures.join("concentrated_acid_flow.png.mcmeta"), b"{\"animation\":{}}").unwrap();

        let (written, warnings) = normalize_fluid_textures(&resources, "smoke_mod", &mut fluids).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(fluids.len(), 1);
        assert_eq!(fluids[0].still_texture, "block/concentrated_acid_still");
        assert_eq!(fluids[0].flowing_texture, "block/concentrated_acid_flow");
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_still.png").is_file());
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_flow.png").is_file());
        assert!(resources.join("assets/smoke_mod/textures/block/concentrated_acid_flow.png.mcmeta").is_file());
        assert_eq!(written.len(), 3);
    }

    #[test]
    fn leaves_unlinked_or_missing_texture_fluid_blocks_unconverted() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("src");
        let resources = temp.path().join("resources");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("FluidInit.java"), r#"
            class FluidInit { static Fluid acid = registerLiquid("acid"); }
            class BlockFluidBase extends BlockFluidClassic { }
            class AcidFluidBlock extends BlockFluidBase { }
        "#).unwrap();
        let block = BlockSource {
            class_name: "AcidFluidBlock".to_owned(),
            superclass: "BlockFluidBase".to_owned(),
            registry_name: "acid".to_owned(),
            source_path: root.join("FluidInit.java").to_string_lossy().to_string(),
            source_text: "class AcidFluidBlock extends BlockFluidBase { } class BlockFluidBase extends BlockFluidClassic { }".to_owned(),
        };
        let (mut fluids, _) = discover_native_fluids(&[root], &[block]).unwrap();
        assert_eq!(fluids.len(), 1);
        let (written, warnings) = normalize_fluid_textures(&resources, "smoke_mod", &mut fluids).unwrap();
        assert!(written.is_empty());
        assert!(!warnings.is_empty());
        assert!(fluids.is_empty());
    }
}
