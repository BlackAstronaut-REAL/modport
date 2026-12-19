//! Source texture and icon recovery for the NeoForge target.
//!
//! This module indexes source assets and resolves texture references from
//! legacy source, compiled classes, blockstates, and registration hints.

use super::*;

pub(super) fn texture_references_from_source(source_text: &str, is_block: bool) -> Vec<String> {
    let mut references = Vec::new();
    let mut push_reference = |value: String| {
        let value = value.trim().replace('\\', "/");
        if !value.is_empty() && !references.iter().any(|existing: &String| existing.eq_ignore_ascii_case(&value)) {
            references.push(value);
        }
    };

    // Prefer calls that explicitly set the registered item's/block's icon.
    // Include MCP and SRG names used by Forge 1.12.2 source and compiled code.
    static CALL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let call_pattern = CALL.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)\b(setTextureName|func_111206_d|setBlockTextureName|func_149658_d|registerIcon|func_94245_a|registerBlockIcons|registerIcons|func_94581_a)\s*\([^)]*?["']([^"']+)["']"#
    ).expect("static legacy texture API regex"));
    for capture in call_pattern.captures_iter(source_text) {
        let method = capture.get(1).map(|value| value.as_str().to_ascii_lowercase()).unwrap_or_default();
        let Some(raw) = capture.get(2).map(|value| value.as_str()) else { continue };
        let mut value = raw.trim().replace('\\', "/");
        if !value.contains('/') && !value.contains(':') {
            if method.contains("block") || method == "func_149658_d" || is_block {
                value = format!("blocks/{value}");
            } else {
                value = format!("items/{value}");
            }
        }
        push_reference(value);
    }

    // Texture and sprite identifiers are often stored in constants/fields
    // rather than passed directly to setTextureName/registerIcon. The preview
    // resolves these too; the native port must use the same source evidence.
    static FIELD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let field_pattern = FIELD.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)\b(?:texture(?:name|location|path|file)?|icon(?:name|path)?|sprite(?:name|location)?|particletexture|guiTexture)\s*(?:=|:)\s*["']([^"']+)["']"#
    ).expect("static texture field regex"));
    for capture in field_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    // Both one- and two-argument ResourceLocation constructors are common in
    // 1.12.2 Forge. Do not match ModelResourceLocation: its variant identifies a
    // baked model (for example "inventory" or blockstate properties), not a texture.
    static RESLOC: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let resource_location_pattern = RESLOC.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)(?:new\s+)?\bResourceLocation\s*\(\s*["']([^"']+)["']\s*(?:,\s*["']([^"']+)["'])?"#
    ).expect("static ResourceLocation texture regex"));
    for capture in resource_location_pattern.captures_iter(source_text) {
        let first = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        let value = if let Some(path) = capture.get(2) {
            if first.contains(':') {
                format!("{}:{}", first.split(':').next().unwrap_or(first), path.as_str())
            } else {
                format!("{first}:{}", path.as_str())
            }
        } else {
            first.to_owned()
        };
        push_reference(value);
    }

    // Some mods use a namespace constant for the first argument, e.g.
    // new ResourceLocation(MOD_ID, "items/ruby"). Recover the literal path.
    static RESLOC_PATH: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let resource_location_path_pattern = RESLOC_PATH.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)(?:new\s+)?\bResourceLocation\s*\(\s*[^,()]+,\s*["']([^"']+)["']"#
    ).expect("static ResourceLocation path regex"));
    for capture in resource_location_path_pattern.captures_iter(source_text) {
        if let Some(path) = capture.get(1) {
            push_reference(path.as_str().to_owned());
        }
    }

    // Literal resource paths are a weaker signal than API calls, but cover
    // helper methods, constants and generated source that inlines a path.
    static LITERAL: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let literal_pattern = LITERAL.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)["']/?((?:[a-z0-9_.-]+:)?(?:textures/)?(?:items?|blocks?|item|block|entity|entities|models?|armor|gui|particle|particles|font)/[a-z0-9_./-]{1,200}(?:\.png)?)["']"#
    ).expect("static texture reference regex"));
    for capture in literal_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    static PNG: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let png_pattern = PNG.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r#"(?i)["']([^"\n]{1,240}\.png)["']"#
    ).expect("static PNG texture reference regex"));
    for capture in png_pattern.captures_iter(source_text) {
        if let Some(value) = capture.get(1) {
            push_reference(value.as_str().to_owned());
        }
    }

    // Preserve the source order because earlier API-backed references are
    // stronger than incidental PNG literals found elsewhere in the class.
    drop(push_reference);
    references
}
/// One-time scan of a textures directory so per-item/block lookups don't each
/// re-walk the whole tree.
pub(super) struct TextureIndex {
    /// lowercase relative path (with `.png`) -> actual relative path
    pub(super) by_lower: BTreeMap<String, String>,
    /// compact(file stem) -> relative paths (with `.png`) sharing that stem
    pub(super) by_stem: BTreeMap<String, Vec<String>>,
    pub(super) exists: bool,
}

