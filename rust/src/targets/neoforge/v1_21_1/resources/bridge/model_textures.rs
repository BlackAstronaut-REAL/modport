//! Legacy and modern model texture/resource normalization.

use super::*;

fn relative_texture_map(textures_root: &Path) -> BTreeMap<String, String> {
    let mut output = BTreeMap::new();
    if !textures_root.is_dir() { return output; }
    for entry in WalkDir::new(textures_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !entry.file_type().is_file()
            || !entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
            continue;
        }
        let Ok(relative) = entry.path().strip_prefix(textures_root) else { continue };
        let key = relative.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        output.entry(key).or_insert_with(|| relative.to_string_lossy().replace('\\', "/"));
    }
    output
}

/// Where a model texture has to live so the block/item atlas stitches it.
///
/// Since the 1.13 flattening the block and item atlases only load textures from
/// `textures/block/` and `textures/item/`. Legacy 1.7-1.12 mods keep them in
/// `blocks/` and `items/` (and sometimes in ad-hoc folders such as `3d/`); a
/// model that points there renders as the missing-texture checkerboard even
/// though the file was copied. Entity, armor and GUI textures are loaded by
/// direct path rather than through the atlas, so they are unaffected.
fn atlas_texture_path(lower_path: &str, default_dir: &str) -> String {
    for (legacy, modern) in [("blocks/", "block/"), ("items/", "item/")] {
        if let Some(rest) = lower_path.strip_prefix(legacy) {
            return format!("{modern}{rest}");
        }
    }
    if lower_path.starts_with("block/") || lower_path.starts_with("item/") {
        return lower_path.to_owned();
    }
    format!("{default_dir}/{lower_path}")
}

/// `(texture file relative to textures/, destination relative to textures/)`
type TextureRelocations = BTreeSet<(String, String)>;

fn normalize_texture_resource(
    reference: &str,
    source_modid: &str,
    target_modid: &str,
    texture_map: &BTreeMap<String, String>,
    default_dir: &str,
    relocations: &mut TextureRelocations,
) -> Option<String> {
    if reference.trim().is_empty() || reference.trim_start().starts_with('#') { return None; }
    let reference = reference.trim().replace('\\', "/");
    // An unprefixed texture reference means `minecraft:` to the game, but it is
    // resolved against this mod first because legacy assets often omit the prefix
    // for their own textures too.
    let implicit_namespace = !reference.contains(':');
    let (namespace, raw_path) = reference.split_once(':').unwrap_or((target_modid, reference.as_str()));
    if namespace != target_modid && !namespace.eq_ignore_ascii_case(source_modid) {
        return None;
    }
    let mut path = raw_path.trim_start_matches('/').to_owned();
    if let Some(index) = path.to_ascii_lowercase().rfind("textures/") {
        path = path[index + "textures/".len()..].to_owned();
    }
    if path.to_ascii_lowercase().ends_with(".png") {
        path.truncate(path.len() - 4);
    }
    let lower_path = path.to_ascii_lowercase();
    let mut candidates = vec![lower_path.clone()];
    if !lower_path.contains('/') {
        match default_dir {
            "block" => {
                candidates.push(format!("block/{lower_path}"));
                candidates.push(format!("blocks/{lower_path}"));
            }
            "item" => {
                candidates.push(format!("item/{lower_path}"));
                candidates.push(format!("items/{lower_path}"));
            }
            _ => {}
        }
    }
    if let Some(rest) = lower_path.strip_prefix("items/") {
        candidates.push(format!("item/{rest}"));
    } else if let Some(rest) = lower_path.strip_prefix("item/") {
        candidates.push(format!("items/{rest}"));
    }
    if let Some(rest) = lower_path.strip_prefix("blocks/") {
        candidates.push(format!("block/{rest}"));
    } else if let Some(rest) = lower_path.strip_prefix("block/") {
        candidates.push(format!("blocks/{rest}"));
    }
    for candidate in candidates {
        let key = format!("{}.png", candidate).to_ascii_lowercase();
        if let Some(actual) = texture_map.get(&key) {
            let without_extension = actual.strip_suffix(".png").or_else(|| actual.strip_suffix(".PNG")).unwrap_or(actual);
            let lower_actual = without_extension.to_ascii_lowercase();
            let atlas_path = atlas_texture_path(&lower_actual, default_dir);
            if atlas_path != lower_actual || atlas_path != without_extension {
                relocations.insert((actual.clone(), format!("{atlas_path}.png")));
            }
            return Some(format!("{target_modid}:{atlas_path}"));
        }
    }
    // No such file in this mod. An unprefixed reference into a block/item folder is
    // a vanilla texture (e.g. `blocks/dirt`); point it at `minecraft:` in the
    // flattened folder name instead of leaving a dangling mod-namespace reference.
    let vanilla_like = ["blocks/", "items/", "block/", "item/"].iter().any(|prefix| lower_path.starts_with(prefix));
    if implicit_namespace && vanilla_like {
        return Some(format!("minecraft:{}", atlas_texture_path(&lower_path, default_dir)));
    }
    Some(format!("{target_modid}:{}", atlas_texture_path(&lower_path, default_dir)))
}

