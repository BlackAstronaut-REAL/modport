//! Generic legacy ore texture modernization and cooking-recipe recovery.
//!
//! This module runs after source assets are copied into the target resource tree.
//! It is intentionally independent of source game version: compiled, decompiled,
//! and source imports all use the same PNG and recipe resources.

use anyhow::{Context, Result};
use png::{BitDepth, ColorType, Decoder, Encoder, Transformations};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const STONE_PALETTE: &[u32] = &[
    0x747474, 0x7F7F7F, 0x8F8F8F, 0x686868, 0x808080,
];

const NETHERRACK_PALETTE: &[u32] = &[
    0xC27373, 0x4E2727, 0x5F3636, 0x884F4F, 0xA65959, 0x733C3C,
    0x5A0606, 0x321919, 0x291111, 0x3C0808, 0x1C0909, 0x830D0D,
    0xAF7259, 0x925656, 0x8F5454, 0x522828, 0x680808, 0x5E0606,
    0x7E4242, 0x170909, 0xB86D6D, 0x5D3434, 0x8D503E, 0x703A3A,
    0x6C3838, 0xD98282, 0x140A0A, 0x590606, 0x9E5D5D, 0x673A3A,
    0x834C4C, 0x9A5353, 0xC28669, 0x743D3D, 0xA95C5C, 0x450707,
    0x1D0A0A, 0x6D2F23, 0x623232, 0xA96363, 0x5B3232, 0x281313,
    0x4D2525, 0x240E0E, 0x170A0A, 0x8D5252, 0x774444, 0x462626,
    0xAC5C5C, 0x6B3D3D, 0xA05E5E, 0x4B2424, 0x391D1D, 0x890F0F,
    0xE1A581, 0x210909, 0x975151, 0x924E4E, 0xA86363, 0x442020,
    0xAA6D55, 0x7E0D0D, 0x4F0707, 0x630707, 0x814A4A, 0x955744,
    0x2B1212, 0x5B2E2E, 0x643838, 0x670808, 0xB06767, 0x653434,
    0x370808, 0x291313, 0x542E2E, 0x9F5555, 0x432020, 0x613737,
    0x2D0808, 0x400707, 0x911111, 0x8A0F0F, 0x9E614B, 0xB66B6B,
    0x713A3A, 0x512828, 0x472626, 0x2F1515, 0x0A0A0A, 0xDEA27F,
    0x870F0F, 0x600606, 0x371C1C, 0x460707, 0xE5AA86, 0x834545,
    0xBF8266, 0x502828, 0xD37D7D, 0x7B0C0C, 0xA86B53, 0x7A4040,
    0x623737, 0x720A0A, 0x783F3F, 0xAD6666, 0x864E4E, 0x603030,
    0x320808, 0xBC6F6F, 0x452525, 0x1B0909, 0x750B0B, 0xCA7878,
    0x633232, 0xC97777, 0x7C0C0C, 0xAA5C5C, 0x9A1313, 0xB26969,
    0x7C4141, 0x311919, 0x683535, 0x260909, 0xAF6767, 0x955858,
    0x884848, 0x2F1414, 0x3F1E1E, 0x5D1E16, 0x190909, 0xA45858,
    0x492424, 0x905240, 0x381A1A, 0x3C1C1C, 0x381D1D,
];

const END_STONE_PALETTE: &[u32] = &[
    0xC3BD89, 0xD9DC9E, 0xEBF8B6, 0xF9F9C5, 0xE8F7B5, 0xD9DE9E,
    0xD5D599, 0xFAFAD0, 0xD3CD95, 0xECF8B4, 0xDEE6A6, 0xF4F9BD,
    0xD4D394, 0xC6C08C, 0xE0EDAD, 0xD7D799, 0xCFC993, 0xDFE6A6,
    0xF2F8BC, 0xDEE9A9, 0xD4D094, 0xDEEDAB, 0xD9E2A2, 0xD3CB93,
    0xF9FAC6,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRock {
    Stone,
    Netherrack,
    EndStone,
}

#[derive(Debug, Clone, Default)]
pub struct OreTextureReport {
    pub modernized: Vec<String>,
    pub deepslate_variants: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct OreTextureVariant {
    pub host_rock: HostRock,
    pub deepslate_path: Option<PathBuf>,
    pub replaced_pixels: usize,
}

#[derive(Debug, Clone)]
struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

/// Classify an ore texture from its filename, without relying on a mod namespace.
pub fn classify_ore_texture_name(name: &str) -> Option<HostRock> {
    let lower = name.to_ascii_lowercase();
    if !lower.contains("ore") {
        return None;
    }
    if lower.contains("nether") {
        Some(HostRock::Netherrack)
    } else if lower.contains("end") {
        Some(HostRock::EndStone)
    } else {
        Some(HostRock::Stone)
    }
}

fn palette(rock: HostRock) -> &'static [u32] {
    match rock {
        HostRock::Stone => STONE_PALETTE,
        HostRock::Netherrack => NETHERRACK_PALETTE,
        HostRock::EndStone => END_STONE_PALETTE,
    }
}

fn bundled_texture(rock: HostRock) -> &'static [u8] {
    match rock {
        HostRock::Stone => include_bytes!("../../assets/ore_modernization/stone.png"),
        HostRock::Netherrack => include_bytes!("../../assets/ore_modernization/netherrack.png"),
        HostRock::EndStone => include_bytes!("../../assets/ore_modernization/end_stone.png"),
    }
}

