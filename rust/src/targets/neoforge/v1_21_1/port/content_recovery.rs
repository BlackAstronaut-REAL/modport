//! Source recovery helpers for item, armor, tool, and block content.

use super::*;

pub(super) fn compact_armor_registry_alias(value: &str) -> String {
    let basename = value.rsplit(':').next().unwrap_or(value).rsplit('/').next().unwrap_or(value);
    let basename = basename.strip_suffix(".png").or_else(|| basename.strip_suffix(".PNG")).unwrap_or(basename);
    basename.chars().filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

/// A legacy ArmorSet has one material/group identifier in addition to its
/// four registered wearable piece IDs. Some legacy scanners also surface the
/// material's atlas basename as a generic item registration. That alias is a
/// render/material resource, not a fifth item.
pub(super) fn is_armor_group_registry_alias(registry_name: &str, armor_sources: &[ArmorSetSource]) -> bool {
    let candidate = compact_armor_registry_alias(registry_name);
    !candidate.is_empty() && armor_sources.iter().any(|armor| {
        candidate == compact_armor_registry_alias(&armor.registry_name)
    })
}


pub(super) fn collect_items(
    equipment: &[EquipmentSource],
    armor_sources: &[ArmorSetSource],
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
    source_release: &str,
) -> Vec<ItemRecord> {
    let exclusions = ItemRecoveryExclusions {
        armor_class_names: armor_sources.iter()
            .flat_map(|armor| armor.fields.values())
            .map(|class| compact(class))
            .collect(),
        armor_registry_aliases: armor_sources.iter()
            .map(|armor| compact_armor_registry_alias(&armor.registry_name))
            .collect(),
    };
    recover_item_records(equipment, &exclusions, language_lore, warnings, source_release)
        .into_iter()
        .map(|item| ItemRecord {
            id: item.id,
            class_name: item.class_name,
            source_path: item.source_path,
            source_text: item.source_text,
            stack_size: item.stack_size,
            kind: item.kind,
            lore: item.lore,
            projectile_entity: None,
            food: item.food,
            durability: item.durability,
            rarity: item.rarity,
            fire_resistant: item.fire_resistant,
            craft_remainder: item.craft_remainder,
            no_repair: item.no_repair,
            warnings: item.warnings,
        })
        .collect()
}

pub(super) fn find_compiled_armor_texture_file(
    resources_root: &Path,
    mod_id: &str,
    source: &ArmorSetSource,
) -> Option<PathBuf> {
    let textures_root = resources_root.join("assets").join(mod_id).join("textures");
    let expression = crate::parsing::regex_cache::cached_regex(r#"(?i)["']([^"'\r\n]*armor/[^"'\r\n]*\.png)["']"#).ok()?;
    let mut values: Vec<String> = expression.captures_iter(&source.source_text)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect();
    for source_path in &source.source_paths {
        if Path::new(source_path).extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("class")) {
            values.extend(compiled_texture_string_constants(source_path));
        }
    }
    values.sort();
    values.dedup();

    for value in values {
        let normalized = value.replace('\\', "/");
        let lower = normalized.to_ascii_lowercase();
        let relative_start = if let Some(marker) = lower.find("textures/") {
            marker + "textures/".len()
        } else if let Some(marker) = lower.find("models/armor/") {
            marker
        } else if let Some(marker) = lower.find("armor/") {
            marker
        } else {
            continue;
        };
        let relative = normalized[relative_start..]
            .trim_start_matches('/')
            .trim_start_matches(':');
        if !relative.to_ascii_lowercase().contains("armor/") { continue; }
        let png_end = relative.to_ascii_lowercase().find(".png");
        let (relative, is_prefix) = match png_end {
            Some(end) => (&relative[..end + 4], false),
            None => (relative, true),
        };
        let relative_path = Path::new(relative);
        if relative_path.components().any(|part| {
            matches!(part,
                std::path::Component::ParentDir
                | std::path::Component::RootDir
                | std::path::Component::Prefix(_))
        }) {
            continue;
        }

        // Some legacy armor models animate their texture by concatenating a
        // numeric frame onto a constant prefix (e.g. "..._armor_" + frame).
        // Preserve a usable atlas even when the bytecode has no complete .png
        // string constant; the source-selected first frame is a safe fallback.
        if !is_prefix {
            let candidate = textures_root.join(relative_path);
            if candidate.is_file() {
                return Some(candidate);
            }
        } else if relative_path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with('_')) {
            let Some(parent) = relative_path.parent() else { continue; };
            let Some(prefix) = relative_path.file_name().and_then(|name| name.to_str()) else { continue; };
            let directory = textures_root.join(parent);
            let mut matches = fs::read_dir(&directory).ok().into_iter().flatten()
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| {
                    path.is_file()
                        && path.extension().and_then(|extension| extension.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
                        && path.file_name().and_then(|name| name.to_str())
                            .is_some_and(|name| name.starts_with(prefix))
                })
                .collect::<Vec<_>>();
            matches.sort();
            if let Some(candidate) = matches.into_iter().next() {
                return Some(candidate);
            }
        }
    }
    None
}