impl TextureIndex {
    pub(super) fn build(textures_root: &Path) -> Self {
        let mut index = TextureIndex { by_lower: BTreeMap::new(), by_stem: BTreeMap::new(), exists: textures_root.is_dir() };
        if !index.exists { return index; }
        for entry in WalkDir::new(textures_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("png")) {
                continue;
            }
            let Ok(relative) = entry.path().strip_prefix(textures_root) else { continue };
            let actual = relative.to_string_lossy().replace('\\', "/");
            let stem = compact(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""));
            index.by_stem.entry(stem).or_default().push(actual.clone());
            index.by_lower.entry(actual.to_ascii_lowercase()).or_insert(actual);
        }
        index
    }
}

pub(super) fn read_compiled_source_bytes(source_path: &str) -> Option<Vec<u8>> {
    if let Some((archive_path, entry_name)) = source_path.split_once("!/") {
        let file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut entry = archive.by_name(entry_name).ok()?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes).ok()?;
        return Some(bytes);
    }
    fs::read(source_path).ok()
}

pub(super) fn read_compiled_parent_class_bytes(
    source_path: &str,
    origin_internal_name: &str,
    parent_internal_name: &str,
) -> Option<Vec<u8>> {
    if let Some((archive_path, source_entry)) = source_path.split_once("!/") {
        let archive_file = fs::File::open(archive_path).ok()?;
        let mut archive = zip::ZipArchive::new(archive_file).ok()?;
        let origin_suffix = format!("{origin_internal_name}.class");
        let prefix = source_entry.strip_suffix(&origin_suffix).unwrap_or("");
        let preferred = format!("{prefix}{parent_internal_name}.class");
        let mut candidates = vec![preferred];
        candidates.push(format!("{parent_internal_name}.class"));
        for candidate in candidates {
            if let Ok(mut entry) = archive.by_name(&candidate) {
                let mut bytes = Vec::new();
                if std::io::Read::read_to_end(&mut entry, &mut bytes).is_ok() {
                    return Some(bytes);
                }
            }
        }
        return None;
    }

    for ancestor in Path::new(source_path).ancestors() {
        let candidate = ancestor.join(format!("{parent_internal_name}.class"));
        if candidate.is_file() {
            if let Ok(bytes) = fs::read(candidate) {
                return Some(bytes);
            }
        }
    }
    None
}

pub(super) fn append_compiled_texture_constants(enriched: &mut String, class: &crate::bytecode::ClassFile) {
    for index in 1..class.constant_pool.len().min(u16::MAX as usize + 1) {
        let Some(value) = class.string_constant(index as u16) else { continue; };
        let lower = value.to_ascii_lowercase();
        if lower.contains("textures/")
            || lower.starts_with("items/")
            || lower.starts_with("blocks/")
            || lower.starts_with("item/")
            || lower.starts_with("block/")
        {
            enriched.push('"');
            enriched.push_str(value);
            enriched.push('"');
            enriched.push('\n');
        }
    }
}