fn normalize_texture_values(
    value: &mut Value,
    source_modid: &str,
    target_modid: &str,
    texture_map: &BTreeMap<String, String>,
    default_dir: &str,
    relocations: &mut TextureRelocations,
) -> bool {
    let mut changed = false;
    match value {
        Value::Object(values) => {
            for (key, child) in values.iter_mut() {
                if key.eq_ignore_ascii_case("textures") {
                    if let Value::Object(textures) = child {
                        for texture in textures.values_mut() {
                            if let Some(reference) = texture.as_str() {
                                if let Some(normalized) = normalize_texture_resource(reference, source_modid, target_modid, texture_map, default_dir, relocations) {
                                    if normalized != reference {
                                        *texture = Value::String(normalized);
                                        changed = true;
                                    }
                                }
                            }
                        }
                    }
                } else if (key.eq_ignore_ascii_case("texture") || key.eq_ignore_ascii_case("particle"))
                    && child.is_string() {
                    if let Some(reference) = child.as_str() {
                        if let Some(normalized) = normalize_texture_resource(reference, source_modid, target_modid, texture_map, default_dir, relocations) {
                            if normalized != reference {
                                *child = Value::String(normalized);
                                changed = true;
                            }
                        }
                    }
                }
                changed |= normalize_texture_values(child, source_modid, target_modid, texture_map, default_dir, relocations);
            }
        }
        Value::Array(values) => {
            for child in values { changed |= normalize_texture_values(child, source_modid, target_modid, texture_map, default_dir, relocations); }
        }
        _ => {}
    }
    changed
}

/// The vanilla `block/cube_all` parent maps every face to `#all`.
/// Some legacy blocks (including the Nicronium Infuser) instead provide the
/// six directional slots used by `block/cube`. Keep those faces connected to
/// their intended textures rather than silently rendering the missing-texture
/// sprite through the inherited `#all` reference.
fn normalize_directional_cube_parent(value: &mut Value) -> bool {
    let Some(object) = value.as_object_mut() else { return false };
    let Some(parent) = object.get("parent").and_then(Value::as_str) else { return false };
    let parent_lower = parent.to_ascii_lowercase();
    if !(parent_lower == "block/cube_all" || parent_lower.ends_with(":block/cube_all")) {
        return false;
    }
    let Some(textures) = object.get("textures").and_then(Value::as_object) else {
        return false;
    };
    let directional_faces = ["down", "up", "north", "east", "south", "west"];
    if textures.contains_key("all")
        || !directional_faces.iter().all(|face| textures.get(*face).is_some_and(Value::is_string))
    {
        return false;
    }

    let replacement = format!("{}cube", &parent[..parent.len() - "cube_all".len()]);
    object.insert("parent".to_owned(), Value::String(replacement));
    true
}

/// Legacy Forge item models may select variants using mod-registered item
/// properties (for example `lostinfinity:mode`). Those client predicates are
/// not registered by the converted mod. The corresponding generated runtime
/// stores the state in the vanilla CustomModelData component, so translate
/// source-mod predicate keys to the supported 1.21.1 item-model property.
pub(in crate::targets::neoforge::v1_21_1::resources) fn normalize_legacy_item_model_predicates(
    value: &mut Value,
    source_modid: &str,
    target_modid: &str,
) -> bool {
    let source_modid = source_modid.trim();
    let target_modid = target_modid.trim();
    if source_modid.is_empty() && target_modid.is_empty() {
        return false;
    }

    let mut changed = false;
    match value {
        Value::Object(values) => {
            if let Some(Value::Array(overrides)) = values.get_mut("overrides") {
                // Legacy item properties commonly return fractional selection
                // values (0.33, 0.66, ...). Modern CustomModelData predicates
                // compare against thresholds, so writing integer states 1, 2,
                // 3 against those fractions makes every non-zero state select
                // the final model. Normalize each legacy property to its
                // ordered discrete state instead.
                let mut thresholds = BTreeMap::<String, Vec<f64>>::new();
                for entry in overrides.iter() {
                    let Some(predicate) = entry.get("predicate").and_then(Value::as_object) else {
                        continue;
                    };
                    if predicate.len() != 1 || predicate.contains_key("custom_model_data") {
                        continue;
                    }
                    let Some((legacy_property, threshold)) = predicate.iter().next() else {
                        continue;
                    };
                    let Some((namespace, _)) = legacy_property.split_once(':') else {
                        continue;
                    };
                    if !namespace.eq_ignore_ascii_case(source_modid)
                        && !namespace.eq_ignore_ascii_case(target_modid) {
                        continue;
                    }
                    let Some(threshold) = threshold.as_f64() else { continue; };
                    thresholds.entry(legacy_property.clone()).or_default().push(threshold);
                }

                for values in thresholds.values_mut() {
                    values.sort_by(|left, right| left.total_cmp(right));
                    values.dedup_by(|left, right| (*left - *right).abs() <= f64::EPSILON);
                }

                for entry in overrides.iter_mut() {
                    let Some(predicate) = entry.get_mut("predicate").and_then(Value::as_object_mut) else {
                        continue;
                    };
                    if predicate.len() != 1 || predicate.contains_key("custom_model_data") {
                        continue;
                    }
                    let Some((legacy_property, threshold)) = predicate.iter().next()
                        .map(|(key, value)| (key.clone(), value.clone())) else {
                        continue;
                    };
                    let Some(threshold) = threshold.as_f64() else { continue; };
                    let Some(states) = thresholds.get(&legacy_property) else { continue; };
                    let Some(state) = states.iter().position(|candidate|
                        (*candidate - threshold).abs() <= f64::EPSILON) else { continue; };

                    predicate.remove(&legacy_property);
                    predicate.insert("custom_model_data".to_owned(), Value::from(state + 1));
                    changed = true;
                }
            }
            for child in values.values_mut() {
                changed |= normalize_legacy_item_model_predicates(child, source_modid, target_modid);
            }
        }
        Value::Array(values) => {
            for child in values {
                changed |= normalize_legacy_item_model_predicates(child, source_modid, target_modid);
            }
        }
        _ => {}
    }
    changed
}

