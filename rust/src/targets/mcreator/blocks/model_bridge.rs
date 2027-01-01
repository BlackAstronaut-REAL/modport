use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

fn snake_case(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            if previous.is_ascii_lowercase() || previous.is_ascii_digit() { output.push('_'); }
        }
        if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_lowercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    let output = output.trim_matches('_').to_owned();
    if output.is_empty() { "converted_content".to_owned() } else { output }
}

fn compact_registry(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn read_json(path: &Path) -> Option<Value> {
    let bytes = fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn json_files(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = WalkDir::new(root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file()
            && entry.path().extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("json")))
        .map(|entry| entry.into_path()).collect();
    files.sort();
    files
}

fn asset_namespaces(root: &Path, modid: &str, section: &str) -> Vec<PathBuf> {
    let mut bases = vec![root.join("src/main/resources/assets").join(modid), root.join("assets").join(modid)];
    bases.retain(|base| base.is_dir());
    bases.into_iter().map(|base| base.join(section)).filter(|path| path.is_dir()).collect()
}

fn collect_model_refs(state: &Value) -> Vec<String> {
    fn visit(value: &Value, output: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(model) = map.get("model").and_then(Value::as_str) {
                    if !output.iter().any(|existing| existing == model) {
                        output.push(model.to_owned());
                    }
                }
                // Multipart apply values may be objects or arrays, and model
                // references can be nested below variant/condition structures.
                for child in map.values() {
                    visit(child, output);
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit(child, output);
                }
            }
            _ => {}
        }
    }

    let mut refs = Vec::new();
    visit(state, &mut refs);
    refs
}

fn unique_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for path in paths {
        let key = fs::canonicalize(&path).unwrap_or_else(|_| path.clone()).to_string_lossy().to_lowercase();
        if seen.insert(key) { result.push(path); }
    }
    result
}

/// Preserve namespaced Minecraft block/item texture paths, matching the old exporter.
pub fn mcreator_texture_ref(value: &str) -> String {
    let value = value.trim().replace('\\', "/");
    if value.is_empty() { return String::new(); }
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("minecraft:block/") {
        return format!("minecraft:{}", &value["minecraft:block/".len()..]);
    }
    if lower.starts_with("minecraft:item/") {
        return format!("minecraft:{}", &value["minecraft:item/".len()..]);
    }
    value
}

fn texture_value(textures: &Map<String, Value>, names: &[&str]) -> String {
    names.iter().find_map(|name| textures.get(*name).and_then(Value::as_str)).unwrap_or("").to_owned()
}

/// Infer MCreator's native block render mode and concrete texture references from
/// block model/blockstate JSON. This ports the old _mcreator_block_model_info helper.
fn registry_token_signature(value: &str) -> Vec<String> {
    let mut tokens = value.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    tokens.sort();
    tokens
}

fn matching_blockstate_path(blockstates_root: &Path, registry: &str) -> Option<PathBuf> {
    let exact = blockstates_root.join(format!("{registry}.json"));
    if exact.is_file() {
        return Some(exact);
    }
    let wanted = registry_token_signature(registry);
    if wanted.is_empty() {
        return None;
    }
    let mut matches = fs::read_dir(blockstates_root).ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file()
                || !path.extension().and_then(|value| value.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("json")) {
                return None;
            }
            let stem = path.file_stem()?.to_str()?;
            (registry_token_signature(stem) == wanted).then_some(path)
        })
        .collect::<Vec<_>>();
    matches.sort();
    (matches.len() == 1).then(|| matches.remove(0))
}

fn mcreator_block_model_info_raw(source_roots: &[PathBuf], source_modid: &str, registry: &str) -> Value {
    let registry = snake_case(registry);
    let mut candidates = Vec::new();

    for root in source_roots {
        for base in asset_namespaces(root, source_modid, "models") {
            let block = base.join("block");
            candidates.push(block.join(format!("{registry}.json")));
            candidates.push(block.join(format!("{registry}_inventory.json")));
        }
        for base in asset_namespaces(root, source_modid, "blockstates") {
            let Some(state) = matching_blockstate_path(&base, &registry) else { continue };
            let Some(payload) = read_json(&state) else { continue };
            for reference in collect_model_refs(&payload) {
                let model_path = reference.split_once(':').map(|(_, path)| path).unwrap_or(&reference).trim_start_matches('/');
                let model_path = model_path.strip_prefix("models/").unwrap_or(model_path);
                for models_root in asset_namespaces(root, source_modid, "models") {
                    candidates.push(models_root.join(format!("{model_path}.json")));
                }
            }
        }
        if candidates.is_empty() {
            for path in json_files(root) {
                let parts: Vec<String> = path.components().filter_map(|part| match part {
                    Component::Normal(value) => Some(value.to_string_lossy().to_ascii_lowercase()),
                    _ => None,
                }).collect();
                let has_block_model_path = parts.windows(2).any(|pair| pair[0] == "models" && pair[1] == "block");
                let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or_default();
                if has_block_model_path && compact_registry(stem) == compact_registry(&registry) { candidates.push(path); }
            }
        }
    }

    for path in unique_paths(candidates).into_iter().filter(|path| path.is_file()) {
        let Some(payload) = read_json(&path) else { continue };
        let parent = payload.get("parent").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
        let textures = payload.get("textures").and_then(Value::as_object).cloned().unwrap_or_default();
        let model_path = path.to_string_lossy().into_owned();

        if parent.ends_with("cross") || parent == "minecraft:block/cross" {
            return json!({"renderType":12,"customModelName":"Cross model","texture":texture_value(&textures,&["cross","plant","particle"]),"modelPath":model_path});
        }
        if parent.ends_with("grass_block") || (textures.contains_key("side") && textures.contains_key("top")
            && textures.contains_key("bottom") && textures.contains_key("overlay")) {
            let side = texture_value(&textures,&["side","all"]);
            return json!({"renderType":14,"customModelName":"Grass block","textureTop":texture_value(&textures,&["top"]),
                "textureBottom":texture_value(&textures,&["bottom"]),"texture":side,"textureLeft":side,"textureFront":side,
                "textureRight":side,"textureBack":side,"modelPath":model_path});
        }
        if parent.ends_with("crop") {
            return json!({"renderType":12,"customModelName":"Cross model","texture":texture_value(&textures,&["crop","all","particle"]),"modelPath":model_path});
        }
        if parent.ends_with("flower_pot_cross") {
            return json!({"renderType":12,"customModelName":"Cross model","texture":texture_value(&textures,&["plant","all","particle"]),"modelPath":model_path});
        }
        if parent.ends_with("cube_all") {
            return json!({"renderType":11,"customModelName":"Single texture","texture":texture_value(&textures,&["all","particle"]),"modelPath":model_path});
        }
        if parent.ends_with("cube") {
            let texture = texture_value(&textures,&["all","particle"]);
            let top = texture_value(&textures,&["up","top"]);
            let bottom = texture_value(&textures,&["down","bottom"]);
            let left = texture_value(&textures,&["west"]);
            let front = texture_value(&textures,&["north"]);
            let right = texture_value(&textures,&["east"]);
            let back = texture_value(&textures,&["south"]);
            return json!({"renderType":10,"customModelName":"Normal","texture":texture,
                "textureTop":if top.is_empty(){&texture}else{&top},
                "textureBottom":if bottom.is_empty(){&texture}else{&bottom},
                "textureLeft":if left.is_empty(){&texture}else{&left},
                "textureFront":if front.is_empty(){&texture}else{&front},
                "textureRight":if right.is_empty(){&texture}else{&right},
                "textureBack":if back.is_empty(){&texture}else{&back},"modelPath":model_path});
        }
        if ["up","down","north","south","east","west","side","top","bottom"].iter().any(|key| textures.contains_key(*key)) {
            let side = texture_value(&textures,&["side","north","particle"]);
            let top = texture_value(&textures,&["top","up"]);
            let bottom = texture_value(&textures,&["bottom","down"]);
            let left = texture_value(&textures,&["west"]);
            let front = texture_value(&textures,&["north"]);
            let right = texture_value(&textures,&["east"]);
            let back = texture_value(&textures,&["south"]);
            return json!({"renderType":11,"texture":side,
                "textureTop":mcreator_texture_ref(if top.is_empty(){&side}else{&top}),
                "textureBottom":mcreator_texture_ref(if bottom.is_empty(){&side}else{&bottom}),
                "textureLeft":mcreator_texture_ref(if left.is_empty(){&side}else{&left}),
                "textureFront":mcreator_texture_ref(if front.is_empty(){&side}else{&front}),
                "textureRight":mcreator_texture_ref(if right.is_empty(){&side}else{&right}),
                "textureBack":mcreator_texture_ref(if back.is_empty(){&side}else{&back}),"modelPath":model_path});
        }
    }
    Value::Object(Map::new())
}

/// Normalize block-model texture fields to MCreator-compatible resource references.
pub fn normalize_block_model_info_textures(mut info: Value) -> Value {
    const FIELDS: &[&str] = &[
        "texture", "textureTop", "textureBottom", "textureLeft",
        "textureFront", "textureRight", "textureBack", "itemTexture",
        "particleTexture",
    ];
    if let Some(object) = info.as_object_mut() {
        for field in FIELDS {
            let value = object.get(*field).and_then(Value::as_str).unwrap_or("").to_owned();
            if !value.is_empty() {
                object.insert((*field).to_owned(), Value::String(mcreator_texture_ref(&value)));
            }
        }
    }
    info
}

/// Infer a block render type and normalize all returned texture references.
pub fn mcreator_block_model_info(source_roots: &[PathBuf], source_modid: &str, registry: &str) -> Value {
    normalize_block_model_info_textures(mcreator_block_model_info_raw(source_roots, source_modid, registry))
}

fn model_texture_stem(reference: &str) -> String {
    let mut value = reference.trim().replace('\\', "/");
    if let Some((_, path)) = value.split_once(':') { value = path.to_owned(); }
    value = value.trim_start_matches('/').to_owned();
    if value.to_ascii_lowercase().starts_with("textures/") { value = value[9..].to_owned(); }
    value = value.rsplit('/').next().unwrap_or("").to_owned();
    if value.to_ascii_lowercase().ends_with(".png") { value.truncate(value.len() - 4); }
    value
}

fn safe_texture_relative(reference: &str) -> Option<PathBuf> {
    let mut value = reference.trim().replace('\\', "/");
    if let Some((_, path)) = value.split_once(':') { value = path.to_owned(); }
    value = value.trim_start_matches('/').to_owned();
    if value.to_ascii_lowercase().starts_with("textures/") { value = value[9..].to_owned(); }
    if value.to_ascii_lowercase().ends_with(".png") { value.truncate(value.len() - 4); }
    let path = PathBuf::from(value);
    if path.components().any(|part| !matches!(part, Component::Normal(_))) { return None; }
    Some(path)
}