pub(super) fn source_with_compiled_texture_references(source_path: &str, source_text: &str) -> String {
    let mut enriched = source_text.to_owned();
    if !Path::new(source_path).extension().and_then(|value| value.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("class")) {
        return enriched;
    }
    let Some(mut bytes) = read_compiled_source_bytes(source_path) else { return enriched; };
    let mut visited = BTreeSet::new();
    let mut origin_internal_name = None::<String>;
    for _ in 0..12 {
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        let internal_name = class.this_name().unwrap_or("").to_owned();
        if internal_name.is_empty() || !visited.insert(internal_name.clone()) {
            break;
        }
        let origin = origin_internal_name.get_or_insert_with(|| internal_name.clone()).clone();
        append_compiled_texture_constants(&mut enriched, &class);
        let Some(parent_internal_name) = class.super_name().map(str::to_owned) else { break; };
        if parent_internal_name.is_empty() {
            break;
        }
        let Some(parent_bytes) = read_compiled_parent_class_bytes(
            source_path, &origin, &parent_internal_name
        ) else {
            break;
        };
        bytes = parent_bytes;
    }
    enriched
}

pub(super) fn compiled_texture_string_constants(source_path: &str) -> Vec<String> {
    let Some(mut bytes) = read_compiled_source_bytes(source_path) else { return Vec::new(); };
    let mut visited = BTreeSet::new();
    let mut output = Vec::new();
    let mut origin_internal_name = None::<String>;
    for _ in 0..12 {
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        let internal_name = class.this_name().unwrap_or("").to_owned();
        if internal_name.is_empty() || !visited.insert(internal_name.clone()) { break; }
        let origin = origin_internal_name.get_or_insert_with(|| internal_name.clone()).clone();
        for index in 1..class.constant_pool.len().min(u16::MAX as usize + 1) {
            if let Some(value) = class.string_constant(index as u16) {
                let value = value.to_owned();
                if !value.trim().is_empty() && !output.contains(&value) {
                    output.push(value);
                }
            }
        }
        let Some(parent_internal_name) = class.super_name().map(str::to_owned) else { break; };
        let Some(parent_bytes) = read_compiled_parent_class_bytes(
            source_path, &origin, &parent_internal_name
        ) else { break; };
        bytes = parent_bytes;
    }
    output
}

/// Texture folders that are loaded by direct path (entity skins, armor layers,
/// GUIs, particles) rather than as block/item sprites. A block or item icon must
/// never be linked to one of these just because a name or string literal in its
/// class collides with the file's name (a spawner block mentioning the mob it
/// spawns, a gauntlet item named after a boss entity, ...).
pub(super) fn is_non_sprite_texture_folder(lower_path: &str) -> bool {
    let first = lower_path.trim_start_matches('/').split('/').next().unwrap_or("");
    matches!(first, "entity" | "entities" | "armor" | "models" | "gui" | "particle" | "particles" | "environment")
}

pub(super) fn find_texture_reference_from_compiled_literals(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_compiled_literals_with_policy(
        textures, mod_id, literals, is_block, false
    )
}

pub(super) fn find_item_sprite_reference_from_compiled_literals(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_compiled_literals_with_policy(
        textures, mod_id, literals, is_block, true
    )
}

pub(super) fn find_texture_reference_from_compiled_literals_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    literals: &[String],
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    if !textures.exists { return None; }
    let mut matches = Vec::<(i32, String)>::new();
    for literal in literals {
        let value = literal.trim().replace('\\', "/");
        if value.is_empty() || value.len() > 256 || value.chars().any(char::is_whitespace) {
            continue;
        }
        let lower = value.to_ascii_lowercase();
        if !(lower.contains('/') || lower.contains(':') || lower.ends_with(".png")
            || value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')) {
            continue;
        }
        let basename = value.rsplit('/').next().unwrap_or(&value);
        let basename = basename.rsplit(':').next().unwrap_or(basename);
        let stem = basename.strip_suffix(".png").or_else(|| basename.strip_suffix(".PNG")).unwrap_or(basename);
        let key = compact(stem);
        if key.len() < 3 { continue; }
        let Some(paths) = textures.by_stem.get(&key) else { continue; };
        for path in paths {
            let lower_path = path.to_ascii_lowercase();
            if sprite_only && is_non_sprite_texture_folder(&lower_path) {
                continue;
            }
            let folder_score = if is_block {
                if lower_path.contains("/blocks/") || lower_path.starts_with("blocks/")
                    || lower_path.contains("/block/") || lower_path.starts_with("block/") { 120 }
                else if lower_path.contains("/items/") || lower_path.starts_with("items/")
                    || lower_path.contains("/item/") || lower_path.starts_with("item/") { -40 }
                else if is_non_sprite_texture_folder(&lower_path) { -60 }
                else { 35 }
            } else if lower_path.contains("/items/") || lower_path.starts_with("items/")
                || lower_path.contains("/item/") || lower_path.starts_with("item/") {
                120
            } else if lower_path.contains("/armor/") || lower_path.starts_with("armor/") {
                // General resource resolution must retain the UV-mapped armor
                // material path. Item model generation uses the sprite-only path.
                90
            } else if lower_path.contains("/entity/") || lower_path.contains("/entities/")
                || lower_path.contains("/blocks/") || lower_path.contains("/block/") {
                -60
            } else {
                30
            };
            let reference_filename = basename.to_ascii_lowercase();
            let reference_hint = if lower.contains('/') && lower_path.ends_with(reference_filename.as_str()) { 20 } else { 0 };
            matches.push((folder_score + reference_hint, path.clone()));
        }
    }
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())));
    let (_, path) = matches.into_iter().find(|(score, _)| *score > 0)?;
    let relative = Path::new(&path).with_extension("");
    Some(format!("{mod_id}:{}", relative.to_string_lossy().replace('\\', "/")))
}