pub(super) fn linked_compiled_armor_model_paths(
    item_class_path: &str,
    source_paths: &[String],
) -> Vec<String> {
    let Some(bytes) = read_compiled_source_bytes(item_class_path) else { return Vec::new(); };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { return Vec::new(); };
    let model_internals: BTreeSet<String> = class.constant_pool.iter().filter_map(|entry| match entry.as_ref()? {
        crate::bytecode::ConstantPoolEntry::Class { name_index } => class.utf8(*name_index),
        _ => None,
    }).filter(|name| {
        let lower = name.to_ascii_lowercase();
        let in_model_package = lower.split('/').any(|part| part == "model" || part == "models");
        !lower.starts_with("net/minecraft/") && in_model_package
    }).map(str::to_owned).collect();

    let mut output = Vec::new();
    for model_internal in model_internals {
        let model_simple = model_internal.rsplit('/').next().unwrap_or(&model_internal);
        if let Some(path) = source_paths.iter()
            .filter(|path| Path::new(path).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("class")))
            .find(|path| {
                Path::new(path).file_stem().and_then(|stem| stem.to_str())
                    .is_some_and(|stem| stem.eq_ignore_ascii_case(model_simple))
            }) {
            if !output.contains(path) { output.push(path.clone()); }
        }
    }
    output.sort();
    output
}

pub(super) fn armor_model_name_slot_score(path: &str, part: &str) -> usize {
    let stem = Path::new(path).file_stem().and_then(|value| value.to_str()).unwrap_or(path);
    let normalized = compact(stem);
    let needles: &[&str] = match part {
        "helmet" => &["helmet", "head", "helm", "mask", "visor", "goggle", "face"],
        "body" => &["chestplate", "chest", "torso", "body", "breast", "upperbody"],
        "leggings" => &["leggings", "leg", "pants", "thigh", "greave"],
        "boots" => &["boots", "boot", "feet", "foot", "shoe", "ankle"],
        _ => &[],
    };
    needles.iter().filter(|needle| normalized.contains(**needle)).map(|needle| needle.len()).max().unwrap_or(0)
}

pub(super) fn armor_model_geometry_slot_score(path: &str, part: &str) -> usize {
    let desired = match part {
        "helmet" => "HEAD",
        "body" => "CHEST",
        "leggings" => "LEGS",
        "boots" => "FEET",
        _ => return 0,
    };
    let Ok(model) = crate::targets::mcreator::models::parse_model_source_with_args(Path::new(path), &[]) else {
        return 0;
    };
    let by_name: HashMap<String, usize> = model.parts.iter().enumerate()
        .map(|(index, model_part)| (model_part.name.clone(), index)).collect();
    model.parts.iter().enumerate().filter(|(index, _)| {
        crate::targets::mcreator::models::inferred_armor_slot_for_part(
            &model, *index, &by_name, &mut BTreeSet::new()
        ) == Some(desired)
    }).count()
}

pub(super) fn select_armor_model_for_slot(
    linked_models: &[String],
    shared_models: &[String],
    part: &str,
) -> Option<String> {
    let candidates = if !linked_models.is_empty() { linked_models } else { shared_models };
    if candidates.is_empty() { return None; }
    if candidates.len() == 1 { return Some(candidates[0].clone()); }

    let mut ranked: Vec<(usize, String)> = candidates.iter().map(|path| {
        let geometry = armor_model_geometry_slot_score(path, part);
        let name = armor_model_name_slot_score(path, part);
        (geometry.saturating_mul(100) + name, path.clone())
    }).collect();
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    let best_score = ranked.first().map(|entry| entry.0).unwrap_or(0);
    let second_score = ranked.get(1).map(|entry| entry.0).unwrap_or(0);
    (best_score > 0 && best_score > second_score).then(|| ranked[0].1.clone())
}