fn model_texture_sources(model_path: &Path, reference: &str) -> Vec<PathBuf> {
    let Some(relative) = safe_texture_relative(reference) else { return Vec::new() };
    let mut candidates = Vec::new();
    let mut cursor = model_path.parent();
    while let Some(directory) = cursor {
        let assets = directory.join("assets");
        if assets.is_dir() {
            if let Ok(namespaces) = fs::read_dir(&assets) {
                let mut namespaces: Vec<PathBuf> = namespaces.filter_map(|entry| entry.ok().map(|v| v.path())).filter(|path| path.is_dir()).collect();
                namespaces.sort();
                for namespace in namespaces {
                    candidates.push(namespace.join("textures").join(&relative).with_extension("png"));
                    candidates.push(assets.join(&relative).with_extension("png"));
                }
            }
            break;
        }
        cursor = directory.parent();
    }
    let target_name = relative.file_name().map(|value| value.to_string_lossy().to_ascii_lowercase() + ".png");
    if let Some(target_name) = target_name {
        let mut roots = vec![model_path.parent().unwrap_or_else(|| Path::new("."))];
        roots.extend(model_path.ancestors().skip(1).take(3));
        for root in roots {
            if !root.is_dir() { continue; }
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if entry.file_type().is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(&target_name) {
                    candidates.push(entry.into_path());
                }
            }
        }
    }
    unique_paths(candidates).into_iter().filter(|path| path.is_file()).collect()
}

fn copy_file_with_metadata(source: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() { fs::create_dir_all(parent)?; }
    if fs::canonicalize(source).ok() != fs::canonicalize(target).ok() {
        fs::copy(source, target).with_context(|| format!("Copying {} to {}", source.display(), target.display()))?;
    }
    let source_meta = PathBuf::from(format!("{}.mcmeta", source.display()));
    if source_meta.is_file() {
        let target_meta = PathBuf::from(format!("{}.mcmeta", target.display()));
        if let Some(parent) = target_meta.parent() { fs::create_dir_all(parent)?; }
        fs::copy(&source_meta, &target_meta).with_context(|| format!("Copying {} to {}", source_meta.display(), target_meta.display()))?;
    }
    Ok(())
}

/// Materialize a model JSON texture reference into the MCreator texture tree.
pub fn copy_model_ref_texture_to_workspace(
    model_path: Option<&Path>,
    texture_ref: &str,
    texture_root: &Path,
    output_subdir: &str,
    registry_name: &str,
) -> Result<String> {
    let reference = texture_ref.trim().replace('\\', "/");
    if reference.is_empty() { return Ok(String::new()); }
    if let Some((namespace, resource_path)) = reference.split_once(':') {
        if namespace.eq_ignore_ascii_case("minecraft") {
            let path = resource_path.trim_start_matches('/').strip_prefix("block/")
                .or_else(|| resource_path.trim_start_matches('/').strip_prefix("item/"))
                .unwrap_or(resource_path.trim_start_matches('/'));
            return Ok(format!("minecraft:{path}"));
        }
    }
    let stem = model_texture_stem(&reference);
    let Some(model_path) = model_path else { return Ok(stem) };
    let Some(source) = model_texture_sources(model_path, &reference).into_iter().next() else { return Ok(stem) };
    let target_dir = if output_subdir.is_empty() { texture_root.to_path_buf() } else { texture_root.join(output_subdir) };
    fs::create_dir_all(&target_dir)?;
    let mut target = target_dir.join(format!("{stem}.png"));
    let mut resolved_stem = stem;
    if target.is_file() && fs::read(&target)? != fs::read(&source)? {
        target = target_dir.join(format!("{registry_name}_{resolved_stem}.png"));
        resolved_stem = target.file_stem().and_then(|value| value.to_str()).unwrap_or("").to_owned();
    }
    copy_file_with_metadata(&source, &target)?;
    Ok(resolved_stem)
}


fn rewrite_model_namespace(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::String(text) => {
            if let Some((namespace, path)) = text.split_once(':') {
                if namespace.eq_ignore_ascii_case(source_modid) {
                    return Value::String(format!("{target_modid}:{path}"));
                }
            }
            Value::String(text)
        }
        Value::Array(values) => Value::Array(values.into_iter()
            .map(|value| rewrite_model_namespace(value, source_modid, target_modid)).collect()),
        Value::Object(values) => Value::Object(values.into_iter()
            .map(|(key, value)| (key, rewrite_model_namespace(value, source_modid, target_modid))).collect()),
        other => other,
    }
}

fn normalize_legacy_blockstate_model_paths(mut value: Value, source_modid: &str) -> Value {
    fn visit(value: &mut Value, source_modid: &str) {
        match value {
            Value::Object(map) => {
                // 1.12 blockstates used the synthetic "normal" variant for
                // blocks without properties. Modern blockstates represent that
                // state with the empty key instead.
                if let Some(Value::Object(variants)) = map.get_mut("variants") {
                    if let Some(normal) = variants.remove("normal") {
                        variants.entry(String::new()).or_insert(normal);
                    }
                }
                if let Some(Value::String(reference)) = map.get_mut("model") {
                    let (namespace, path) = reference.split_once(':')
                        .map(|(namespace, path)| (Some(namespace), path.to_owned()))
                        .unwrap_or((None, reference.clone()));
                    let belongs_to_source = namespace.is_none()
                        || namespace.is_some_and(|value| value.eq_ignore_ascii_case(source_modid));
                    if belongs_to_source
                        && !path.starts_with("block/")
                        && !path.starts_with("item/")
                        && !path.contains('/')
                    {
                        *reference = match namespace {
                            Some(namespace) => format!("{namespace}:block/{path}"),
                            None => format!("block/{path}"),
                        };
                    }
                }
                for child in map.values_mut() {
                    visit(child, source_modid);
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit(child, source_modid);
                }
            }
            _ => {}
        }
    }
    visit(&mut value, source_modid);
    value
}

fn safe_model_reference(reference: &str, source_modid: &str) -> Option<PathBuf> {
    let reference = reference.trim().replace('\\', "/");
    let (namespace, mut path) = reference.split_once(':')
        .map(|(namespace, path)| (Some(namespace), path))
        .unwrap_or((None, reference.as_str()));
    if namespace.is_some_and(|namespace| !namespace.eq_ignore_ascii_case(source_modid)) {
        return None;
    }
    path = path.trim_start_matches('/');
    path = path.strip_prefix("models/").unwrap_or(path);
    let path = PathBuf::from(path);
    if path.components().any(|part| !matches!(part, Component::Normal(_))) {
        return None;
    }
    Some(path.with_extension("json"))
}