pub(super) fn find_block_texture_from_blockstate(
    textures: &TextureIndex,
    mod_id: &str,
    namespace_root: &Path,
    block_id: &str,
) -> Option<String> {
    if !textures.exists {
        return None;
    }
    let state_path = namespace_root.join("blockstates").join(format!("{block_id}.json"));
    let state: Value = serde_json::from_slice(&fs::read(&state_path).ok()?).ok()?;
    let models_root = namespace_root.join("models");
    let mut model_ids = BTreeSet::new();

    fn collect_models(value: &Value, output: &mut BTreeSet<String>) {
        match value {
            Value::Object(map) => {
                if let Some(model) = map.get("model").and_then(Value::as_str) {
                    output.insert(model.to_owned());
                }
                for child in map.values() {
                    collect_models(child, output);
                }
            }
            Value::Array(values) => {
                for child in values {
                    collect_models(child, output);
                }
            }
            _ => {}
        }
    }
    collect_models(&state, &mut model_ids);

    fn model_candidates(models_root: &Path, model_id: &str) -> Vec<PathBuf> {
        let model_path = model_id.split_once(':').map(|(_, path)| path).unwrap_or(model_id);
        let path = Path::new(model_path);
        let mut candidates = Vec::new();
        candidates.push(models_root.join(path).with_extension("json"));
        if path.components().next().and_then(|part| part.as_os_str().to_str()) != Some("block") {
            candidates.push(models_root.join("block").join(path).with_extension("json"));
        }
        candidates.dedup();
        candidates
    }

    fn texture_file(textures: &TextureIndex, value: &str, mod_id: &str) -> Option<String> {
        let (namespace, raw_path) = value.split_once(':').unwrap_or((mod_id, value));
        if !namespace.eq_ignore_ascii_case(mod_id) {
            return None;
        }
        let mut path = raw_path.trim_start_matches('/').to_owned();
        if let Some(rest) = path.strip_prefix("textures/") {
            path = rest.to_owned();
        }
        if !path.to_ascii_lowercase().ends_with(".png") {
            path.push_str(".png");
        }
        textures.by_lower.get(&path.to_ascii_lowercase()).cloned()
    }

    fn resolve_texture_alias<'a>(
        key: &'a str,
        map: &'a serde_json::Map<String, Value>,
        visited: &mut BTreeSet<String>,
    ) -> Option<&'a str> {
        if !visited.insert(key.to_owned()) {
            return None;
        }
        let value = map.get(key)?.as_str()?;
        if let Some(alias) = value.strip_prefix('#') {
            resolve_texture_alias(alias, map, visited)
        } else {
            Some(value)
        }
    }

    fn collect_model_textures(
        textures: &TextureIndex,
        models_root: &Path,
        mod_id: &str,
        model_id: &str,
        visited_models: &mut BTreeSet<String>,
        output: &mut Vec<(i32, String)>,
        depth: usize,
    ) {
        if depth > 12 || !visited_models.insert(model_id.to_owned()) {
            return;
        }
        if model_id.split_once(':')
            .is_some_and(|(namespace, _)| !namespace.eq_ignore_ascii_case(mod_id)) {
            return;
        }
        for model_path in model_candidates(models_root, model_id) {
            let Ok(bytes) = fs::read(&model_path) else { continue; };
            let Ok(model) = serde_json::from_slice::<Value>(&bytes) else { continue; };
            if let Some(texture_map) = model.get("textures").and_then(Value::as_object) {
                for (name, score) in [
                    ("all", 120), ("front", 115), ("side", 110), ("texture", 105),
                    ("top", 100), ("particle", 70), ("bottom", 60),
                ] {
                    let Some(value) = resolve_texture_alias(name, texture_map, &mut BTreeSet::new()) else {
                        continue;
                    };
                    if let Some(path) = texture_file(textures, value, mod_id) {
                        output.push((score, path));
                    }
                }
            }
            if let Some(parent) = model.get("parent").and_then(Value::as_str) {
                if !parent.starts_with("block/") {
                    collect_model_textures(
                        textures, models_root, mod_id, parent, visited_models, output, depth + 1
                    );
                }
            }
            return;
        }
    }

    let mut matches = Vec::<(i32, String)>::new();
    for model_id in model_ids {
        collect_model_textures(
            textures, &models_root, mod_id, &model_id, &mut BTreeSet::new(), &mut matches, 0
        );
    }
    matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let (_, path) = matches.into_iter().next()?;
    let relative = path.strip_suffix(".png").unwrap_or(&path);
    Some(format!("{mod_id}:{relative}"))
}