pub(super) fn collect_native_armors(
    sources: &[ArmorSetSource],
    equipment: &[EquipmentSource],
    language_lore: &LegacyLanguageLoreIndex,
    stats_index: &BTreeMap<String, BTreeMap<String, f64>>,
    existing_items: &[ItemRecord],
    resources_root: &Path,
    mod_id: &str,
) -> Result<Vec<ArmorSetRecord>> {
    let existing_ids: BTreeSet<String> = existing_items.iter().map(|item| item.id.clone()).collect();
    let equipment_lore: BTreeMap<String, Vec<String>> = equipment.iter()
        .map(|source| (compact(&source.class_name), extract_legacy_lore(&source.source_text)))
        .filter(|(_, lore)| !lore.is_empty())
        .collect();
    let mut seen_materials = BTreeSet::new();
    let mut seen_piece_ids = existing_ids;
    let mut output = Vec::new();

    for source in sources {
        let fallback_material = format!("{}_armor", snake_id(&source.prefix));
        let candidate_material = normalized_id(&source.registry_name);
        let material_id = if candidate_material.is_empty() {
            fallback_material
        } else {
            candidate_material
        };
        if !seen_materials.insert(material_id.clone()) {
            continue;
        }

        let mut candidates = vec![
            compact(&source.prefix),
            compact(material_id.trim_end_matches("_armor")),
            compact(&source.registry_name),
        ];
        candidates.extend(source.fields.values().map(|field| compact(field)));
        candidates.sort();
        candidates.dedup();

        let selected_stats = candidates.iter()
            .find_map(|key| stats_index.get(key))
            .cloned()
            .unwrap_or_default();

        let unbreakable = selected_stats.get("durability").is_some_and(|value| *value <= 0.0);
        let durability_multiplier = selected_stats.get("durability")
            .copied().unwrap_or(15.0).round().clamp(1.0, 1000.0) as u32;
        let durability_multiplier = if unbreakable { 37 } else { durability_multiplier };
        let enchantability = selected_stats.get("enchantability")
            .copied().unwrap_or(10.0).round().clamp(1.0, 100.0) as u32;

        let mut defense = BTreeMap::new();
        for (key, default) in [
            ("helmet", 2.0),
            ("body", 5.0),
            ("leggings", 6.0),
            ("boots", 2.0),
        ] {
            defense.insert(
                key.to_owned(),
                selected_stats.get(key).copied().unwrap_or(default).round().clamp(0.0, 30.0) as u32
            );
        }

        let toughness = selected_stats.get("toughness").copied().unwrap_or(0.0).clamp(0.0, 20.0) as f32;
        let knockback_resistance = selected_stats.get("knockback_resistance")
            .copied().unwrap_or(0.0).clamp(0.0, 1.0) as f32;

        let mut warnings = Vec::new();
        if selected_stats.is_empty() {
            warnings.push("Armor defense, durability and enchantability were not recovered; conservative material defaults were used.".to_owned());
        }
        warnings.push("Unknown repair items and custom armor effects are not transferred yet; generated armor currently repairs with iron ingots.".to_owned());

        let asset_base = snake_id(&source.prefix);
        let mut texture_bases = vec![asset_base.clone(), material_id.trim_end_matches("_armor").to_owned()];
        let mut armor_piece_registry_ids = Vec::new();
        for class in source.fields.values() {
            if let Some(value) = source.registered_piece_ids.get(class) {
                armor_piece_registry_ids.push(value.clone());
            }
            for part in source.fields.keys() {
                if let Some(value) = source.registered_piece_ids.get(&format!("{class}::{part}")) {
                    armor_piece_registry_ids.push(value.clone());
                }
            }
        }
        texture_bases.extend(armor_piece_registry_ids.into_iter().map(|value| {
            let id = normalized_id(&value);
            ["_helmet", "_helm", "_head", "_chestplate", "_chest", "_body", "_leggings", "_boots"]
                .iter().find_map(|suffix| id.strip_suffix(suffix).map(str::to_owned))
                .unwrap_or(id)
        }));
        texture_bases.sort();
        texture_bases.dedup();

        let texture_root = resources_root.join("assets").join(mod_id);
        let mut layer_one = find_armor_layer(&texture_root, &texture_bases, 1);
        let mut layer_two = find_armor_layer(&texture_root, &texture_bases, 2);
        // Many 1.12 mods use getArmorTexture() to point directly at one
        // custom atlas under textures/armor instead of supplying vanilla
        // *_layer_1/2 files. Recover that path from the compiled item class.
        let custom_texture = find_compiled_armor_texture_file(resources_root, mod_id, source);
        let armor_texture_path = custom_texture.as_ref()
            .and_then(|path| path.strip_prefix(texture_root.join("textures")).ok())
            .map(|path| format!("textures/{}", path.to_string_lossy().replace('\\', "/")));
        if let Some(custom_texture) = custom_texture {
            if layer_one.is_none() { layer_one = Some(custom_texture.clone()); }
            if layer_two.is_none() { layer_two = Some(custom_texture); }
        }
        let texture_asset = asset_base;

        let canonical_armor_dir = texture_root.join("textures/models/armor");
        fs::create_dir_all(&canonical_armor_dir)?;
        for (layer, source_path) in [(1usize, layer_one.as_ref()), (2usize, layer_two.as_ref())] {
            if let Some(source_path) = source_path {
                let destination = canonical_armor_dir.join(format!("{texture_asset}_layer_{layer}.png"));
                if source_path != &destination {
                    fs::copy(source_path, &destination)
                        .with_context(|| format!("normalizing armor texture {} to {}", source_path.display(), destination.display()))?;
                }
            } else {
                warnings.push(format!("Armor texture layer {layer} for '{}' was not found; the game will use a missing-texture fallback for that layer.", source.prefix));
            }
        }

        let mut pieces = Vec::new();
        for (part, class) in &source.fields {
            let suffix = match part.as_str() {
                "helmet" => "helmet",
                "body" => "chestplate",
                "leggings" => "leggings",
                "boots" => "boots",
                _ => continue,
            };
            let raw_id = source.registered_piece_ids.get(&format!("{class}::{part}"))
                .or_else(|| source.registered_piece_ids.get(class))
                .map(|value| normalized_id(value))
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("{}_{}", snake_id(&source.prefix), suffix));
            if !seen_piece_ids.insert(raw_id.clone()) {
                warnings.push(format!(
                    "Armor piece registry ID '{}' conflicts with an already registered item or armor piece; skipped that armor slot.",
                    raw_id
                ));
                continue;
            }
            let matching_class_path = source.source_paths.iter()
                .filter(|path| Path::new(path).file_stem().and_then(|stem| stem.to_str()) == Some(class.as_str()))
                .min_by_key(|path| {
                    if Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("class")) { 0 }
                    else { 1 }
                }).cloned().unwrap_or_default();
            // Bind the model referenced by this exact armor class. A set can
            // contain several distinct custom models, so choosing the first
            // ModelArmor class in the group can silently paint every slot with
            // the same geometry.
            let model_candidates: Vec<String> = source.source_paths.iter()
                .filter(|path| {
                    let lower = path.replace('\\', "/").to_ascii_lowercase();
                    let in_model_package = lower.split('/').any(|part| part == "model" || part == "models");
                    in_model_package
                        && Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("class"))
                })
                .cloned().collect();
            let linked_models = linked_compiled_armor_model_paths(
                &matching_class_path, &source.source_paths
            );
            let shared_models = if shared_armor_class_model_fallback(&source.fields, class, &model_candidates).is_some() {
                model_candidates.clone()
            } else {
                Vec::new()
            };
            let model_source_path = select_armor_model_for_slot(
                &linked_models, &shared_models, part
            );
            if (linked_models.len() > 1 || shared_models.len() > 1) && model_source_path.is_none() {
                warnings.push(format!(
                    "Armor item '{}' references multiple custom model classes, but none could be confidently assigned to its {part} slot; no model was guessed.",
                    class
                ));
            }
            let generated_model_class = model_source_path.as_deref().map(|path| {
                let stem = Path::new(path).file_stem().and_then(|value| value.to_str()).unwrap_or("LegacyArmor");
                format!("Converted{}", java_type_identifier(stem))
            });
            let mut piece_lore = equipment_lore.get(&compact(class)).cloned()
                .unwrap_or_else(|| extract_legacy_lore(&source.source_text));
            if !matching_class_path.is_empty() {
                for line in crate::conversion::items::lore::extract_compiled_legacy_lore(Path::new(&matching_class_path)) {
                    if !piece_lore.contains(&line) {
                        piece_lore.push(line);
                    }
                }
            }
            for line in language_lore.for_registry(&raw_id) {
                if !piece_lore.contains(&line) {
                    piece_lore.push(line);
                }
            }
            pieces.push(ArmorPieceRecord {
                id: raw_id,
                class_name: class.clone(),
                part: part.clone(),
                source_path: matching_class_path,
                model_source_path,
                generated_model_class,
                durability: ArmorItemTypeDurability::for_part(part, durability_multiplier),
                lore: piece_lore,
            });
        }

        if pieces.is_empty() {
            continue;
        }
        pieces.sort_by(|a, b| a.part.cmp(&b.part).then(a.id.cmp(&b.id)));
        output.push(ArmorSetRecord {
            source_prefix: source.prefix.clone(),
            material_id,
            texture_asset,
            armor_texture_path,
            durability_multiplier,
            enchantability,
            defense,
            toughness,
            knockback_resistance,
            unbreakable,
            pieces,
            warnings,
        });
    }

    output.sort_by(|a, b| a.material_id.cmp(&b.material_id));
    Ok(output)
}