/// ResourceLocation strings without a namespace normally resolve to Minecraft.
/// Legacy models sometimes used them for a same-mod parent anyway; when that
/// exact model exists in the source namespace, make the intended target namespace
/// explicit so the copied parent is actually used rather than a missing vanilla model.
fn rewrite_unqualified_source_model_parent(
    mut payload: Value,
    models_root: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Value {
    let Some(parent) = payload.get("parent").and_then(Value::as_str).map(str::to_owned) else {
        return payload;
    };
    if parent.contains(':') {
        return payload;
    }
    // Forge-era content packs sometimes referenced these common slab parents
    // without providing model JSON for them. They have direct modern vanilla
    // equivalents, so keep the original half/upper geometry instead of baking
    // a parent that does not exist in 1.21.1.
    match parent.trim_start_matches('/').to_ascii_lowercase().as_str() {
        "block/half_slab" | "blocks/half_slab" => {
            payload["parent"] = json!("minecraft:block/slab");
            return payload;
        }
        "block/upper_slab" | "blocks/upper_slab" => {
            payload["parent"] = json!("minecraft:block/slab_top");
            return payload;
        }
        _ => {}
    }
    let Some(relative) = safe_model_reference(&parent, source_modid) else {
        return payload;
    };
    if !models_root.join(&relative).is_file() {
        return payload;
    }
    let model_id = relative.with_extension("").to_string_lossy().replace('\\', "/");
    payload["parent"] = json!(format!("{target_modid}:{model_id}"));
    payload
}

/// Apply the same source-model check to every model selected by a blockstate,
/// including multipart apply arrays and property variants.
fn rewrite_unqualified_source_model_refs(
    mut payload: Value,
    models_root: &Path,
    source_modid: &str,
    target_modid: &str,
) -> Value {
    fn visit(value: &mut Value, models_root: &Path, source_modid: &str, target_modid: &str) {
        match value {
            Value::Object(map) => {
                if let Some(Value::String(reference)) = map.get_mut("model") {
                    if !reference.contains(':') {
                        if let Some(relative) = safe_model_reference(reference, source_modid) {
                            if models_root.join(&relative).is_file() {
                                let model_id = relative.with_extension("").to_string_lossy().replace('\\', "/");
                                *reference = format!("{target_modid}:{model_id}");
                            }
                        }
                    }
                }
                for child in map.values_mut() {
                    visit(child, models_root, source_modid, target_modid);
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit(child, models_root, source_modid, target_modid);
                }
            }
            _ => {}
        }
    }
    visit(&mut payload, models_root, source_modid, target_modid);
    payload
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockModelRenderInfo {
    pub render_type: String,
    pub no_occlusion: bool,
    pub no_collision: bool,
}

fn render_info_for_type(value: &str) -> Option<BlockModelRenderInfo> {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty() { return None; }
    let transparent = value != "minecraft:solid" && value != "solid";
    Some(BlockModelRenderInfo {
        render_type: if value.contains(':') { value } else { format!("minecraft:{value}") },
        no_occlusion: transparent,
        no_collision: false,
    })
}

fn render_type_priority(value: &str) -> u8 {
    match value.to_ascii_lowercase().as_str() {
        "solid" | "minecraft:solid" => 0,
        "cutout" | "minecraft:cutout" => 1,
        "cutout_mipped" | "minecraft:cutout_mipped" => 2,
        "translucent" | "minecraft:translucent" => 3,
        "tripwire" | "minecraft:tripwire" => 4,
        _ => 0,
    }
}

fn merge_render_info(target: &mut Option<BlockModelRenderInfo>, incoming: BlockModelRenderInfo) {
    match target {
        Some(existing) => {
            existing.no_occlusion |= incoming.no_occlusion;
            existing.no_collision |= incoming.no_collision;
            if render_type_priority(&incoming.render_type) > render_type_priority(&existing.render_type) {
                existing.render_type = incoming.render_type;
            }
        }
        None => *target = Some(incoming),
    }
}

fn render_info_for_parent(parent: &str) -> Option<BlockModelRenderInfo> {
    let lower = parent.trim().to_ascii_lowercase();
    let leaf = lower.rsplit('/').next().unwrap_or(&lower);
    let render_type = match leaf {
        "cross" | "tinted_cross" | "crop" | "flower_pot_cross" | "torch" | "soul_torch" | "redstone_torch"
        | "fire_floor0" | "fire_floor1" | "fire_side0" | "fire_side1"
        | "rail" | "rail_flat" | "rail_curved" | "redstone_dust" => "minecraft:cutout",
        "leaves" | "leaves2" => "minecraft:cutout_mipped",
        "glass" | "glass_pane" | "tinted_glass" | "water" | "ice" | "slime_block" | "honey_block" => "minecraft:translucent",
        "tripwire" => "minecraft:tripwire",
        _ => return None,
    };
    let mut info = render_info_for_type(render_type)?;
    if matches!(leaf, "cross" | "tinted_cross" | "crop" | "flower_pot_cross") {
        info.no_collision = true;
    }
    Some(info)
}

fn source_texture_index(base: &Path) -> std::sync::Arc<BTreeMap<String, PathBuf>> {
    // Called once per block; the walk is identical for every block of a mod, so cache it.
    static CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<PathBuf, std::sync::Arc<BTreeMap<String, PathBuf>>>>> =
        std::sync::OnceLock::new();
    if cfg!(test) {
        // Tests mutate one source tree between calls.
        return std::sync::Arc::new(build_source_texture_index(base));
    }
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap().get(base) {
        return hit.clone();
    }
    let built = std::sync::Arc::new(build_source_texture_index(base));
    cache.lock().unwrap().insert(base.to_path_buf(), built.clone());
    built
}

fn build_source_texture_index(base: &Path) -> BTreeMap<String, PathBuf> {
    let textures_root = base.join("textures");
    let mut index = BTreeMap::new();
    if !textures_root.is_dir() {
        return index;
    }
    for entry in WalkDir::new(&textures_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !entry.file_type().is_file()
            || !entry.path().extension().and_then(|value| value.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
        {
            continue;
        }
        let path = entry.into_path();
        let Ok(relative) = path.strip_prefix(&textures_root) else { continue };
        let key = relative.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        index.entry(key).or_insert(path);
    }
    index
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextureAlpha {
    Opaque,
    Cutout,
    Translucent,
}

fn png_texture_alpha(path: &Path) -> Option<TextureAlpha> {
    let file = fs::File::open(path).ok()?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buffer).ok()?;
    let pixels = &buffer[..frame.buffer_size()];
    let (stride, alpha_offset) = match frame.color_type {
        png::ColorType::Rgba => (4, 3),
        png::ColorType::GrayscaleAlpha => (2, 1),
        _ => return Some(TextureAlpha::Opaque),
    };

    let mut has_transparency = false;
    for pixel in pixels.chunks_exact(stride) {
        let alpha = pixel[alpha_offset];
        if alpha != 255 {
            has_transparency = true;
            if alpha != 0 {
                return Some(TextureAlpha::Translucent);
            }
        }
    }
    Some(if has_transparency { TextureAlpha::Cutout } else { TextureAlpha::Opaque })
}

fn source_texture_path(
    reference: &str,
    source_modid: &str,
    texture_index: &BTreeMap<String, PathBuf>,
) -> Option<PathBuf> {
    let reference = reference.trim().replace('\\', "/");
    let (namespace, raw_path) = reference.split_once(':').unwrap_or((source_modid, reference.as_str()));
    if !namespace.eq_ignore_ascii_case(source_modid) {
        return None;
    }
    let mut path = raw_path.trim_start_matches('/').to_owned();
    if path.to_ascii_lowercase().starts_with("textures/") {
        path = path["textures/".len()..].to_owned();
    }
    if !path.to_ascii_lowercase().ends_with(".png") {
        path.push_str(".png");
    }
    let relative = PathBuf::from(&path);
    if relative.components().any(|component| !matches!(component, Component::Normal(_))) {
        return None;
    }
    texture_index.get(&path.to_ascii_lowercase()).cloned()
}

fn resolve_texture_alias<'a>(
    value: &'a str,
    textures: &'a Map<String, Value>,
    visited: &mut BTreeSet<String>,
) -> Option<&'a str> {
    let Some(alias) = value.strip_prefix('#') else { return Some(value) };
    if !visited.insert(alias.to_owned()) {
        return None;
    }
    let next = textures.get(alias)?.as_str()?;
    resolve_texture_alias(next, textures, visited)
}

/// Resolve a model texture ResourceLocation to its source-namespace PNG path.
/// Model JSON keeps the original path (for example `demo:blocks/stone`), so
/// placed-block assets must be copied without flattening it into MCreator's
/// separate `textures/block` element-icon directory.
fn safe_source_model_texture_reference(reference: &str, source_modid: &str) -> Option<PathBuf> {
    let reference = reference.trim().replace('\\', "/");
    let (namespace, raw_path) = reference.split_once(':')
        .unwrap_or(("minecraft", reference.as_str()));
    if !namespace.eq_ignore_ascii_case(source_modid) {
        return None;
    }

    let mut path = raw_path.trim_start_matches('/').to_owned();
    if path.to_ascii_lowercase().starts_with("textures/") {
        path = path["textures/".len()..].to_owned();
    }
    if path.to_ascii_lowercase().ends_with(".png") {
        path.truncate(path.len() - 4);
    }
    if path.is_empty() {
        return None;
    }
    let relative = PathBuf::from(format!("{path}.png"));
    if relative.components().any(|part| !matches!(part, Component::Normal(_))) {
        return None;
    }
    Some(relative)
}

/// Copy all source-owned textures resolved by a block model and its parent chain.
/// Child texture variables override inherited parent variables, matching model
/// baking, and aliases are resolved only after the full inherited table is built.
fn copy_source_model_chain_textures(
    models_root: &Path,
    reference: &str,
    source_modid: &str,
    texture_index: &BTreeMap<String, PathBuf>,
    output_assets: &Path,
) -> Result<Vec<PathBuf>> {
    let mut chain = Vec::new();
    collect_source_model_chain(
        models_root,
        reference,
        source_modid,
        &mut BTreeSet::new(),
        &mut chain,
    );
    if chain.is_empty() {
        return Ok(Vec::new());
    }

    let mut textures = Map::new();
    for model in chain.iter().rev() {
        if let Some(values) = model.get("textures").and_then(Value::as_object) {
            for (key, value) in values {
                textures.insert(key.clone(), value.clone());
            }
        }
    }

    let mut copied = Vec::new();
    let mut seen = BTreeSet::new();
    for value in textures.values().filter_map(Value::as_str) {
        let Some(reference) = resolve_texture_alias(value, &textures, &mut BTreeSet::new()) else {
            continue;
        };
        let Some(relative) = safe_source_model_texture_reference(reference, source_modid) else {
            continue;
        };
        let key = relative.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        if !seen.insert(key.clone()) {
            continue;
        }
        let Some(source) = texture_index.get(&key) else {
            continue;
        };

        let destination = output_assets.join("textures").join(&relative);
        copy_file_with_metadata(source, &destination)
            .with_context(|| format!("Staging placed-block model texture {}", reference))?;
        copied.push(destination.clone());

        let sidecar = PathBuf::from(format!("{}.mcmeta", destination.display()));
        if sidecar.is_file() {
            copied.push(sidecar);
        }
    }
    Ok(copied)
}

fn alpha_render_info(
    textures: &Map<String, Value>,
    source_modid: &str,
    texture_index: &BTreeMap<String, PathBuf>,
    full_block: bool,
) -> Option<BlockModelRenderInfo> {
    let mut detected = TextureAlpha::Opaque;
    let mut found_texture = false;
    for reference in textures.values().filter_map(Value::as_str) {
        let Some(reference) = resolve_texture_alias(reference, textures, &mut BTreeSet::new()) else {
            continue;
        };
        let Some(path) = source_texture_path(reference, source_modid, texture_index) else {
            continue;
        };
        let Some(alpha) = png_texture_alpha(&path) else { continue };
        found_texture = true;
        if alpha == TextureAlpha::Translucent {
            detected = TextureAlpha::Translucent;
            break;
        }
        if alpha == TextureAlpha::Cutout {
            detected = TextureAlpha::Cutout;
        }
    }
    if !found_texture || detected == TextureAlpha::Opaque {
        return None;
    }
    render_info_for_type(match detected {
        TextureAlpha::Opaque => "minecraft:solid",
        // Full cubes with cutout holes (leaf-like blocks) need mipmapped cutout so distant
        // faces do not shimmer or turn into solid-looking blobs.
        TextureAlpha::Cutout if full_block => "minecraft:cutout_mipped",
        TextureAlpha::Cutout => "minecraft:cutout",
        TextureAlpha::Translucent => "minecraft:translucent",
    })
}

fn collect_source_model_chain(
    models_root: &Path,
    reference: &str,
    source_modid: &str,
    visited: &mut BTreeSet<String>,
    output: &mut Vec<Value>,
) {
    if !visited.insert(reference.to_ascii_lowercase()) || visited.len() > 32 {
        return;
    }
    let Some(relative) = safe_model_reference(reference, source_modid) else { return };
    let Some(payload) = read_json(&models_root.join(relative)) else { return };
    let parent = payload.get("parent").and_then(Value::as_str).map(str::to_owned);
    output.push(payload);
    if let Some(parent) = parent {
        collect_source_model_chain(models_root, &parent, source_modid, visited, output);
    }
}

fn resolve_source_model_render_info(
    models_root: &Path,
    reference: &str,
    source_modid: &str,
    texture_index: &BTreeMap<String, PathBuf>,
) -> Option<BlockModelRenderInfo> {
    let mut chain = Vec::new();
    collect_source_model_chain(models_root, reference, source_modid, &mut BTreeSet::new(), &mut chain);
    if chain.is_empty() {
        return None;
    }

    // Explicit NeoForge model metadata wins over inferred texture transparency.
    if let Some(info) = chain.iter().find_map(|model| {
        model.get("render_type").and_then(Value::as_str).and_then(render_info_for_type)
    }) {
        return Some(info);
    }

    // Parent render layers (cross, leaves, glass, etc.) are more specific than
    // guessing from image alpha and retain their vanilla semantics.
    if let Some(info) = chain.iter().find_map(|model| {
        model.get("parent").and_then(Value::as_str).and_then(render_info_for_parent)
    }) {
        return Some(info);
    }

    // Model texture variables are inherited from parents, with child values
    // overriding parent values. Resolve aliases only after building that map.
    let mut textures = Map::new();
    for model in chain.iter().rev() {
        if let Some(values) = model.get("textures").and_then(Value::as_object) {
            for (key, value) in values {
                textures.insert(key.clone(), value.clone());
            }
        }
    }
    let full_block = chain.iter().any(|model| {
        model.get("parent").and_then(Value::as_str).is_some_and(|parent| {
            let lower = parent.to_ascii_lowercase();
            let leaf = lower.rsplit('/').next().unwrap_or(&lower);
            leaf.starts_with("cube") || matches!(leaf, "block" | "orientable" | "orientable_with_bottom" | "leaves")
        })
    });
    alpha_render_info(&textures, source_modid, texture_index, full_block)
}

pub fn source_block_model_render_info(
    source_roots: &[PathBuf],
    source_modid: &str,
    registry: &str,
) -> Option<BlockModelRenderInfo> {
    let registry = snake_case(registry);
    let mut combined: Option<BlockModelRenderInfo> = None;
    for root in source_roots {
        let bases = [
            root.join("src/main/resources/assets").join(source_modid),
            root.join("assets").join(source_modid),
        ];
        for base in bases {
            if !base.is_dir() { continue; }
            let models_root = base.join("models");
            let texture_index = source_texture_index(&base);
            let mut references = Vec::new();
            let blockstate = matching_blockstate_path(&base.join("blockstates"), &registry)
                .unwrap_or_else(|| base.join("blockstates").join(format!("{registry}.json")));
            if let Some(state) = read_json(&blockstate) {
                references.extend(collect_model_refs(&state));
            }
            references.push(format!("block/{registry}"));
            references.sort();
            references.dedup();
            for reference in references {
                if let Some(info) = resolve_source_model_render_info(
                    &models_root, &reference, source_modid, &texture_index
                ) {
                    merge_render_info(&mut combined, info);
                }
            }
        }
    }
    combined
}


fn collect_state_property_values(value: &Value, output: &mut BTreeMap<String, BTreeSet<String>>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if key == "OR" || key == "AND" {
                    collect_state_property_values(child, output);
                    continue;
                }
                let values = output.entry(key.clone()).or_default();
                match child {
                    Value::String(raw) => values.extend(raw.split('|').map(str::to_owned)),
                    Value::Array(items) => {
                        for item in items {
                            if let Some(raw) = item.as_str() {
                                values.extend(raw.split('|').map(str::to_owned));
                            }
                        }
                    }
                    _ => {}
                }
                collect_state_property_values(child, output);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_state_property_values(item, output);
            }
        }
        _ => {}
    }
}