pub(super) fn find_texture_reference_for_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_for_source_indexed_with_policy(
        textures, mod_id, source_path, source_text, is_block, false
    )
}

pub(super) fn find_item_sprite_reference_for_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_for_source_indexed_with_policy(
        textures, mod_id, source_path, source_text, is_block, true
    )
}

pub(super) fn find_texture_reference_for_source_indexed_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    let enriched = source_with_compiled_texture_references(source_path, source_text);
    if sprite_only {
        find_item_sprite_reference_from_source_indexed(textures, mod_id, &enriched, is_block)
            .or_else(|| find_item_sprite_reference_from_compiled_literals(
                textures, mod_id, &compiled_texture_string_constants(source_path), is_block
            ))
    } else {
        find_texture_reference_from_source_indexed(textures, mod_id, &enriched, is_block)
            .or_else(|| find_texture_reference_from_compiled_literals(
                textures, mod_id, &compiled_texture_string_constants(source_path), is_block
            ))
    }
}

pub(super) fn find_texture_reference_from_source(
    textures_root: &Path,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed(&TextureIndex::build(textures_root), mod_id, source_text, is_block)
}

pub(super) fn find_texture_reference_from_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed_with_policy(
        textures, mod_id, source_text, is_block, false
    )
}

pub(super) fn find_item_sprite_reference_from_source_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
) -> Option<String> {
    find_texture_reference_from_source_indexed_with_policy(
        textures, mod_id, source_text, is_block, true
    )
}