struct ArmorItemTypeDurability;
impl ArmorItemTypeDurability {
    fn for_part(part: &str, multiplier: u32) -> u32 {
        let base = match part {
            "helmet" => 11,
            "body" => 16,
            "leggings" => 15,
            "boots" => 13,
            _ => 1,
        };
        multiplier.saturating_mul(base).clamp(1, 100_000)
    }
}

pub(super) fn snake_id(value: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                out.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_owned();
    if out.is_empty() { "converted_armor".to_owned() } else { out }
}

pub(super) fn find_armor_layer(namespace_root: &Path, bases: &[String], layer: usize) -> Option<PathBuf> {
    if !namespace_root.is_dir() { return None; }
    let mut expected = BTreeSet::new();
    for base in bases {
        let base = snake_id(base);
        expected.insert(format!("{base}_layer_{layer}"));
        expected.insert(format!("{base}__layer_{layer}"));
        expected.insert(format!("{base}_{layer}"));
        expected.insert(format!("{base}layer{layer}"));
    }
    let squash = |value: &str| value.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let expected_squashed: BTreeSet<String> = expected.iter().map(|value| squash(value)).collect();
    let mut paths: Vec<PathBuf> = WalkDir::new(namespace_root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("png")))
        // Legacy mods such as OreSpawn keep `<name>_1.png` / `_2.png` loose in assets/<modid>/.
        .filter(|entry| entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase().contains("/armor/")
            || entry.path().parent() == Some(namespace_root))
        .filter(|entry| expected_squashed.contains(&squash(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""))))
        .map(|entry| entry.into_path()).collect();
    paths.sort_by_key(|path| path.to_string_lossy().to_ascii_lowercase());
    if let Some(found) = paths.into_iter().next() { return Some(found); }
    // Loose skins often use a shortened material name (`pink_1.png` for CrystalPink,
    // `peacock_1.png` for PeacockFeather): accept a unique name contained in the set prefix.
    let suffix = format!("{layer}");
    let base_squashed: Vec<String> = bases.iter().map(|base| squash(base)).collect();
    let mut loose: Vec<PathBuf> = fs::read_dir(namespace_root).ok()?.filter_map(|entry| entry.ok()).map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("png")))
        .filter(|path| {
            let stem = squash(path.file_stem().and_then(|v| v.to_str()).unwrap_or(""));
            stem.strip_suffix(&suffix).is_some_and(|name| name.len() >= 4
                && base_squashed.iter().any(|base| base.starts_with(name) || base.ends_with(name)))
        }).collect();
    loose.sort();
    loose.into_iter().next()
}