fn decode_png(bytes: &[u8]) -> Result<RgbaImage> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().context("reading PNG header")?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer).context("decoding PNG pixels")?;
    let channels = match info.color_type {
        ColorType::Rgba => 4,
        ColorType::Rgb => 3,
        ColorType::GrayscaleAlpha => 2,
        ColorType::Grayscale => 1,
        ColorType::Indexed => anyhow::bail!("indexed PNG was not expanded by the decoder"),
    };
    let mut pixels = Vec::with_capacity(info.width as usize * info.height as usize * 4);
    for y in 0..info.height as usize {
        for x in 0..info.width as usize {
            let offset = y * info.line_size + x * channels;
            let sample = &buffer[offset..offset + channels];
            match info.color_type {
                ColorType::Rgba => pixels.extend_from_slice(sample),
                ColorType::Rgb => pixels.extend_from_slice(&[sample[0], sample[1], sample[2], 255]),
                ColorType::GrayscaleAlpha => pixels.extend_from_slice(&[sample[0], sample[0], sample[0], sample[1]]),
                ColorType::Grayscale => pixels.extend_from_slice(&[sample[0], sample[0], sample[0], 255]),
                ColorType::Indexed => unreachable!(),
            }
        }
    }
    Ok(RgbaImage { width: info.width, height: info.height, pixels })
}

fn encode_png(image: &RgbaImage) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    {
        let mut encoder = Encoder::new(&mut output, image.width, image.height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header().context("writing PNG header")?;
        writer.write_image_data(&image.pixels).context("writing PNG pixels")?;
    }
    Ok(output)
}

fn rgb_key(pixel: &[u8]) -> u32 {
    ((pixel[0] as u32) << 16) | ((pixel[1] as u32) << 8) | pixel[2] as u32
}

fn composite_over(source: &[u8], base: &[u8]) -> [u8; 4] {
    let source_alpha = source[3] as u32;
    let base_alpha = base[3] as u32;
    let inverse = 255 - source_alpha;
    let output_alpha = source_alpha + (base_alpha * inverse + 127) / 255;
    if output_alpha == 0 {
        return [0, 0, 0, 0];
    }

    let mut output = [0u8; 4];
    for channel in 0..3 {
        let source_part = source[channel] as u32 * source_alpha;
        let base_part = (base[channel] as u32 * base_alpha * inverse + 127) / 255;
        output[channel] = ((source_part + base_part + output_alpha / 2) / output_alpha).min(255) as u8;
    }
    output[3] = output_alpha.min(255) as u8;
    output
}

/// Replace only exact legacy host-rock palette pixels; all other sprite pixels
/// remain overlaid on the new rock tile, preserving ore flecks and transparency.
fn replace_host_rock_pixels(
    source: &RgbaImage,
    base: &RgbaImage,
    old_palette: &[u32],
) -> (RgbaImage, usize) {
    let colors: HashSet<u32> = old_palette.iter().copied().collect();
    let mut output = Vec::with_capacity(source.pixels.len());
    let mut replaced = 0usize;
    for y in 0..source.height as usize {
        for x in 0..source.width as usize {
            let source_offset = (y * source.width as usize + x) * 4;
            let base_offset = ((y % base.height as usize) * base.width as usize + (x % base.width as usize)) * 4;
            let pixel = &source.pixels[source_offset..source_offset + 4];
            let tile_pixel = &base.pixels[base_offset..base_offset + 4];
            if colors.contains(&rgb_key(pixel)) {
                output.extend_from_slice(tile_pixel);
                replaced += 1;
            } else {
                output.extend_from_slice(&composite_over(pixel, tile_pixel));
            }
        }
    }
    (
        RgbaImage { width: source.width, height: source.height, pixels: output },
        replaced,
    )
}