pub(super) fn find_texture_reference_from_source_indexed_with_policy(
    textures: &TextureIndex,
    mod_id: &str,
    source_text: &str,
    is_block: bool,
    sprite_only: bool,
) -> Option<String> {
    if !textures.exists { return None; }
    let files = &textures.by_lower;

    let mut candidates = Vec::<String>::new();
    for reference in texture_references_from_source(source_text, is_block) {
        let (namespace, raw_path) = reference.split_once(':').unwrap_or((mod_id, reference.as_str()));
        // Source namespaces have already been remapped into this target
        // texture directory; resolve the copied path independently of the
        // original ResourceLocation namespace.
        if namespace.eq_ignore_ascii_case("minecraft") { continue; }
        let mut path = raw_path.trim_start_matches('/').to_ascii_lowercase();
        if let Some(index) = path.rfind("textures/") {
            path = path[index + "textures/".len()..].to_owned();
        }
        if path.ends_with(".png") { path.truncate(path.len() - 4); }
        if candidates.iter().any(|candidate| candidate == &path) { continue; }
        if sprite_only && is_non_sprite_texture_folder(&path) {
            let basename = Path::new(&path).file_name().and_then(|value| value.to_str()).unwrap_or("");
            if !basename.is_empty() {
                if is_block {
                    candidates.push(format!("blocks/{basename}"));
                    candidates.push(format!("block/{basename}"));
                } else {
                    candidates.push(format!("items/{basename}"));
                    candidates.push(format!("item/{basename}"));
                }
            }
        } else {
            candidates.push(path.clone());
        }
        if let Some(rest) = path.strip_prefix("items/") { candidates.push(format!("item/{rest}")); }
        if let Some(rest) = path.strip_prefix("item/") { candidates.push(format!("items/{rest}")); }
        if let Some(rest) = path.strip_prefix("blocks/") { candidates.push(format!("block/{rest}")); }
        if let Some(rest) = path.strip_prefix("block/") { candidates.push(format!("blocks/{rest}")); }
        if !path.contains('/') {
            candidates.push(format!("{}s/{path}", if is_block { "block" } else { "item" }));
            candidates.push(format!("{}/{path}", if is_block { "block" } else { "item" }));
        }
    }
    for candidate in candidates {
        if sprite_only && is_non_sprite_texture_folder(&candidate.to_ascii_lowercase()) {
            continue;
        }
        let key = format!("{}.png", candidate.to_ascii_lowercase());
        if let Some(actual) = files.get(&key) {
            let without_extension = actual.strip_suffix(".png").or_else(|| actual.strip_suffix(".PNG")).unwrap_or(actual);
            return Some(format!("{mod_id}:{}", without_extension.to_ascii_lowercase()));
        }
    }
    None
}

pub(super) fn find_texture_reference(textures_root: &Path, mod_id: &str, registry_id: &str, class_name: &str) -> Option<String> {
    find_texture_reference_indexed(&TextureIndex::build(textures_root), mod_id, registry_id, class_name)
}

pub(super) fn texture_lookup_stems(registry_id: &str, class_name: &str) -> BTreeSet<String> {
    let mut wanted = BTreeSet::new();
    let registry_name = registry_id
        .split_once(':')
        .map(|(_, name)| name)
        .unwrap_or(registry_id);
    let registry_stem = compact(registry_name);
    if !registry_stem.is_empty() {
        wanted.insert(registry_stem);
    }

    let normalized_class = class_name.replace('\\', "/");
    let without_extension = normalized_class
        .strip_suffix(".class")
        .unwrap_or(&normalized_class);
    let path_simple = without_extension
        .rsplit('/')
        .next()
        .unwrap_or(without_extension);
    let class_simple = path_simple.rsplit('.').next().unwrap_or(path_simple);
    let class_simple = class_simple
        .rsplit(|ch: char| ch as u32 == 36)
        .next()
        .unwrap_or(class_simple);
    let compact_class = compact(class_simple);
    if !compact_class.is_empty() {
        wanted.insert(compact_class);
    }

    // Legacy Java classes commonly add Item/Block prefixes that are absent
    // from both registry IDs and texture basenames.
    let lower = class_simple.to_ascii_lowercase();
    for prefix in ["itemblock", "blockentity", "tileentity", "item", "block"] {
        if let Some(remainder) = lower.strip_prefix(prefix).filter(|value| !value.is_empty()) {
            let stem = compact(remainder);
            if !stem.is_empty() {
                wanted.insert(stem);
            }
        }
    }
    wanted
}

/// Per-registration icon name captured from `setUnlocalizedName("x")` chains.
pub(super) fn find_explicit_icon_hint(textures: &TextureIndex, mod_id: &str, source_text: &str) -> Option<String> {
    find_icon_hint_preferring(textures, mod_id, source_text, "item/")
}

pub(super) fn find_icon_hint_preferring(textures: &TextureIndex, mod_id: &str, source_text: &str, folder: &str) -> Option<String> {
    let start = source_text.rfind("// @icon:")? + "// @icon:".len();
    let name = source_text[start..].lines().next()?.trim();
    let name = name.strip_prefix("item.").or_else(|| name.strip_prefix("tile.")).unwrap_or(name);
    if name.is_empty() { return None; }
    let paths = textures.by_stem.get(&compact(name))?;
    let path = paths.iter().filter(|p| !is_non_sprite_texture_folder(&p.to_ascii_lowercase()))
        .min_by_key(|p| (!p.to_ascii_lowercase().starts_with(folder), p.len()))?;
    let reference = path.strip_suffix(".png").unwrap_or(path);
    Some(format!("{mod_id}:{reference}"))
}