pub(super) fn native_tool_generated_kind(kind: &str) -> &'static str {
    match kind {
        "Sword" => "native SwordItem + SimpleTier",
        "Axe" => "native AxeItem + SimpleTier",
        "Pickaxe" => "native PickaxeItem + SimpleTier",
        "Shovel" => "native ShovelItem + SimpleTier",
        "Hoe" => "native HoeItem + SimpleTier",
        "Bow" => "native BowItem",
        "Fishing Rod" => "native FishingRodItem",
        "Shears" => "native ShearsItem",
        _ => "basic Item fallback",
    }
}

pub(super) fn collect_native_tools(
    equipment: &[EquipmentSource],
    material_stats: &BTreeMap<String, ToolMaterialStats>,
    language_lore: &LegacyLanguageLoreIndex,
    warnings: &mut Vec<String>,
) -> Vec<ToolRecord> {
    let normalized_materials = material_stats.iter().map(|(key, stats)| (
        key.clone(),
        ToolMaterialProperties {
            harvest_level: stats.harvest_level,
            uses: stats.uses,
            efficiency: stats.efficiency,
            damage: stats.damage,
            enchantability: stats.enchantability,
        },
    )).collect::<BTreeMap<_, _>>();
    recover_tools(equipment, &normalized_materials, language_lore, warnings)
        .into_iter()
        .map(|tool| ToolRecord {
            id: tool.id.clone(),
            class_name: tool.class_name,
            source_path: tool.source_path,
            kind: tool.kind,
            tier_field: java_field_name(&tool.id, "TIER"),
            harvest_level: tool.harvest_level,
            tag: tool.tag,
            uses: tool.uses,
            efficiency: tool.efficiency,
            damage_bonus: tool.damage_bonus,
            enchantability: tool.enchantability,
            attribute_damage: tool.attribute_damage,
            attribute_speed: tool.attribute_speed,
            durability: tool.durability,
            unbreakable: tool.unbreakable,
            no_repair: tool.no_repair,
            lore: tool.lore,
            source_text: tool.source_text,
            warnings: tool.warnings,
        })
        .collect()
}