/// Modernize one ore PNG in-place in the copied target resource tree.
pub fn modernize_ore_texture_file(path: &Path, texture_name: &str) -> Result<Option<OreTextureVariant>> {
    let Some(host_rock) = classify_ore_texture_name(texture_name) else {
        return Ok(None);
    };
    let original_bytes = fs::read(path)
        .with_context(|| format!("reading ore texture {}", path.display()))?;
    let source = decode_png(&original_bytes)
        .with_context(|| format!("decoding ore texture {}", path.display()))?;
    let base = decode_png(bundled_texture(host_rock)).context("decoding bundled host-rock texture")?;
    if base.width == 0 || base.height == 0 {
        anyhow::bail!("bundled host-rock texture has invalid dimensions");
    }

    let (modernized, replaced) = replace_host_rock_pixels(&source, &base, palette(host_rock));
    if replaced > 0 {
        fs::write(path, encode_png(&modernized)?)
            .with_context(|| format!("writing modernized ore texture {}", path.display()))?;
    } else if host_rock != HostRock::Stone {
        return Ok(None);
    }

    // Overworld ores always receive a deepslate texture. If the old palette is
    // absent, keep the source sprite intact and surface a warning to the user.
    let deepslate_path = if host_rock == HostRock::Stone {
        let deepslate = decode_png(include_bytes!("../../assets/ore_modernization/deepslate.png"))
            .context("decoding bundled deepslate texture")?;
        let (variant, _) = replace_host_rock_pixels(&source, &deepslate, palette(HostRock::Stone));
        let file_stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("ore");
        let variant_path = path.with_file_name(format!("{file_stem}_deepslate.png"));
        fs::write(&variant_path, encode_png(&variant)?)
            .with_context(|| format!("writing deepslate ore texture {}", variant_path.display()))?;
        Some(variant_path)
    } else {
        None
    };

    Ok(Some(OreTextureVariant { host_rock, deepslate_path, replaced_pixels: replaced }))
}

/// Modernize every texture whose basename contains ore in a copied namespace.
/// The input roots are never modified.
pub fn modernize_texture_tree(namespace_assets_root: &Path) -> Result<OreTextureReport> {
    modernize_texture_tree_skipping(namespace_assets_root, &std::collections::BTreeSet::new())
}

/// Like [`modernize_texture_tree`], but leaves the textures named in `skip_stems` (lower-case file stems) alone: ores
/// that replace Nether or End rock keep their own look and get no deepslate counterpart.
pub fn modernize_texture_tree_skipping(namespace_assets_root: &Path, skip_stems: &std::collections::BTreeSet<String>) -> Result<OreTextureReport> {
    let textures_root = namespace_assets_root.join("textures");
    let mut report = OreTextureReport::default();
    if !textures_root.is_dir() {
        return Ok(report);
    }

    let mut candidates = WalkDir::new(&textures_root)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| path.extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("png")))
        .filter(|path| !path.file_stem().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase().ends_with("_deepslate"))
        .collect::<Vec<_>>();
    candidates.sort_by_key(|path| path.to_string_lossy().to_ascii_lowercase());

    for path in candidates {
        let name = path.file_stem().and_then(|value| value.to_str()).unwrap_or("");
        if classify_ore_texture_name(name).is_none() || skip_stems.contains(&name.to_ascii_lowercase()) {
            continue;
        }
        match modernize_ore_texture_file(&path, name) {
            Ok(Some(variant)) => {
                if variant.replaced_pixels > 0 {
                    report.modernized.push(path.to_string_lossy().replace('\\', "/"));
                } else if variant.host_rock == HostRock::Stone {
                    report.warnings.push(format!(
                        "Overworld ore texture {} did not contain classic stone palette pixels; its original sprite was retained for the deepslate variant.",
                        path.display()
                    ));
                }
                if let Some(deepslate) = variant.deepslate_path {
                    report.deepslate_variants.push(deepslate.to_string_lossy().replace('\\', "/"));
                }
            }
            Ok(None) => {
                report.warnings.push(format!(
                    "Ore texture {} did not contain any matching legacy host-rock palette pixels.",
                    path.display()
                ));
            }
            Err(error) => report.warnings.push(format!(
                "Could not modernize ore texture {}: {error:#}", path.display()
            )),
        }
    }
    report.modernized.sort();
    report.deepslate_variants.sort();
    report.warnings.sort();
    Ok(report)
}