/// "AmethystBody" -> "Amethyst Chestplate", "MothScaleLegs" -> "Moth Scale Leggings".
pub(super) fn armor_piece_display_name(class_name: &str) -> String {
    let mut words = Vec::<String>::new();
    let mut current = String::new();
    for ch in class_name.chars() {
        if ch.is_ascii_uppercase() && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() { words.push(current); }
    for word in &mut words {
        match word.as_str() {
            "Body" | "Chest" => *word = "Chestplate".to_owned(),
            "Legs" => *word = "Leggings".to_owned(),
            _ => {}
        }
    }
    words.join(" ")
}

pub(super) fn find_texture_reference_indexed(
    textures: &TextureIndex,
    mod_id: &str,
    registry_id: &str,
    class_name: &str,
) -> Option<String> {
    if !textures.exists {
        return None;
    }

    let wanted = texture_lookup_stems(registry_id, class_name);
    let registry_name = registry_id
        .split_once(':')
        .map(|(_, name)| name)
        .unwrap_or(registry_id);
    let registry_stem = compact(registry_name);
    let mut candidates = Vec::<(i32, &String)>::new();

    // Exact registry/class matches always beat heuristic variants.
    for stem in &wanted {
        if let Some(paths) = textures.by_stem.get(stem) {
            for path in paths {
                let lower_path = path.to_ascii_lowercase();
                // Do not fall back to direct-path resources when generating atlas sprites.
                if is_non_sprite_texture_folder(&lower_path) {
                    continue;
                }
                let candidate_stem = compact(
                    Path::new(path.as_str())
                        .file_stem()
                        .and_then(|value| value.to_str())
                        .unwrap_or(""),
                );
                let exact_score = if candidate_stem == registry_stem { 1200 } else { 1100 };
                candidates.push((exact_score, path));
            }
        }
    }

    // Legacy block assets often name a single face rather than the registry
    // itself (for example, <block>_front.png). Recover only recognizable face
    // and state suffixes to avoid linking unrelated similarly-prefixed files.
    const TEXTURE_VARIANT_SUFFIXES: &[&str] = &[
        "front", "back", "side", "top", "bottom", "topbottom",
        "north", "south", "east", "west", "active", "inactive",
        "on", "off", "lit", "unlit",
    ];
    for (texture_stem, paths) in &textures.by_stem {
        let Some(base) = wanted.iter().filter(|base| base.len() >= 6)
            .filter(|base| texture_stem.starts_with(base.as_str()))
            .max_by_key(|base| base.len()) else { continue; };
        let suffix = &texture_stem[base.len()..];
        let Some(variant_rank) = TEXTURE_VARIANT_SUFFIXES.iter()
            .position(|variant| suffix.starts_with(variant)) else { continue; };
        for path in paths {
            let lower_path = path.to_ascii_lowercase();
            if is_non_sprite_texture_folder(&lower_path) {
                continue;
            }
            let block_folder = lower_path.contains("/blocks/") || lower_path.starts_with("blocks/")
                || lower_path.contains("/block/") || lower_path.starts_with("block/");
            let item_folder = lower_path.contains("/items/") || lower_path.starts_with("items/")
                || lower_path.contains("/item/") || lower_path.starts_with("item/");
            let folder_score = if block_folder { 25 } else if item_folder { -10 }
                else if is_non_sprite_texture_folder(&lower_path) { -300 } else { 0 };
            let score = 600 - variant_rank as i32 + folder_score + base.len().min(20) as i32;
            candidates.push((score, path));
        }
    }

    candidates.sort_by(|(score_a, path_a), (score_b, path_b)| {
        score_b.cmp(score_a).then_with(|| path_a.to_ascii_lowercase().cmp(&path_b.to_ascii_lowercase()))
    });
    let path = candidates.first()?.1;
    let relative = Path::new(path.as_str()).with_extension("");
    Some(format!(
        "{mod_id}:{}",
        relative.to_string_lossy().replace('\\', "/")
    ))
}

