use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

fn files_under(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = WalkDir::new(root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path()).collect();
    files.sort();
    files
}

fn named_directories(root: &Path, name: &str) -> Vec<PathBuf> {
    WalkDir::new(root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_dir() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|entry| entry.into_path()).collect()
}

fn resource_roots(root: &Path, name: &str) -> Vec<PathBuf> {
    let candidates = if name == "assets" {
        vec![root.join("src/main/resources/assets"), root.join("assets"), root.join("src/main/resources")]
    } else {
        vec![root.join("src/main/resources/data"), root.join("data")]
    };
    let mut roots: Vec<PathBuf> = candidates.into_iter().filter(|p| p.exists()).collect();
    roots.extend(named_directories(root, name));
    roots
}

fn relative_components(path: &Path) -> Vec<String> {
    path.components().filter_map(|component| match component {
        Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
        _ => None,
    }).collect()
}

fn relative_key(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn rewrite_namespace_string(value: &str, source_modid: &str, target_modid: &str) -> String {
    let source = source_modid.trim().to_lowercase();
    let target = target_modid.trim().to_lowercase();
    if source.is_empty() || target.is_empty() || source == target { return value.to_owned(); }
    let prefix = format!("{source}:");
    if value.to_lowercase().starts_with(&prefix) {
        return format!("{target}{}", &value[source.len()..]);
    }
    let tag_prefix = format!("#{source}:");
    if value.to_lowercase().starts_with(&tag_prefix) {
        return format!("#{target}{}", &value[source.len() + 1..]);
    }
    value.to_owned()
}

fn rewrite_namespace(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::String(text) => Value::String(rewrite_namespace_string(&text, source_modid, target_modid)),
        Value::Array(values) => Value::Array(values.into_iter().map(|v| rewrite_namespace(v, source_modid, target_modid)).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k, rewrite_namespace(v, source_modid, target_modid))).collect()),
        other => other,
    }
}


fn rewrite_legacy_translation_key(key: &str, source_modid: &str, target_modid: &str) -> String {
    let mut parts: Vec<String> = key.split('.').map(str::to_owned).collect();
    if parts.len() < 2 { return key.to_owned(); }

    let kind = match parts[0].to_ascii_lowercase().as_str() {
        "item" => "item",
        "tile" | "block" => "block",
        "entity" => "entity",
        "container" => "container",
        _ => return key.to_owned(),
    };
    // Modern language keys are usually <kind>.<namespace>.<path>[.<suffix>].
    // Do not rewrite vanilla/dependency namespaces while migrating legacy
    // <kind>.<unlocalized-name>.name keys.
    if parts.len() >= 4 {
        let namespace = parts[1].split_once(':').map(|(namespace, _)| namespace).unwrap_or(&parts[1]);
        if !namespace.eq_ignore_ascii_case(source_modid)
            && !namespace.eq_ignore_ascii_case(target_modid) {
            return key.to_owned();
        }
    }
    let last = parts.last().map(|value| value.to_ascii_lowercase()).unwrap_or_default();
    let legacy_suffix = matches!(last.as_str(), "name" | "desc" | "description" | "tooltip" | "info");
    if legacy_suffix { parts.pop(); }

    if parts.len() < 2 { return key.to_owned(); }
    let mut identifiers = parts.into_iter().skip(1).collect::<Vec<_>>();
    if identifiers.is_empty() { return key.to_owned(); }

    if let Some(first) = identifiers.first().cloned() {
        if first.eq_ignore_ascii_case(source_modid) && !source_modid.is_empty() {
            identifiers.remove(0);
        } else if let Some((namespace, path)) = first.split_once(':') {
            if namespace.eq_ignore_ascii_case(source_modid) || source_modid.is_empty()
                || namespace.eq_ignore_ascii_case(target_modid) {
                identifiers[0] = path.to_owned();
            }
        }
    }
    if identifiers.is_empty() { return key.to_owned(); }

    let has_legacy_name_suffix = last == "name";
    let has_legacy_description_suffix = matches!(last.as_str(), "desc" | "description" | "tooltip" | "info");
    let had_source_namespace = key.split('.').nth(1).is_some_and(|part| {
        part.eq_ignore_ascii_case(source_modid) || part.eq_ignore_ascii_case(target_modid)
    }) || key.split('.').nth(1).is_some_and(|part| {
        part.split_once(':').is_some_and(|(namespace, _)| {
            namespace.eq_ignore_ascii_case(source_modid) || namespace.eq_ignore_ascii_case(target_modid)
        })
    });

    if has_legacy_name_suffix || has_legacy_description_suffix || had_source_namespace {
        let mut output = format!("{kind}.{target_modid}.{}", identifiers.join("."));
        if has_legacy_description_suffix {
            output.push('.');
            output.push_str(&last);
        }
        output
    } else {
        key.to_owned()
    }
}