/// Resolve the matching deepslate texture for a blockstate-selected texture.
pub fn find_deepslate_texture_for_reference(
    namespace_assets_root: &Path,
    texture_reference: &str,
) -> Option<String> {
    let (_, raw) = texture_reference.split_once(':').unwrap_or(("", texture_reference));
    let mut relative = raw.trim_start_matches('/').replace('\\', "/");
    if let Some(rest) = relative.strip_prefix("textures/") {
        relative = rest.to_owned();
    }
    if relative.to_ascii_lowercase().ends_with(".png") {
        relative.truncate(relative.len() - 4);
    }
    let path = Path::new(&relative);
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let stem = path.file_stem()?.to_string_lossy();
    if classify_ore_texture_name(&stem) != Some(HostRock::Stone) {
        return None;
    }
    let candidate = namespace_assets_root.join("textures").join(parent)
        .join(format!("{stem}_deepslate.png"));
    if candidate.is_file() {
        Some(parent.join(format!("{stem}_deepslate")).to_string_lossy().replace('\\', "/"))
    } else {
        None
    }
}

/// Create a basic full-cube model and blockstate for an automatic deepslate ore.
pub fn write_deepslate_block_resources(
    namespace_assets_root: &Path,
    mod_id: &str,
    block_id: &str,
    texture_path: &str,
) -> Result<Vec<String>> {
    let blockstate_path = namespace_assets_root.join("blockstates").join(format!("{block_id}.json"));
    let model_path = namespace_assets_root.join("models/block").join(format!("{block_id}.json"));
    let namespaced_texture = if texture_path.contains(':') {
        texture_path.to_owned()
    } else {
        format!("{mod_id}:{texture_path}")
    };
    let model_id = format!("{mod_id}:block/{block_id}");
    let mut written = Vec::new();

    if !blockstate_path.is_file() {
        if let Some(parent) = blockstate_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&blockstate_path, format!("{}\n", serde_json::to_string_pretty(&json!({
            "variants": { "": { "model": model_id } }
        }))?))?;
        written.push(blockstate_path.strip_prefix(namespace_assets_root)
            .unwrap_or(&blockstate_path).to_string_lossy().replace('\\', "/"));
    }
    if !model_path.is_file() {
        if let Some(parent) = model_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&model_path, format!("{}\n", serde_json::to_string_pretty(&json!({
            "parent": "minecraft:block/cube_all",
            "textures": { "all": namespaced_texture.clone(), "particle": namespaced_texture }
        }))?))?;
        written.push(model_path.strip_prefix(namespace_assets_root)
            .unwrap_or(&model_path).to_string_lossy().replace('\\', "/"));
    }
    Ok(written)
}

fn resource_leaf(value: &str) -> String {
    let without_tag = value.trim().trim_start_matches('#');
    without_tag.rsplit(':').next().unwrap_or(without_tag).to_ascii_lowercase()
}

fn collect_ingredient_refs(value: &Value, refs: &mut BTreeSet<String>) {
    match value {
        Value::String(item) => { refs.insert(item.clone()); }
        Value::Object(object) => {
            if let Some(item) = object.get("item").and_then(Value::as_str) {
                refs.insert(item.to_owned());
            }
            if let Some(tag) = object.get("tag").and_then(Value::as_str) {
                refs.insert(format!("#{tag}"));
            }
            if let Some(items) = object.get("items") {
                match items {
                    Value::String(item) => { refs.insert(item.clone()); }
                    Value::Array(values) => {
                        for item in values.iter().filter_map(Value::as_str) {
                            refs.insert(item.to_owned());
                        }
                    }
                    _ => {}
                }
            }
            for child in object.values() {
                collect_ingredient_refs(child, refs);
            }
        }
        Value::Array(values) => {
            for child in values {
                collect_ingredient_refs(child, refs);
            }
        }
        _ => {}
    }
}