fn collect_variant_property_values(
    state: &Value,
    output: &mut BTreeMap<String, BTreeSet<String>>,
) {
    if let Some(variants) = state.get("variants").and_then(Value::as_object) {
        for key in variants.keys() {
            if key == "normal" || key.is_empty() { continue; }
            for pair in key.split(',') {
                if let Some((property, raw_value)) = pair.split_once('=') {
                    output.entry(property.trim().to_owned())
                        .or_default()
                        .extend(raw_value.split('|').map(|value| value.trim().to_owned()));
                }
            }
        }
    }
    if let Some(parts) = state.get("multipart").and_then(Value::as_array) {
        for part in parts {
            if let Some(when) = part.get("when") {
                collect_state_property_values(when, output);
            }
        }
    }
}

fn model_parent_shape(parent: &str) -> Option<&'static str> {
    let path = parent.split_once(':').map(|(_, path)| path).unwrap_or(parent);
    let leaf = path.trim_end_matches(".json").rsplit('/').next()?.to_ascii_lowercase();
    match leaf.as_str() {
        "slab" | "slab_top" => Some("slab"),
        "stairs" | "inner_stairs" | "outer_stairs" => Some("stairs"),
        "cube_column" | "cube_column_horizontal" => Some("pillar"),
        "fence_post" | "fence_side" | "fence_inventory" => Some("fence"),
        "wall_post" | "wall_side" | "wall_inventory" |
        "template_wall_post" | "template_wall_side" => Some("wall"),
        "cross" | "tinted_cross" => Some("cross"),
        "crop" => Some("crop"),
        _ => None,
    }
}

fn model_reference_shape(
    models_root: &Path,
    reference: &str,
    source_modid: &str,
    visited: &mut BTreeSet<String>,
) -> Option<&'static str> {
    let normalized = reference.trim().replace('\\', "/");
    if !visited.insert(normalized.to_ascii_lowercase()) || visited.len() > 64 {
        return None;
    }
    let relative = safe_model_reference(&normalized, source_modid)?;
    let model = read_json(&models_root.join(relative))?;
    let parent = model.get("parent").and_then(Value::as_str)?;
    if let Some(shape) = model_parent_shape(parent) {
        return Some(shape);
    }
    let relative_parent = safe_model_reference(parent, source_modid)?;
    if models_root.join(&relative_parent).is_file() {
        return model_reference_shape(models_root, parent, source_modid, visited);
    }
    None
}

/// Recover the native state family required by the copied source blockstate/model.
/// Minecraft's model variants are only bakeable when the registered Block exposes
/// the same state properties (axis, age, wall/fence connections, etc.).
pub fn source_blockstate_native_shape(
    source_roots: &[PathBuf],
    source_modid: &str,
    registry: &str,
) -> Option<&'static str> {
    let registry = snake_case(registry);
    let mut selected = None;
    for root in source_roots {
        let bases = [
            root.join("src/main/resources/assets").join(source_modid),
            root.join("assets").join(source_modid),
        ];
        for base in bases {
            let state_path = matching_blockstate_path(&base.join("blockstates"), &registry)
                .unwrap_or_else(|| base.join("blockstates").join(format!("{registry}.json")));
            let Some(state) = read_json(&state_path) else { continue };
            let mut properties = BTreeMap::<String, BTreeSet<String>>::new();
            collect_variant_property_values(&state, &mut properties);

            let keys: BTreeSet<&str> = properties.keys().map(String::as_str).collect();
            let has_cardinal = ["north", "south", "east", "west"]
                .iter().all(|key| keys.contains(key));
            let values_for = |key: &str| properties.get(key);
            let has_wall_values = ["north", "south", "east", "west"].iter().any(|key| {
                values_for(key).is_some_and(|values|
                    values.iter().any(|value| matches!(value.as_str(), "low" | "tall" | "none"))
                )
            });

            let state_shape = if registry.ends_with("_double")
                && !keys.contains("half") && !keys.contains("type") {
                Some("cube")
            } else if keys.contains("axis") {
                Some("pillar")
            } else if keys.contains("facing") && keys.contains("half") && keys.contains("shape") {
                Some("stairs")
            } else if keys.len() == 1 && keys.contains("active") {
                Some("active")
            } else if keys.contains("age") {
                Some("crop")
            } else if ["type", "half"].iter().any(|property| {
                values_for(property).is_some_and(|values|
                    values.iter().any(|value| matches!(value.as_str(), "bottom" | "top" | "double"))
                )
            }) {
                Some("slab")
            } else if has_cardinal && (keys.contains("up") || has_wall_values) {
                Some("wall")
            } else {
                None
            };

            if let Some(shape) = state_shape {
                selected = Some(shape);
                continue;
            }

            let models_root = base.join("models");
            let mut model_shape = None;
            for reference in collect_model_refs(&state) {
                let path = reference.trim().replace('\\', "/");
                let (namespace, mut model_path) = path.split_once(':')
                    .map(|(namespace, path)| (Some(namespace), path.to_owned()))
                    .unwrap_or((None, path.clone()));
                if namespace.is_some_and(|namespace| !namespace.eq_ignore_ascii_case(source_modid)) {
                    continue;
                }
                if !model_path.contains('/') {
                    model_path = format!("block/{model_path}");
                }
                if let Some(shape) = model_reference_shape(
                    &models_root,
                    &model_path,
                    source_modid,
                    &mut BTreeSet::new(),
                ) {
                    if shape == "wall" || shape == "fence" {
                        model_shape = Some(shape);
                        break;
                    }
                    if model_shape.is_none() {
                        model_shape = Some(shape);
                    }
                }
            }

            if model_shape.is_none() {
                let has_fence_connections = has_cardinal && keys.contains("waterlogged")
                    && !keys.contains("up");
                if has_fence_connections {
                    model_shape = Some("fence");
                } else if keys.contains("facing") {
                    let directions = values_for("facing").cloned().unwrap_or_default();
                    model_shape = Some(if directions.iter().any(|value| matches!(value.as_str(), "up" | "down")) {
                        "directional"
                    } else {
                        "horizontal_directional"
                    });
                }
            }

            if let Some(shape) = model_shape {
                selected = Some(shape);
            }
        }
    }
    selected
}



/// Recover a source blockstate property whose values are non-negative integers.
/// Legacy content such as variable coral, ore clusters and inkable floor variants
/// uses custom integer properties which do not exist on a vanilla Block. Emitting
/// the variant JSON without registering the same property makes every placed
/// state resolve to the missing model, even though the model and texture files
/// were copied correctly.
pub fn source_blockstate_integer_property(
    source_roots: &[PathBuf],
    source_modid: &str,
    registry: &str,
) -> Option<(String, i32, i32)> {
    let registry = snake_case(registry);
    const BUILTIN_PROPERTIES: &[&str] = &[
        "active", "age", "axis", "east", "facing", "half", "north",
        "shape", "south", "type", "up", "waterlogged", "west", "variant",
    ];
    for root in source_roots {
        let bases = [
            root.join("src/main/resources/assets").join(source_modid),
            root.join("assets").join(source_modid),
        ];
        for base in bases {
            let state_path = matching_blockstate_path(&base.join("blockstates"), &registry)
                .unwrap_or_else(|| base.join("blockstates").join(format!("{registry}.json")));
            let Some(state) = read_json(&state_path) else { continue };
            let mut properties = BTreeMap::<String, BTreeSet<String>>::new();
            collect_variant_property_values(&state, &mut properties);
            for (property, values) in properties {
                if BUILTIN_PROPERTIES.contains(&property.as_str()) || values.len() < 2 {
                    continue;
                }
                let numbers = values.iter()
                    .map(|value| value.parse::<i32>())
                    .collect::<std::result::Result<Vec<_>, _>>();
                let Ok(numbers) = numbers else { continue };
                let Some(minimum) = numbers.iter().min().copied() else { continue };
                let Some(maximum) = numbers.iter().max().copied() else { continue };
                if minimum >= 0 && maximum > minimum {
                    return Some((property, minimum, maximum));
                }
            }
        }
    }
    None
}

fn normalize_native_blockstate_properties(mut payload: Value, native_shape: Option<&str>) -> Value {
    fn normalize_wall_value(value: &mut Value) {
        match value {
            Value::String(raw) => {
                let mapped = raw.split('|').map(|entry| match entry.trim() {
                    "true" => "low",
                    "false" => "none",
                    other => other,
                }).collect::<Vec<_>>().join("|");
                *raw = mapped;
            }
            Value::Array(values) => {
                for value in values {
                    normalize_wall_value(value);
                }
            }
            _ => {}
        }
    }

    fn normalize_wall_condition(value: &mut Value) {
        match value {
            Value::Object(map) => {
                for (key, child) in map {
                    if matches!(key.as_str(), "north" | "south" | "east" | "west") {
                        normalize_wall_value(child);
                    } else {
                        normalize_wall_condition(child);
                    }
                }
            }
            Value::Array(values) => {
                for value in values {
                    normalize_wall_condition(value);
                }
            }
            _ => {}
        }
    }

    // A property that has exactly one possible value across the entire
    // blockstate cannot select between models. Legacy blocks frequently retain
    // inert "variant=default" keys, but the generated vanilla Block has no such
    // property. Drop only that redundant key instead of registering a fake
    // enum or leaving an unbakeable variant.
    let mut source_properties = BTreeMap::<String, BTreeSet<String>>::new();
    collect_variant_property_values(&payload, &mut source_properties);
    let drop_fixed_variant = source_properties.get("variant")
        .is_some_and(|values| values.len() == 1);

    fn visit(value: &mut Value, native_shape: Option<&str>, drop_fixed_variant: bool) {
        match value {
            Value::Object(map) => {
                if let Some(Value::Object(variants)) = map.get_mut("variants") {
                    let mut normalized = Map::new();
                    for (key, variant) in std::mem::take(variants) {
                        let next_key = key.split(',')
                            .filter_map(|part| {
                                let Some((property, raw_value)) = part.split_once('=') else {
                                    return Some(part.to_owned());
                                };
                                let mut property = property.trim().to_owned();
                                let mut value = raw_value.trim().to_owned();
                                if property == "variant" && drop_fixed_variant {
                                    return None;
                                }
                                if native_shape == Some("slab")
                                    && property == "half"
                                    && matches!(value.as_str(), "bottom" | "top" | "double")
                                {
                                    property = "type".to_owned();
                                }
                                if native_shape == Some("wall")
                                    && matches!(property.as_str(), "north" | "south" | "east" | "west")
                                {
                                    value = value.split('|').map(|entry| match entry.trim() {
                                        "true" => "low",
                                        "false" => "none",
                                        other => other,
                                    }).collect::<Vec<_>>().join("|");
                                }
                                Some(format!("{property}={value}"))
                            })
                            .collect::<Vec<_>>()
                            .join(",");
                        normalized.entry(next_key).or_insert(variant);
                    }
                    *variants = normalized;
                }

                if native_shape == Some("wall") {
                    if let Some(when) = map.get_mut("when") {
                        normalize_wall_condition(when);
                    }
                }
                for child in map.values_mut() {
                    visit(child, native_shape, drop_fixed_variant);
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit(child, native_shape, drop_fixed_variant);
                }
            }
            _ => {}
        }
    }
    visit(&mut payload, native_shape, drop_fixed_variant);
    payload
}