pub(super) fn infer_block_shape(source: &BlockSource, plant_like: bool) -> &'static str {
    let combined = format!(
        "{} {} {} {}",
        source.class_name, source.superclass, source.registry_name, source.source_text
    ).to_ascii_lowercase();

    // Legacy torches (BlockTorch subclasses) stand or hang on a wall with a flame; they are not full cubes.
    if matches!(source.superclass.rsplit(['.', '/']).next().unwrap_or(""), "BlockTorch" | "TorchBlock") {
        return "torch";
    }
    if super::duplicator_log::is_duplicator_source(&source.source_text) {
        return "duplicator_log";
    }
    if super::cake_block::is_cake_source(&source.source_text, &source.superclass) {
        return "cake";
    }

    // CropBlock exposes the AGE state used by legacy crop blockstates. It must
    // be selected before the broader plant-like/cross-model fallback.
    if ["blockcrops", "cropblock", "blockstem", "stemblock"].iter()
        .any(|token| combined.contains(token))
    {
        return "crop";
    }
    if ["blockwall", "wallblock"].iter().any(|token| combined.contains(token)) {
        return "wall";
    }
    if ["blockfence", "fenceblock"].iter().any(|token| combined.contains(token))
        && !combined.contains("fencegate")
    {
        return "fence";
    }
    if ["blocklog", "logblock", "rotatedpillarblock"].iter()
        .any(|token| combined.contains(token))
        || combined.contains("logs_")
        || combined.contains("_log")
    {
        return "pillar";
    }
    if ["blockslab", "slabblock", "blockhalf"].iter().any(|token| combined.contains(token)) {
        return "slab";
    }
    if ["blockstairs", "stairsblock"].iter().any(|token| combined.contains(token)) {
        return "stairs";
    }
    if plant_like { return "cross"; }
    // getRenderType() == 1 draws crossed planes (not a cube) even on a solid, collidable block.
    if crate::parsing::regex_cache::cached_regex(r"(?:func_149645_b|getRenderType)\s*\(\s*\)\s*\{\s*return\s+1\s*;")
        .map(|regex| regex.is_match(&source.source_text)).unwrap_or(false)
    {
        return "cross";
    }
    "cube"
}