fn replace_ingredient_item(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::String(item) if item.eq_ignore_ascii_case(from) || resource_leaf(item) == resource_leaf(from) => {
            *item = to.to_owned();
        }
        Value::Object(object) => {
            if object.get("item").and_then(Value::as_str).is_some_and(|item| {
                item.eq_ignore_ascii_case(from) || resource_leaf(item) == resource_leaf(from)
            }) {
                object.insert("item".to_owned(), json!(to));
            }
            if let Some(items) = object.get_mut("items") {
                match items {
                    Value::String(item) if item.eq_ignore_ascii_case(from) || resource_leaf(item) == resource_leaf(from) => {
                        *item = to.to_owned();
                    }
                    Value::Array(values) => {
                        for value in values {
                            if value.as_str().is_some_and(|item| {
                                item.eq_ignore_ascii_case(from) || resource_leaf(item) == resource_leaf(from)
                            }) {
                                *value = json!(to);
                            }
                        }
                    }
                    _ => {}
                }
            }
            for child in object.values_mut() {
                replace_ingredient_item(child, from, to);
            }
        }
        Value::Array(values) => {
            for child in values {
                replace_ingredient_item(child, from, to);
            }
        }
        _ => {}
    }
}

fn ore_material_aliases(ore_block_ids: &[String]) -> BTreeSet<String> {
    let mut aliases = BTreeSet::new();
    for id in ore_block_ids {
        let leaf = resource_leaf(id);
        let mut value = leaf.as_str();
        if let Some(rest) = value.strip_prefix("deepslate_") {
            value = rest;
        }
        let alias = value.replace("ore", "").trim_matches('_').to_owned();
        if alias.len() >= 3 {
            aliases.insert(alias);
        }
    }
    aliases
}

fn is_ore_input(
    refs: &BTreeSet<String>,
    recipe_name: &str,
    aliases: &BTreeSet<String>,
) -> bool {
    if recipe_name.to_ascii_lowercase().contains("ore") {
        return true;
    }
    refs.iter().any(|reference| {
        let lower = reference.to_ascii_lowercase();
        if lower.starts_with('#') {
            return lower.contains("ore");
        }
        let leaf = resource_leaf(reference);
        leaf.contains("ore") || aliases.iter().any(|alias| leaf.contains(alias))
    })
}

fn is_food_input(refs: &BTreeSet<String>, foods: &BTreeSet<String>) -> bool {
    refs.iter().any(|reference| {
        let lower = reference.to_ascii_lowercase();
        if lower.starts_with('#') {
            return ["meat", "fish", "food", "raw"].iter().any(|word| lower.contains(word));
        }
        foods.contains(&resource_leaf(reference))
    })
}

fn recipe_dedup_key(payload: &Value) -> String {
    format!(
        "{}|{}|{}",
        payload.get("type").and_then(Value::as_str).unwrap_or(""),
        serde_json::to_string(payload.get("ingredient").unwrap_or(&Value::Null)).unwrap_or_default(),
        serde_json::to_string(payload.get("result").unwrap_or(&Value::Null)).unwrap_or_default()
    )
}

fn cooking_variant(mut payload: Value, recipe_type: &str, cooking_time: i64, category: &str) -> Value {
    payload["type"] = json!(recipe_type);
    payload["cookingtime"] = json!(cooking_time);
    if payload.get("category").is_none() {
        payload["category"] = json!(category);
    }
    payload
}

fn write_recipe_unlock(
    resources_root: &Path,
    mod_id: &str,
    recipe_relative: &Path,
    payload: &Value,
) -> Result<Option<String>> {
    let mut ingredients = BTreeSet::new();
    collect_ingredient_refs(payload.get("ingredient").unwrap_or(&Value::Null), &mut ingredients);
    let ingredients: Vec<String> = ingredients.into_iter()
        .filter(|value| !value.starts_with('#'))
        .collect();
    if ingredients.is_empty() {
        return Ok(None);
    }

    let recipe_key = recipe_relative.with_extension("").to_string_lossy().replace('\\', "/");
    let recipe_id = format!("{mod_id}:{recipe_key}");
    let mut criteria = serde_json::Map::new();
    criteria.insert("has_the_recipe".to_owned(), json!({
        "trigger": "minecraft:recipe_unlocked",
        "conditions": { "recipe": recipe_id }
    }));
    let mut requirements = vec!["has_the_recipe".to_owned()];
    for (index, ingredient) in ingredients.iter().enumerate() {
        let name = format!("has_ingredient_{index}");
        criteria.insert(name.clone(), json!({
            "trigger": "minecraft:inventory_changed",
            "conditions": { "items": [{ "items": ingredient }] }
        }));
        requirements.push(name);
    }

    let advancement = json!({
        "parent": "minecraft:recipes/root",
        "criteria": criteria,
        "requirements": [requirements],
        "rewards": { "recipes": [recipe_id] }
    });
    let path = resources_root.join("data").join(mod_id)
        .join("advancement/recipes").join(recipe_relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&advancement)?))?;
    Ok(Some(path.strip_prefix(resources_root).unwrap_or(&path)
        .to_string_lossy().replace('\\', "/")))
}