fn rewrite_language_payload(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::Object(values) => {
            let mut output = serde_json::Map::new();
            for (key, value) in values {
                let rewritten = rewrite_legacy_translation_key(&key, source_modid, target_modid);
                output.entry(rewritten).or_insert_with(|| {
                    rewrite_language_payload(value, source_modid, target_modid)
                });
            }
            Value::Object(output)
        }
        Value::Array(values) => Value::Array(values.into_iter()
            .map(|value| rewrite_language_payload(value, source_modid, target_modid)).collect()),
        other => other,
    }
}

fn decode_legacy_lang_value(value: &str) -> String {
    let mut output = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' { output.push(ch); continue; }
        match chars.next() {
            Some('n') => output.push('\n'),
            Some('r') => output.push('\r'),
            Some('t') => output.push('\t'),
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some('u') => {
                let digits: String = chars.by_ref().take(4).collect();
                if let Ok(code) = u32::from_str_radix(&digits, 16) {
                    if let Some(decoded) = char::from_u32(code) { output.push(decoded); }
                }
            }
            Some(other) => { output.push('\\'); output.push(other); }
            None => output.push('\\'),
        }
    }
    output
}

fn merge_legacy_lang_file(
    source: &Path,
    destination: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Result<()> {
    let bytes = fs::read(source).with_context(|| format!("Reading legacy language file {}", source.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut values = if destination.is_file() {
        serde_json::from_slice::<Value>(&fs::read(destination)?)
            .ok().and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else {
        serde_json::Map::new()
    };
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = rewrite_legacy_translation_key(key.trim(), source_modid, target_modid);
        values.entry(key).or_insert_with(|| Value::String(decode_legacy_lang_value(value.trim())));
    }
    write_json(destination, &Value::Object(values))
}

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

/// Legacy Forge item models may select variants using mod-registered item
/// properties (for example `lostinfinity:mode`). Those client predicates are
/// not registered by the converted mod. The corresponding generated runtime
/// stores the state in the vanilla CustomModelData component, so translate
/// source-mod predicate keys to the supported 1.21.1 item-model property.
fn normalize_legacy_item_model_predicates(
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
                for entry in overrides {
                    let Some(predicate) = entry.get_mut("predicate").and_then(Value::as_object_mut) else {
                        continue;
                    };
                    if predicate.contains_key("custom_model_data") {
                        continue;
                    }
                    let custom_properties = predicate.keys().filter(|key| {
                        let Some((namespace, _)) = key.split_once(':') else { return false; };
                        namespace.eq_ignore_ascii_case(source_modid)
                            || namespace.eq_ignore_ascii_case(target_modid)
                    }).cloned().collect::<Vec<_>>();
                    // A single legacy property maps cleanly to the one scalar
                    // CustomModelData value supported by the 1.21.1 model predicate.
                    if predicate.len() == 1 && custom_properties.len() == 1 {
                        if let [legacy_property] = custom_properties.as_slice() {
                        if let Some(threshold) = predicate.remove(legacy_property) {
                            let threshold = if legacy_property.rsplit(':').next() == Some("characters") {
                                threshold.as_f64()
                                    .map(|value| Value::from((value * 3.0).round()))
                                    .unwrap_or(threshold)
                            } else {
                                threshold
                            };
                            predicate.insert("custom_model_data".to_owned(), threshold);
                            changed = true;
                        }
                        }
                    }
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

fn rewrite_sound_json(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::String(text) => {
            let mut output = text;
            if let Some((namespace, path)) = output.split_once(':') {
                if namespace.eq_ignore_ascii_case(source_modid.trim()) {
                    output = format!("{}:{path}", target_modid.trim().to_lowercase());
                }
            }
            if let Some(path) = output.strip_prefix("sounds/") {
                output = format!("sounds/{}", path.to_lowercase());
            } else if let Some((namespace, path)) = output.split_once(':') {
                if namespace.eq_ignore_ascii_case(target_modid.trim()) && path.starts_with("sounds/") {
                    output = format!("{namespace}:sounds/{}", &path[7..].to_lowercase());
                }
            }
            // 1.13+ resource locations are lowercase-only; sound names are ids, not prose.
            if !output.chars().any(char::is_whitespace) { output = output.to_lowercase(); }
            Value::String(output)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(|v| rewrite_sound_json(v, source_modid, target_modid)).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k.to_lowercase(), rewrite_sound_json(v, source_modid, target_modid))).collect()),
        other => other,
    }
}

/// 1.7.10 `sounds.json` entries name files without a namespace; 1.21 reads those as `minecraft:`.
fn namespace_bare_sounds(mut value: Value, target_modid: &str) -> Value {
    let ns = target_modid.trim().to_lowercase();
    let fix = |v: &mut Value| match v {
        Value::String(t) if !t.contains(':') => *t = format!("{ns}:{t}"),
        Value::Object(o) => {
            if let Some(Value::String(t)) = o.get_mut("name") { if !t.contains(':') { *t = format!("{ns}:{t}"); } }
        }
        _ => {}
    };
    if let Value::Object(events) = &mut value {
        for event in events.values_mut() {
            if let Some(Value::Array(list)) = event.get_mut("sounds") { list.iter_mut().for_each(fix); }
        }
    }
    value
}

fn migrate_legacy_recipe_result(value: Value) -> Value {
    match value {
        Value::Object(mut object) => {
            for child in object.values_mut() {
                *child = migrate_legacy_recipe_result(std::mem::take(child));
            }
            if let Some(Value::Object(result)) = object.get_mut("result") {
                if !result.contains_key("id") {
                    if let Some(item) = result.remove("item") {
                        result.insert("id".to_owned(), item);
                    }
                }
            }
            Value::Object(object)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(migrate_legacy_recipe_result).collect()),
        other => other,
    }
}

fn rewrite_biome_modifier_type(value: Value) -> Value {
    match value {
        Value::String(text) if text.eq_ignore_ascii_case("forge:add_features") => Value::String("neoforge:add_features".to_owned()),
        Value::Array(values) => Value::Array(values.into_iter().map(rewrite_biome_modifier_type).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k, rewrite_biome_modifier_type(v))).collect()),
        other => other,
    }
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))
        .with_context(|| format!("Writing imported resource {}", path.display()))
}

