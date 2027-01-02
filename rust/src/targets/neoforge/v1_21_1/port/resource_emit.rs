//! NeoForge 1.21.1 resource, model, and block-data writers.
//!
//! Source texture lookup and normalized block/item records are supplied by the
//! parent port pipeline; this module owns writes into the target resource tree.

use super::*;

pub(super) fn write_missing_entity_texture(resources_root: &Path, mod_id: &str) -> Result<Vec<String>> {
    const PNG: &[u8] = &[
        137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,16,0,0,0,16,8,6,0,0,0,31,243,255,97,
        0,0,0,39,73,68,65,84,120,218,99,248,207,240,255,63,50,22,16,16,64,193,132,228,25,134,129,
        1,164,106,64,151,31,14,6,140,166,131,209,116,0,196,0,0,148,22,31,144,162,242,70,0,0,0,
        0,73,69,78,68,174,66,96,130,
    ];
    let path = resources_root.join("assets").join(mod_id).join("textures/entity/missing.png");
    if !path.is_file() {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, PNG)?;
    }
    Ok(vec![relative_to(resources_root, &path)])
}

pub(super) fn item_sprite_texture_references(
    textures: &TextureIndex,
    mod_id: &str,
    source_path: &str,
    source_text: &str,
) -> Vec<String> {
    if !textures.exists { return Vec::new(); }
    let enriched = source_with_compiled_texture_references(source_path, source_text);
    let mut references = texture_references_from_source(&enriched, false);
    references.extend(compiled_texture_string_constants(source_path));
    let mut resolved = Vec::<String>::new();
    for reference in references {
        let (namespace, raw) = reference.split_once(':').unwrap_or((mod_id, reference.as_str()));
        if namespace.eq_ignore_ascii_case("minecraft") { continue; }
        let mut path = raw.trim().replace('\\', "/").to_ascii_lowercase();
        if let Some(index) = path.rfind("textures/") {
            path = path[index + "textures/".len()..].to_owned();
        }
        if path.ends_with(".png") { path.truncate(path.len() - 4); }
        let mut candidates = vec![path.clone()];
        if let Some(rest) = path.strip_prefix("items/") { candidates.push(format!("item/{rest}")); }
        if let Some(rest) = path.strip_prefix("item/") { candidates.push(format!("items/{rest}")); }
        if !path.contains('/') {
            candidates.push(format!("items/{path}"));
            candidates.push(format!("item/{path}"));
        }
        for candidate in candidates {
            let key = format!("{candidate}.png").to_ascii_lowercase();
            let Some(actual) = textures.by_lower.get(&key) else { continue; };
            let lower = actual.to_ascii_lowercase();
            if !(lower.starts_with("items/") || lower.starts_with("item/")) { continue; }
            let relative = actual.strip_suffix(".png").or_else(|| actual.strip_suffix(".PNG")).unwrap_or(actual);
            let value = format!("{mod_id}:{}", relative.replace('\\', "/"));
            if !resolved.iter().any(|existing| existing.eq_ignore_ascii_case(&value)) {
                resolved.push(value);
            }
            break;
        }
    }
    resolved
}

fn mode_item_texture_exists(
    resources_root: &Path,
    mod_id: &str,
    textures: &TextureIndex,
    texture: &str,
) -> bool {
    let texture = texture.trim();
    if texture.is_empty() || texture.starts_with('#') {
        return true;
    }
    let (namespace, path) = texture.split_once(':').unwrap_or((mod_id, texture));
    if namespace == "minecraft" {
        return true;
    }
    let relative = if path.to_ascii_lowercase().ends_with(".png") {
        path.to_owned()
    } else {
        format!("{path}.png")
    };
    if namespace == mod_id {
        return textures.by_lower.contains_key(&relative.to_ascii_lowercase());
    }
    resources_root
        .join("assets")
        .join(namespace)
        .join("textures")
        .join(relative)
        .is_file()
}


fn mode_override_layer0_texture(
    resources_root: &Path,
    mod_id: &str,
    textures: &TextureIndex,
    model_id: &str,
) -> Option<String> {
    let (namespace, model_path) = model_id.split_once(':').unwrap_or((mod_id, model_id));
    if namespace == "minecraft"
        || Path::new(model_path).components().any(|component| {
            matches!(component, std::path::Component::ParentDir)
        })
    {
        return None;
    }
    let model_file = resources_root.join("assets").join(namespace)
        .join("models").join(format!("{model_path}.json"));
    let texture = flat_block_model_texture(resources_root, &model_file, &["layer0"])?;
    let texture_namespace = texture.split_once(':')
        .map(|(namespace, _)| namespace)
        .unwrap_or(mod_id);
    // Vanilla layer0 values are valid references, but they are not copied
    // default sprites for this mod's item. Keep the available override model
    // itself as the fallback rather than flattening the vanilla texture.
    (texture_namespace != "minecraft"
        && mode_item_texture_exists(resources_root, mod_id, textures, &texture))
        .then_some(texture)
}