/// When a legacy full-block variant references a missing model but the same
/// asset set contains half/upper slab models, reconstruct the full cube's
/// three-face texture mapping from that sibling model family. This is narrowly
/// limited to the well-defined slab-to-cube case; arbitrary missing models are
/// left missing rather than silently replaced with guessed geometry.
fn missing_full_block_model_from_slab_sibling(
    models_root: &Path,
    reference: &str,
    source_modid: &str,
) -> Option<(String, Value)> {
    let relative = safe_model_reference(reference, source_modid)?;
    if models_root.join(&relative).is_file() {
        return None;
    }
    let stem = relative.file_stem()?.to_str()?;
    for suffix in ["_half", "_upper", "_top"] {
        let candidate_stem = format!("{stem}{suffix}");
        let candidate_ref = format!("{source_modid}:block/{candidate_stem}");
        let mut chain = Vec::new();
        collect_source_model_chain(
            models_root,
            &candidate_ref,
            source_modid,
            &mut BTreeSet::new(),
            &mut chain,
        );
        if chain.is_empty() {
            continue;
        }
        let mut textures = Map::new();
        for model in chain.iter().rev() {
            if let Some(values) = model.get("textures").and_then(Value::as_object) {
                for (key, value) in values {
                    textures.insert(key.clone(), value.clone());
                }
            }
        }
        let texture = |keys: &[&str]| -> Option<String> {
            keys.iter().find_map(|key| {
                let raw = textures.get(*key)?.as_str()?;
                resolve_texture_alias(raw, &textures, &mut BTreeSet::new())
                    .map(str::to_owned)
            })
        };
        let side = texture(&["side", "all"])?;
        let top = texture(&["top", "all"]).unwrap_or_else(|| side.clone());
        let bottom = texture(&["bottom", "all"]).unwrap_or_else(|| side.clone());
        return Some((
            candidate_ref,
            json!({
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {"top": top, "bottom": bottom, "side": side}
            }),
        ));
    }
    None
}