fn copy_if_missing(source: &Path, destination: &Path) -> Result<bool> {
    if !source.is_file() || destination.exists() { return Ok(false); }
    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::copy(source, destination)
        .with_context(|| format!("Copying {} to {}", source.display(), destination.display()))?;
    Ok(true)
}

fn remap_first_component(relative: &Path, source_modid: &str, target_modid: &str) -> PathBuf {
    let parts = relative_components(relative);
    if parts.len() < 2 || !parts[0].eq_ignore_ascii_case(source_modid.trim()) {
        return relative.to_path_buf();
    }
    let mut output = PathBuf::from(target_modid.trim());
    for part in parts.iter().skip(1) { output.push(part); }
    output
}

fn lowercase_sound_path(relative: &Path) -> PathBuf {
    let parts = relative_components(relative);
    if parts.len() < 3 || !parts[1].eq_ignore_ascii_case("sounds") { return relative.to_path_buf(); }
    let mut output = PathBuf::new();
    for part in &parts[..parts.len() - 1] { output.push(part); }
    output.push(parts.last().unwrap().to_lowercase());
    output
}

fn contains_generated_data_directory(relative: &Path) -> bool {
    let generated = ["dimension", "dimension_type", "biome", "biomes"];
    relative_components(relative).iter().skip(1)
        .any(|part| generated.contains(&part.to_lowercase().as_str()))
}

/// Native port of oldVer/mcreator_source_bridge.py::_copy_source_resources.
/// What to do with one source resource file. Jobs are planned sequentially, in
/// the same order and with the same first-wins de-duplication as the original
/// single-threaded implementation, and then executed in parallel.
enum ResourceJobKind {
    /// Legacy `.lang` file merged into a `<locale>.json` destination.
    Lang,
    /// Asset JSON: namespace rewrite (+ language / sounds.json handling).
    AssetJson { is_language_file: bool, is_sounds_json: bool },
    /// Data JSON: namespace rewrite, biome-modifier and recipe migration.
    DataJson { is_recipe: bool },
    /// Plain copy-if-missing.
    Plain,
}

struct ResourceJob {
    index: usize,
    source: PathBuf,
    destination: PathBuf,
    kind: ResourceJobKind,
}

fn run_resource_job(job: &ResourceJob, source_modid: &str, target_modid: &str) -> Result<usize> {
    let source = &job.source;
    let destination = &job.destination;
    match &job.kind {
        ResourceJobKind::Lang => {
            merge_legacy_lang_file(source, destination, source_modid, target_modid)?;
            Ok(1)
        }
        ResourceJobKind::AssetJson { is_language_file, is_sounds_json } => {
            if let Some(mut payload) = read_json(source) {
                payload = rewrite_namespace(payload, source_modid, target_modid);
                if *is_language_file {
                    payload = rewrite_language_payload(payload, source_modid, target_modid);
                }
                if *is_sounds_json && payload.is_object() {
                    payload = rewrite_sound_json(payload, source_modid, target_modid);
                    payload = namespace_bare_sounds(payload, target_modid);
                }
                write_json(destination, &payload)?;
                return Ok(1);
            }
            Ok(copy_if_missing(source, destination)? as usize)
        }
        ResourceJobKind::DataJson { is_recipe } => {
            if let Some(payload) = read_json(source) {
                let mut payload = rewrite_biome_modifier_type(rewrite_namespace(payload, source_modid, target_modid));
                if *is_recipe {
                    payload = migrate_legacy_recipe_result(payload);
                }
                write_json(destination, &payload)?;
                return Ok(1);
            }
            Ok(copy_if_missing(source, destination)? as usize)
        }
        ResourceJobKind::Plain => Ok(copy_if_missing(source, destination)? as usize),
    }
}