pub(super) fn write_one_mode_item_model(
    resources_root: &Path,
    namespace_root: &Path,
    textures: &TextureIndex,
    mod_id: &str,
    id: &str,
    class_name: &str,
    source_path: &str,
    source_text: &str,
    parent: &str,
    mode_count: usize,
    written: &mut Vec<String>,
) -> Result<()> {
    let model_path = namespace_root.join(format!("models/item/{id}.json"));
    if !model_path.is_file() { return Ok(()); }
    let mut model = serde_json::from_slice::<Value>(&fs::read(&model_path)?)?;
    let mut overrides = model.get("overrides").and_then(Value::as_array).cloned().unwrap_or_default();

    // Legacy mods often registered their own item-property names (for example
    // lostinfinity:mode or lostinfinity:cloaking). Those properties do not
    // exist in 1.21.1. Preserve the original override model instead of replacing
    // it with a flat texture-only model, and drive the same override through
    // the modern custom_model_data component written by the recovered ability.
    let mut legacy_predicate_counts = BTreeMap::<String, i64>::new();
    let mut legacy_override_models = Vec::<String>::new();
    for entry in &mut overrides {
        let first_model = entry.get("model").and_then(Value::as_str).map(str::to_owned);
        let Some(predicate) = entry.get_mut("predicate").and_then(Value::as_object_mut) else {
            continue;
        };
        let legacy_keys = predicate.keys()
            .filter(|key| key.contains(':') && !key.starts_with("minecraft:"))
            .cloned().collect::<Vec<_>>();
        // The pre-pass rewrites source properties to CMD before this writer.
        // Retain those alternate models as fallback candidates, but do not
        // capture unrelated vanilla predicates such as minecraft:pull.
        if predicate.contains_key("custom_model_data") || !legacy_keys.is_empty() {
            if let Some(model_id) = first_model {
                legacy_override_models.push(model_id);
            }
        }
        if legacy_keys.is_empty() { continue; }
        for key in legacy_keys {
            predicate.remove(&key);
            if !predicate.contains_key("custom_model_data") {
                let value = legacy_predicate_counts.entry(key).or_default();
                *value += 1;
                predicate.insert("custom_model_data".to_owned(), json!(*value));
            }
        }
    }

    let mut changed = false;
    let root_texture = model.get("textures").and_then(|value| value.get("layer0"))
        .and_then(Value::as_str).filter(|value| !value.trim().is_empty()).map(str::to_owned);
    let root_texture_exists = root_texture.as_deref().is_some_and(|texture| {
        mode_item_texture_exists(resources_root, mod_id, textures, texture)
    });
    // Legacy element models keep their UV atlas in a named texture slot
    // (commonly "0"), not layer0. They are real 3D geometry and must never be
    // repaired by the flat-sprite fallback below.
    let has_element_geometry = model.get("elements")
        .and_then(Value::as_array)
        .is_some_and(|elements| !elements.is_empty());

    // The resource pre-pass may already have rewritten legacy property
    // predicates (for example lostinfinity:empty) to custom_model_data before
    // this writer runs. Recognize both untouched legacy keys and normalized
    // CMD overrides when recovering the model's default state.
    let has_model_state_overrides = !legacy_predicate_counts.is_empty()
        || overrides.iter().any(|entry| {
            entry.get("predicate").and_then(Value::as_object)
                .is_some_and(|predicate| predicate.contains_key("custom_model_data"))
        });

    // Mode overrides are not necessarily present on stacks in chests or in the
    // creative menu: the inventory synchronizer only updates player inventory
    // stacks. A stack without its CMD gets state zero, so its root model must
    // have a usable default texture regardless of whether the pre-pass already
    // translated the original legacy property predicate.
    if has_model_state_overrides && !root_texture_exists && !has_element_geometry {
        // A legacy item-property override describes an alternate state, not the
        // default icon. ISwitchModels properties return zero for ordinary stacks,
        // so a root model without its own texture disappears until a thrown/empty
        // state selects one of the alternate (often greyed-out) models. Recover the
        // actual item sprite first and keep the original normal item parent.
        let default_sprite = find_item_sprite_reference_for_source_indexed(
            textures, mod_id, source_path, source_text, false
        ).or_else(|| find_texture_reference_indexed(textures, mod_id, id, class_name))
            // This is a fallback for a mod-owned default icon, not a general
            // model guess. Do not let an unresolved/vanilla candidate suppress
            // an available source override model (Dawn/Dusk and empty states).
            .filter(|texture| {
                let namespace = texture.split_once(':')
                    .map(|(namespace, _)| namespace)
                    .unwrap_or(mod_id);
                namespace.eq_ignore_ascii_case(mod_id)
                    && mode_item_texture_exists(resources_root, mod_id, textures, texture)
            });
        if let Some(texture) = default_sprite {
            if model.get("parent").and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty() || value == "minecraft:builtin/entity")
            {
                model["parent"] = json!(parent);
            }
            let texture_map = model["textures"].as_object_mut();
            if let Some(texture_map) = texture_map {
                texture_map.insert("layer0".to_owned(), json!(texture));
            } else {
                model["textures"] = json!({ "layer0": texture });
            }
            changed = true;
        } else {
            // No default sprite could be identified. Keep the previous safe
            // fallback so an available override model still renders in menus.
            let override_model_exists = |model_id: &str| {
                let (namespace, path) = model_id.split_once(':').unwrap_or((mod_id, model_id));
                if namespace == "minecraft" {
                    return true;
                }
                resources_root.join("assets").join(namespace).join("models")
                    .join(format!("{path}.json")).is_file()
            };
            let first_available_model = legacy_override_models.iter()
                .find(|model_id| override_model_exists(model_id));
            let first_available_texture = legacy_override_models.iter()
                .find_map(|model_id| {
                    override_model_exists(model_id)
                        .then(|| mode_override_layer0_texture(
                            resources_root, mod_id, textures, model_id
                        ))
                        .flatten()
                });
            if let Some(texture) = first_available_texture {
                // Some legacy state models inherit from this root item model.
                // Pointing the root at one of those variants creates a parent
                // cycle (root -> variant -> root) and leaves Dawn/Dusk blank.
                // Recover the variant's real, copied flat sprite instead,
                // keeping the root on the normal item parent.
                if model.get("parent").and_then(Value::as_str)
                    .is_none_or(|value| value.trim().is_empty() || value == "minecraft:builtin/entity")
                {
                    model["parent"] = json!(parent);
                }
                if let Some(texture_map) = model.get_mut("textures").and_then(Value::as_object_mut) {
                    texture_map.insert("layer0".to_owned(), json!(texture));
                } else {
                    model["textures"] = json!({ "layer0": texture });
                }
                changed = true;
            } else if let Some(model_id) = first_available_model {
                // Preserve the pre-existing last-resort behavior for incomplete
                // source models whose alternate model has no local flat sprite.
                // This path is intentionally not used for element-based 3D roots.
                model["parent"] = json!(model_id);
                if let Some(texture_map) = model.get_mut("textures").and_then(Value::as_object_mut) {
                    texture_map.remove("layer0");
                }
                changed = true;
            }
        }
    }

    // Source-backed mode switches may only change a texture and ship no
    // legacy override model. When no root texture exists, the first recovered
    // sprite is the default (mode zero); later sprites become CMD overrides.
    if legacy_predicate_counts.is_empty() && mode_count >= 2 {
        let references = item_sprite_texture_references(textures, mod_id, source_path, source_text);
        let base_texture = root_texture.clone().or_else(|| references.first().cloned());
        if root_texture.is_none() {
            if let Some(texture) = base_texture.as_ref() {
                let texture_map = model["textures"].as_object_mut();
                if let Some(texture_map) = texture_map {
                    texture_map.insert("layer0".to_owned(), json!(texture));
                } else {
                    model["textures"] = json!({ "layer0": texture });
                }
                changed = true;
            }
        }
        let mut alternate = Vec::<String>::new();
        for reference in references {
            if base_texture.as_deref().is_some_and(|base| base.eq_ignore_ascii_case(&reference)) { continue; }
            if !alternate.iter().any(|existing| existing.eq_ignore_ascii_case(&reference)) {
                alternate.push(reference);
            }
        }
        for (index, texture) in alternate.into_iter().take(mode_count.saturating_sub(1)).enumerate() {
            let custom_model_data = (index + 1) as i64;
            let variant_id = format!("{id}_mode_{custom_model_data}");
            let variant_path = namespace_root.join(format!("models/item/{variant_id}.json"));
            write_json_file(&variant_path, &json!({
                "parent": parent,
                "textures": { "layer0": texture }
            }))?;
            written.push(relative_to(resources_root, &variant_path));
            let exists = overrides.iter().any(|entry| {
                entry.get("predicate").and_then(|value| value.get("custom_model_data"))
                    .and_then(Value::as_i64) == Some(custom_model_data)
            });
            if !exists {
                overrides.push(json!({
                    "predicate": { "custom_model_data": custom_model_data },
                    "model": format!("{mod_id}:item/{variant_id}")
                }));
            }
        }
    }

    if !overrides.is_empty() {
        if !has_element_geometry
            && model.get("parent").and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty())
        {
            model["parent"] = json!(parent);
            changed = true;
        }
        model["overrides"] = Value::Array(overrides);
        changed = true;
    }
    if changed {
        write_json_file(&model_path, &model)?;
        written.push(relative_to(resources_root, &model_path));
    }
    Ok(())
}