/// Add blasting recipes for ore smelting inputs, deepslate block recipes when a
/// recipe consumes an ore block, and smoker/campfire variants for food inputs.
pub fn expand_cooking_recipes(
    resources_root: &Path,
    mod_id: &str,
    ore_block_ids: &[String],
    deepslate_ore_block_ids: &[String],
    food_item_ids: &[String],
) -> Result<Vec<String>> {
    let recipe_root = resources_root.join("data").join(mod_id).join("recipe");
    if !recipe_root.is_dir() {
        return Ok(Vec::new());
    }

    let mut source_paths = WalkDir::new(&recipe_root)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("json")))
        .collect::<Vec<_>>();
    source_paths.sort_by_key(|path| path.to_string_lossy().to_ascii_lowercase());

    let mut existing = HashSet::<String>::new();
    let mut source_recipes = Vec::<(PathBuf, Value)>::new();
    for path in source_paths {
        let Ok(bytes) = fs::read(&path) else { continue };
        let Ok(payload) = serde_json::from_slice::<Value>(&bytes) else { continue };
        if !payload.is_object() {
            continue;
        }
        existing.insert(recipe_dedup_key(&payload));
        source_recipes.push((path, payload));
    }

    let normalized_foods: BTreeSet<String> = food_item_ids.iter().map(|id| resource_leaf(id)).collect();
    let aliases = ore_material_aliases(ore_block_ids);
    let mut pending = Vec::<(PathBuf, Value)>::new();

    for (source_path, source_payload) in &source_recipes {
        if source_payload.get("type").and_then(Value::as_str) != Some("minecraft:smelting") {
            continue;
        }
        let mut refs = BTreeSet::new();
        collect_ingredient_refs(source_payload.get("ingredient").unwrap_or(&Value::Null), &mut refs);
        let recipe_name = source_path.file_stem().and_then(|value| value.to_str()).unwrap_or("");
        let ore_input = is_ore_input(&refs, recipe_name, &aliases);
        let food_input = is_food_input(&refs, &normalized_foods);

        if ore_input {
            let blasting = cooking_variant(source_payload.clone(), "minecraft:blasting", 100, "blocks");
            pending.push((
                source_path.with_file_name(format!("{recipe_name}_blasting.json")),
                blasting,
            ));

            // Only rewrite actual ore-block ingredients. Raw materials and
            // ore-dictionary tags remain shared by both stone and deepslate ores.
            for ore_id in deepslate_ore_block_ids {
                if !refs.iter().any(|item| resource_leaf(item) == resource_leaf(ore_id)) {
                    continue;
                }
                let deepslate_id = format!("{mod_id}:{}_deepslate", resource_leaf(ore_id));
                let mut deepslate_smelting = source_payload.clone();
                if let Some(ingredient) = deepslate_smelting.get_mut("ingredient") {
                    replace_ingredient_item(ingredient, ore_id, &deepslate_id);
                }
                pending.push((
                    source_path.with_file_name(format!("{recipe_name}_deepslate.json")),
                    deepslate_smelting.clone(),
                ));
                let deepslate_blasting = cooking_variant(
                    deepslate_smelting, "minecraft:blasting", 100, "blocks"
                );
                pending.push((
                    source_path.with_file_name(format!("{recipe_name}_deepslate_blasting.json")),
                    deepslate_blasting,
                ));
            }
        }

        if food_input {
            pending.push((
                source_path.with_file_name(format!("{recipe_name}_smoking.json")),
                cooking_variant(source_payload.clone(), "minecraft:smoking", 100, "food"),
            ));
            pending.push((
                source_path.with_file_name(format!("{recipe_name}_campfire.json")),
                cooking_variant(source_payload.clone(), "minecraft:campfire_cooking", 600, "food"),
            ));
        }
    }

    pending.sort_by_key(|(path, payload)| {
        (path.to_string_lossy().to_ascii_lowercase(), recipe_dedup_key(payload))
    });
    let mut generated = Vec::new();
    let mut used_paths = HashSet::<PathBuf>::new();

    for (suggested_path, payload) in pending {
        let key = recipe_dedup_key(&payload);
        if !existing.insert(key) {
            continue;
        }
        let parent = suggested_path.parent().unwrap_or(&recipe_root);
        let stem = suggested_path.file_stem().and_then(|value| value.to_str()).unwrap_or("generated_recipe");
        let mut destination = suggested_path.clone();
        let mut suffix = 2usize;
        while destination.exists() || !used_paths.insert(destination.clone()) {
            destination = parent.join(format!("{stem}_{suffix}.json"));
            suffix += 1;
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&destination, format!("{}\n", serde_json::to_string_pretty(&payload)?))
            .with_context(|| format!("writing generated cooking recipe {}", destination.display()))?;
        let relative = destination.strip_prefix(resources_root).unwrap_or(&destination)
            .to_string_lossy().replace('\\', "/");
        generated.push(relative);

        if let Ok(recipe_relative) = destination.strip_prefix(&recipe_root) {
            if let Some(advancement) = write_recipe_unlock(resources_root, mod_id, recipe_relative, &payload)? {
                generated.push(advancement);
            }
        }
    }

    generated.sort();
    generated.dedup();
    Ok(generated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn solid_png(color: [u8; 4]) -> Vec<u8> {
        encode_png(&RgbaImage { width: 16, height: 16, pixels: color.repeat(16 * 16) }).unwrap()
    }

    fn rgba_from_rgb(value: u32) -> [u8; 4] {
        [
            ((value >> 16) & 255) as u8,
            ((value >> 8) & 255) as u8,
            (value & 255) as u8,
            255,
        ]
    }

    #[test]
    fn bundled_textures_are_valid_16_by_16_pngs() {
        for texture in [
            include_bytes!("../../assets/ore_modernization/stone.png").as_slice(),
            include_bytes!("../../assets/ore_modernization/deepslate.png").as_slice(),
            include_bytes!("../../assets/ore_modernization/netherrack.png").as_slice(),
            include_bytes!("../../assets/ore_modernization/end_stone.png").as_slice(),
        ] {
            let decoded = decode_png(texture).unwrap();
            assert_eq!((decoded.width, decoded.height), (16, 16));
        }
    }

    #[test]
    fn classifies_overworld_nether_and_end_ores_by_texture_name() {
        assert_eq!(classify_ore_texture_name("ruby_ore"), Some(HostRock::Stone));
        assert_eq!(classify_ore_texture_name("nether_ruby_ore"), Some(HostRock::Netherrack));
        assert_eq!(classify_ore_texture_name("ruby_ore_end"), Some(HostRock::EndStone));
        assert_eq!(classify_ore_texture_name("ruby_block"), None);
    }

    #[test]
    fn replaces_only_legacy_host_pixels_and_emits_deepslate_variant() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("ruby_ore.png");
        let mut pixels = vec![0u8; 16 * 16 * 4];
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[0x74, 0x74, 0x74, 255]);
        }
        pixels[4..8].copy_from_slice(&[220, 20, 20, 255]);
        fs::write(&path, encode_png(&RgbaImage { width: 16, height: 16, pixels }).unwrap()).unwrap();

        let variant = modernize_ore_texture_file(&path, "ruby_ore").unwrap().unwrap();
        let base = decode_png(&fs::read(&path).unwrap()).unwrap();
        let deep_path = variant.deepslate_path.unwrap();
        let deep = decode_png(&fs::read(deep_path).unwrap()).unwrap();
        let stone_tile = decode_png(include_bytes!("../../assets/ore_modernization/stone.png")).unwrap();
        let deep_tile = decode_png(include_bytes!("../../assets/ore_modernization/deepslate.png")).unwrap();

        assert_eq!(&base.pixels[..4], &stone_tile.pixels[..4]);
        assert_eq!(&deep.pixels[..4], &deep_tile.pixels[..4]);
        assert_eq!(&base.pixels[4..8], &[220, 20, 20, 255]);
        assert_eq!(&deep.pixels[4..8], &[220, 20, 20, 255]);
    }

    #[test]
    fn overworld_ore_always_gets_a_deepslate_variant_without_palette_matches() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("already_modern_ruby_ore.png");
        let original = solid_png([220, 20, 20, 255]);
        fs::write(&path, &original).unwrap();

        let variant = modernize_ore_texture_file(&path, "already_modern_ruby_ore").unwrap().unwrap();
        assert_eq!(variant.replaced_pixels, 0);
        assert!(variant.deepslate_path.as_ref().is_some_and(|path| path.is_file()));
        assert_eq!(fs::read(&path).unwrap(), original);
    }

    #[test]
    fn dimensional_ores_use_their_own_rock_and_do_not_create_deepslate() {
        let temp = tempdir().unwrap();
        let nether = temp.path().join("ruby_nether_ore.png");
        let end = temp.path().join("ruby_end_ore.png");
        fs::write(&nether, solid_png(rgba_from_rgb(NETHERRACK_PALETTE[0]))).unwrap();
        fs::write(&end, solid_png(rgba_from_rgb(END_STONE_PALETTE[0]))).unwrap();

        let nether_result = modernize_ore_texture_file(&nether, "ruby_nether_ore").unwrap().unwrap();
        let end_result = modernize_ore_texture_file(&end, "ruby_end_ore").unwrap().unwrap();
        assert_eq!(nether_result.host_rock, HostRock::Netherrack);
        assert_eq!(end_result.host_rock, HostRock::EndStone);
        assert!(nether_result.deepslate_path.is_none());
        assert!(end_result.deepslate_path.is_none());
    }

    #[test]
    fn expands_ore_blasting_deepslate_food_smoking_and_campfire_recipes() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        let recipe_root = root.join("data/demo/recipe");
        fs::create_dir_all(&recipe_root).unwrap();
        fs::write(recipe_root.join("ruby_ore.json"), br#"{
            "type":"minecraft:smelting","category":"blocks",
            "ingredient":{"item":"demo:ruby_ore"},
            "result":{"id":"demo:ruby_ingot"},"experience":0.7,"cookingtime":200
        }"#).unwrap();
        fs::write(recipe_root.join("nether_ruby_ore.json"), br#"{
            "type":"minecraft:smelting","category":"blocks",
            "ingredient":{"item":"demo:nether_ruby_ore"},
            "result":{"id":"demo:nether_ruby_ingot"},"experience":0.7,"cookingtime":200
        }"#).unwrap();
        fs::write(recipe_root.join("beef.json"), br#"{
            "type":"minecraft:smelting","category":"food",
            "ingredient":{"item":"minecraft:beef"},
            "result":{"id":"minecraft:cooked_beef"},"experience":0.35,"cookingtime":200
        }"#).unwrap();

        let generated = expand_cooking_recipes(
            root,
            "demo",
            &["ruby_ore".to_owned(), "nether_ruby_ore".to_owned()],
            &["ruby_ore".to_owned()],
            &["minecraft:beef".to_owned()]
        ).unwrap();
        assert!(generated.iter().any(|path| path.ends_with("ruby_ore_blasting.json")));
        assert!(generated.iter().any(|path| path.ends_with("ruby_ore_deepslate.json")));
        assert!(generated.iter().any(|path| path.ends_with("ruby_ore_deepslate_blasting.json")));
        assert!(generated.iter().any(|path| path.ends_with("nether_ruby_ore_blasting.json")));
        assert!(!generated.iter().any(|path| path.contains("nether_ruby_ore_deepslate")));
        assert!(generated.iter().any(|path| path.ends_with("beef_smoking.json")));
        assert!(generated.iter().any(|path| path.ends_with("beef_campfire.json")));

        let deepslate: Value = serde_json::from_slice(
            &fs::read(recipe_root.join("ruby_ore_deepslate.json")).unwrap()
        ).unwrap();
        assert_eq!(deepslate["ingredient"]["item"], "demo:ruby_ore_deepslate");
        let smoker: Value = serde_json::from_slice(
            &fs::read(recipe_root.join("beef_smoking.json")).unwrap()
        ).unwrap();
        assert_eq!(smoker["type"], "minecraft:smoking");
        assert_eq!(smoker["cookingtime"], 100);
    }

    #[test]
    fn finds_deepslate_only_for_a_matching_overworld_ore_texture() {
        let temp = tempdir().unwrap();
        let texture = temp.path().join("textures/block/ruby_ore_deepslate.png");
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&texture, solid_png([1, 2, 3, 255])).unwrap();

        assert_eq!(
            find_deepslate_texture_for_reference(temp.path(), "demo:block/ruby_ore").as_deref(),
            Some("block/ruby_ore_deepslate")
        );
        assert!(find_deepslate_texture_for_reference(temp.path(), "demo:block/ruby_nether_ore").is_none());
    }
}