/// Relocates legacy structure template NBT and CSV resources into modern
/// datapack paths. NBT contents are copied byte-for-byte so the original block
/// and block-entity identifiers remain intact; original asset copies remain
/// available to legacy readers. The CSV layout is kept separately.
fn migrate_legacy_structure_resources(
    source_root: &Path,
    output_resources: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Result<usize> {
    if source_modid.trim().is_empty() || target_modid.trim().is_empty() {
        return Ok(0);
    }
    let mut copied = 0usize;
    for entry in WalkDir::new(source_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !entry.file_type().is_file() { continue; }
        let source = entry.path();
        let parts = relative_components(source);
        let Some(assets_index) = parts.iter().position(|part| part.eq_ignore_ascii_case("assets")) else {
            continue;
        };
        if assets_index + 2 >= parts.len()
            || !parts[assets_index + 1].eq_ignore_ascii_case(source_modid)
            || !parts[assets_index + 2].eq_ignore_ascii_case("structures")
            || assets_index + 3 >= parts.len() {
            continue;
        }
        let suffix = &parts[assets_index + 3..];
        let extension = source.extension().and_then(|value| value.to_str()).unwrap_or("");
        let destination_relative = if extension.eq_ignore_ascii_case("nbt") {
            let mut relative = PathBuf::from("data").join(target_modid).join("structures");
            for part in suffix { relative.push(part); }
            relative
        } else if extension.eq_ignore_ascii_case("csv") {
            let mut relative = PathBuf::from("data").join(target_modid).join("legacy_grid");
            for part in suffix { relative.push(part); }
            relative
        } else {
            continue;
        };
        let destination = output_resources.join(destination_relative);
        copied += copy_if_missing(source, &destination)? as usize;
    }
    Ok(copied)
}

pub fn copy_source_resources(
    source_root: &Path,
    output_resources: &Path,
    source_modid: Option<&str>,
    target_modid: Option<&str>,
) -> Result<usize> {
    use rayon::prelude::*;

    let source_modid = source_modid.unwrap_or("").trim();
    let target_modid = target_modid.unwrap_or("").trim();
    let has_modids = !source_modid.is_empty() && !target_modid.is_empty();
    let mut jobs = Vec::<ResourceJob>::new();
    let mut seen = HashSet::<String>::new();

    // ---- Plan: assets (sequential, preserves first-wins precedence) ----
    for assets_root in resource_roots(source_root, "assets") {
        for source in files_under(&assets_root) {
            let Ok(relative) = source.strip_prefix(&assets_root) else { continue };
            if !seen.insert(relative_key(relative)) { continue; }
            let mut relative = relative.to_path_buf();
            if has_modids {
                relative = remap_first_component(&relative, source_modid, target_modid);
            }
            let relative_parts = relative_components(&relative);
            let is_language_file = relative_parts.len() >= 3
                && relative_parts[1].eq_ignore_ascii_case("lang");
            let extension_is = |ext: &str| source.extension().and_then(|v| v.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case(ext));
            if is_language_file && extension_is("lang") {
                let locale = source.file_stem().and_then(|value| value.to_str()).unwrap_or("en_us").to_ascii_lowercase();
                let mut language_relative = relative.clone();
                language_relative.set_file_name(format!("{locale}.json"));
                let destination = output_resources.join("assets").join(language_relative);
                jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::Lang });
                continue;
            }
            if extension_is("json") && has_modids {
                let is_sounds_json = relative.file_name().and_then(|v| v.to_str())
                    .is_some_and(|v| v.eq_ignore_ascii_case("sounds.json"));
                let destination = output_resources.join("assets").join(&relative);
                jobs.push(ResourceJob {
                    index: jobs.len(), source, destination,
                    kind: ResourceJobKind::AssetJson { is_language_file, is_sounds_json },
                });
                continue;
            }
            let parts = relative_components(&relative);
            if parts.len() >= 3 && parts[1].eq_ignore_ascii_case("sounds") && extension_is("ogg") {
                relative = lowercase_sound_path(&relative);
            }
            let destination = output_resources.join("assets").join(&relative);
            jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::Plain });
        }
    }

    // ---- Plan: data ----
    seen.clear();
    for data_root in resource_roots(source_root, "data") {
        for source in files_under(&data_root) {
            let Ok(relative) = source.strip_prefix(&data_root) else { continue };
            if !seen.insert(relative_key(relative)) || contains_generated_data_directory(relative) { continue; }
            let mut relative = relative.to_path_buf();
            let parts = relative_components(&relative);
            if has_modids && parts.first().is_some_and(|part| part.eq_ignore_ascii_case(source_modid)) {
                relative = remap_first_component(&relative, source_modid, target_modid);
            }
            let parts = relative_components(&relative);
            if !target_modid.is_empty() && parts.len() >= 3
                && parts[1].eq_ignore_ascii_case("forge") && parts[2].eq_ignore_ascii_case("biome_modifier") {
                let mut migrated = PathBuf::from(target_modid);
                migrated.push("neoforge");
                migrated.push("biome_modifier");
                for part in parts.iter().skip(3) { migrated.push(part); }
                relative = migrated;
            }
            let destination = output_resources.join("data").join(&relative);
            let is_json = source.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("json"));
            if is_json && has_modids {
                let relative_parts = relative_components(&relative);
                let is_recipe = relative_parts.len() >= 2 && relative_parts[1].eq_ignore_ascii_case("recipes");
                jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::DataJson { is_recipe } });
                continue;
            }
            jobs.push(ResourceJob { index: jobs.len(), source, destination, kind: ResourceJobKind::Plain });
        }
    }

    // ---- Execute ----
    // Jobs that target the same destination (case-insensitively, so case-folding
    // filesystems behave too) stay in plan order on one thread; everything else
    // runs concurrently.
    let mut groups = BTreeMap::<String, Vec<&ResourceJob>>::new();
    for job in &jobs {
        groups.entry(job.destination.to_string_lossy().to_ascii_lowercase()).or_default().push(job);
    }
    let groups: Vec<Vec<&ResourceJob>> = groups.into_values().collect();
    let mut outcomes: Vec<(usize, Result<usize>)> = groups.par_iter().flat_map_iter(|group| {
        group.iter().map(|job| (job.index, run_resource_job(job, source_modid, target_modid))).collect::<Vec<_>>()
    }).collect();

    // Report the first error in plan order, like the sequential version did.
    outcomes.sort_by_key(|(index, _)| *index);
    let mut copied = 0usize;
    for (_, outcome) in outcomes {
        copied += outcome?;
    }
    for source_root in [source_root] {
        copied += migrate_legacy_structure_resources(source_root, output_resources, source_modid, target_modid)?;
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn remaps_asset_namespaces_and_sound_sample_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let namespace = source.join("assets/chaospersists");
        fs::create_dir_all(namespace.join("sounds/entity")).unwrap();
        fs::create_dir_all(namespace.join("models/item")).unwrap();
        fs::write(namespace.join("sounds/entity/ROAR.OGG"), b"OggS").unwrap();
        fs::write(namespace.join("models/item/ore.json"), serde_json::to_vec(&json!({
            "parent":"chaospersists:item/generated",
            "texture":"#chaospersists:items/ore",
            "vanilla":"minecraft:item/generated"
        })).unwrap()).unwrap();
        fs::write(namespace.join("sounds.json"), serde_json::to_vec(&json!({
            "chaospersists.entity.roar":{"sounds":[{"name":"chaospersists:sounds/Entity/ROAR"}]}
        })).unwrap()).unwrap();

        let copied = copy_source_resources(&source, &output, Some("chaospersists"), Some("targetmod")).unwrap();
        assert!(copied >= 3);
        assert!(output.join("assets/targetmod/sounds/entity/roar.ogg").is_file());
        let model: Value = serde_json::from_slice(&fs::read(output.join("assets/targetmod/models/item/ore.json")).unwrap()).unwrap();
        assert_eq!(model["parent"], "targetmod:item/generated");
        assert_eq!(model["texture"], "#targetmod:items/ore");
        assert_eq!(model["vanilla"], "minecraft:item/generated");
        let sounds: Value = serde_json::from_slice(&fs::read(output.join("assets/targetmod/sounds.json")).unwrap()).unwrap();
        assert_eq!(sounds["chaospersists.entity.roar"]["sounds"][0]["name"], "targetmod:sounds/entity/roar");
    }

    #[test]
    fn migrates_legacy_recipe_result_item_to_modern_id_and_remaps_namespace() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let recipe_dir = source.join("data/oldmod/recipes");
        fs::create_dir_all(&recipe_dir).unwrap();
        fs::write(recipe_dir.join("ruby.json"), serde_json::to_vec(&json!({
            "type": "minecraft:crafting_shaped",
            "pattern": ["R"],
            "key": {"R": {"item": "oldmod:ruby_ore"}},
            "result": {"item": "oldmod:ruby", "count": 2}
        })).unwrap()).unwrap();

        copy_source_resources(&source, &output, Some("oldmod"), Some("newmod")).unwrap();
        let migrated: Value = serde_json::from_slice(
            &fs::read(output.join("data/newmod/recipes/ruby.json")).unwrap()
        ).unwrap();
        assert_eq!(migrated["key"]["R"]["item"], "newmod:ruby_ore");
        assert_eq!(migrated["result"]["id"], "newmod:ruby");
        assert_eq!(migrated["result"]["count"], 2);
        assert!(migrated["result"].get("item").is_none());
    }

    #[test]
    fn skips_generated_data_and_migrates_forge_biome_modifiers() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let generated = source.join("data/demo/dimension_type");
        let modifier = source.join("data/demo/forge/biome_modifier");
        let feature = source.join("data/demo/worldgen/placed_feature");
        fs::create_dir_all(&generated).unwrap();
        fs::create_dir_all(&modifier).unwrap();
        fs::create_dir_all(&feature).unwrap();
        fs::write(generated.join("dimension.json"), b"{\"ignored\":true}").unwrap();
        fs::write(modifier.join("add_ore.json"), serde_json::to_vec(&json!({
            "type":"forge:add_features","features":["demo:ore"]
        })).unwrap()).unwrap();
        fs::write(feature.join("ore.json"), serde_json::to_vec(&json!({"feature":"demo:ore"})).unwrap()).unwrap();

        let copied = copy_source_resources(&source, &output, Some("demo"), Some("newmod")).unwrap();
        assert_eq!(copied, 2);
        assert!(!output.join("data/newmod/dimension_type/dimension.json").exists());
        let migrated: Value = serde_json::from_slice(&fs::read(output.join("data/newmod/neoforge/biome_modifier/add_ore.json")).unwrap()).unwrap();
        assert_eq!(migrated["type"], "neoforge:add_features");
        assert_eq!(migrated["features"][0], "newmod:ore");
        let worldgen: Value = serde_json::from_slice(&fs::read(output.join("data/newmod/worldgen/placed_feature/ore.json")).unwrap()).unwrap();
        assert_eq!(worldgen["feature"], "newmod:ore");
    }

    #[test]
    fn preserves_existing_plain_files_and_copies_animated_texture_metadata() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let src_assets = source.join("assets/demo/textures/item");
        let dst_assets = output.join("assets/demo/textures/item");
        fs::create_dir_all(&src_assets).unwrap();
        fs::create_dir_all(&dst_assets).unwrap();
        fs::write(src_assets.join("icon.png"), b"new-png").unwrap();
        fs::write(src_assets.join("icon.png.mcmeta"), b"{\"animation\":{}}").unwrap();
        fs::write(dst_assets.join("icon.png"), b"existing-png").unwrap();

        copy_source_resources(&source, &output, Some("demo"), Some("demo")).unwrap();
        assert_eq!(fs::read(dst_assets.join("icon.png")).unwrap(), b"existing-png");
        assert_eq!(fs::read(dst_assets.join("icon.png.mcmeta")).unwrap(), b"{\"animation\":{}}");
    }

    #[test]
    fn rewrites_resource_location_values_but_not_object_keys() {
        let value = json!({"#demo:old_tag":"demo:item/a","unchanged":"minecraft:stone"});
        let result = rewrite_namespace(value, "demo", "other");
        assert_eq!(result["#demo:old_tag"], "other:item/a");
        assert_eq!(rewrite_namespace_string("#demo:old_tag", "demo", "other"), "#other:old_tag");
        assert_eq!(result["unchanged"], "minecraft:stone");
    }

    #[test]
    fn migrates_legacy_lang_names_to_target_namespace_json() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let language = source.join("assets/oldmod/lang/en_US.lang");
        fs::create_dir_all(language.parent().unwrap()).unwrap();
        fs::write(&language,
            "item.ruby_sword.name=Ruby Sword\nitem.ruby_sword.desc=§6Legendary weapon\n"
        ).unwrap();

        copy_source_resources(&source, &output, Some("oldmod"), Some("newmod")).unwrap();
        let migrated_path = output.join("assets/newmod/lang/en_us.json");
        assert!(migrated_path.is_file());
        let migrated: Value = serde_json::from_slice(&fs::read(migrated_path).unwrap()).unwrap();
        assert_eq!(migrated["item.newmod.ruby_sword"], "Ruby Sword");
        assert_eq!(migrated["item.newmod.ruby_sword.desc"], "§6Legendary weapon");
    }

    #[test]
    fn rewrites_legacy_json_language_keys_and_keeps_vanilla_keys() {
        let input = json!({
            "item.oldmod.ruby_sword.name": "Ruby Sword",
            "tile.ruby_ore.name": "Ruby Ore",
            "item.ruby_staff.description": "A staff",
            "item.minecraft.diamond.name": "Diamond"
        });
        let output = rewrite_language_payload(input, "oldmod", "newmod");
        assert_eq!(output["item.newmod.ruby_sword"], "Ruby Sword");
        assert_eq!(output["block.newmod.ruby_ore"], "Ruby Ore");
        assert_eq!(output["item.newmod.ruby_staff.description"], "A staff");
        assert_eq!(output["item.minecraft.diamond.name"], "Diamond");
    }

    #[test]
    fn normalizes_namespaced_model_textures_against_copied_files() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let texture = resources.join("assets/newmod/textures/items/RubySword.PNG");
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&texture, b"texture").unwrap();

        let model = resources.join("assets/newmod/models/item/ruby_sword.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({
            "parent":"minecraft:item/handheld",
            "textures":{"layer0":"oldmod:Textures/Items/RUBYSWORD.PNG","particle":"minecraft:item/diamond"}
        })).unwrap()).unwrap();

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 1);
        let rewritten: Value = serde_json::from_slice(&fs::read(model).unwrap()).unwrap();
        assert_eq!(rewritten["textures"]["layer0"], "newmod:item/rubysword");
        assert!(resources.join("assets/newmod/textures/item/rubysword.png").is_file(),
            "legacy items/ texture must be copied into the item atlas folder");
        assert_eq!(rewritten["textures"]["particle"], "minecraft:item/diamond");
        assert!(resources.join("assets/newmod/textures/items/rubysword.png").is_file());
    }

    #[test]
    fn converts_legacy_namespaced_item_predicates_to_custom_model_data() {
        let mut model = json!({
            "overrides": [
                {
                    "predicate": {"lostinfinity:mode": 1.0},
                    "model": "lostinfinity:item/bladesofduality_flipped"
                },
                {
                    "predicate": {"lostinfinity:characters": 0.33},
                    "model": "lostinfinity:item/sword_of_selection_io"
                },
                {
                    "predicate": {"lostinfinity:empty": 1.0},
                    "model": "lostinfinity:item/infinity_trident_empty"
                },
                {
                    "predicate": {"minecraft:pulling": 1.0},
                    "model": "minecraft:item/bow_pulling_0"
                },
                {
                    "predicate": {"lostinfinity:mode": 1.0, "minecraft:pulling": 1.0},
                    "model": "lostinfinity:item/ambiguous"
                }
            ]
        });
        assert!(normalize_legacy_item_model_predicates(&mut model, "lostinfinity", "converted"));
        let overrides = model["overrides"].as_array().unwrap();
        assert_eq!(overrides[0]["predicate"]["custom_model_data"], 1.0);
        assert!(overrides[0]["predicate"].get("lostinfinity:mode").is_none());
        assert_eq!(overrides[1]["predicate"]["custom_model_data"], 0.33);
        assert_eq!(overrides[2]["predicate"]["custom_model_data"], 1.0);
        assert_eq!(overrides[3]["predicate"]["minecraft:pulling"], 1.0);
        assert!(overrides[3]["predicate"].get("custom_model_data").is_none());
        assert_eq!(overrides[4]["predicate"]["lostinfinity:mode"], 1.0);
        assert_eq!(overrides[4]["predicate"]["minecraft:pulling"], 1.0);

        assert!(!normalize_legacy_item_model_predicates(&mut model, "lostinfinity", "converted"),
            "normalizing the converted model a second time must be a no-op");
    }

    #[test]
    fn relocates_legacy_block_item_and_adhoc_textures_into_atlas_folders() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures");
        for (path, body) in [
            ("blocks/acid_lantern.png", "block"),
            ("blocks/acid_lantern.png.mcmeta", "{\"animation\":{}}"),
            ("items/abyssal_curse.png", "item"),
            ("3d/sword_of_insanity.png", "sword"),
            ("entity/deviant/skin.png", "entity"),
        ] {
            let file = textures.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, body).unwrap();
        }
        let write_model = |relative: &str, value: Value| {
            let model = resources.join("assets/newmod/models").join(relative);
            fs::create_dir_all(model.parent().unwrap()).unwrap();
            fs::write(&model, serde_json::to_vec(&value).unwrap()).unwrap();
            model
        };
        let block = write_model("block/acid_lantern.json", json!({
            "parent":"block/cube_all","textures":{"all":"newmod:blocks/acid_lantern"}}));
        let item = write_model("item/abyssal_curse.json", json!({
            "parent":"item/generated","textures":{"layer0":"newmod:items/abyssal_curse"}}));
        let adhoc = write_model("item/sword_of_insanity.json", json!({
            "parent":"item/handheld","textures":{"layer0":"newmod:3d/sword_of_insanity"}}));
        let already_modern = write_model("block/fine.json", json!({
            "parent":"block/cube_all","textures":{"all":"newmod:block/fine","particle":"minecraft:block/stone"}}));
        fs::create_dir_all(textures.join("block")).unwrap();
        fs::write(textures.join("block/fine.png"), b"fine").unwrap();

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 3);
        let read = |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };
        assert_eq!(read(&block)["textures"]["all"], "newmod:block/acid_lantern");
        assert_eq!(read(&item)["textures"]["layer0"], "newmod:item/abyssal_curse");
        assert_eq!(read(&adhoc)["textures"]["layer0"], "newmod:item/3d/sword_of_insanity");
        assert_eq!(read(&already_modern)["textures"]["all"], "newmod:block/fine");
        assert_eq!(read(&already_modern)["textures"]["particle"], "minecraft:block/stone");

        // Files exist where the atlas looks, animation sidecars travel with them,
        // and the legacy copies stay for code that loads them by direct path.
        assert!(textures.join("block/acid_lantern.png").is_file());
        assert!(textures.join("block/acid_lantern.png.mcmeta").is_file());
        assert!(textures.join("item/abyssal_curse.png").is_file());
        assert!(textures.join("item/3d/sword_of_insanity.png").is_file());
        assert!(textures.join("blocks/acid_lantern.png").is_file());
        assert!(textures.join("entity/deviant/skin.png").is_file());

        // Idempotent: a second pass (the porter runs one after native model generation) is a no-op.
        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 0);
    }

    #[test]
    fn unprefixed_vanilla_texture_references_resolve_to_minecraft_namespace() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures/blocks");
        fs::create_dir_all(&textures).unwrap();
        fs::write(textures.join("own_ore.png"), b"ore").unwrap();
        let model = resources.join("assets/newmod/models/block/mixed.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({
            "parent":"block/cube",
            "textures":{"down":"blocks/dirt","up":"blocks/own_ore","north":"newmod:blocks/own_ore"}
        })).unwrap()).unwrap();
        normalize_model_texture_references(resources, "oldmod", "newmod").unwrap();
        let rewritten: Value = serde_json::from_slice(&fs::read(model).unwrap()).unwrap();
        assert_eq!(rewritten["textures"]["down"], "minecraft:block/dirt");
        assert_eq!(rewritten["textures"]["up"], "newmod:block/own_ore");
        assert_eq!(rewritten["textures"]["north"], "newmod:block/own_ore");
    }


    #[test]
    fn resolves_bare_legacy_block_texture_stems_from_plural_texture_folder() {
        let temp = tempdir().unwrap();
        let resources = temp.path();
        let textures = resources.join("assets/newmod/textures/Blocks");
        fs::create_dir_all(&textures).unwrap();
        for name in ["EmberLeaf", "EmberVine"] {
            fs::write(textures.join(format!("{name}.PNG")), b"plant texture").unwrap();
        }

        let block_models = resources.join("assets/newmod/models/block");
        fs::create_dir_all(&block_models).unwrap();
        for name in ["emberleaf", "embervine"] {
            fs::write(
                block_models.join(format!("{name}.json")),
                serde_json::to_vec(&json!({
                    "parent": "minecraft:block/cross",
                    "textures": { "cross": name }
                })).unwrap(),
            ).unwrap();
        }

        assert_eq!(normalize_model_texture_references(resources, "oldmod", "newmod").unwrap(), 2);
        for name in ["emberleaf", "embervine"] {
            let model: Value = serde_json::from_slice(&fs::read(
                block_models.join(format!("{name}.json"))
            ).unwrap()).unwrap();
            assert_eq!(model["textures"]["cross"], format!("newmod:block/{name}"));
            assert!(resources.join(format!("assets/newmod/textures/block/{name}.png")).is_file());
        }
        assert!(resources.join("assets/newmod/textures/Blocks/EmberLeaf.PNG").is_file());
        assert!(resources.join("assets/newmod/textures/Blocks/EmberVine.PNG").is_file());
    }

    #[test]
    fn migrates_legacy_nbt_and_csv_structure_resources_into_datapack_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let output = temp.path().join("out");
        let structures = source.join("src/main/resources/assets/oldmod/structures");
        fs::create_dir_all(structures.join("rooms")).unwrap();
        fs::create_dir_all(structures.join("predefined")).unwrap();
        let original_nbt = b"legacy-structure-template-bytes";
        fs::write(structures.join("rooms/entry.nbt"), original_nbt).unwrap();
        fs::write(structures.join("predefined/layout.csv"), "0entry:0:0\n").unwrap();

        let copied = copy_source_resources(&source, &output, Some("oldmod"), Some("ported")).unwrap();
        assert!(copied >= 4, "expected both original and migrated structure resources to be counted");
        let migrated_bytes = fs::read(output.join("data/ported/structures/rooms/entry.nbt")).unwrap();
        assert_eq!(migrated_bytes, original_nbt, "structure NBT must be copied byte-for-byte");
        assert_eq!(fs::read_to_string(output.join("data/ported/legacy_grid/predefined/layout.csv")).unwrap(),
            "0entry:0:0\n");
        // Original assets are still preserved for any code that expects them.
        assert!(output.join("assets/ported/structures/rooms/entry.nbt").is_file());
    }

}