pub(super) fn write_mode_item_model_variants(
    resources_root: &Path,
    mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    mode_variants: &BTreeMap<String, usize>,
) -> Result<Vec<String>> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let textures = TextureIndex::build(&namespace_root.join("textures"));
    let mut written = Vec::new();
    for item in items {
        let count = mode_variants.get(&normalized_id(&item.id)).copied().unwrap_or(1);
        write_one_mode_item_model(resources_root, &namespace_root, &textures, mod_id,
            &item.id, &item.class_name, &item.source_path, &item.source_text, "minecraft:item/generated",
            count, &mut written)?;
    }
    for tool in tools {
        let count = mode_variants.get(&normalized_id(&tool.id)).copied().unwrap_or(1);
        let parent = match tool.kind.as_str() {
            "Bow" => "minecraft:item/bow",
            "Fishing Rod" => "minecraft:item/handheld_rod",
            "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Shears" => "minecraft:item/handheld",
            _ => "minecraft:item/generated",
        };
        write_one_mode_item_model(resources_root, &namespace_root, &textures, mod_id,
            &tool.id, &tool.class_name, &tool.source_path, &tool.source_text, parent, count, &mut written)?;
    }
    written.sort();
    written.dedup();
    Ok(written)
}

/// Armor pieces have no registry display-name entry from bytecode alone; take the
/// `addNameForObject(Field, "en_US", "Name")` text from the sources instead of the
/// texture-derived fallback.
pub(super) fn apply_source_armor_names(
    roots: &[PathBuf], source_mod_id: &str, resources_root: &Path, mod_id: &str, armors: &[ArmorSetRecord],
) {
    let lang = resources_root.join("assets").join(mod_id).join("lang/en_us.json");
    let Ok(bytes) = fs::read(&lang) else { return; };
    let Some(mut map) = serde_json::from_slice::<Value>(&bytes).ok().and_then(|v| v.as_object().cloned()) else { return; };
    let field_map = crate::targets::mcreator::recipes::source_field_registered_names(roots, source_mod_id);
    let catalog = crate::localization::LocalizationCatalog::load(roots, &field_map);
    let mut changed = false;
    for armor in armors {
        for piece in &armor.pieces {
            let Some(name) = catalog.exact_name(&piece.id) else { continue; };
            let key = format!("item.{mod_id}.{}", piece.id);
            if map.get(&key).and_then(Value::as_str) != Some(name.as_str()) {
                map.insert(key, json!(name));
                changed = true;
            }
        }
    }
    if changed {
        if let Ok(text) = serde_json::to_string_pretty(&Value::Object(map)) { let _ = fs::write(&lang, text); }
    }
}