pub(super) fn collect_blocks(
    sources: &[BlockSource],
    warnings: &mut Vec<String>,
    registry_fields: &BTreeMap<String, BTreeSet<String>>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Vec<BlockRecord> {
    let mut blocks = Vec::new();
    for source in sources {
        let mut properties = source_block_properties_with_registry_map(source, registry_fields);
        if matches!(source.superclass.rsplit(['.', '/']).next().unwrap_or(""), "BlockReed" | "SugarCaneBlock") {
            properties.insert("reed_like".to_owned(), json!(true));
        }
        if let Some(drop) = properties.get("custom_drop").and_then(Value::as_str) {
            if drop.is_empty() || properties.get("drop_amount").and_then(Value::as_f64).unwrap_or(1.0) <= 0.0 {
                properties.insert("custom_drop_empty".to_owned(), json!(true));
            } else if let Some(field) = drop.strip_prefix("Items.") {
                if let Some(registries) = registry_fields.get(field) {
                    if let Some(registry) = registries.iter().next() {
                        properties.insert(
                            "custom_drop_resource".to_owned(),
                            json!(format!("{target_mod_id}:{registry}")),
                        );
                    }
                } else {
                    // extract_block_drop only produces Items.* without a registry
                    // lookup for explicit vanilla Items/Blocks fields.
                    properties.insert(
                        "custom_drop_resource".to_owned(),
                        json!(format!("minecraft:{}", normalized_id(field))),
                    );
                }
            } else if let Some((namespace, path)) = drop.split_once(':') {
                let namespace = if namespace.eq_ignore_ascii_case(source_mod_id) {
                    target_mod_id
                } else {
                    namespace
                };
                properties.insert(
                    "custom_drop_resource".to_owned(),
                    json!(format!("{namespace}:{path}")),
                );
            } else {
                properties.insert(
                    "custom_drop_resource".to_owned(),
                    json!(format!("{target_mod_id}:{}", normalized_id(drop))),
                );
            }
        }
        let plant_like = is_plant_source(source);
        let mut block_warnings = Vec::new();
        block_warnings.push(match infer_block_shape(source, plant_like) {
            "slab" => "Legacy slab class detected; native slab state and models are generated, but double-slab merging and custom placement rules remain pending.".to_owned(),
            "stairs" => "Legacy stair class detected; native stair variants/models are generated, but shape calculation and custom placement rules remain pending.".to_owned(),
            "cross" => "Plant-like class detected; a cross model and non-collision fallback are generated; growth and special placement remain pending.".to_owned(),
            _ => "Custom block methods, state properties, interactions, dynamic drops and tick behavior are not copied; this entry uses a simple native Block.".to_owned(),
        });
        if plant_like {
            block_warnings.push("Plant-like source detected; a cross-model and non-collision fallback is emitted, but growth and special placement behavior remain pending.".to_owned());
        }
        if source.class_name == "ResourceBlockstateFallback" {
            block_warnings.push("Only a source blockstate resource was found; a basic Block and BlockItem were synthesized. Original constructor properties, loot behavior, interactions, and special state logic were unavailable.".to_owned());
        }
        let id = normalized_block_id(&source.registry_name);
        if id.is_empty() {
            warnings.push(format!("Skipped block {} because its registry ID was empty.", source.class_name));
            continue;
        }
        if !plant_like && infer_block_shape(source, plant_like) == "cross" {
            properties.insert("solid_cross".to_owned(), json!(true));
        }
        if let Some(spawn) = super::random_spawn_block::recover(&source.source_text, &id, target_mod_id) {
            properties.insert("random_spawn".to_owned(), spawn);
        }
        blocks.push(BlockRecord {
            id,
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            properties,
            plant_like,
            shape: infer_block_shape(source, plant_like).to_owned(),
            source_text: source.source_text.clone(),
            warnings: block_warnings,
        });
    }
    blocks
}
/// Infer only a minimal native block when the source has a namespaced blockstate
/// JSON but the legacy registration syntax could not be resolved. Prefer the
/// source mod's own namespace so resource remapping stays aligned.
pub(super) fn discover_blockstate_fallbacks(
    roots: &[PathBuf],
    source_mod_id: &str,
    warnings: &mut Vec<String>,
) -> Vec<BlockSource> {
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    let excluded_namespaces = ["minecraft", "forge", "neoforge", "fabric", "quilt", "c", "builtin"];
    // Hardness, light and sounds live in the registration code, not in blockstate JSON.
    let instance_fragments = crate::discovery::compiled_registry::scan_compiled_registrations(roots)
        .map(|index| crate::source::forge::common::blocks::compiled_properties::scan_block_instance_fragments(&index))
        .unwrap_or_default();

    for root in roots {
        if !root.is_dir() { continue; }
        let metadata = crate::parsing::metadata::infer_mod_metadata(root);
        let preferred = if !metadata.modid.trim().is_empty() {
            metadata.modid.trim().to_owned()
        } else if let Some(namespace) = infer_namespace(root) {
            namespace
        } else {
            source_mod_id.to_owned()
        };

        let mut assets_roots = Vec::<PathBuf>::new();
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_dir()
                && entry.file_name().to_string_lossy().eq_ignore_ascii_case("assets")
            {
                assets_roots.push(entry.into_path());
            }
        }
        assets_roots.sort();

        for assets_root in assets_roots {
            let Ok(entries) = fs::read_dir(&assets_root) else { continue };
            let mut candidates = Vec::<(String, PathBuf)>::new();
            for entry in entries.flatten() {
                if !entry.path().is_dir() { continue; }
                let namespace = entry.file_name().to_string_lossy().to_string();
                if excluded_namespaces.iter().any(|value| value.eq_ignore_ascii_case(&namespace)) {
                    continue;
                }
                let states = entry.path().join("blockstates");
                if states.is_dir() {
                    candidates.push((namespace, states));
                }
            }

            let selected: Vec<(String, PathBuf)> = if !preferred.is_empty() {
                candidates.iter()
                    .filter(|(namespace, _)| namespace.eq_ignore_ascii_case(&preferred))
                    .cloned()
                    .collect()
            } else if candidates.len() == 1 {
                candidates.clone()
            } else {
                Vec::new()
            };
            if selected.is_empty() && !candidates.is_empty() {
                warnings.push(format!(
                    "Found {} non-vanilla blockstate namespace(s) under {} but none matched source mod ID '{}'; left those resources unregistered rather than importing dependency blocks.",
                    candidates.len(), assets_root.display(), preferred
                ));
                continue;
            }

            for (namespace, states_root) in selected {
                let Ok(files) = fs::read_dir(&states_root) else { continue };
                let mut state_files: Vec<PathBuf> = files.flatten().map(|entry| entry.path())
                    .filter(|path| path.is_file()
                        && path.extension().and_then(|value| value.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("json")))
                    .collect();
                state_files.sort();
                for path in state_files {
                    let Ok(bytes) = fs::read(&path) else { continue };
                    if !serde_json::from_slice::<Value>(&bytes).is_ok_and(|value| value.is_object()) {
                        continue;
                    }
                    let Some(id) = path.file_stem().and_then(|value| value.to_str()).map(str::to_owned) else { continue };
                    let key = format!("{}:{}", namespace.to_ascii_lowercase(), id.to_ascii_lowercase());
                    if !seen.insert(key) { continue; }
                    let recovered_text = instance_fragments.get(&id.to_ascii_lowercase()).cloned().unwrap_or_default();
                    output.push(BlockSource {
                        class_name: "ResourceBlockstateFallback".to_owned(),
                        superclass: "Block".to_owned(),
                        registry_name: id,
                        source_path: path.to_string_lossy().replace('\\', "/"),
                        source_text: recovered_text,
                    });
                }
            }
        }
    }

    if !output.is_empty() {
        warnings.push(format!(
            "{} block(s) were inferred from the mod's blockstate JSON because their Java/bytecode registration could not be recovered. They receive basic Block + BlockItem registrations; source-specific properties and behavior remain unknown.",
            output.len()
        ));
    }
    output
}

// Keep content-record deduplication next to the source recovery that produces these records.
pub(super) fn deduplicate_items(items: &mut Vec<ItemRecord>, warnings: &mut Vec<String>) {
    items.sort_by(|a, b| a.id.cmp(&b.id).then(a.class_name.cmp(&b.class_name)));
    let mut seen = BTreeSet::new();
    items.retain(|item| {
        if seen.insert(item.id.clone()) { true }
        else {
            warnings.push(format!("Duplicate item registry ID '{}' was found; retained the first sorted source class.", item.id));
            false
        }
    });
}

pub(super) fn deduplicate_blocks(blocks: &mut Vec<BlockRecord>, warnings: &mut Vec<String>) {
    blocks.sort_by(|a, b| a.id.cmp(&b.id).then(a.class_name.cmp(&b.class_name)));
    let mut seen = BTreeSet::new();
    blocks.retain(|block| {
        if seen.insert(block.id.clone()) { true }
        else {
            warnings.push(format!("Duplicate block registry ID '{}' was found; retained the first sorted source class.", block.id));
            false
        }
    });
}