/// Repair texture ResourceLocations in copied block/item model JSON. Legacy
/// Forge assets commonly vary in path casing, use a textures/ prefix or .png
/// suffix in references, or mix singular/plural item and block texture paths.
pub fn normalize_model_texture_references(
    output_resources: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Result<usize> {
    let namespace_root = output_resources.join("assets").join(target_modid);
    let model_root = namespace_root.join("models");
    let textures_root = namespace_root.join("textures");
    let texture_map = relative_texture_map(&textures_root);
    if !model_root.is_dir() { return Ok(0); }

    let mut files = Vec::new();
    for entry in WalkDir::new(&model_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json")) {
            files.push(entry.into_path());
        }
    }
    files.sort();
    // Minecraft resource paths are case-sensitive. When a model refers to a
    // lower-case ResourceLocation but the legacy asset file is mixed-case, copy
    // the original file and animation sidecar to the normalized lower-case path.
    for (lower_key, actual_relative) in &texture_map {
        if lower_key == actual_relative { continue; }
        let source = textures_root.join(actual_relative);
        let destination = textures_root.join(lower_key);
        if !destination.is_file() {
            if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
            fs::copy(&source, &destination)
                .with_context(|| format!("Normalizing texture path {} to {}", source.display(), destination.display()))?;
        }
        let source_meta = PathBuf::from(format!("{}.mcmeta", source.to_string_lossy()));
        let destination_meta = PathBuf::from(format!("{}.mcmeta", destination.to_string_lossy()));
        if source_meta.is_file() && !destination_meta.is_file() {
            fs::copy(&source_meta, &destination_meta)?;
        }
    }

    let block_models = model_root.join("block");
    let mut relocations = TextureRelocations::new();
    let mut rewritten = 0usize;
    for path in files {
        let Some(mut value) = read_json(&path) else { continue };
        // Textures outside block/ and item/ follow the kind of model that uses them.
        let default_dir = if path.starts_with(&block_models) { "block" } else { "item" };
        let mut changed = normalize_texture_values(
            &mut value, source_modid, target_modid, &texture_map, default_dir, &mut relocations
        );
        if path.starts_with(&block_models) {
            changed |= normalize_directional_cube_parent(&mut value);
        }
        if path.starts_with(model_root.join("item")) {
            changed |= normalize_legacy_item_model_predicates(&mut value, source_modid, target_modid);
        }
        if changed {
            write_json(&path, &value)?;
            rewritten += 1;
        }
    }

    // Copy (not move) textures into the atlas folders: entities, GUIs or code may
    // still load the legacy location directly.
    for (actual_relative, atlas_relative) in &relocations {
        let source = textures_root.join(actual_relative);
        let destination = textures_root.join(atlas_relative);
        if source == destination { continue; }
        if source.is_file() && !destination.exists() {
            if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
            fs::copy(&source, &destination)
                .with_context(|| format!("Relocating texture {} into atlas folder {}", source.display(), destination.display()))?;
        }
        let source_meta = PathBuf::from(format!("{}.mcmeta", source.to_string_lossy()));
        let destination_meta = PathBuf::from(format!("{}.mcmeta", destination.to_string_lossy()));
        if source_meta.is_file() && !destination_meta.exists() {
            fs::copy(&source_meta, &destination_meta)?;
        }
    }
    Ok(rewritten)
}