pub(super) fn write_native_resources(
    resources_root: &Path,
    mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    fluids: &[NativeFluidSource],
) -> Result<Vec<String>> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let textures_root = namespace_root.join("textures");
    let texture_index = TextureIndex::build(&textures_root);
    let mut written = Vec::new();

    let lang = namespace_root.join("lang/en_us.json");
    if let Some(parent) = lang.parent() { fs::create_dir_all(parent)?; }
    let mut localization = if lang.is_file() {
        serde_json::from_slice::<Value>(&fs::read(&lang)?).ok()
            .and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else { Map::new() };

    for item in items {
        let key = format!("item.{mod_id}.{}", item.id);
        localize_generated_entry(&mut localization, key, mod_id, "item", &item.id, &item.source_text);
        let model_path = namespace_root.join(format!("models/item/{}.json", item.id));
        if !model_path.exists() {
            let texture = find_explicit_icon_hint(&texture_index, mod_id, &item.source_text)
                .or_else(|| find_item_sprite_reference_for_source_indexed(
                    &texture_index, mod_id, &item.source_path, &item.source_text, false
                )).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &item.id, &item.class_name))
                .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
            write_json_file(&model_path, &json!({
                "parent": "minecraft:item/generated",
                "textures": {"layer0": texture}
            }))?;
            written.push(relative_to(resources_root, &model_path));
        }
    }

    for tool in tools {
        let key = format!("item.{mod_id}.{}", tool.id);
        localize_generated_entry(&mut localization, key, mod_id, "item", &tool.id, &tool.source_text);
        let model_path = namespace_root.join(format!("models/item/{}.json", tool.id));
        if !model_path.exists() {
            let texture = find_explicit_icon_hint(&texture_index, mod_id, &tool.source_text).or_else(|| find_item_sprite_reference_for_source_indexed(
                &texture_index, mod_id, &tool.source_path, &tool.source_text, false
            )).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &tool.id, &tool.class_name))
                .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
            let parent = match tool.kind.as_str() {
                "Bow" => "minecraft:item/bow",
                "Fishing Rod" => "minecraft:item/handheld_rod",
                "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" | "Shears" => "minecraft:item/handheld",
                _ => "minecraft:item/generated",
            };
            write_json_file(&model_path, &json!({
                "parent": parent,
                "textures": {"layer0": texture}
            }))?;
            written.push(relative_to(resources_root, &model_path));
        }
    }

    for block in blocks {
        let key = format!("block.{mod_id}.{}", block.id);
        if block.properties.get("generated_deepslate_ore").and_then(Value::as_bool) == Some(true) {
            // Generated deepslate ores read "Deepslate <ore name>", like the vanilla ones.
            let base = block.id.strip_suffix("_deepslate").unwrap_or(&block.id);
            let base_name = localization.get(&format!("block.{mod_id}.{base}")).and_then(Value::as_str).map(str::to_owned)
                .unwrap_or_else(|| fallback_display_name(mod_id, base));
            let plain = base_name.trim().trim_end_matches("Deepslate").trim();
            let name = if plain.to_ascii_lowercase().starts_with("deepslate ") { plain.to_owned() } else { format!("Deepslate {plain}") };
            localization.insert(key, json!(name));
        } else {
            localize_generated_entry(&mut localization, key, mod_id, "block", &block.id, &block.source_text);
        }

        let block_model = namespace_root.join(format!("models/block/{}.json", block.id));
        let block_state = namespace_root.join(format!("blockstates/{}.json", block.id));
        // Use the real copied blockstate/model resources for registered blocks.
        // A block's source_path points at Java or bytecode, not at its JSON model.
        // When a blockstate exists but cannot be resolved, preserve an obvious
        // missing-texture marker instead of guessing from unrelated class literals.
        let texture = if block_state.is_file() {
            find_block_texture_from_blockstate(&texture_index, mod_id, &namespace_root, &block.id)
                .unwrap_or_else(|| "minecraft:missingno".to_owned())
        } else {
            find_icon_hint_preferring(&texture_index, mod_id, &block.source_text, "block/").or_else(|| find_item_sprite_reference_for_source_indexed(
                &texture_index, mod_id, &block.source_path, &block.source_text, true
            )).or_else(|| find_texture_reference_indexed(
                &texture_index, mod_id, &block.id, &block.class_name
            )).unwrap_or_else(|| "minecraft:missingno".to_owned())
        };

        match block.shape.as_str() {
            "slab" => {
                if !block_state.exists() {
                    let mut variants = Map::new();
                    variants.insert("type=bottom".to_owned(), json!({"model":format!("{mod_id}:block/{}", block.id)}));
                    variants.insert("type=top".to_owned(), json!({"model":format!("{mod_id}:block/{}_top", block.id)}));
                    variants.insert("type=double".to_owned(), json!({"model":format!("{mod_id}:block/{}_double", block.id)}));
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                let models = [
                    (block_model.clone(), json!({"parent":"minecraft:block/slab","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_top.json", block.id)), json!({"parent":"minecraft:block/slab_top","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_double.json", block.id)), json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}})),
                ];
                for (path, model) in models {
                    if !path.exists() {
                        write_json_file(&path, &model)?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "stairs" => {
                let mut variants = Map::new();
                for facing in ["east", "west", "south", "north"] {
                    let y = match facing { "east" => 0, "south" => 90, "west" => 180, _ => 270 };
                    for half in ["bottom", "top"] {
                        let x = if half == "top" { 180 } else { 0 };
                        for shape in ["straight", "inner_left", "inner_right", "outer_left", "outer_right"] {
                            let suffix = match shape {
                                "inner_left" | "inner_right" => "_inner",
                                "outer_left" | "outer_right" => "_outer",
                                _ => "",
                            };
                            let model = format!("{mod_id}:block/{}{suffix}", block.id);
                            let key = format!("facing={facing},half={half},shape={shape}");
                            variants.insert(key, json!({"model":model,"x":x,"y":y,"uvlock":true}));
                        }
                    }
                }
                if !block_state.exists() {
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                let base_textures = json!({"bottom":texture,"top":texture,"side":texture});
                let models = [
                    (block_model.clone(), json!({"parent":"minecraft:block/stairs","textures":base_textures})),
                    (namespace_root.join(format!("models/block/{}_inner.json", block.id)), json!({"parent":"minecraft:block/inner_stairs","textures":{"bottom":texture,"top":texture,"side":texture}})),
                    (namespace_root.join(format!("models/block/{}_outer.json", block.id)), json!({"parent":"minecraft:block/outer_stairs","textures":{"bottom":texture,"top":texture,"side":texture}})),
                ];
                for (path, model) in models {
                    if !path.exists() {
                        write_json_file(&path, &model)?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "pillar" => {
                if !block_state.exists() {
                    let model = format!("{mod_id}:block/{}", block.id);
                    write_json_file(&block_state, &json!({"variants":{
                        "axis=x":{"model":model,"x":90,"y":90},
                        "axis=y":{"model":model},
                        "axis=z":{"model":model,"x":90}
                    }}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    write_json_file(&block_model, &json!({
                        "parent":"minecraft:block/cube_column",
                        "textures":{"side":texture,"end":texture}
                    }))?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            "fence" => {
                if !block_state.exists() {
                    let post = format!("{mod_id}:block/{}_post", block.id);
                    let side = format!("{mod_id}:block/{}_side", block.id);
                    let mut multipart = vec![json!({"apply":{"model":post}})];
                    for (direction, rotation) in [("north",0),("east",90),("south",180),("west",270)] {
                        let mut when = Map::new();
                        when.insert(direction.to_owned(), json!("true"));
                        multipart.push(json!({
                            "when":Value::Object(when),
                            "apply":{"model":side,"y":rotation,"uvlock":true}
                        }));
                    }
                    write_json_file(&block_state, &json!({"multipart":multipart}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                for (suffix,parent) in [("_post","minecraft:block/fence_post"),("_side","minecraft:block/fence_side")] {
                    let path = namespace_root.join(format!("models/block/{}{suffix}.json", block.id));
                    if !path.exists() {
                        write_json_file(&path, &json!({"parent":parent,"textures":{"texture":texture}}))?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "wall" => {
                if !block_state.exists() {
                    let post = format!("{mod_id}:block/{}_post", block.id);
                    let side = format!("{mod_id}:block/{}_side", block.id);
                    let side_tall = format!("{mod_id}:block/{}_side_tall", block.id);
                    let mut multipart = vec![json!({"when":{"up":"true"},"apply":{"model":post}})];
                    for direction in ["north","east","south","west"] {
                        let mut low_when = Map::new();
                        low_when.insert(direction.to_owned(), json!("low"));
                        multipart.push(json!({"when":Value::Object(low_when),"apply":{"model":side}}));
                        let mut tall_when = Map::new();
                        tall_when.insert(direction.to_owned(), json!("tall"));
                        multipart.push(json!({"when":Value::Object(tall_when),"apply":{"model":side_tall}}));
                    }
                    write_json_file(&block_state, &json!({"multipart":multipart}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                for (suffix,parent) in [
                    ("_post","minecraft:block/wall_post"),
                    ("_side","minecraft:block/wall_side"),
                    ("_side_tall","minecraft:block/wall_side_tall")
                ] {
                    let path = namespace_root.join(format!("models/block/{}{suffix}.json", block.id));
                    if !path.exists() {
                        write_json_file(&path, &json!({"parent":parent,"textures":{"wall":texture}}))?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
            }
            "crop" if crop_stage_textures(&texture_index, mod_id, block).len() >= 2 => {
                // Legacy crops registerIcon("mod:prefix_" + i) per growth stage; map ages onto them.
                let stages = crop_stage_textures(&texture_index, mod_id, block);
                let count = stages.len();
                let mut variants = Map::new();
                for age in 0..=7usize {
                    let stage = if age == 7 { count - 1 } else { (age * count / 8).min(count - 2) };
                    variants.insert(
                        format!("age={age}"),
                        json!({"model":format!("{mod_id}:block/{}_stage{stage}", block.id)}),
                    );
                }
                write_json_file(&block_state, &json!({"variants":variants}))?;
                written.push(relative_to(resources_root, &block_state));
                for (index, stage_texture) in stages.iter().enumerate() {
                    let path = namespace_root.join(format!("models/block/{}_stage{index}.json", block.id));
                    write_json_file(&path, &json!({
                        "parent":"minecraft:block/crop",
                        "render_type":"minecraft:cutout",
                        "textures":{"crop":stage_texture}
                    }))?;
                    written.push(relative_to(resources_root, &path));
                }
                write_json_file(&block_model, &json!({
                    "parent":"minecraft:block/crop",
                    "render_type":"minecraft:cutout",
                    "textures":{"crop":stages[count - 1]}
                }))?;
                written.push(relative_to(resources_root, &block_model));
            }
            "crop" => {
                if !block_state.exists() {
                    let mut variants = Map::new();
                    for age in 0..=7 {
                        variants.insert(
                            format!("age={age}"),
                            json!({"model":format!("{mod_id}:block/{}", block.id)}),
                        );
                    }
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    write_json_file(&block_model, &json!({
                        "parent":"minecraft:block/crop",
                        "textures":{"crop":texture}
                    }))?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            "cake" => {
                let prefix = super::cake_block::texture_prefix(block);
                let legacy_dir = textures_root.join("blocks");
                let block_dir = textures_root.join("block");
                fs::create_dir_all(&block_dir)?;
                for part in ["top", "bottom", "side", "inner"] {
                    let from = legacy_dir.join(format!("{prefix}_{part}.png"));
                    let to = block_dir.join(format!("{prefix}_{part}.png"));
                    if from.is_file() && !to.exists() {
                        fs::copy(&from, &to)?;
                        written.push(relative_to(resources_root, &to));
                    }
                }
                let face = |part: &str| format!("{mod_id}:block/{prefix}_{part}");
                let textures = json!({
                    "particle": face("side"), "bottom": face("bottom"), "top": face("top"),
                    "side": face("side"), "inside": face("inner")
                });
                let mut variants = Map::new();
                for bites in 0..6 {
                    let model = if bites == 0 { format!("{mod_id}:block/{}", block.id) } else { format!("{mod_id}:block/{}_slice{bites}", block.id) };
                    variants.insert(format!("bites={bites}"), json!({"model":model}));
                    let (path, parent) = if bites == 0 {
                        (block_model.clone(), "minecraft:block/cake_uneaten".to_owned())
                    } else {
                        (namespace_root.join(format!("models/block/{}_slice{bites}.json", block.id)), format!("minecraft:block/cake_slice{bites}"))
                    };
                    let _ = parent;
                    // Explicit 14x4 legacy-sized slice (matches the collision shape) instead of the vanilla 14x8 cake.
                    let x0 = 1.0 + bites as f64 * 2.0;
                    let face = |uv: [f64; 4], tex: &str, cull: &str| json!({"uv":uv,"texture":tex,"cullface":cull});
                    let model = json!({
                        "textures": textures,
                        "render_type": "minecraft:cutout",
                        "elements": [{
                            "from": [x0, 0, 1], "to": [15, 4, 15],
                            "faces": {
                                "down": face([x0, 1.0, 15.0, 15.0], "#bottom", "down"),
                                "up": face([x0, 1.0, 15.0, 15.0], "#top", "up"),
                                "north": {"uv":[1.0, 12.0, 15.0 - (x0 - 1.0), 16.0], "texture":"#side"},
                                "south": {"uv":[x0, 12.0, 15.0, 16.0], "texture":"#side"},
                                "west": if bites == 0 { json!({"uv":[1.0, 12.0, 15.0, 16.0], "texture":"#side"}) } else { json!({"uv":[1.0, 12.0, 15.0, 16.0], "texture":"#inside"}) },
                                "east": {"uv":[1.0, 12.0, 15.0, 16.0], "texture":"#side"}
                            }
                        }]
                    });
                    write_json_file(&path, &model)?;
                    written.push(relative_to(resources_root, &path));
                }
                write_json_file(&block_state, &json!({"variants":variants}))?;
                written.push(relative_to(resources_root, &block_state));
            }
            "torch" => {
                let wall_model = format!("{}_wall", block.id);
                if !block_state.exists() {
                    let standing = format!("{mod_id}:block/{}", block.id);
                    let wall = format!("{mod_id}:block/{wall_model}");
                    write_json_file(&block_state, &json!({"variants":{
                        "facing=up":{"model":standing},
                        "facing=east":{"model":wall},
                        "facing=south":{"model":wall,"y":90},
                        "facing=west":{"model":wall,"y":180},
                        "facing=north":{"model":wall,"y":270}
                    }}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                for (name, parent) in [(block.id.clone(), "minecraft:block/template_torch"), (wall_model, "minecraft:block/template_torch_wall")] {
                    let path = namespace_root.join(format!("models/block/{name}.json"));
                    if !path.exists() {
                        write_json_file(&path, &json!({"parent":parent,"textures":{"torch":texture},"render_type":"minecraft:cutout"}))?;
                        written.push(relative_to(resources_root, &path));
                    }
                }
                let item_model = namespace_root.join(format!("models/item/{}.json", block.id));
                if !item_model.exists() {
                    write_json_file(&item_model, &json!({"parent":"minecraft:item/generated","textures":{"layer0":texture}}))?;
                    written.push(relative_to(resources_root, &item_model));
                }
            }
            "directional" | "horizontal_directional" => {
                if !block_state.exists() {
                    let model = format!("{mod_id}:block/{}", block.id);
                    let mut variants = Map::new();
                    let entries: &[(&str,i64,i64)] = if block.shape == "directional" {
                        &[("down",90,0),("up",270,0),("north",0,0),("south",0,180),("west",0,270),("east",0,90)]
                    } else {
                        &[("north",0,0),("south",0,180),("west",0,270),("east",0,90)]
                    };
                    for (facing,x,y) in entries {
                        variants.insert(
                            format!("facing={facing}"),
                            json!({"model":model,"x":x,"y":y,"uvlock":true}),
                        );
                    }
                    write_json_file(&block_state, &json!({"variants":variants}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    let mut model = json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}});
                    if let Some(kind) = block.properties.get("legacy_render_type") { model["render_type"] = kind.clone(); }
                    write_json_file(&block_model, &model)?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
            _ => {
                if !block_state.exists() {
                    write_json_file(&block_state, &json!({"variants":{"":{"model":format!("{mod_id}:block/{}", block.id)}}}))?;
                    written.push(relative_to(resources_root, &block_state));
                }
                if !block_model.exists() {
                    let mut model = if block.plant_like || block.shape == "cross" {
                        json!({"parent":"minecraft:block/cross","textures":{"cross":texture},"render_type":"minecraft:cutout"})
                    } else {
                        json!({"parent":"minecraft:block/cube_all","textures":{"all":texture}})
                    };
                    if let Some(kind) = block.properties.get("legacy_render_type") { model["render_type"] = kind.clone(); }
                    write_json_file(&block_model, &model)?;
                    written.push(relative_to(resources_root, &block_model));
                }
            }
        }

        // A cube whose recovered texture is one of a `<name>_top/_bottom/_side` set (the legacy block registered
        // them as separate icons and picked one per face) becomes a bottom/top/side cube.
        if block_model.is_file() {
            let loaded = fs::read_to_string(&block_model).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok());
            if let Some(mut model) = loaded {
                let all = (model.get("parent").and_then(Value::as_str) == Some("minecraft:block/cube_all"))
                    .then(|| model["textures"]["all"].as_str().map(str::to_owned)).flatten();
                if let Some(all) = all {
                    let (ns, path) = all.split_once(':').unwrap_or((mod_id, all.as_str()));
                    let name = path.rsplit('/').next().unwrap_or(path);
                    if let Some(stem) = ["_top", "_bottom", "_side"].iter().find_map(|suffix| name.strip_suffix(suffix)) {
                        let block_dir = textures_root.join("block");
                        let have = |part: &str| {
                            let file = format!("{stem}_{part}.png");
                            if block_dir.join(&file).is_file() { return true; }
                            let legacy = textures_root.join("blocks").join(&file);
                            if legacy.is_file() { let _ = fs::create_dir_all(&block_dir); return fs::copy(&legacy, block_dir.join(&file)).is_ok(); }
                            false
                        };
                        if have("top") && have("bottom") && have("side") {
                            let face = |part: &str| format!("{ns}:block/{stem}_{part}");
                            let mut cube = json!({"parent":"minecraft:block/cube_bottom_top","textures":{
                                "top":face("top"),"bottom":face("bottom"),"side":face("side"),"particle":face("side")}});
                            if let Some(kind) = model.get("render_type") { cube["render_type"] = kind.clone(); }
                            model = cube;
                            write_json_file(&block_model, &model)?;
                        }
                    }
                }
            }
        }

        if super::tint_block::tint_of(block).is_some() && block_model.is_file() {
            if let Some(tinted) = fs::read_to_string(&block_model).ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .and_then(|model| super::tint_block::tint_cube_model(&model, block.properties.get("legacy_tint_top_only").and_then(Value::as_bool).unwrap_or(false))) {
                write_json_file(&block_model, &tinted)?;
            }
        }

        let item_model = namespace_root.join(format!("models/item/{}.json", block.id));
        // A copied legacy item model can still point at the placed-block geometry.
        // Plants/crosses/crops must always use the flat sprite in inventory, hand,
        // and dropped-item rendering, even when an item model already exists.
        let force_flat_plant_icon = block.plant_like || matches!(block.shape.as_str(), "cross" | "crop");
        if force_flat_plant_icon || !item_model.exists() {
            let block_texture = (texture != "minecraft:missingno").then(|| texture.clone());
            let model_texture = fs::read_to_string(&block_model).ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .and_then(|model| {
                    let parent = model.get("parent").and_then(Value::as_str).unwrap_or("");
                    let flat = block.plant_like
                        || matches!(block.shape.as_str(), "cross" | "crop")
                        || matches!(parent, "minecraft:block/cross" | "minecraft:block/crop" | "minecraft:block/tinted_cross" | "minecraft:block/block")
                        || parent.ends_with(":block/cross")
                        || parent.ends_with(":block/crop")
                        || parent.ends_with(":block/tinted_cross");
                    // A `block/block` parent with its own elements is a real (tinted) cube, not a flat icon.
                    let has_elements = model.get("elements").and_then(Value::as_array).is_some_and(|elements| !elements.is_empty());
                    if !flat || has_elements { return None; }
                    let preferred = if block.shape == "crop" || parent.ends_with("/crop") || parent.ends_with(":block/crop") {
                        &["crop", "cross", "all", "particle"][..]
                    } else {
                        &["cross", "crop", "all", "particle"][..]
                    };
                    flat_block_model_texture(resources_root, &block_model, preferred)
                });
            let flat_texture = if force_flat_plant_icon {
                block_texture.or(model_texture)
            } else {
                model_texture
            };
            match flat_texture {
                Some(texture) => write_json_file(&item_model, &json!({
                    "parent":"minecraft:item/generated",
                    "gui_light":"front",
                    "textures":{"layer0":texture}
                }))?,
                None if !item_model.exists() => write_json_file(&item_model, &json!({"parent":format!("{mod_id}:block/{}", block.id)}))?,
                None => continue,
            }
            written.push(relative_to(resources_root, &item_model));
        }
    }

    write_native_block_data(resources_root, mod_id, blocks, &mut written)?;

    for armor in armors {
        for piece in &armor.pieces {
            let key = format!("item.{mod_id}.{}", piece.id);
            let source_text = items.iter().find(|item| item.class_name == piece.class_name)
                .map(|item| item.source_text.as_str()).unwrap_or("");
            let key_for_name = key.clone();
            localize_generated_entry(&mut localization, key, mod_id, "item", &piece.id, source_text);
            if localization.get(&key_for_name).and_then(Value::as_str)
                .is_some_and(|name| name.to_ascii_lowercase().starts_with(&mod_id.to_ascii_lowercase()))
            {
                localization.insert(key_for_name, json!(armor_piece_display_name(&piece.class_name)));
            }
            let model_path = namespace_root.join(format!("models/item/{}.json", piece.id));
            if !model_path.exists() {
                let piece_icon_aliases = |class: &str| -> Vec<String> {
                    let (base, part) = [("Body", "Chest"), ("Chestplate", "Chest"), ("Legs", "Leggings"),
                        ("Leggings", "Leggings"), ("Helmet", "Helmet"), ("Boots", "Boots")].iter()
                        .find_map(|(from, to)| class.strip_suffix(from).map(|base| (base.to_owned(), (*to).to_owned())))
                        .unwrap_or((class.to_owned(), String::new()));
                    let mut bases = vec![base.clone()];
                    if let Some(rest) = base.strip_prefix("Crystal") { bases.push(rest.to_owned()); }
                    if let Some(rest) = base.strip_suffix("Feather") { bases.push(rest.to_owned()); }
                    bases.into_iter().map(|b| format!("{b}{part}")).collect()
                };
                let texture = find_item_sprite_reference_for_source_indexed(
                    &texture_index, mod_id, &piece.source_path, "", false
                ).or_else(|| find_texture_reference_indexed(&texture_index, mod_id, &piece.id, &piece.class_name))
                    .or_else(|| piece_icon_aliases(&piece.class_name).into_iter().find_map(|alias| {
                        find_texture_reference_indexed(&texture_index, mod_id, &alias.to_ascii_lowercase(), &alias)
                    }))
                    .unwrap_or_else(|| "minecraft:item/barrier".to_owned());
                write_json_file(&model_path, &json!({
                    "parent": "minecraft:item/generated",
                    "textures": {"layer0": texture}
                }))?;
                written.push(relative_to(resources_root, &model_path));
            }
        }
        for layer in [1, 2] {
            let path = namespace_root.join(format!("textures/models/armor/{}_layer_{layer}.png", armor.texture_asset));
            if path.is_file() {
                written.push(relative_to(resources_root, &path));
            }
        }
    }

    for fluid in fluids {
        let display = display_name_from_id(&fluid.registry_name);
        localization.insert(
            format!("fluid.{mod_id}.{}", fluid.registry_name),
            json!(display),
        );
        localization.insert(
            format!("item.{mod_id}.{}", fluid.bucket_registry_name),
            json!(format!("{display} Bucket")),
        );
        let model_path = namespace_root.join(format!("models/item/{}.json", fluid.bucket_registry_name));
        write_json_file(&model_path, &json!({
            "loader": "neoforge:fluid_container",
            "parent": "neoforge:item/bucket",
            "fluid": format!("{mod_id}:{}", fluid.registry_name)
        }))?;
        written.push(relative_to(resources_root, &model_path));
    }

    let wolf_food_items: BTreeSet<String> = items.iter()
        .filter(|item| item.food.as_ref().is_some_and(|food| food.wolf_favorite_meat))
        .map(|item| format!("{mod_id}:{}", item.id))
        .collect();
    if !wolf_food_items.is_empty() {
        let wolf_food_tag = resources_root.join("data/minecraft/tags/item/wolf_food.json");
        merge_tag_values(&wolf_food_tag, &wolf_food_items)?;
        written.push(relative_to(resources_root, &wolf_food_tag));
    }

    write_json_file(&lang, &Value::Object(localization))?;
    written.push(relative_to(resources_root, &lang));
    written.sort();
    written.dedup();
    Ok(written)
}

pub(super) fn merge_tag_values(path: &Path, new_values: &BTreeSet<String>) -> Result<()> {
    if new_values.is_empty() { return Ok(()); }
    let mut root = if path.is_file() {
        serde_json::from_slice::<Value>(&fs::read(path)?)
            .ok().and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else {
        Map::new()
    };
    let values = root.entry("values".to_owned()).or_insert_with(|| json!([]));
    if !values.is_array() { *values = json!([]); }
    let entries = values.as_array_mut().expect("tag values initialized as array");
    let mut seen: BTreeSet<String> = entries.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    for value in new_values {
        if seen.insert(value.clone()) {
            entries.push(json!(value));
        }
    }
    root.entry("replace".to_owned()).or_insert(json!(false));
    write_json_file(path, &Value::Object(root))
}

pub(super) fn block_loot_table(block: &BlockRecord, mod_id: &str) -> Value {
    if block.properties.get("custom_drop_empty").and_then(Value::as_bool).unwrap_or(false) {
        return json!({"type":"minecraft:block","pools":[]});
    }
    let drop = block.properties.get("custom_drop_resource")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| block.properties.get("custom_drop")
            .and_then(Value::as_str)
            .map(|value| {
                let value = value.trim().trim_matches('"').trim_matches('\'');
                if let Some(field) = value.strip_prefix("Items.") {
                    format!("minecraft:{}", normalized_id(field))
                } else if value.contains(':') {
                    value.to_owned()
                } else {
                    format!("{mod_id}:{value}")
                }
            }))
        .unwrap_or_else(|| format!("{mod_id}:{}", block.id));
    let amount_value = block.properties.get("drop_amount")
        .and_then(Value::as_f64).unwrap_or(1.0);
    if amount_value <= 0.0 {
        return json!({"type":"minecraft:block","pools":[]});
    }
    // Loot table set_count expects an integer item count. Keep the serialized
    // JSON integer-typed instead of turning source count 2 into the decimal 2.0.
    let amount = amount_value.clamp(1.0, 64.0).round() as i64;
    let mut entry = json!({"type":"minecraft:item","name":drop});
    if amount > 1 {
        entry["functions"] = json!([{
            "function":"minecraft:set_count",
            "count":amount
        }]);
    }
    json!({
        "type":"minecraft:block",
        "pools":[{
            "rolls":1.0,
            "entries":[entry],
            "conditions":[{"condition":"minecraft:survives_explosion"}]
        }]
    })
}

pub(super) fn write_native_block_data(
    resources_root: &Path,
    mod_id: &str,
    blocks: &[BlockRecord],
    written: &mut Vec<String>,
) -> Result<()> {
    let mut mineable = BTreeMap::<String, BTreeSet<String>>::new();
    let mut needs_stone = BTreeSet::new();
    let mut needs_iron = BTreeSet::new();
    let mut needs_diamond = BTreeSet::new();

    for block in blocks {
        let id = format!("{mod_id}:{}", block.id);
        let requires_tool = block.properties.get("requires_correct_tool")
            .and_then(Value::as_bool).unwrap_or(false);
        let destroy_tool = block.properties.get("destroy_tool")
            .and_then(Value::as_str)
            .map(str::to_ascii_lowercase)
            .or_else(|| requires_tool.then(|| "pickaxe".to_owned()));

        if let Some(tool) = destroy_tool {
            if ["pickaxe", "axe", "shovel", "hoe"].contains(&tool.as_str()) {
                mineable.entry(tool).or_default().insert(id.clone());
            }
        }

        let harvest = block.properties.get("harvest_level").and_then(Value::as_u64).unwrap_or(0);
        if harvest == 1 {
            needs_stone.insert(id.clone());
        } else if harvest == 2 {
            needs_iron.insert(id.clone());
        } else if harvest >= 3 {
            needs_diamond.insert(id.clone());
        }

        let loot_path = resources_root.join("data").join(mod_id)
            .join("loot_table/blocks").join(format!("{}.json", block.id));
        if !loot_path.exists() {
            write_json_file(&loot_path, &block_loot_table(block, mod_id))?;
            written.push(relative_to(resources_root, &loot_path));
        }
    }

    for (tool, values) in mineable {
        let path = resources_root.join("data/minecraft/tags/block/mineable")
            .join(format!("{tool}.json"));
        merge_tag_values(&path, &values)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_stone.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_stone_tool.json");
        merge_tag_values(&path, &needs_stone)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_iron.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_iron_tool.json");
        merge_tag_values(&path, &needs_iron)?;
        written.push(relative_to(resources_root, &path));
    }
    if !needs_diamond.is_empty() {
        let path = resources_root.join("data/minecraft/tags/block/needs_diamond_tool.json");
        merge_tag_values(&path, &needs_diamond)?;
        written.push(relative_to(resources_root, &path));
    }
    written.sort();
    written.dedup();
    Ok(())
}

pub(super) fn write_json_file(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))
        .with_context(|| format!("writing resource JSON {}", path.display()))
}


fn merge_model_texture_maps(
    resources_root: &Path,
    model_path: &Path,
    visited: &mut BTreeSet<PathBuf>,
    textures: &mut Map<String, Value>,
) {
    if !visited.insert(model_path.to_path_buf()) { return; }
    let Ok(bytes) = fs::read(model_path) else { return; };
    let Ok(model) = serde_json::from_slice::<Value>(&bytes) else { return; };

    if let Some(parent) = model.get("parent").and_then(Value::as_str) {
        // Unqualified parent identifiers use Minecraft's default namespace.
        let (namespace, path) = parent.split_once(':').unwrap_or(("minecraft", parent));
        let relative = Path::new(path);
        if namespace != "minecraft"
            && !relative.components().any(|component| matches!(component, std::path::Component::ParentDir))
        {
            let parent_path = resources_root.join("assets").join(namespace)
                .join("models").join(format!("{}.json", path));
            if parent_path.is_file() {
                merge_model_texture_maps(resources_root, &parent_path, visited, textures);
            }
        }
    }

    if let Some(source) = model.get("textures").and_then(Value::as_object) {
        for (key, value) in source {
            textures.insert(key.clone(), value.clone());
        }
    }
}

fn resolve_model_texture_alias(
    textures: &Map<String, Value>,
    key: &str,
    visited: &mut BTreeSet<String>,
) -> Option<String> {
    if !visited.insert(key.to_owned()) { return None; }
    let value = textures.get(key)?.as_str()?.trim();
    if value.is_empty() { return None; }
    if let Some(reference) = value.strip_prefix('#') {
        return resolve_model_texture_alias(textures, reference, visited);
    }
    (!value.contains("missingno")).then(|| value.to_owned())
}

fn flat_block_model_texture(
    resources_root: &Path,
    model_path: &Path,
    preferred_keys: &[&str],
) -> Option<String> {
    let mut textures = Map::new();
    merge_model_texture_maps(
        resources_root, model_path, &mut BTreeSet::new(), &mut textures
    );
    let mut keys = preferred_keys.iter().map(|key| (*key).to_owned()).collect::<Vec<_>>();
    let extra_keys = textures.keys()
        .filter(|key| !keys.iter().any(|existing| existing == *key))
        .cloned()
        .collect::<Vec<_>>();
    keys.extend(extra_keys);
    keys.into_iter().find_map(|key| {
        resolve_model_texture_alias(&textures, &key, &mut BTreeSet::new())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn crop_and_cross_item_sprites_resolve_parent_model_texture_aliases() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/example");
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::create_dir_all(namespace.join("models/block")).unwrap();
        fs::create_dir_all(namespace.join("models/item")).unwrap();

        for id in ["inherited_cross", "inherited_crop"] {
            fs::write(
                namespace.join(format!("blockstates/{id}.json")),
                format!(r#"{{"variants":{{"":{{"model":"example:block/{id}"}}}}}}"#),
            ).unwrap();
            fs::write(
                namespace.join(format!("models/item/{id}.json")),
                format!(r#"{{"parent":"example:block/{id}"}}"#),
            ).unwrap();
        }
        fs::write(
            namespace.join("models/block/cross_base.json"),
            r#"{"parent":"minecraft:block/cross","textures":{"plant":"example:block/inherited_cross_sprite"}}"#,
        ).unwrap();
        fs::write(
            namespace.join("models/block/inherited_cross.json"),
            r##"{"parent":"example:block/cross_base","textures":{"cross":"#plant"}}"##,
        ).unwrap();
        fs::write(
            namespace.join("models/block/crop_base.json"),
            r#"{"parent":"minecraft:block/crop","textures":{"plant":"example:block/inherited_crop_sprite"}}"#,
        ).unwrap();
        fs::write(
            namespace.join("models/block/inherited_crop.json"),
            r##"{"parent":"example:block/crop_base","textures":{"crop":"#plant"}}"##,
        ).unwrap();

        let make_block = |id: &str, shape: &str| BlockRecord {
            id: id.to_owned(),
            class_name: format!("Block{id}"),
            source_path: String::new(),
            properties: Map::new(),
            plant_like: false,
            shape: shape.to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        write_native_resources(
            &resources, "example", &[], &[],
            &[
                make_block("inherited_cross", "cross"),
                make_block("inherited_crop", "crop"),
            ],
            &[], &[],
        ).unwrap();

        for (id, texture) in [
            ("inherited_cross", "example:block/inherited_cross_sprite"),
            ("inherited_crop", "example:block/inherited_crop_sprite"),
        ] {
            let generated: Value = serde_json::from_slice(
                &fs::read(namespace.join(format!("models/item/{id}.json"))).unwrap()
            ).unwrap();
            assert_eq!(generated["parent"], "minecraft:item/generated");
            assert_eq!(generated["textures"]["layer0"], texture);
        }
    }

    #[test]
    fn existing_cross_plant_item_model_is_replaced_with_a_flat_sprite() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/example");
        fs::create_dir_all(namespace.join("textures/block")).unwrap();
        fs::create_dir_all(namespace.join("blockstates")).unwrap();
        fs::create_dir_all(namespace.join("models/block")).unwrap();
        fs::create_dir_all(namespace.join("models/item")).unwrap();
        fs::write(namespace.join("textures/block/emberleaf.png"), b"texture").unwrap();
        fs::write(
            namespace.join("blockstates/emberleaf.json"),
            r#"{"variants":{"":{"model":"example:block/emberleaf"}}}"#,
        ).unwrap();
        fs::write(
            namespace.join("models/block/emberleaf.json"),
            r#"{"parent":"minecraft:block/cross","textures":{"cross":"example:block/emberleaf"}}"#,
        ).unwrap();
        // A copied item model incorrectly using the placed cross geometry must be normalized.
        fs::write(
            namespace.join("models/item/emberleaf.json"),
            r#"{"parent":"example:block/emberleaf"}"#,
        ).unwrap();

        let block = BlockRecord {
            id: "emberleaf".to_owned(),
            class_name: "BlockEmberleaf".to_owned(),
            source_path: String::new(),
            properties: Map::new(),
            plant_like: true,
            shape: "cross".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        write_native_resources(&resources, "example", &[], &[], &[block], &[], &[]).unwrap();

        let generated: Value = serde_json::from_slice(
            &fs::read(namespace.join("models/item/emberleaf.json")).unwrap()
        ).unwrap();
        assert_eq!(generated["parent"], "minecraft:item/generated");
        assert_eq!(generated["gui_light"], "front");
        assert_eq!(generated["textures"]["layer0"], "example:block/emberleaf");
    }
}


#[cfg(test)]
mod mode_item_model_regression_tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn flat_mode_variant_supplies_root_sprite_without_creating_a_parent_cycle() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/example");
        fs::create_dir_all(namespace.join("models/item")).unwrap();
        fs::create_dir_all(namespace.join("textures/item")).unwrap();
        fs::write(namespace.join("textures/item/dawn_mode_zero.png"), b"sprite").unwrap();
        fs::write(
            namespace.join("models/item/dawn.json"),
            r#"{"parent":"minecraft:item/generated","overrides":[{"predicate":{"custom_model_data":1},"model":"example:item/dawn_mode_1"}]}"#,
        ).unwrap();
        fs::write(
            namespace.join("models/item/dawn_mode_1.json"),
            r#"{"parent":"example:item/dawn","textures":{"layer0":"example:item/dawn_mode_zero"}}"#,
        ).unwrap();

        let texture_index = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources, &namespace, &texture_index, "example", "dawn",
            "ItemDawn", "", "", "minecraft:item/generated", 2, &mut written,
        ).unwrap();

        let root: Value = serde_json::from_slice(
            &fs::read(namespace.join("models/item/dawn.json")).unwrap()
        ).unwrap();
        assert_eq!(root["parent"], "minecraft:item/generated");
        assert_eq!(root["textures"]["layer0"], "example:item/dawn_mode_zero");
        assert_eq!(root["overrides"][0]["model"], "example:item/dawn_mode_1");
        let variant: Value = serde_json::from_slice(
            &fs::read(namespace.join("models/item/dawn_mode_1.json")).unwrap()
        ).unwrap();
        assert_eq!(variant["parent"], "example:item/dawn");
    }

    #[test]
    fn element_based_weapon_models_keep_uv_slots_and_geometry_instead_of_getting_flattened() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let namespace = resources.join("assets/example");
        fs::create_dir_all(namespace.join("models/item")).unwrap();
        fs::create_dir_all(namespace.join("textures/3d")).unwrap();
        fs::write(namespace.join("textures/3d/avenger.png"), b"uv atlas").unwrap();
        fs::write(
            namespace.join("models/item/avenger.json"),
            r##"{
                "textures":{"0":"example:3d/avenger"},
                "elements":[{"from":[6,0,6],"to":[10,19,10],"faces":{"north":{"uv":[0,0,1,1],"texture":"#0"}}}],
                "overrides":[{"predicate":{"custom_model_data":1},"model":"example:item/avenger_empty"}]
            }"##,
        ).unwrap();
        fs::write(
            namespace.join("models/item/avenger_empty.json"),
            r##"{"textures":{"0":"example:3d/avenger"},"elements":[{"from":[6,0,6],"to":[10,19,10],"faces":{"north":{"uv":[0,0,1,1],"texture":"#0"}}}]}"##,
        ).unwrap();

        let texture_index = TextureIndex::build(&namespace.join("textures"));
        let mut written = Vec::new();
        write_one_mode_item_model(
            &resources, &namespace, &texture_index, "example", "avenger",
            "ItemAvenger", "", "", "minecraft:item/generated", 2, &mut written,
        ).unwrap();

        let root: Value = serde_json::from_slice(
            &fs::read(namespace.join("models/item/avenger.json")).unwrap()
        ).unwrap();
        assert!(root["elements"].as_array().is_some_and(|elements| !elements.is_empty()));
        assert_eq!(root["textures"]["0"], "example:3d/avenger");
        assert!(root["textures"].get("layer0").is_none());
        assert!(root.get("parent").is_none());
    }
}

/// Growth-stage textures `<prefix>_0..N` for a legacy crop, found from `"prefix_" + i`
/// icon registration in its source, or from the block id (`orespawn_mothplant` -> `moth_N`).
fn crop_stage_textures(textures: &TextureIndex, mod_id: &str, block: &BlockRecord) -> Vec<String> {
    let mut prefixes = Vec::<String>::new();
    if let Some(regex) = crate::parsing::regex_cache::cached_regex(r#""(?:[A-Za-z0-9_]+:)?([A-Za-z0-9_]+_)"\s*\+\s*[A-Za-z_]\w*"#).ok() {
        for capture in regex.captures_iter(&block.source_text) {
            if let Some(prefix) = capture.get(1) { prefixes.push(prefix.as_str().to_owned()); }
        }
    }
    let id = block.id.strip_prefix(&format!("{mod_id}_")).unwrap_or(&block.id);
    let base = id.trim_end_matches("plant").trim_end_matches("crop").trim_end_matches('_');
    if !base.is_empty() { prefixes.push(format!("{base}_")); }
    for prefix in prefixes {
        let mut stages = Vec::new();
        for index in 0..8 {
            let stem = format!("{prefix}{index}");
            let Some(paths) = textures.by_stem.get(&compact(&stem)) else { break };
            let Some(path) = paths.iter().filter(|p| !is_non_sprite_texture_folder(&p.to_ascii_lowercase()))
                .min_by_key(|p| p.len()) else { break };
            stages.push(format!("{mod_id}:{}", path.strip_suffix(".png").unwrap_or(path)));
        }
        if stages.len() >= 2 { return stages; }
    }
    Vec::new()
}