/// Copy exact source blockstate and referenced block-model JSON into the target
/// workspace resource tree while remapping only the imported mod namespace.
pub fn copy_source_block_model_resources(
    source_roots: &[PathBuf],
    source_modid: &str,
    target_modid: &str,
    registry: &str,
    workspace_root: &Path,
) -> Result<Vec<PathBuf>> {
    let registry = snake_case(registry);
    let native_shape = source_blockstate_native_shape(source_roots, source_modid, &registry);
    let output_assets = workspace_root.join("src/main/resources/assets").join(target_modid);
    let mut outputs = Vec::new();
    let mut seen_outputs = BTreeSet::new();

    for root in source_roots {
        let bases = [
            root.join("src/main/resources/assets").join(source_modid),
            root.join("assets").join(source_modid),
        ];
        for base in bases {
            if !base.is_dir() {
                continue;
            }

            let blockstate = matching_blockstate_path(&base.join("blockstates"), &registry)
                .unwrap_or_else(|| base.join("blockstates").join(format!("{registry}.json")));
            let models_root = base.join("models");
            let texture_index = source_texture_index(&base);
            let mut pending_models = Vec::<String>::new();
            let mut slab_double_source_model = None::<String>;
            let mut needs_slab_double_model = false;
            if let Some(payload) = read_json(&blockstate) {
                // Legacy 1.12 blockstates commonly name models as
                // "modid:block_name", which resolved under models/block/.
                // Modern resource locations require the explicit "block/"
                // segment, so canonicalize before copying and namespace rewrite.
                let payload = normalize_legacy_blockstate_model_paths(payload, source_modid);
                let payload = normalize_native_blockstate_properties(payload, native_shape);
                let model_refs = collect_model_refs(&payload);
                if native_shape == Some("slab") {
                    slab_double_source_model = model_refs.first().cloned();
                }
                pending_models.extend(model_refs);
                let mut rewritten = rewrite_unqualified_source_model_refs(
                    payload, &models_root, source_modid, target_modid
                );
                rewritten = rewrite_model_namespace(rewritten, source_modid, target_modid);
                if native_shape == Some("slab") {
                    if let Some(variants) = rewritten.get_mut("variants").and_then(Value::as_object_mut) {
                        if !variants.contains_key("type=double") {
                            variants.insert(
                                "type=double".to_owned(),
                                json!({"model": format!("{target_modid}:block/{registry}_double")}),
                            );
                            needs_slab_double_model = true;
                        }
                    }
                }
                let destination = output_assets.join("blockstates").join(format!("{registry}.json"));
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&destination, format!("{}\n", serde_json::to_string_pretty(&rewritten)?))
                    .with_context(|| format!("Writing copied blockstate {}", destination.display()))?;
                let key = destination.to_string_lossy().to_ascii_lowercase();
                if seen_outputs.insert(key) {
                    outputs.push(destination);
                }
            }

            // A world blockstate may reference a child model whose parent is
            // another mod-owned model. Copy that parent chain as well: copying
            // only the direct child leaves placed geometry unbaked even when
            // its separate dropped-item model still renders.
            pending_models.push(format!("block/{registry}"));
            let mut processed_refs = BTreeSet::<String>::new();
            while let Some(reference) = pending_models.pop() {
                if !processed_refs.insert(reference.to_ascii_lowercase()) {
                    continue;
                }
                let Some(relative) = safe_model_reference(&reference, source_modid) else {
                    continue;
                };
                let source = models_root.join(&relative);
                if !source.is_file() {
                    if let Some((texture_source_ref, fallback_model)) =
                        missing_full_block_model_from_slab_sibling(
                            &models_root, &reference, source_modid
                        )
                    {
                        for texture_path in copy_source_model_chain_textures(
                            &models_root,
                            &texture_source_ref,
                            source_modid,
                            &texture_index,
                            &output_assets,
                        )? {
                            let key = texture_path.to_string_lossy().to_ascii_lowercase();
                            if seen_outputs.insert(key) {
                                outputs.push(texture_path);
                            }
                        }
                        let rewritten = rewrite_model_namespace(
                            fallback_model, source_modid, target_modid
                        );
                        let destination = output_assets.join("models").join(&relative);
                        if let Some(parent) = destination.parent() {
                            fs::create_dir_all(parent)?;
                        }
                        fs::write(
                            &destination,
                            format!("{}\n", serde_json::to_string_pretty(&rewritten)?),
                        ).with_context(|| format!(
                            "Writing reconstructed full-block model {} from slab siblings",
                            destination.display()
                        ))?;
                        let key = destination.to_string_lossy().to_ascii_lowercase();
                        if seen_outputs.insert(key) {
                            outputs.push(destination);
                        }
                    }
                    continue;
                }
                let Some(payload) = read_json(&source) else {
                    continue;
                };

                // The copied model JSON retains its original texture resource paths.
                // Stage every source-owned texture used anywhere in its inherited
                // texture table at that exact path (including legacy "blocks/" paths).
                for texture_path in copy_source_model_chain_textures(
                    &models_root,
                    &reference,
                    source_modid,
                    &texture_index,
                    &output_assets,
                )? {
                    let key = texture_path.to_string_lossy().to_ascii_lowercase();
                    if seen_outputs.insert(key) {
                        outputs.push(texture_path);
                    }
                }

                if let Some(parent) = payload.get("parent").and_then(Value::as_str) {
                    pending_models.push(parent.to_owned());
                }
                let mut payload = rewrite_unqualified_source_model_parent(
                    payload, &models_root, source_modid, target_modid
                );
                if payload.get("render_type").is_none() {
                    if let Some(info) = resolve_source_model_render_info(
                        &models_root, &reference, source_modid, &texture_index
                    ) {
                        payload["render_type"] = json!(info.render_type);
                    }
                }

                let rewritten = rewrite_model_namespace(payload, source_modid, target_modid);
                let destination = output_assets.join("models").join(&relative);
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&destination, format!("{}\n", serde_json::to_string_pretty(&rewritten)?))
                    .with_context(|| format!("Writing copied block model {}", destination.display()))?;
                let key = destination.to_string_lossy().to_ascii_lowercase();
                if seen_outputs.insert(key) {
                    outputs.push(destination);
                }
            }

            if needs_slab_double_model {
                let reference = slab_double_source_model
                    .unwrap_or_else(|| format!("{source_modid}:block/{registry}"));
                let mut chain = Vec::new();
                collect_source_model_chain(
                    &models_root,
                    &reference,
                    source_modid,
                    &mut BTreeSet::new(),
                    &mut chain,
                );
                let mut inherited_textures = Map::new();
                for model in chain.iter().rev() {
                    if let Some(textures) = model.get("textures").and_then(Value::as_object) {
                        for (key, value) in textures {
                            inherited_textures.insert(key.clone(), value.clone());
                        }
                    }
                }
                let texture = |keys: &[&str]| -> Option<String> {
                    keys.iter().find_map(|key| {
                        let raw = inherited_textures.get(*key)?.as_str()?;
                        resolve_texture_alias(raw, &inherited_textures, &mut BTreeSet::new())
                            .map(str::to_owned)
                    })
                };
                let side = texture(&["side", "all", "top", "bottom"])
                    .unwrap_or_else(|| "minecraft:block/stone".to_owned());
                let top = texture(&["top", "all"]).unwrap_or_else(|| side.clone());
                let bottom = texture(&["bottom", "all"]).unwrap_or_else(|| side.clone());
                let double_model = rewrite_model_namespace(
                    json!({
                        "parent": "minecraft:block/cube_bottom_top",
                        "textures": {
                            "top": top,
                            "bottom": bottom,
                            "side": side
                        }
                    }),
                    source_modid,
                    target_modid,
                );
                let destination = output_assets.join("models/block").join(format!("{registry}_double.json"));
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(
                    &destination,
                    format!("{}\n", serde_json::to_string_pretty(&double_model)?),
                ).with_context(|| format!("Writing generated double-slab model {}", destination.display()))?;
                let key = destination.to_string_lossy().to_ascii_lowercase();
                if seen_outputs.insert(key) {
                    outputs.push(destination);
                }
            }
        }
    }
    Ok(outputs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn preserves_lis_integer_variants_slabs_and_weighted_block_models() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let assets = source.join("assets/demo");
        let states = assets.join("blockstates");
        let models = assets.join("models/block");
        let textures = assets.join("textures/blocks");
        fs::create_dir_all(&states).unwrap();
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&textures).unwrap();

        // LIS coral, ore and floor blocks use integer blockstate properties.
        for (registry, maximum) in [
            ("rough_coral", 15),
            ("dark_rough_coral", 15),
            ("synchronite_ore", 4),
            ("inkable_floor", 6),
        ] {
            let mut variants = Map::new();
            for amount in 0..=maximum {
                let model_name = format!("{registry}_{amount}");
                variants.insert(
                    format!("amount={amount}"),
                    json!({"model": format!("demo:block/{model_name}")}),
                );
                fs::write(
                    models.join(format!("{model_name}.json")),
                    serde_json::to_vec(&json!({
                        "parent": "minecraft:block/cube_all",
                        "textures": {"all": format!("demo:blocks/{model_name}")}
                    })).unwrap(),
                ).unwrap();
                fs::write(textures.join(format!("{model_name}.png")), b"texture").unwrap();
            }
            fs::write(
                states.join(format!("{registry}.json")),
                serde_json::to_vec(&json!({"variants": variants})).unwrap(),
            ).unwrap();

            assert_eq!(
                source_blockstate_integer_property(&[source.clone()], "demo", registry),
                Some(("amount".to_owned(), 0, maximum)),
                "the complete integer state range must be recovered for {registry}"
            );
            let output = temp.path().join(format!("out_{registry}"));
            copy_source_block_model_resources(
                &[source.clone()], "demo", "ported", registry, &output
            ).unwrap();
            let target = output.join("src/main/resources/assets/ported");
            let copied: Value = serde_json::from_slice(
                &fs::read(target.join(format!("blockstates/{registry}.json"))).unwrap()
            ).unwrap();
            assert!(copied["variants"].get("amount=0").is_some());
            assert!(copied["variants"].get(&format!("amount={maximum}")).is_some());
            for amount in 0..=maximum {
                let model_name = format!("{registry}_{amount}");
                assert!(target.join(format!("models/block/{model_name}.json")).is_file());
                assert!(target.join(format!("textures/blocks/{model_name}.png")).is_file());
            }
        }

        // The factory platform and murkplank slab state keys carry a constant
        // variant=default field in addition to the bottom/top half selector.
        for registry in ["factory_platform_half", "murkplank_half"] {
            let (bottom_model, upper_model) = if registry == "factory_platform_half" {
                ("factory_platform_half", "factory_platform_upper")
            } else {
                ("murkplank_half", "murkplank_upper")
            };
            let mut variants = Map::new();
            variants.insert(
                "half=bottom,variant=default".to_owned(),
                json!({"model": format!("demo:block/{bottom_model}")}),
            );
            variants.insert(
                "half=top,variant=default".to_owned(),
                json!({"model": format!("demo:block/{upper_model}")}),
            );
            fs::write(
                states.join(format!("{registry}.json")),
                serde_json::to_vec(&json!({"variants": variants})).unwrap(),
            ).unwrap();
            for model_name in [bottom_model, upper_model] {
                fs::write(
                    models.join(format!("{model_name}.json")),
                    serde_json::to_vec(&json!({
                        "parent": if model_name.ends_with("_upper") {
                            "block/upper_slab"
                        } else {
                            "block/half_slab"
                        },
                        "textures": {
                            "top": "demo:blocks/platform_top",
                            "bottom": "demo:blocks/platform_bottom",
                            "side": "demo:blocks/platform_side"
                        }
                    })).unwrap(),
                ).unwrap();
            }
            for texture in ["platform_top", "platform_bottom", "platform_side"] {
                fs::write(textures.join(format!("{texture}.png")), b"texture").unwrap();
            }

            assert_eq!(
                source_blockstate_native_shape(&[source.clone()], "demo", registry),
                Some("slab")
            );
            let output = temp.path().join(format!("out_{registry}"));
            copy_source_block_model_resources(
                &[source.clone()], "demo", "ported", registry, &output
            ).unwrap();
            let copied: Value = serde_json::from_slice(
                &fs::read(output.join(format!(
                    "src/main/resources/assets/ported/blockstates/{registry}.json"
                ))).unwrap()
            ).unwrap();
            let variants = copied["variants"].as_object().unwrap();
            assert!(variants.contains_key("type=bottom"));
            assert!(variants.contains_key("type=top"));
            assert!(variants.contains_key("type=double"));
            assert!(variants.keys().all(|key| !key.contains("variant=")));
            let target_assets = output.join("src/main/resources/assets/ported");
            let copied_half: Value = serde_json::from_slice(
                &fs::read(target_assets.join(format!("models/block/{bottom_model}.json"))).unwrap()
            ).unwrap();
            let copied_upper: Value = serde_json::from_slice(
                &fs::read(target_assets.join(format!("models/block/{upper_model}.json"))).unwrap()
            ).unwrap();
            assert_eq!(copied_half["parent"], "minecraft:block/slab");
            assert_eq!(copied_upper["parent"], "minecraft:block/slab_top");
        }

        // Factory Platform's double/full blockstate points to a base model
        // that is absent from the source pack, while its half/upper siblings
        // contain the complete top/bottom/side texture table.
        fs::write(
            states.join("factory_platform_double.json"),
            br#"{ "variants": { "variant=default": { "model": "demo:block/factory_platform" } } }"#,
        ).unwrap();
        assert_eq!(
            source_blockstate_native_shape(&[source.clone()], "demo", "factory_platform_double"),
            Some("cube"),
            "a separately registered double slab is a full block, not another SlabBlock"
        );
        let output = temp.path().join("out_factory_platform_double");
        copy_source_block_model_resources(
            &[source.clone()], "demo", "ported", "factory_platform_double", &output
        ).unwrap();
        let target = output.join("src/main/resources/assets/ported");
        let full_model: Value = serde_json::from_slice(
            &fs::read(target.join("models/block/factory_platform.json")).unwrap()
        ).unwrap();
        assert_eq!(full_model["parent"], "minecraft:block/cube_bottom_top");
        assert_eq!(full_model["textures"]["top"], "ported:blocks/platform_top");
        assert_eq!(full_model["textures"]["bottom"], "ported:blocks/platform_bottom");
        assert_eq!(full_model["textures"]["side"], "ported:blocks/platform_side");
        let full_state: Value = serde_json::from_slice(
            &fs::read(target.join("blockstates/factory_platform_double.json")).unwrap()
        ).unwrap();
        assert!(full_state["variants"].get("").is_some());
        assert!(target.join("textures/blocks/platform_top.png").is_file());
        assert!(target.join("textures/blocks/platform_bottom.png").is_file());
        assert!(target.join("textures/blocks/platform_side.png").is_file());

        // Empty Hivenite uses a weighted list under the legacy "normal" key;
        // every referenced model and each model's texture must be staged.
        let mut weighted = Vec::new();
        for suffix in ["", "2", "3", "4"] {
            let model_name = format!("empty_hivenite{suffix}");
            weighted.push(json!({
                "model": format!("demo:block/{model_name}"),
                "weight": 100
            }));
            fs::write(
                models.join(format!("{model_name}.json")),
                serde_json::to_vec(&json!({
                    "parent": "minecraft:block/cube_all",
                    "textures": {"all": format!("demo:blocks/{model_name}")}
                })).unwrap(),
            ).unwrap();
            fs::write(textures.join(format!("{model_name}.png")), b"texture").unwrap();
        }
        fs::write(
            states.join("empty_hivenite.json"),
            serde_json::to_vec(&json!({"variants": {"normal": weighted}})).unwrap(),
        ).unwrap();
        let output = temp.path().join("out_empty_hivenite");
        copy_source_block_model_resources(
            &[source.clone()], "demo", "ported", "hivenite_empty", &output
        ).unwrap();
        let target = output.join("src/main/resources/assets/ported");
        let copied: Value = serde_json::from_slice(
            &fs::read(target.join("blockstates/hivenite_empty.json")).unwrap()
        ).unwrap();
        assert!(copied["variants"].get("").is_some());
        assert!(copied["variants"].get("normal").is_none());
        for suffix in ["", "2", "3", "4"] {
            let model_name = format!("empty_hivenite{suffix}");
            assert!(target.join(format!("models/block/{model_name}.json")).is_file());
            assert!(target.join(format!("textures/blocks/{model_name}.png")).is_file());
        }
    }

    #[test]
    fn copies_all_placed_block_model_textures_at_their_original_resource_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let assets = source.join("assets/demo");
        let state = assets.join("blockstates/stone_stairs.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(
            &state,
            br#"{ "variants": { "": { "model": "demo:block/stone_stairs" } } }"#,
        ).unwrap();

        let models = assets.join("models/block");
        fs::create_dir_all(&models).unwrap();
        fs::write(
            models.join("stone_stairs.json"),
            br##"{
                "parent": "demo:block/shared_stairs",
                "textures": { "top": "demo:blocks/stone_top_override" }
            }"##,
        ).unwrap();
        fs::write(
            models.join("shared_stairs.json"),
            br##"{
                "parent": "minecraft:block/stairs",
                "textures": {
                    "bottom": "demo:blocks/stone_bottom",
                    "side": "demo:blocks/stone_side",
                    "top": "demo:blocks/stone_top"
                }
            }"##,
        ).unwrap();

        let texture_dir = assets.join("textures/blocks");
        fs::create_dir_all(&texture_dir).unwrap();
        for name in ["stone_bottom", "stone_side", "stone_top_override"] {
            fs::write(texture_dir.join(format!("{name}.png")), name.as_bytes()).unwrap();
        }
        fs::write(
            PathBuf::from(format!("{}", texture_dir.join("stone_side.png").display()) + ".mcmeta"),
            br#"{ "animation": {} }"#,
        ).unwrap();

        let output = temp.path().join("workspace");
        let copied = copy_source_block_model_resources(
            &[source],
            "demo",
            "converted",
            "stone_stairs",
            &output,
        ).unwrap();

        let target = output.join("src/main/resources/assets/converted");
        for name in ["stone_bottom", "stone_side", "stone_top_override"] {
            assert!(
                target.join(format!("textures/blocks/{name}.png")).is_file(),
                "missing placed-block texture {name}"
            );
        }
        assert!(target.join("textures/blocks/stone_side.png.mcmeta").is_file());
        assert!(copied.iter().any(|path| path.ends_with("textures/blocks/stone_side.png")));
        assert!(copied.iter().any(|path| path.ends_with("textures/blocks/stone_side.png.mcmeta")));

        let copied_model: Value = serde_json::from_slice(
            &fs::read(target.join("models/block/stone_stairs.json")).unwrap()
        ).unwrap();
        assert_eq!(
            copied_model["textures"]["top"],
            "converted:blocks/stone_top_override"
        );
    }

    #[test]
    fn copied_blockstates_normalize_legacy_slab_and_wall_properties_for_native_classes() {
        let temp = tempdir().unwrap();
        let assets = temp.path().join("assets/demo");
        let states = assets.join("blockstates");
        let models = assets.join("models/block");
        fs::create_dir_all(&states).unwrap();
        fs::create_dir_all(&models).unwrap();

        fs::write(
            states.join("slab.json"),
            br#"{ "variants": { "half=bottom": { "model": "demo:slab" }, "half=top": { "model": "demo:slab_top" } } }"#,
        ).unwrap();
        fs::write(
            models.join("slab.json"),
            br#"{ "parent": "minecraft:block/slab", "textures": { "side": "demo:blocks/stone_side", "top": "demo:blocks/stone_top", "bottom": "demo:blocks/stone_bottom" } }"#
        ).unwrap();
        fs::write(models.join("slab_top.json"), br#"{ "parent": "minecraft:block/slab_top" }"#).unwrap();

        fs::write(
            states.join("wall.json"),
            br#"{ "variants": { "north=true,east=false,south=true,west=false": { "model": "demo:wall" } }, "multipart": [{ "when": { "north": "true", "east": "false" }, "apply": { "model": "demo:wall" } }] }"#,
        ).unwrap();
        fs::write(models.join("wall.json"), br#"{ "parent": "minecraft:block/wall_post" }"#).unwrap();

        let output = temp.path().join("workspace");
        copy_source_block_model_resources(
            &[temp.path().to_path_buf()], "demo", "converted", "slab", &output
        ).unwrap();
        copy_source_block_model_resources(
            &[temp.path().to_path_buf()], "demo", "converted", "wall", &output
        ).unwrap();

        let target = output.join("src/main/resources/assets/converted/blockstates");
        let slab: Value = serde_json::from_slice(&fs::read(target.join("slab.json")).unwrap()).unwrap();
        assert!(slab["variants"].get("type=bottom").is_some());
        assert!(slab["variants"].get("type=top").is_some());
        assert!(slab["variants"].get("half=bottom").is_none());
        assert!(slab["variants"].get("type=double").is_some());
        assert_eq!(
            slab["variants"]["type=double"]["model"],
            "converted:block/slab_double"
        );
        let double_model: Value = serde_json::from_slice(
            &fs::read(output.join("src/main/resources/assets/converted/models/block/slab_double.json")).unwrap()
        ).unwrap();
        assert_eq!(double_model["parent"], "minecraft:block/cube_bottom_top");
        assert_eq!(double_model["textures"]["side"], "converted:blocks/stone_side");

        let wall: Value = serde_json::from_slice(&fs::read(target.join("wall.json")).unwrap()).unwrap();
        assert!(wall["variants"].get("north=low,east=none,south=low,west=none").is_some());
        assert_eq!(wall["multipart"][0]["when"]["north"], "low");
        assert_eq!(wall["multipart"][0]["when"]["east"], "none");
    }

    #[test]
    fn infers_native_block_state_families_from_variants_and_model_parents() {
        let temp = tempdir().unwrap();
        let assets = temp.path().join("assets/demo");
        let states = assets.join("blockstates");
        let models = assets.join("models/block");
        fs::create_dir_all(&states).unwrap();
        fs::create_dir_all(&models).unwrap();

        fs::write(
            states.join("log.json"),
            br#"{ "variants": { "axis=x": { "model": "demo:log" }, "axis=y": { "model": "demo:log" } } }"#,
        ).unwrap();
        fs::write(
            models.join("log.json"),
            br#"{ "parent": "minecraft:block/cube_column", "textures": { "side": "demo:blocks/log" } }"#,
        ).unwrap();

        fs::write(
            states.join("stairs.json"),
            br#"{ "variants": { "facing=north,half=bottom,shape=straight": { "model": "demo:stairs" } } }"#,
        ).unwrap();
        fs::write(
            models.join("stairs.json"),
            br#"{ "parent": "minecraft:block/stairs" }"#,
        ).unwrap();

        fs::write(
            states.join("slab.json"),
            br#"{ "variants": { "half=bottom": { "model": "demo:slab" }, "half=top": { "model": "demo:slab_top" } } }"#,
        ).unwrap();
        fs::write(
            models.join("slab.json"),
            br#"{ "parent": "minecraft:block/slab" }"#,
        ).unwrap();

        fs::write(
            states.join("fence.json"),
            br#"{ "multipart": [{ "when": { "north": "true" }, "apply": { "model": "demo:fence_side" } }, { "apply": { "model": "demo:fence_post" } }] }"#,
        ).unwrap();
        fs::write(
            models.join("fence_side.json"),
            br#"{ "parent": "minecraft:block/fence_side" }"#,
        ).unwrap();

        fs::write(
            states.join("wall.json"),
            br#"{ "multipart": [{ "when": { "north": "low|tall" }, "apply": { "model": "demo:wall_side" } }, { "apply": { "model": "demo:wall_post" } }] }"#,
        ).unwrap();
        fs::write(
            models.join("wall_side.json"),
            br#"{ "parent": "minecraft:block/template_wall_side" }"#,
        ).unwrap();

        fs::write(
            states.join("crop.json"),
            br#"{ "variants": { "age=0": { "model": "demo:crop" }, "age=7": { "model": "demo:crop" } } }"#,
        ).unwrap();
        fs::write(
            models.join("crop.json"),
            br#"{ "parent": "minecraft:block/crop" }"#,
        ).unwrap();

        fs::write(
            states.join("cross.json"),
            br#"{ "variants": { "normal": { "model": "demo:cross" } } }"#,
        ).unwrap();
        fs::write(
            models.join("cross.json"),
            br#"{ "parent": "minecraft:block/cross" }"#,
        ).unwrap();

        let roots = [temp.path().to_path_buf()];
        for (registry, expected) in [
            ("log", "pillar"),
            ("stairs", "stairs"),
            ("slab", "slab"),
            ("fence", "fence"),
            ("wall", "wall"),
            ("crop", "crop"),
            ("cross", "cross"),
        ] {
            assert_eq!(
                source_blockstate_native_shape(&roots, "demo", registry),
                Some(expected),
                "{registry} state did not resolve to {expected}"
            );
        }
    }

    #[test]
    fn upgrades_legacy_112_blockstate_model_ids_to_modern_block_paths() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let assets = source.join("assets/lostinfinity");
        let state = assets.join("blockstates/acid_lantern.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(&state, br#"{ "variants": { "normal": { "model": "lostinfinity:acid_lantern" } } }"#).unwrap();

        let model = assets.join("models/block/acid_lantern.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, br#"{ "parent": "block/cube_all", "textures": { "all": "lostinfinity:blocks/acid_lantern" } }"#).unwrap();

        let output = temp.path().join("workspace");
        copy_source_block_model_resources(
            &[source], "lostinfinity", "converted", "acid_lantern", &output
        ).unwrap();

        let target = output.join("src/main/resources/assets/converted");
        let state: Value = serde_json::from_slice(
            &fs::read(target.join("blockstates/acid_lantern.json")).unwrap()
        ).unwrap();
        assert_eq!(
            state["variants"][""]["model"],
            "converted:block/acid_lantern"
        );
        assert!(state["variants"].get("normal").is_none());
        assert!(target.join("models/block/acid_lantern.json").is_file());
        assert!(!target.join("models/acid_lantern.json").exists());
    }

    #[test]
    fn copies_custom_models_outside_the_block_folder_and_their_parent_chain() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let assets = source.join("assets/demo");
        let state = assets.join("blockstates/ruby_ore.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::write(&state, serde_json::to_vec(&json!({
            "variants": {"": {"model":"demo:custom/ruby_ore"}}
        })).unwrap()).unwrap();

        let custom = assets.join("models/custom/ruby_ore.json");
        fs::create_dir_all(custom.parent().unwrap()).unwrap();
        fs::write(&custom, serde_json::to_vec(&json!({
            "parent":"demo:shared/ore_base",
            "textures":{"all":"demo:block/ruby_ore"}
        })).unwrap()).unwrap();
        let parent = assets.join("models/shared/ore_base.json");
        fs::create_dir_all(parent.parent().unwrap()).unwrap();
        fs::write(&parent, serde_json::to_vec(&json!({
            "parent":"minecraft:block/cube_all",
            "textures":{"all":"demo:block/ruby_ore"}
        })).unwrap()).unwrap();

        let output = temp.path().join("workspace");
        let copied = copy_source_block_model_resources(
            &[source], "demo", "converted", "ruby_ore", &output
        ).unwrap();
        assert_eq!(copied.len(), 3);
        let root = output.join("src/main/resources/assets/converted");
        let state: Value = serde_json::from_slice(
            &fs::read(root.join("blockstates/ruby_ore.json")).unwrap()
        ).unwrap();
        assert_eq!(state["variants"][""]["model"], "converted:custom/ruby_ore");
        let custom: Value = serde_json::from_slice(
            &fs::read(root.join("models/custom/ruby_ore.json")).unwrap()
        ).unwrap();
        assert_eq!(custom["parent"], "converted:shared/ore_base");
        assert!(root.join("models/shared/ore_base.json").is_file());
    }

    #[test]
    fn copies_blockstate_and_all_variant_multipart_models_with_namespace_remapping() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let assets = source.join("assets/demo");
        let blockstate = assets.join("blockstates/duct.json");
        fs::create_dir_all(blockstate.parent().unwrap()).unwrap();
        let blockstate_json = json!({
            "variants": {
                "facing=north": {"model":"demo:block/duct"},
                "facing=south": [{"model":"demo:block/duct_alt","y":180}]
            },
            "multipart": [{
                "when": {"powered": "true"},
                "apply": [
                    {"model":"demo:block/duct_joint"},
                    {"model":"demo:block/duct_overlay"}
                ]
            }]
        });
        fs::write(&blockstate, serde_json::to_vec(&blockstate_json).unwrap()).unwrap();
        for name in ["duct", "duct_alt", "duct_joint"] {
            let path = assets.join(format!("models/block/{name}.json"));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, serde_json::to_vec(&json!({
                "parent":"minecraft:block/cube_all",
                "textures":{"all":"demo:block/duct"}
            })).unwrap()).unwrap();
        }
        let overlay = assets.join("models/block/duct_overlay.json");
        fs::write(&overlay, serde_json::to_vec(&json!({
            "parent":"demo:block/duct_parent",
            "textures":{"all":"demo:block/duct"}
        })).unwrap()).unwrap();
        let parent = assets.join("models/block/duct_parent.json");
        fs::write(&parent, serde_json::to_vec(&json!({
            "parent":"minecraft:block/cube_all",
            "textures":{"all":"demo:block/duct"}
        })).unwrap()).unwrap();

        let output = temp.path().join("workspace");
        let copied = copy_source_block_model_resources(
            &[source], "demo", "converted", "duct", &output
        ).unwrap();
        assert_eq!(copied.len(), 6, "blockstate, four referenced models, and the custom parent should be copied");
        let target_state = output.join("src/main/resources/assets/converted/blockstates/duct.json");
        let state: Value = serde_json::from_slice(&fs::read(target_state).unwrap()).unwrap();
        assert_eq!(state["variants"]["facing=north"]["model"], "converted:block/duct");
        assert_eq!(state["variants"]["facing=south"][0]["model"], "converted:block/duct_alt");

        let target_model = output.join("src/main/resources/assets/converted/models/block/duct.json");
        let model: Value = serde_json::from_slice(&fs::read(target_model).unwrap()).unwrap();
        assert_eq!(model["parent"], "minecraft:block/cube_all");
        assert_eq!(model["textures"]["all"], "converted:block/duct");
        assert!(output.join("src/main/resources/assets/converted/models/block/duct_alt.json").is_file());
        assert!(output.join("src/main/resources/assets/converted/models/block/duct_joint.json").is_file());
        assert!(output.join("src/main/resources/assets/converted/models/block/duct_overlay.json").is_file());
        let copied_parent: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/assets/converted/models/block/duct_parent.json")
        ).unwrap()).unwrap();
        assert_eq!(copied_parent["parent"], "minecraft:block/cube_all");
    }

    #[test]
    fn unqualified_source_blockstate_and_parent_models_are_namespaced_after_copy() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let assets = source.join("assets/demo");
        let state = assets.join("blockstates/widget.json");
        let child = assets.join("models/block/widget.json");
        let parent = assets.join("models/shared/widget_base.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::create_dir_all(child.parent().unwrap()).unwrap();
        fs::create_dir_all(parent.parent().unwrap()).unwrap();

        // Both references are unqualified in the source. The vanilla parent
        // remains vanilla, while the source-owned parent must be remapped.
        fs::write(&state, br#"{"variants":{"":{"model":"block/widget"}}}"#).unwrap();
        fs::write(&child, br#"{"parent":"shared/widget_base","textures":{"all":"demo:block/widget"}}"#).unwrap();
        fs::write(&parent, br#"{"parent":"block/orientable","textures":{"front":"demo:block/widget_front","side":"demo:block/widget_side","top":"demo:block/widget_top"}}"#).unwrap();

        let output = temp.path().join("workspace");
        copy_source_block_model_resources(&[source], "demo", "converted", "widget", &output).unwrap();
        let target = output.join("src/main/resources/assets/converted");
        let state: Value = serde_json::from_slice(&fs::read(target.join("blockstates/widget.json")).unwrap()).unwrap();
        assert_eq!(state["variants"][""]["model"], "converted:block/widget");
        let child: Value = serde_json::from_slice(&fs::read(target.join("models/block/widget.json")).unwrap()).unwrap();
        assert_eq!(child["parent"], "converted:shared/widget_base");
        let parent: Value = serde_json::from_slice(&fs::read(target.join("models/shared/widget_base.json")).unwrap()).unwrap();
        assert_eq!(parent["parent"], "block/orientable");
        assert_eq!(parent["textures"]["front"], "converted:block/widget_front");
    }

    fn write_rgba_png(path: &Path, pixels: &[u8]) {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).unwrap(); }
        let file = fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, (pixels.len() / 4) as u32, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(pixels).unwrap();
    }

    #[test]
    fn alpha_textures_select_cutout_or_translucent_render_layers() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let assets = source.join("assets/demo");
        let models = assets.join("models/block");
        let textures = assets.join("textures/block");
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&textures).unwrap();
        fs::create_dir_all(assets.join("blockstates")).unwrap();

        fs::write(models.join("foliage.json"), br#"{"parent":"block/cube_all","textures":{"all":"demo:block/foliage"}}"#).unwrap();
        fs::write(models.join("crystal.json"), br#"{"parent":"block/cube_all","textures":{"all":"demo:block/crystal"}}"#).unwrap();
        fs::write(assets.join("blockstates/foliage.json"), br#"{"variants":{"":{"model":"demo:block/foliage"}}}"#).unwrap();
        fs::write(assets.join("blockstates/crystal.json"), br#"{"variants":{"":{"model":"demo:block/crystal"}}}"#).unwrap();

        // Binary alpha belongs on the cutout layer; partial alpha requires blending.
        write_rgba_png(&textures.join("foliage.png"), &[0, 255, 0, 0, 20, 180, 20, 255]);
        write_rgba_png(&textures.join("crystal.png"), &[20, 80, 180, 128, 40, 100, 220, 255]);

        let foliage = source_block_model_render_info(&[source.clone()], "demo", "foliage").unwrap();
        // Full cubes use mipmapped cutout.
        assert_eq!(foliage.render_type, "minecraft:cutout_mipped");
        assert!(foliage.no_occlusion);
        let crystal = source_block_model_render_info(&[source], "demo", "crystal").unwrap();
        assert_eq!(crystal.render_type, "minecraft:translucent");
        assert!(crystal.no_occlusion);
    }

    #[test]
    fn cross_models_receive_cutout_render_type_and_non_occluding_block_properties() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let assets = source.join("assets/demo");
        let state = assets.join("blockstates/flower.json");
        let model = assets.join("models/block/flower.json");
        fs::create_dir_all(state.parent().unwrap()).unwrap();
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&state, br#"{"variants":{"":{"model":"demo:block/flower"}}}"#).unwrap();
        fs::write(&model, br#"{"parent":"minecraft:block/cross","textures":{"cross":"demo:block/flower"}}"#).unwrap();

        let info = source_block_model_render_info(&[source.clone()], "demo", "flower").unwrap();
        assert_eq!(info.render_type, "minecraft:cutout");
        assert!(info.no_occlusion);
        assert!(info.no_collision);

        let output = temp.path().join("workspace");
        copy_source_block_model_resources(&[source], "demo", "converted", "flower", &output).unwrap();
        let copied: Value = serde_json::from_slice(&fs::read(
            output.join("src/main/resources/assets/converted/models/block/flower.json")
        ).unwrap()).unwrap();
        assert_eq!(copied["render_type"], "minecraft:cutout");
    }

    #[test]
    fn explicit_translucent_model_type_disables_occlusion_without_removing_collision() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("src");
        let model = source.join("assets/demo/models/block/stained_glass.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, br#"{"parent":"minecraft:block/cube_all","render_type":"minecraft:translucent","textures":{"all":"demo:block/stained_glass"}}"#).unwrap();

        let info = source_block_model_render_info(&[source], "demo", "stained_glass").unwrap();
        assert_eq!(info.render_type, "minecraft:translucent");
        assert!(info.no_occlusion);
        assert!(!info.no_collision);
    }

    #[test]
    fn grass_block_parent_maps_to_native_render_type() {
        let temp = tempdir().unwrap();
        let model = temp.path().join("src/assets/demo/models/block/grass.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({"parent":"minecraft:block/grass_block",
            "textures":{"side":"demo:block/grass","top":"demo:block/grass_top","bottom":"demo:block/dirt","overlay":"minecraft:block/grass_side_overlay"}})).unwrap()).unwrap();
        let info = mcreator_block_model_info(&[temp.path().join("src")], "demo", "grass");
        assert_eq!(info["renderType"], 14);
        assert_eq!(info["textureTop"], "demo:block/grass_top");
    }

    #[test]
    fn cube_all_uses_single_texture_render_type() {
        let temp = tempdir().unwrap();
        let model = temp.path().join("src/assets/demo/models/block/ore.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/ore","particle":"demo:block/ore"}})).unwrap()).unwrap();
        let info = mcreator_block_model_info(&[temp.path().join("src")], "demo", "ore");
        assert_eq!(info["renderType"], 11);
        assert_eq!(info["customModelName"], "Single texture");
    }

    #[test]
    fn plant_cross_parent_maps_to_cross_model_type() {
        let temp = tempdir().unwrap();
        let model = temp.path().join("src/assets/demo/models/block/flower.json");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&model, serde_json::to_vec(&json!({"parent":"minecraft:block/cross","textures":{"cross":"demo:block/flower"}})).unwrap()).unwrap();
        let info = mcreator_block_model_info(&[temp.path().join("src")], "demo", "flower");
        assert_eq!(info["renderType"], 12);
        assert_eq!(info["customModelName"], "Cross model");
    }

    #[test]
    fn blockstate_variants_resolve_referenced_models() {
        let temp = tempdir().unwrap();
        let assets = temp.path().join("src/assets/demo");
        let blockstate = assets.join("blockstates/ore.json");
        let model = assets.join("models/block/ore_variant.json");
        fs::create_dir_all(blockstate.parent().unwrap()).unwrap();
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::write(&blockstate, br#"{"variants":{"":{"model":"demo:block/ore_variant"}}}"#).unwrap();
        fs::write(&model, br#"{"parent":"minecraft:block/cube_all","textures":{"all":"demo:block/ore"}}"#).unwrap();
        let info = mcreator_block_model_info(&[temp.path().join("src")], "demo", "ore");
        assert_eq!(info["customModelName"], "Single texture");
        assert!(info["modelPath"].as_str().unwrap().ends_with("ore_variant.json"));
    }

    #[test]
    fn model_texture_is_copied_with_animation_metadata() {
        let temp = tempdir().unwrap();
        let src_root = temp.path().join("src");
        let model = src_root.join("assets/demo/models/block/foo.json");
        let texture = src_root.join("assets/demo/textures/block/foo.png");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&model, b"{}").unwrap();
        fs::write(&texture, b"pngdata").unwrap();
        fs::write(format!("{}.mcmeta", texture.display()), b"{\"animation\":{}}").unwrap();
        let output = temp.path().join("out");
        let stem = copy_model_ref_texture_to_workspace(Some(&model), "demo:block/foo", &output, "block", "foo").unwrap();
        assert_eq!(stem, "foo");
        assert_eq!(fs::read(output.join("block/foo.png")).unwrap(), b"pngdata");
        assert_eq!(fs::read(output.join("block/foo.png.mcmeta")).unwrap(), b"{\"animation\":{}}");
    }

    #[test]
    fn normalizes_all_mcreator_texture_fields_and_keeps_unknown_fields() {
        let info = json!({
            "texture":"minecraft:block/stone",
            "textureTop":"demo:block/top",
            "textureBack":"minecraft:item/stick",
            "modelPath":"source/models/block/test.json",
            "extra":"preserved"
        });
        let normalized = normalize_block_model_info_textures(info);
        assert_eq!(normalized["texture"], "minecraft:stone");
        assert_eq!(normalized["textureTop"], "demo:block/top");
        assert_eq!(normalized["textureBack"], "minecraft:stick");
        assert_eq!(normalized["modelPath"], "source/models/block/test.json");
        assert_eq!(normalized["extra"], "preserved");
    }

    #[test]
    fn minecraft_textures_remain_namespaced() {
        assert_eq!(copy_model_ref_texture_to_workspace(None, "minecraft:block/diamond_ore", Path::new("."), "block", "ore").unwrap(), "minecraft:diamond_ore");
    }

    #[test]
    fn collisions_receive_registry_prefixed_texture_stem() {
        let temp = tempdir().unwrap();
        let src_root = temp.path().join("src");
        let model = src_root.join("assets/demo/models/block/foo.json");
        let texture = src_root.join("assets/demo/textures/block/foo.png");
        fs::create_dir_all(model.parent().unwrap()).unwrap();
        fs::create_dir_all(texture.parent().unwrap()).unwrap();
        fs::write(&model, b"{}").unwrap();
        fs::write(&texture, b"source-texture").unwrap();
        let output = temp.path().join("out/block");
        fs::create_dir_all(&output).unwrap();
        fs::write(output.join("foo.png"), b"different-existing-texture").unwrap();
        let stem = copy_model_ref_texture_to_workspace(Some(&model), "demo:block/foo", &temp.path().join("out"), "block", "ore").unwrap();
        assert_eq!(stem, "ore_foo");
        assert_eq!(fs::read(output.join("ore_foo.png")).unwrap(), b"source-texture");
    }
}
