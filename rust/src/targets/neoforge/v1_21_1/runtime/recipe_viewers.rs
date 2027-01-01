//! Optional JEI and EMI recipe-viewer plugins for generated NeoForge projects.
//!
//! The integration is generated for every port, but both viewer APIs remain compile-only
//! and the plugin entrypoints are isolated in their own client compatibility packages.
//! Vanilla datapack recipes continue to be handled by the viewers' built-in integrations.

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

use crate::{
    conversion::blocks::fluid::NativeFluidSource,
    conversion::recipes::machine_recipes::NativeMachineRecipePlan,
    discovery::mod_graph::EntityMetadata,
    conversion::entities::legacy_interactions::LegacyMobInteractionReport,
};

#[derive(Debug, Clone, Serialize, Default)]
pub struct NativeRecipeViewerReport {
    pub jei_categories: usize,
    pub emi_categories: usize,
    pub machine_categories: usize,
    pub machine_recipes_registered: usize,
    pub unsupported_machine_recipes: usize,
    pub mob_drop_entries: usize,
    pub block_drop_entries: usize,
    pub other_loot_entries: usize,
    pub special_method_entries: usize,
    pub acquisition_catalog: String,
}

pub struct RecipeViewerWriteResult {
    pub report: NativeRecipeViewerReport,
    pub generated_java_files: Vec<String>,
    pub generated_resource_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct AcquisitionEntry {
    id: String,
    kind: String,
    source_id: String,
    source_label: String,
    source_item_id: String,
    required_item_id: String,
    chance_description: String,
    item_id: String,
    min_count: u32,
    max_count: u32,
    quantity_variable: bool,
}

#[derive(Debug, Clone)]
struct MachineDefinition {
    id: String,
    title: String,
    icon_item: String,
    block_items: Vec<String>,
}

fn qualified_id(value: &str, mod_id: &str) -> String {
    let value = value.trim();
    if value.contains(':') {
        value.to_owned()
    } else {
        format!("{mod_id}:{value}")
    }
}

fn safe_path(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '/' | '.') {
            output.push(character.to_ascii_lowercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    let output = output.trim_matches(|character| matches!(character, '_' | '/' | '.'));
    if output.is_empty() { "unknown".to_owned() } else { output.to_owned() }
}

fn java_quote(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => output.push(' '),
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn title_case(value: &str) -> String {
    value
        .split(|character: char| character == '_' || character == '-' || character == '/')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn item_count_range(entry: &Value) -> (u32, u32) {
    let mut minimum = entry.get("count").and_then(Value::as_u64).map(|v| v as u32);
    let mut maximum = minimum;
    if let Some(functions) = entry.get("functions").and_then(Value::as_array) {
        for function in functions {
            let name = function.get("function").and_then(Value::as_str).unwrap_or_default();
            if !name.ends_with("set_count") {
                continue;
            }
            if let Some(count) = function.get("count") {
                match count {
                    Value::Number(number) => {
                        if let Some(value) = number.as_u64() {
                            minimum = Some(value as u32);
                            maximum = Some(value as u32);
                        }
                    }
                    Value::Object(object) => {
                        let min = object.get("min").and_then(Value::as_u64).map(|v| v as u32);
                        let max = object.get("max").and_then(Value::as_u64).map(|v| v as u32);
                        if min.is_some() || max.is_some() {
                            minimum = min.or(max).or(minimum);
                            maximum = max.or(min).or(maximum);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let minimum = minimum.unwrap_or(1);
    let maximum = maximum.unwrap_or(minimum).max(minimum);
    (minimum, maximum)
}

fn merge_acquisition(
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
    entry: AcquisitionEntry,
) {
    let key = (entry.kind.clone(), entry.source_id.clone(), entry.required_item_id.clone(), entry.item_id.clone());
    entries
        .entry(key)
        .and_modify(|existing| {
            existing.min_count = existing.min_count.min(entry.min_count);
            existing.max_count = existing.max_count.max(entry.max_count);
            existing.quantity_variable |= entry.quantity_variable
                || existing.min_count != existing.max_count;
        })
        .or_insert(entry);
}

fn loot_table_resource(resources_root: &Path, table_name: &str, namespace: &str) -> Option<(String, PathBuf)> {
    let table_id = qualified_id(table_name, namespace);
    let (table_namespace, table_path) = table_id.split_once(':')?;
    let valid_segment = |segment: &str| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
            })
    };
    if !valid_segment(table_namespace)
        || !table_path.split('/').all(valid_segment)
    {
        return None;
    }
    let singular = resources_root.join("data").join(table_namespace).join("loot_table").join(format!("{table_path}.json"));
    let plural = resources_root.join("data").join(table_namespace).join("loot_tables").join(format!("{table_path}.json"));
    let legacy_assets = resources_root.join("assets").join(table_namespace).join("loot_tables").join(format!("{table_path}.json"));
    let path = if singular.is_file() { singular } else if plural.is_file() { plural } else { legacy_assets };
    Some((table_id, path))
}

fn item_tag_resource(resources_root: &Path, tag_name: &str, namespace: &str) -> Option<(String, PathBuf)> {
    let tag_name = tag_name.strip_prefix('#').unwrap_or(tag_name);
    let tag_id = qualified_id(tag_name, namespace);
    let (tag_namespace, tag_path) = tag_id.split_once(':')?;
    let valid_segment = |segment: &str| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
            })
    };
    if !valid_segment(tag_namespace) || !tag_path.split('/').all(valid_segment) {
        return None;
    }
    let tag_root = resources_root.join("data").join(tag_namespace).join("tags");
    let singular = tag_root.join("item").join(format!("{tag_path}.json"));
    let plural = tag_root.join("items").join(format!("{tag_path}.json"));
    let path = if singular.is_file() { singular } else { plural };
    Some((tag_id, path))
}

fn add_loot_item(
    item_name: &str,
    namespace: &str,
    kind: &str,
    source_id: &str,
    source_label: &str,
    source_item_id: &str,
    min_count: u32,
    max_count: u32,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    let item_id = qualified_id(item_name, namespace);
    let id = safe_path(&format!("{kind}/{source_id}/{item_id}"));
    merge_acquisition(entries, AcquisitionEntry {
        id,
        kind: kind.to_owned(),
        source_id: source_id.to_owned(),
        source_label: source_label.to_owned(),
        source_item_id: source_item_id.to_owned(),
        required_item_id: String::new(),
        chance_description: String::new(),
        item_id,
        min_count,
        max_count,
        quantity_variable: min_count != max_count,
    });
}

fn visit_item_tag_reference(
    tag_name: &str,
    resources_root: &Path,
    namespace: &str,
    kind: &str,
    source_id: &str,
    source_label: &str,
    source_item_id: &str,
    min_count: u32,
    max_count: u32,
    visited_tags: &mut BTreeSet<String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    let Some((tag_id, path)) = item_tag_resource(resources_root, tag_name, namespace) else {
        return;
    };
    if !visited_tags.insert(tag_id.clone()) {
        return;
    }

    if let Ok(bytes) = fs::read(&path) {
        if let Ok(tag) = serde_json::from_slice::<Value>(&bytes) {
            let tag_namespace = tag_id.split_once(':').map(|(namespace, _)| namespace).unwrap_or(namespace);
            if let Some(values) = tag.get("values").and_then(Value::as_array) {
                for value in values {
                    let value_name = value.as_str().or_else(|| {
                        value.get("id").and_then(Value::as_str)
                    });
                    let Some(value_name) = value_name else { continue };
                    if let Some(nested_tag) = value_name.strip_prefix('#') {
                        visit_item_tag_reference(
                            nested_tag,
                            resources_root,
                            tag_namespace,
                            kind,
                            source_id,
                            source_label,
                            source_item_id,
                            min_count,
                            max_count,
                            visited_tags,
                            entries,
                        );
                    } else if !value_name.is_empty() {
                        add_loot_item(
                            value_name,
                            tag_namespace,
                            kind,
                            source_id,
                            source_label,
                            source_item_id,
                            min_count,
                            max_count,
                            entries,
                        );
                    }
                }
            }
        }
    }

    visited_tags.remove(&tag_id);
}

fn visit_loot_table_reference(
    table_name: &str,
    resources_root: &Path,
    namespace: &str,
    kind: &str,
    source_id: &str,
    source_label: &str,
    source_item_id: &str,
    visited_tables: &mut BTreeSet<String>,
    visited_tags: &mut BTreeSet<String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    let Some((table_id, path)) = loot_table_resource(resources_root, table_name, namespace) else {
        return;
    };
    if !visited_tables.insert(table_id.clone()) {
        return;
    }

    if let Ok(bytes) = fs::read(&path) {
        if let Ok(table) = serde_json::from_slice::<Value>(&bytes) {
            if let Some(pools) = table.get("pools").and_then(Value::as_array) {
                let table_namespace = table_id.split_once(':').map(|(namespace, _)| namespace).unwrap_or(namespace);
                for pool in pools {
                    if let Some(pool_entries) = pool.get("entries").and_then(Value::as_array) {
                        for entry in pool_entries {
                            visit_loot_entry(
                                entry,
                                resources_root,
                                table_namespace,
                                kind,
                                source_id,
                                source_label,
                                source_item_id,
                                visited_tables,
                                visited_tags,
                                entries,
                            );
                        }
                    }
                }
            }
        }
    }

    visited_tables.remove(&table_id);
}

fn visit_loot_entry(
    entry: &Value,
    resources_root: &Path,
    namespace: &str,
    kind: &str,
    source_id: &str,
    source_label: &str,
    source_item_id: &str,
    visited_tables: &mut BTreeSet<String>,
    visited_tags: &mut BTreeSet<String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    let entry_type = entry.get("type").and_then(Value::as_str).unwrap_or_default();
    if entry_type.ends_with(":item") || entry_type == "item" {
        if let Some(item_name) = entry.get("name").and_then(Value::as_str) {
            let (min_count, max_count) = item_count_range(entry);
            add_loot_item(
                item_name,
                namespace,
                kind,
                source_id,
                source_label,
                source_item_id,
                min_count,
                max_count,
                entries,
            );
        }
    } else if entry_type.ends_with(":tag") || entry_type == "tag" {
        if let Some(tag_name) = entry.get("name").and_then(Value::as_str) {
            let (min_count, max_count) = item_count_range(entry);
            visit_item_tag_reference(
                tag_name,
                resources_root,
                namespace,
                kind,
                source_id,
                source_label,
                source_item_id,
                min_count,
                max_count,
                visited_tags,
                entries,
            );
        }
    } else if entry_type.ends_with(":loot_table") || entry_type == "loot_table" {
        if let Some(table_name) = entry.get("name").and_then(Value::as_str) {
            visit_loot_table_reference(
                table_name,
                resources_root,
                namespace,
                kind,
                source_id,
                source_label,
                source_item_id,
                visited_tables,
                visited_tags,
                entries,
            );
        }
    }

    for key in ["children", "entries"] {
        if let Some(children) = entry.get(key).and_then(Value::as_array) {
            for child in children {
                visit_loot_entry(
                    child,
                    resources_root,
                    namespace,
                    kind,
                    source_id,
                    source_label,
                    source_item_id,
                    visited_tables,
                    visited_tags,
                    entries,
                );
            }
        }
    }
}

fn source_item_for_loot_group(group: &str, source_id: &str) -> (String, String) {
    match group {
        "entities" => (
            format!("{source_id}_spawn_egg"),
            format!("Mob drops · {}", title_case(source_id.rsplit(':').next().unwrap_or(source_id))),
        ),
        "blocks" => (
            source_id.to_owned(),
            format!("Block drops · {}", title_case(source_id.rsplit(':').next().unwrap_or(source_id))),
        ),
        "fishing" => ("minecraft:fishing_rod".to_owned(), "Fishing loot".to_owned()),
        "archaeology" => ("minecraft:brush".to_owned(), "Archaeology loot".to_owned()),
        "chests" => ("minecraft:chest".to_owned(), "Chest loot".to_owned()),
        "gameplay" => ("minecraft:chest".to_owned(), "Gameplay loot".to_owned()),
        _ => ("minecraft:chest".to_owned(), "Other loot".to_owned()),
    }
}

fn scan_loot_tables(
    resources_root: &Path,
    entity_names: &BTreeMap<String, String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<()> {
    let data_root = resources_root.join("data");
    if !data_root.exists() {
        return Ok(());
    }

    for file in WalkDir::new(&data_root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !file.file_type().is_file()
            || file.path().extension().and_then(|extension| extension.to_str()) != Some("json")
        {
            continue;
        }
        let relative = match file.path().strip_prefix(&data_root) {
            Ok(relative) => relative,
            Err(_) => continue,
        };
        let parts = relative
            .components()
            .filter_map(|component| component.as_os_str().to_str().map(str::to_owned))
            .collect::<Vec<_>>();
        if parts.len() < 4 || !matches!(parts[1].as_str(), "loot_table" | "loot_tables") {
            continue;
        }

        let namespace = parts[0].clone();
        let group = parts[2].as_str();
        let Some(kind) = (match group {
            "entities" => Some("mob_drop"),
            "blocks" => Some("block_drop"),
            "chests" | "fishing" | "archaeology" | "gameplay" => Some("other_loot"),
            _ => None,
        }) else {
            continue;
        };

        let mut table_parts = parts[3..].to_vec();
        if let Some(last) = table_parts.last_mut() {
            *last = last.trim_end_matches(".json").to_owned();
        }
        let table_name = table_parts.join("/");
        if table_name.is_empty() {
            continue;
        }
        // Keep the loot-table group in the acquisition source key, but use
        // the registry-backed id (without the group prefix) for the item
        // that represents the acquisition source.
        let source_id = format!("{namespace}:{group}/{table_name}");
        let source_registry_id = format!("{namespace}:{table_name}");
        let (source_item_id, source_label) = if group == "entities" {
            let entity_name = entity_names.get(&source_registry_id)
                .cloned()
                .unwrap_or_else(|| title_case(&table_name));
            (
                format!("{source_registry_id}_spawn_egg"),
                format!("Mob drops · {entity_name}"),
            )
        } else {
            let (source_item_id, fallback_label) =
                source_item_for_loot_group(group, &source_registry_id);
            let label = if group == "blocks" {
                fallback_label
            } else {
                format!("{fallback_label} · {}", title_case(&table_name))
            };
            (source_item_id, label)
        };

        let Ok(bytes) = fs::read(file.path()) else { continue };
        let Ok(table) = serde_json::from_slice::<Value>(&bytes) else { continue };
        let Some(pools) = table.get("pools").and_then(Value::as_array) else { continue };
        let mut visited_tables = BTreeSet::new();
        let mut visited_tags = BTreeSet::new();
        visited_tables.insert(source_id.clone());
        for pool in pools {
            if let Some(pool_entries) = pool.get("entries").and_then(Value::as_array) {
                for entry in pool_entries {
                    visit_loot_entry(
                        entry,
                        resources_root,
                        &namespace,
                        kind,
                        &source_id,
                        &source_label,
                        &source_item_id,
                        &mut visited_tables,
                        &mut visited_tags,
                        entries,
                    );
                }
            }
        }
    }
    Ok(())
}


/// Reads legacy flat loot tables from assets/<namespace>/loot_tables/<name>.json.
fn scan_legacy_flat_loot_tables(
    resources_root: &Path,
    entity_names: &BTreeMap<String, String>,
    block_names: &BTreeSet<String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<usize> {
    let root = resources_root.join("assets");
    if !root.exists() { return Ok(0); }
    let mut recovered = 0usize;
    for file in WalkDir::new(&root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !file.file_type().is_file() || file.path().extension().and_then(|extension| extension.to_str()) != Some("json") { continue; }
        let Ok(relative) = file.path().strip_prefix(&root) else { continue };
        let parts = relative.components().filter_map(|component| component.as_os_str().to_str().map(str::to_owned)).collect::<Vec<_>>();
        if parts.len() < 3 || parts[1] != "loot_tables" { continue; }
        let namespace = &parts[0];
        let mut table_parts = parts[2..].to_vec();
        if let Some(last) = table_parts.last_mut() { *last = last.trim_end_matches(".json").to_owned(); }
        let group = table_parts.first().filter(|part| matches!(
            part.as_str(), "entities" | "entity" | "blocks" | "block" | "chests" | "fishing" | "archaeology" | "gameplay"
        )).cloned();
        if group.is_some() { table_parts.remove(0); }
        let table_name = table_parts.join("/");
        if table_name.is_empty() { continue; }
        let registry_id = format!("{namespace}:{table_name}");
        let group = group.unwrap_or_else(|| {
            if entity_names.contains_key(&registry_id) { "entities".to_owned() }
            else if block_names.contains(&registry_id) { "blocks".to_owned() }
            else { "loot_tables".to_owned() }
        });
        let (kind, source_item_id, source_label) = match group.as_str() {
            "entities" | "entity" => {
                let name = entity_names.get(&registry_id).cloned().unwrap_or_else(|| title_case(&table_name));
                ("mob_drop", format!("{registry_id}_spawn_egg"), format!("Mob drops · {name}"))
            }
            "blocks" | "block" => (
                "block_drop", registry_id.clone(), format!("Block drops · {}", title_case(&table_name))
            ),
            _ => (
                "other_loot", "minecraft:chest".to_owned(), format!("Loot table · {}", title_case(&table_name))
            ),
        };
        let source_id = format!("{namespace}:{group}/{table_name}");
        let Ok(bytes) = fs::read(file.path()) else { continue };
        let Ok(table) = serde_json::from_slice::<Value>(&bytes) else { continue };
        let Some(pools) = table.get("pools").and_then(Value::as_array) else { continue };
        let mut visited_tables = BTreeSet::new();
        let mut visited_tags = BTreeSet::new();
        visited_tables.insert(registry_id);
        for pool in pools {
            if let Some(pool_entries) = pool.get("entries").and_then(Value::as_array) {
                for entry in pool_entries {
                    visit_loot_entry(entry, resources_root, namespace, kind, &source_id, &source_label,
                        &source_item_id, &mut visited_tables, &mut visited_tags, entries);
                }
            }
        }
        recovered += 1;
    }
    Ok(recovered)
}

fn legacy_acquisition_block_ids(
    resources_root: &Path,
    mod_id: &str,
    mining_bonus_drops: &[crate::conversion::combat::plan::NativeMiningBonusDropRule],
    interactions: &LegacyMobInteractionReport,
) -> BTreeSet<String> {
    let qualify = |value: &str| if value.contains(':') { value.to_owned() } else { format!("{mod_id}:{value}") };
    let mut result = BTreeSet::new();
    for rule in mining_bonus_drops { result.extend(rule.block_registry_names.iter().map(|value| qualify(value))); }
    for harvest in &interactions.special_harvests { result.insert(qualify(&harvest.registry_name)); }
    for interaction in &interactions.block_interactions { result.insert(qualify(&interaction.registry_name)); }
    for drop in &interactions.projectile_block_drops { result.insert(qualify(&drop.required_block_registry_name)); }
    let root = resources_root.join("assets");
    if root.exists() {
        for file in WalkDir::new(&root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !file.file_type().is_file() || file.path().extension().and_then(|extension| extension.to_str()) != Some("json") { continue; }
            let Ok(relative) = file.path().strip_prefix(&root) else { continue };
            let parts = relative.components().filter_map(|component| component.as_os_str().to_str().map(str::to_owned)).collect::<Vec<_>>();
            if parts.len() < 3 || parts[1] != "blockstates" { continue; }
            let mut name = parts[2..].to_vec();
            if let Some(last) = name.last_mut() { *last = last.trim_end_matches(".json").to_owned(); }
            let path = name.join("/");
            if !path.is_empty() { result.insert(format!("{}:{path}", parts[0])); }
        }
    }
    result
}

fn compact_identifier(value: &str) -> String {
    value.chars().filter(|character| character.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn identifier_tokens(value: &str) -> Vec<String> {
    value.split(|character: char| !character.is_ascii_alphanumeric())
        .map(str::to_ascii_lowercase)
        .filter(|token| token.len() >= 3 && !matches!(token.as_str(), "the" | "and" | "for" | "with" | "from"))
        .collect()
}

fn candidate_with_path(candidates: &BTreeMap<String, String>, namespace: &str, path: &str) -> Option<String> {
    candidates.keys().find(|id| {
        id.split_once(':').is_some_and(|(candidate_namespace, candidate_path)| {
            candidate_namespace == namespace && candidate_path.eq_ignore_ascii_case(path)
        })
    }).cloned()
}

fn candidate_paths_with_prefix(candidates: &BTreeMap<String, String>, namespace: &str, prefix: &str, excluded: &[&str]) -> Vec<String> {
    candidates.keys().filter(|id| {
        let Some((candidate_namespace, raw_path)) = id.split_once(':') else { return false };
        let path = raw_path.to_ascii_lowercase();
        candidate_namespace == namespace && path.starts_with(prefix)
            && !excluded.iter().any(|excluded| path == *excluded)
    }).cloned().collect()
}

fn resolve_jei_description_items(
    namespace: &str,
    hint: &str,
    category: &str,
    description: &str,
    fluids: &[NativeFluidSource],
    candidates: &BTreeMap<String, String>,
) -> Vec<String> {
    let compact_hint = compact_identifier(hint);
    if compact_hint.is_empty() { return Vec::new(); }

    // The Acid collection entry is an item-backed fluid container, not the
    // fluid block. Resolve it from the recovered fluid record so custom bucket
    // registry names remain intact and never synthesize a guessed item ID.
    if category == "misc" && hint == "acidbucket" {
        let description = compact_identifier(description);
        let matching_buckets = fluids.iter().filter_map(|fluid| {
            let fluid_tokens = identifier_tokens(&fluid.registry_name);
            if fluid_tokens.len() < 2 || !fluid_tokens.iter().all(|token| description.contains(token)) {
                return None;
            }
            let bucket_id = qualified_id(&fluid.bucket_registry_name, namespace);
            candidates.contains_key(&bucket_id).then_some(bucket_id)
        }).collect::<BTreeSet<_>>();
        return if matching_buckets.len() == 1 {
            matching_buckets.into_iter().collect()
        } else {
            Vec::new()
        };
    }

    if category == "chemistryclays" {
        return candidate_with_path(candidates, namespace, &format!("{hint}_catenation_pouch")).into_iter().collect();
    }
    if category == "ingots" {
        return candidate_with_path(candidates, namespace, &format!("{hint}_ingot")).into_iter().collect();
    }
    if category == "machines" {
        let exact = match hint {
            "engine" => Some("combustion_engine"),
            "fusion" => Some("fusion_table"),
            _ => None,
        };
        if let Some(path) = exact {
            return candidate_with_path(candidates, namespace, path).into_iter().collect();
        }
        if hint == "irg" {
            return candidates.iter().filter(|(id, display)| {
                id.split_once(':').is_some_and(|(candidate_namespace, _)| candidate_namespace == namespace)
                    && compact_identifier(display) == "interdimensionalriftgenerator"
            }).map(|(id, _)| id.clone()).collect();
        }
    }
    if category == "minigames.map" {
        return candidate_with_path(candidates, namespace, &format!("map_{hint}")).into_iter().collect();
    }
    if category == "misc" && hint == "claysupports" {
        return ["clay_support_base", "clay_support_cap", "clay_reinforcement"]
            .iter().filter_map(|path| candidate_with_path(candidates, namespace, path)).collect();
    }
    if category == "misc" && hint == "essence" {
        return ["luminescent_cubes", "gloominessence_cubes"]
            .iter().filter_map(|path| candidate_with_path(candidates, namespace, path)).collect();
    }
    if category == "unknown" && hint == "lifeforce" {
        return candidate_with_path(candidates, namespace, "contained_lifeforce").into_iter().collect();
    }
    if category == "unknown" && hint == "fossils" {
        return candidate_paths_with_prefix(candidates, namespace, "fossil_", &["fossil_finder", "fossil_combiner"]);
    }
    if category == "unknown" && hint == "scroll" {
        return candidate_with_path(candidates, namespace, "scroll_of_redirection").into_iter().collect();
    }
    if category == "unknown" && hint == "watchfuleye" {
        return candidate_paths_with_prefix(candidates, namespace, "watchful_eye_", &[]);
    }
    if category == "unknown" && hint == "droidlocation" {
        return candidate_paths_with_prefix(candidates, namespace, "droidlocationdata_", &[]);
    }

    let mut ranked = Vec::<(usize, String)>::new();
    for (id, display) in candidates {
        if !id.split_once(':').is_some_and(|(candidate_namespace, _)| candidate_namespace == namespace) { continue; }
        let path = id.rsplit(':').next().unwrap_or(id);
        let compact_path = compact_identifier(path);
        if compact_path == compact_hint { ranked.push((10_000 + compact_path.len(), id.clone())); continue; }
        let tokens = identifier_tokens(path);
        let matching = tokens.iter().filter(|token| compact_hint.contains(token.as_str())).collect::<BTreeSet<_>>();
        if !tokens.is_empty() && matching.len() == tokens.len() {
            ranked.push((100 + matching.iter().map(|token| token.len()).sum::<usize>(), id.clone()));
            continue;
        }
        let name_tokens = identifier_tokens(display);
        let name_matching = name_tokens.iter().filter(|token| compact_hint.contains(token.as_str())).collect::<BTreeSet<_>>();
        if !name_tokens.is_empty() && name_matching.len() == name_tokens.len() {
            ranked.push((50 + name_matching.iter().map(|token| token.len()).sum::<usize>(), id.clone()));
        }
    }
    ranked.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
    let Some((score, id)) = ranked.first().cloned() else { return Vec::new() };
    if ranked.get(1).is_some_and(|next| next.0 == score && next.1 != id) { return Vec::new(); }
    vec![id]
}

fn is_placeholder_jei_overview(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    ["(minigame)", "(item used)", "(block used)", "(tool used)", "(item)", "(block)"]
        .iter().any(|placeholder| value.contains(placeholder))
}

/// Turns the source mod's own description.<namespace>.jei.* keys into obtaining recipes.
fn scan_legacy_jei_descriptions(
    resources_root: &Path,
    fluids: &[NativeFluidSource],
    registered_content_candidates: &BTreeMap<String, String>,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<usize> {
    let root = resources_root.join("assets");
    if !root.exists() { return Ok(0); }
    let mut candidates = BTreeMap::<String, String>::new();
    let mut descriptions = BTreeMap::<String, String>::new();
    let mut translations = BTreeMap::<String, String>::new();
    let mut language_files = WalkDir::new(&root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|extension| extension.to_str())
            .is_some_and(|extension| matches!(extension, "lang" | "json")))
        .collect::<Vec<_>>();
    language_files.sort_by_key(|entry| {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if name.starts_with("en_us") { 0 } else { 1 }
    });
    for file in language_files {
        let Ok(relative) = file.path().strip_prefix(&root) else { continue };
        let parts = relative.components().filter_map(|component| component.as_os_str().to_str().map(str::to_owned)).collect::<Vec<_>>();
        if parts.len() < 3 || parts[1] != "lang" { continue; }
        let mut values = BTreeMap::<String, String>::new();
        match file.path().extension().and_then(|extension| extension.to_str()) {
            Some("lang") => {
                let Ok(text) = fs::read_to_string(file.path()) else { continue };
                for line in text.lines() {
                    let line = line.trim_start_matches('\u{feff}').trim();
                    if line.is_empty() || line.starts_with('#') { continue; }
                    if let Some((key, value)) = line.split_once('=') { values.entry(key.trim().to_owned()).or_insert_with(|| value.trim().to_owned()); }
                }
            }
            Some("json") => {
                let Ok(bytes) = fs::read(file.path()) else { continue };
                let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(&bytes) else { continue };
                for (key, value) in object { if let Some(value) = value.as_str() { values.entry(key).or_insert(value.to_owned()); } }
            }
            _ => continue,
        }
        for (key, value) in values {
            if key.strip_prefix("description.").is_some_and(|after| after.contains(".jei.")) {
                descriptions.entry(key).or_insert(value);
            } else if key.starts_with("item.") || key.starts_with("tile.") || key.starts_with("block.") {
                translations.entry(format!("{}|{}", parts[0], key)).or_insert(value);
            }
        }
    }
    for file in WalkDir::new(&root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !file.file_type().is_file() || file.path().extension().and_then(|extension| extension.to_str()) != Some("json") { continue; }
        let Ok(relative) = file.path().strip_prefix(&root) else { continue };
        let parts = relative.components().filter_map(|component| component.as_os_str().to_str().map(str::to_owned)).collect::<Vec<_>>();
        let path_parts = if parts.len() >= 4 && parts[1] == "models" && parts[2] == "item" {
            parts[3..].to_vec()
        } else if parts.len() >= 3 && parts[1] == "blockstates" {
            parts[2..].to_vec()
        } else {
            continue;
        };
        let mut path_parts = path_parts;
        if let Some(last) = path_parts.last_mut() { *last = last.trim_end_matches(".json").to_owned(); }
        let path = path_parts.join("/");
        if !path.is_empty() { candidates.entry(format!("{}:{path}", parts[0])).or_insert_with(|| title_case(&path)); }
    }
    for (compound, display) in &translations {
        let Some((namespace, key)) = compound.split_once('|') else { continue };
        let raw = key.strip_prefix("item.").or_else(|| key.strip_prefix("tile.")).or_else(|| key.strip_prefix("block."));
        let Some(raw) = raw else { continue };
        let mut parts = raw.split('.').collect::<Vec<_>>();
        if parts.last().is_some_and(|part| matches!(*part, "name" | "desc" | "description" | "tooltip")) { parts.pop(); }
        if parts.first().is_some_and(|part| *part == namespace) { parts.remove(0); }
        if !parts.is_empty() {
            candidates.entry(format!("{namespace}:{}", parts.join("/")))
                .and_modify(|name| *name = display.clone())
                .or_insert_with(|| display.clone());
        }
    }
    // Include registered items and blocks even when no model JSON or language
    // key was recovered; otherwise their obtaining methods disappear entirely.
    for (id, display) in registered_content_candidates {
        let path = id.rsplit(':').next().unwrap_or(id);
        let fallback = if display == path { title_case(path) } else { display.clone() };
        candidates.entry(id.clone()).or_insert(fallback);
    }

    let mut category_overviews = BTreeMap::<(String, String), String>::new();
    let mut individual_descriptions = Vec::<(String, String, String, String, String)>::new();
    for (key, description) in descriptions {
        let Some(after) = key.strip_prefix("description.") else { continue };
        let Some((source_namespace, method)) = after.split_once(".jei.") else { continue };
        if method.is_empty() { continue; }
        if !method.contains('.') {
            category_overviews.entry((source_namespace.to_owned(), method.to_owned()))
                .or_insert(description);
            continue;
        }
        let mut parts = method.split('.').collect::<Vec<_>>();
        let Some(hint) = parts.pop() else { continue };
        if hint.is_empty() || parts.is_empty() { continue; }
        individual_descriptions.push((
            key.clone(), source_namespace.to_owned(), parts.join("."), hint.to_owned(), description
        ));
    }

    let mut recovered = 0usize;
    for (key, source_namespace, category, hint, description) in individual_descriptions {
        let item_ids = resolve_jei_description_items(
            &source_namespace, &hint, &category, &description, fluids, &candidates
        );
        let category_tokens = category.split('.').collect::<Vec<_>>();
        let mut overview_parts = Vec::new();
        for depth in 1..=category_tokens.len() {
            let category_prefix = category_tokens[..depth].join(".");
            if let Some(overview) = category_overviews.get(&(source_namespace.clone(), category_prefix)) {
                if !overview.is_empty() && !description.contains(overview) && !is_placeholder_jei_overview(overview) {
                    overview_parts.push(overview.clone());
                }
            }
        }
        let full_description = if overview_parts.is_empty() {
            description.clone()
        } else {
            format!("{}\n{}", overview_parts.join("\n"), description)
        };
        for item_id in item_ids {
            let display = candidates.get(&item_id).cloned().unwrap_or_else(|| title_case(item_id.rsplit(':').next().unwrap_or(&item_id)));
            merge_acquisition(entries, AcquisitionEntry {
                id: safe_path(&format!("jei_description/{key}/{}", item_id.replace(':', "_"))),
                kind: "special_method".to_owned(),
                source_id: key.clone(),
                source_label: format!("Legacy JEI · {display}"),
                source_item_id: String::new(),
                required_item_id: String::new(),
                chance_description: full_description.clone(),
                item_id,
                min_count: 1,
                max_count: 1,
                quantity_variable: false,
            });
            recovered += 1;
        }
    }
    Ok(recovered)
}

fn scan_legacy_mob_drops(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    entities: &[EntityMetadata],
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<usize> {
    let entity_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity");
    let drop_pattern = Regex::new(
        r#"LegacyDrops\.drop\(this,\s*"([^"]+)"\s*,\s*([^)]+)\)"#,
    )?;
    let mut recovered = 0usize;
    for entity in entities {
        // EntityMetadata may retain a fully-qualified source class name, while
        // generated entity Java uses only the simple class name.
        let simple_class = entity.class_name.rsplit(['/', '.']).next().unwrap_or(&entity.class_name);
        let path = entity_dir.join(format!("Converted{simple_class}.java"));
        let Ok(source) = fs::read_to_string(&path) else { continue };
        let source_id = qualified_id(&entity.registry_name, mod_id);
        let source_item_id = format!("{source_id}_spawn_egg");
        for capture in drop_pattern.captures_iter(&source) {
            let Some(item_name) = capture.get(1).map(|value| value.as_str()) else { continue };
            let item_id = qualified_id(item_name, mod_id);
            let count_expression = capture.get(2).map(|value| value.as_str().trim()).unwrap_or("1");
            let fixed_count = count_expression.parse::<u32>().ok();
            let count = fixed_count.unwrap_or(1);
            let id = safe_path(&format!("legacy_mob/{source_id}/{item_id}"));
            merge_acquisition(entries, AcquisitionEntry {
                id,
                kind: "mob_drop".to_owned(),
                source_id: source_id.clone(),
                source_label: if fixed_count.is_some() {
                    format!("Mob drops · {}", entity.display_name)
                } else {
                    format!("Mob drops · {} (dynamic count)", entity.display_name)
                },
                source_item_id: source_item_id.clone(),
                required_item_id: String::new(),
                chance_description: String::new(),
                item_id,
                min_count: count,
                max_count: count,
                quantity_variable: fixed_count.is_none(),
            });
            recovered += 1;
        }
    }
    Ok(recovered)
}

fn scan_legacy_chest_hooks(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<usize> {
    let path = output_root
        .join("src/main/java")
        .join(package.replace('.', "/"))
        .join("registry/LegacyChestHooks.java");
    let Ok(source) = fs::read_to_string(path) else {
        return Ok(0);
    };
    let pattern = Regex::new(
        r#"add\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\);"#,
    )?;
    let mut rows = Vec::new();
    let mut total_weights = BTreeMap::<String, u32>::new();
    for capture in pattern.captures_iter(&source) {
        let table = capture[1].to_owned();
        let item = capture[2].to_owned();
        let minimum = capture[3].parse::<u32>().unwrap_or(1).max(1);
        let maximum = capture[4].parse::<u32>().unwrap_or(minimum).max(minimum);
        let weight = capture[5].parse::<u32>().unwrap_or(1).max(1);
        *total_weights.entry(table.clone()).or_insert(0) += weight;
        rows.push((table, item, minimum, maximum, weight));
    }

    for (table, item, minimum, maximum, weight) in &rows {
        let item_id = qualified_id(item, mod_id);
        let table_name = table.rsplit('/').next().unwrap_or(table);
        let total = total_weights.get(table).copied().unwrap_or(*weight);
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("legacy_chest/{table}/{item_id}")),
            kind: "other_loot".to_owned(),
            source_id: table.to_owned(),
            source_label: format!("Legacy chest loot · {}", title_case(table_name)),
            source_item_id: "minecraft:chest".to_owned(),
            required_item_id: String::new(),
            chance_description: format!("Weighted custom pool: {weight} of {total}"),
            item_id,
            min_count: *minimum,
            max_count: *maximum,
            quantity_variable: minimum != maximum,
        });
    }

    Ok(rows.len())
}

fn add_mining_bonus_drops(
    mod_id: &str,
    rules: &[crate::conversion::combat::plan::NativeMiningBonusDropRule],
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    for rule in rules {
        let tool_id = qualified_id(&rule.tool_registry_name, mod_id);
        let drop_id = qualified_id(&rule.drop_registry_name, mod_id);
        let denominator = rule.chance_denominator.max(1);
        let chance_description = if denominator == 1 {
            "Chance: guaranteed".to_owned()
        } else {
            format!("Chance: 1 in {denominator}")
        };
        for block in &rule.block_registry_names {
            let block_id = qualified_id(block, mod_id);
            let source_name = title_case(block_id.rsplit(':').next().unwrap_or(&block_id));
            merge_acquisition(entries, AcquisitionEntry {
                id: safe_path(&format!("mining_bonus/{block_id}/{tool_id}/{drop_id}")),
                kind: "block_drop".to_owned(),
                source_id: block_id.clone(),
                source_label: format!("Bonus mining drop · {source_name}"),
                source_item_id: block_id,
                required_item_id: tool_id.clone(),
                chance_description: chance_description.clone(),
                item_id: drop_id.clone(),
                min_count: rule.quantity.max(1),
                max_count: rule.quantity.max(1),
                quantity_variable: false,
            });
        }
    }
}

fn add_legacy_block_acquisitions(
    mod_id: &str,
    interactions: &LegacyMobInteractionReport,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    for harvest in &interactions.special_harvests {
        let Some(output_item) = harvest.output_item.as_deref() else { continue };
        let source_id = qualified_id(&harvest.registry_name, mod_id);
        let item_id = qualified_id(output_item, mod_id);
        let required_item_id = harvest.required_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        if harvest.output_max_count == 0 {
            continue;
        }
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("special_harvest/{source_id}/{required_item_id}/{item_id}")),
            kind: "block_drop".to_owned(),
            source_id: source_id.clone(),
            source_label: format!(
                "Special harvest · {}",
                title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
            ),
            source_item_id: source_id,
            required_item_id,
            chance_description: if harvest.required_item_offhand {
                "Requires the tool in the offhand".to_owned()
            } else {
                String::new()
            },
            item_id,
            min_count: harvest.output_min_count,
            max_count: harvest.output_max_count.max(harvest.output_min_count),
            quantity_variable: harvest.output_min_count != harvest.output_max_count,
        });
    }

    for interaction in &interactions.block_interactions {
        let source_id = qualified_id(&interaction.registry_name, mod_id);
        let required_item_id = interaction.required_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        let rewards = if interaction.output_items.is_empty() {
            interaction.output_item.as_deref()
                .map(|item| vec![(item.to_owned(), interaction.output_count)])
                .unwrap_or_default()
        } else {
            interaction.output_items.iter()
                .map(|reward| (reward.item.clone(), reward.count))
                .collect::<Vec<_>>()
        };
        for (output_item, count) in rewards {
            if count == 0 {
                continue;
            }
            let item_id = qualified_id(&output_item, mod_id);
            let mut details = Vec::new();
            if interaction.consumes_item && !required_item_id.is_empty() {
                details.push("Consumes the required item");
            }
            if interaction.requires_not_sneaking {
                details.push("Cannot be sneaking");
            }
            merge_acquisition(entries, AcquisitionEntry {
                id: safe_path(&format!("block_interaction/{source_id}/{required_item_id}/{item_id}")),
                kind: "block_drop".to_owned(),
                source_id: source_id.clone(),
                source_label: format!(
                    "Block interaction · {}",
                    title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
                ),
                source_item_id: source_id.clone(),
                required_item_id: required_item_id.clone(),
                chance_description: details.join(" · "),
                item_id,
                min_count: count,
                max_count: count,
                quantity_variable: false,
            });
        }
    }

    for drop in &interactions.projectile_block_drops {
        let source_id = qualified_id(&drop.required_block_registry_name, mod_id);
        let item_id = qualified_id(&drop.drop_item_registry_name, mod_id);
        if drop.drop_count == 0 {
            continue;
        }
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("projectile_block/{source_id}/{}/{item_id}", drop.projectile_registry_name)),
            kind: "block_drop".to_owned(),
            source_id: source_id.clone(),
            source_label: format!(
                "Projectile block drop · {}",
                title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
            ),
            source_item_id: source_id,
            required_item_id: String::new(),
            chance_description: format!("Triggered by {}", drop.projectile_registry_name),
            item_id,
            min_count: drop.drop_count,
            max_count: drop.drop_count,
            quantity_variable: false,
        });
    }
}

fn machine_definitions(
    mod_id: &str,
    recipes: &[NativeMachineRecipePlan],
) -> Vec<MachineDefinition> {
    let mut definitions = BTreeMap::<String, MachineDefinition>::new();
    for recipe in recipes {
        let id = safe_path(&recipe.machine_id);
        let block_items = if recipe.associated_blocks.is_empty() {
            vec![qualified_id(&recipe.machine_id, mod_id)]
        } else {
            recipe.associated_blocks.iter()
                .map(|block| qualified_id(block, mod_id))
                .collect()
        };
        let icon_item = block_items.first().cloned()
            .unwrap_or_else(|| qualified_id(&recipe.machine_id, mod_id));
        definitions.entry(id.clone()).or_insert_with(|| MachineDefinition {
            id,
            title: title_case(recipe.machine_id.rsplit(':').next().unwrap_or(&recipe.machine_id)),
            icon_item,
            block_items,
        });
    }
    definitions.into_values().collect()
}

fn java_list_builder(method_name: &str, element_type: &str, entries: &[String]) -> String {
    // Keep every generated method well below the JVM's 64 KiB bytecode limit.
    // A single static List.of(...) initializer grows into one oversized <clinit>
    // when mods have thousands of loot/acquisition entries.
    const ENTRIES_PER_METHOD: usize = 24;
    let suffix = method_name.strip_prefix("create").unwrap_or(method_name);
    let mut output = format!(
        "private static List<{element_type}> {method_name}() {{\n    List<{element_type}> entries = new ArrayList<>();\n"
    );
    for chunk_index in 0..entries.len().div_ceil(ENTRIES_PER_METHOD) {
        output.push_str(&format!(
            "    append{suffix}{chunk_index}(entries);\n"
        ));
    }
    output.push_str("    return List.copyOf(entries);\n}\n\n");

    for (chunk_index, chunk) in entries.chunks(ENTRIES_PER_METHOD).enumerate() {
        output.push_str(&format!(
            "private static void append{suffix}{chunk_index}(List<{element_type}> entries) {{\n"
        ));
        for entry in chunk {
            output.push_str(&format!("    entries.add({entry});\n"));
        }
        output.push_str("}\n\n");
    }
    output
}

fn machine_definitions_java(definitions: &[MachineDefinition]) -> String {
    let entries = definitions.iter().map(|definition| {
        let block_items = definition.block_items.iter()
            .map(|item| java_quote(item))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "new MachineDefinition({}, {}, {}, new String[]{{{}}})",
            java_quote(&definition.id),
            java_quote(&definition.title),
            java_quote(&definition.icon_item),
            block_items
        )
    }).collect::<Vec<_>>();
    java_list_builder("createMachineDefinitions", "MachineDefinition", &entries)
}

fn machine_recipes_java(mod_id: &str, recipes: &[NativeMachineRecipePlan]) -> String {
    let entries = recipes.iter().map(|recipe| {
        let ingredients = recipe.ingredients.iter()
            .map(|ingredient| ingredient.item.as_deref().map(|item| qualified_id(item, mod_id)).unwrap_or_default())
            .map(|item| java_quote(&item))
            .collect::<Vec<_>>()
            .join(", ");
        let counts = recipe.ingredients.iter()
            .map(|ingredient| ingredient.count.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let catalyst = recipe.catalyst_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        let fuel = recipe.fuel_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        format!(
            "new MachineRecipe({}, {}, new String[]{{{}}}, new int[]{{{}}}, {}, {}, {}, {}, {}, {}, {}, {})",
            java_quote(&safe_path(&recipe.machine_id)),
            java_quote(&safe_path(&recipe.recipe_id)),
            ingredients,
            counts,
            java_quote(&catalyst),
            java_quote(&fuel),
            java_quote(&qualified_id(&recipe.result_item, mod_id)),
            recipe.result_count,
            java_quote(&recipe.matching_mode),
            recipe.cook_ticks,
            recipe.fuel_burn_ticks,
            recipe.runtime_supported,
        )
    }).collect::<Vec<_>>();
    java_list_builder("createMachineRecipes", "MachineRecipe", &entries)
}

fn acquisition_java(entries: &[AcquisitionEntry]) -> String {
    let entries = entries.iter().map(|entry| format!(
        "new ObtainingRecipe({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
        java_quote(&entry.id),
        java_quote(&entry.kind),
        java_quote(&entry.source_id),
        java_quote(&entry.source_label),
        java_quote(&entry.source_item_id),
        java_quote(&entry.required_item_id),
        java_quote(&entry.chance_description),
        java_quote(&entry.item_id),
        entry.min_count,
        entry.max_count,
        entry.quantity_variable,
    )).collect::<Vec<_>>();
    java_list_builder("createObtainingRecipes", "ObtainingRecipe", &entries)
}

fn generate_jei_plugin(
    package: &str,
    mod_id: &str,
    definitions: &[MachineDefinition],
    recipes: &[NativeMachineRecipePlan],
    acquisitions: &[AcquisitionEntry],
) -> String {
    let template = r#"package @PACKAGE@.client.compat.jei;

import java.util.ArrayList;
import java.util.List;

import mezz.jei.api.IModPlugin;
import mezz.jei.api.JeiPlugin;
import mezz.jei.api.gui.builder.IRecipeLayoutBuilder;
import mezz.jei.api.gui.drawable.IDrawable;
import mezz.jei.api.helpers.IGuiHelper;
import mezz.jei.api.recipe.IFocusGroup;
import mezz.jei.api.recipe.RecipeIngredientRole;
import mezz.jei.api.recipe.RecipeType;
import mezz.jei.api.recipe.category.IRecipeCategory;
import mezz.jei.api.registration.IRecipeCatalystRegistration;
import mezz.jei.api.registration.IRecipeCategoryRegistration;
import mezz.jei.api.registration.IRecipeRegistration;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

@JeiPlugin
public final class ModportJeiPlugin implements IModPlugin {
    private static final String MOD_ID = "@MOD_ID@";
    private static final List<MachineDefinition> MACHINE_DEFINITIONS = createMachineDefinitions();
    private static final List<MachineRecipe> MACHINE_RECIPES = createMachineRecipes();
    private static final List<ObtainingRecipe> OBTAINING_RECIPES = createObtainingRecipes();

    @DATA_BUILDERS@

    private static final RecipeType<ObtainingRecipe> MOB_DROPS = RecipeType.create(MOD_ID, "obtaining/mob_drops", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> BLOCK_DROPS = RecipeType.create(MOD_ID, "obtaining/block_drops", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> OTHER_LOOT = RecipeType.create(MOD_ID, "obtaining/other_loot", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> SPECIAL_METHODS = RecipeType.create(MOD_ID, "obtaining/special_methods", ObtainingRecipe.class);

    private final List<MachineCategory> machineCategories = new ArrayList<>();

    @Override
    public ResourceLocation getPluginUid() {
        return ResourceLocation.fromNamespaceAndPath(MOD_ID, "recipe_viewer");
    }

    @Override
    public void registerCategories(IRecipeCategoryRegistration registration) {
        IGuiHelper gui = registration.getJeiHelpers().getGuiHelper();
        machineCategories.clear();
        for (MachineDefinition definition : MACHINE_DEFINITIONS) {
            MachineCategory category = new MachineCategory(gui, definition);
            machineCategories.add(category);
            registration.addRecipeCategories(category);
        }
        if (hasKind("mob_drop")) registration.addRecipeCategories(new ObtainingCategory(gui, MOB_DROPS, "Mob Drops", Items.SPAWNER));
        if (hasKind("block_drop")) registration.addRecipeCategories(new ObtainingCategory(gui, BLOCK_DROPS, "Block Drops", Items.STONE));
        if (hasKind("other_loot")) registration.addRecipeCategories(new ObtainingCategory(gui, OTHER_LOOT, "Other Loot", Items.CHEST));
        if (hasKind("special_method")) registration.addRecipeCategories(new ObtainingCategory(gui, SPECIAL_METHODS, "Special Methods", Items.BOOK));
    }

    @Override
    public void registerRecipes(IRecipeRegistration registration) {
        for (MachineCategory category : machineCategories) {
            registration.addRecipes(category.recipeType, MACHINE_RECIPES.stream()
                .filter(recipe -> recipe.machineId.equals(category.definition.id)).toList());
        }
        if (hasKind("mob_drop")) registration.addRecipes(MOB_DROPS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("mob_drop")).toList());
        if (hasKind("block_drop")) registration.addRecipes(BLOCK_DROPS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("block_drop")).toList());
        if (hasKind("other_loot")) registration.addRecipes(OTHER_LOOT, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("other_loot")).toList());
        if (hasKind("special_method")) registration.addRecipes(SPECIAL_METHODS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("special_method")).toList());
    }

    @Override
    public void registerRecipeCatalysts(IRecipeCatalystRegistration registration) {
        for (MachineCategory category : machineCategories) {
            for (String blockId : category.definition.blockItems) {
                ItemStack block = stack(blockId, 1);
                if (!block.isEmpty()) registration.addRecipeCatalysts(category.recipeType, block);
            }
        }
    }

    private static boolean hasKind(String kind) {
        return OBTAINING_RECIPES.stream().anyMatch(recipe -> recipe.kind.equals(kind));
    }

    private static List<String> wrapDescription(String value, int maximumWidth) {
        List<String> lines = new ArrayList<>();
        StringBuilder line = new StringBuilder();
        var font = Minecraft.getInstance().font;
        for (String word : value.split("\\s+")) {
            if (word.isBlank()) continue;
            if (line.length() > 0 && font.width(line.toString() + " " + word) > maximumWidth) {
                lines.add(line.toString());
                line.setLength(0);
            }
            if (font.width(word) <= maximumWidth) {
                if (line.length() > 0) line.append(' ');
                line.append(word);
                continue;
            }
            for (int index = 0; index < word.length();) {
                int codePoint = word.codePointAt(index);
                String character = new String(Character.toChars(codePoint));
                if (line.length() > 0 && font.width(line.toString() + character) > maximumWidth) {
                    lines.add(line.toString());
                    line.setLength(0);
                }
                line.append(character);
                index += Character.charCount(codePoint);
            }
        }
        if (line.length() > 0) lines.add(line.toString());
        return lines;
    }

    private static ItemStack stack(String id, int count) {
        if (id == null || id.isBlank()) return ItemStack.EMPTY;
        ResourceLocation location = ResourceLocation.tryParse(id);
        if (location == null) return ItemStack.EMPTY;
        Item item = BuiltInRegistries.ITEM.get(location);
        if (item == Items.AIR) return ItemStack.EMPTY;
        return new ItemStack(item, Math.max(1, count));
    }

    private static ItemStack sourceStack(ObtainingRecipe recipe) {
        ItemStack source = stack(recipe.sourceItemId, 1);
        if (source.isEmpty() && recipe.kind.equals("mob_drop")) {
            return new ItemStack(Items.SPAWNER);
        }
        return source;
    }

    private static String obtainingSourceLabel(ObtainingRecipe recipe) {
        if (!recipe.kind.equals("block_drop")) return recipe.sourceLabel;
        ResourceLocation location = ResourceLocation.tryParse(recipe.sourceId);
        if (location == null || !BuiltInRegistries.BLOCK.containsKey(location)) return recipe.sourceLabel;
        String display = BuiltInRegistries.BLOCK.get(location).getName().getString();
        if (display.isBlank()) return recipe.sourceLabel;
        int separator = recipe.sourceLabel.indexOf("·");
        return separator < 0 ? display : recipe.sourceLabel.substring(0, separator + 1) + " " + display;
    }

    private static String obtainingDetails(ObtainingRecipe recipe) {
        String details = recipe.chanceDescription == null ? "" : recipe.chanceDescription;
        if (!recipe.kind.equals("block_drop") || recipe.requiredItemId.isBlank()) return details;
        ItemStack required = stack(recipe.requiredItemId, 1);
        if (required.isEmpty()) return details;
        String requirement = "Required tool: " + required.getHoverName().getString();
        return details.isBlank() ? requirement : details + " · " + requirement;
    }

    private record MachineDefinition(String id, String title, String iconItem, String[] blockItems) {}
    private record MachineRecipe(String machineId, String id, String[] ingredients, int[] counts,
                                 String catalyst, String fuel, String result, int resultCount,
                                 String matching, int cookTicks, int fuelTicks, boolean runtimeSupported) {}
    private record ObtainingRecipe(String id, String kind, String sourceId, String sourceLabel,
                                   String sourceItemId, String requiredItemId, String chanceDescription,
                                   String itemId, int minCount, int maxCount, boolean quantityVariable) {}

    private static final class MachineCategory implements IRecipeCategory<MachineRecipe> {
        private final MachineDefinition definition;
        private final RecipeType<MachineRecipe> recipeType;
        private final IDrawable background;

        private MachineCategory(IGuiHelper gui, MachineDefinition definition) {
            this.definition = definition;
            this.recipeType = RecipeType.create(MOD_ID, "machine/" + definition.id, MachineRecipe.class);
            this.background = gui.createBlankDrawable(184, 116);
            this.gui = gui;
        }

        private final IGuiHelper gui;
        @Override public RecipeType<MachineRecipe> getRecipeType() { return recipeType; }
        @Override public Component getTitle() { return Component.literal(definition.title); }
        @Override public IDrawable getBackground() { return background; }
        @Override public IDrawable getIcon() {
            ItemStack icon = stack(definition.iconItem, 1);
            return gui.createDrawableItemStack(icon.isEmpty() ? new ItemStack(Items.CRAFTING_TABLE) : icon);
        }

        @Override
        public void setRecipe(IRecipeLayoutBuilder builder, MachineRecipe recipe, IFocusGroup focuses) {
            boolean sequence = recipe.matching.equals("sequence");
            for (int index = 0; index < recipe.ingredients.length && index < 16; index++) {
                int x = sequence ? 8 + (index % 3) * 27 : 8 + (index % 4) * 22;
                int y = sequence ? 18 + (index / 3) * 24 : 8 + (index / 4) * 22;
                var slot = builder.addSlot(RecipeIngredientRole.INPUT, x, y).setStandardSlotBackground();
                String itemId = recipe.ingredients[index];
                if (itemId == null || itemId.isBlank()) continue;
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack ingredient = stack(itemId, count);
                if (!ingredient.isEmpty()) slot.addItemStack(ingredient);
            }
            if (sequence) {
                // These are the three physical inventory slots. Each numbered
                // recipe step may select whichever physical slot holds its item.
                for (int inputSlot = 0; inputSlot < 3; inputSlot++) {
                    builder.addSlot(RecipeIngredientRole.INPUT, 104, 18 + inputSlot * 24)
                        .setStandardSlotBackground();
                }
            } else {
                if (!recipe.catalyst.isBlank()) {
                    ItemStack catalyst = stack(recipe.catalyst, 1);
                    if (!catalyst.isEmpty()) builder.addSlot(RecipeIngredientRole.CATALYST, 104, 8).addItemStack(catalyst);
                }
                if (!recipe.fuel.isBlank()) {
                    ItemStack fuel = stack(recipe.fuel, 1);
                    if (!fuel.isEmpty()) builder.addSlot(RecipeIngredientRole.INPUT, 104, 38).addItemStack(fuel);
                }
            }
            ItemStack output = stack(recipe.result, recipe.resultCount);
            int outputY = sequence ? 42 : 30;
            if (!output.isEmpty()) builder.addSlot(RecipeIngredientRole.OUTPUT, 156, outputY).addItemStack(output);
        }

        @Override
        public void draw(MachineRecipe recipe, mezz.jei.api.gui.ingredient.IRecipeSlotsView slots,
                         net.minecraft.client.gui.GuiGraphics graphics, double mouseX, double mouseY) {
            if (recipe.matching.equals("sequence")) {
                for (int index = 0; index < recipe.ingredients.length && index < 9; index++) {
                    int x = 8 + (index % 3) * 27;
                    int y = 8 + (index / 3) * 24;
                    graphics.drawString(Minecraft.getInstance().font,
                        Component.literal(Integer.toString(index + 1)), x + 5, y, 0x404040, false);
                }
                graphics.drawString(Minecraft.getInstance().font, Component.literal("3 inputs"), 104, 8, 0x404040, false);
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Out"), 156, 8, 0x404040, false);
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Select the matching input each step"), 8, 85, 0x404040, false);
            } else if (recipe.fuelTicks > 0) {
                graphics.drawString(Minecraft.getInstance().font,
                    Component.literal("Fuel burn: " + recipe.fuelTicks + " ticks"), 8, 85, 0x404040, false);
            }
            graphics.drawString(Minecraft.getInstance().font, Component.literal("Mode: " + recipe.matching), 8, 96, 0x404040, false);
            if (!recipe.runtimeSupported) {
                graphics.drawString(Minecraft.getInstance().font,
                    Component.literal("Recovered only — runtime adapter incomplete"), 8, 72, 0xAA5500, false);
            }
            if (recipe.cookTicks > 0) {
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Time: " + recipe.cookTicks + " ticks"), 8, 107, 0x404040, false);
            }
        }
    }

    private static final class ObtainingCategory implements IRecipeCategory<ObtainingRecipe> {
        private final IGuiHelper gui;
        private final RecipeType<ObtainingRecipe> recipeType;
        private final String title;
        private final Item iconItem;
        private final IDrawable background;

        private ObtainingCategory(IGuiHelper gui, RecipeType<ObtainingRecipe> recipeType, String title, Item iconItem) {
            this.gui = gui;
            this.recipeType = recipeType;
            this.title = title;
            this.iconItem = iconItem;
            this.background = gui.createBlankDrawable(184, 120);
        }

        @Override public RecipeType<ObtainingRecipe> getRecipeType() { return recipeType; }
        @Override public Component getTitle() { return Component.literal(title); }
        @Override public IDrawable getBackground() { return background; }
        @Override public IDrawable getIcon() { return gui.createDrawableItemStack(new ItemStack(iconItem)); }

        @Override
        public void setRecipe(IRecipeLayoutBuilder builder, ObtainingRecipe recipe, IFocusGroup focuses) {
            ItemStack source = sourceStack(recipe);
            ItemStack required = stack(recipe.requiredItemId, 1);
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            if (!required.isEmpty()) builder.addSlot(RecipeIngredientRole.INPUT, 42, 32).addItemStack(required);
            if (!source.isEmpty()) builder.addSlot(RecipeIngredientRole.CATALYST, 8, 32).addItemStack(source);
            if (!output.isEmpty()) builder.addSlot(RecipeIngredientRole.OUTPUT, 132, 32).addItemStack(output);
        }

        @Override
        public void draw(ObtainingRecipe recipe, mezz.jei.api.gui.ingredient.IRecipeSlotsView slots,
                         net.minecraft.client.gui.GuiGraphics graphics, double mouseX, double mouseY) {
            List<String> titleLines = wrapDescription(obtainingSourceLabel(recipe), 168);
            for (int index = 0; index < titleLines.size() && index < 2; index++) {
                graphics.drawString(Minecraft.getInstance().font, Component.literal(titleLines.get(index)), 8, 7 + index * 10, 0x404040, false);
            }
            if (recipe.kind.equals("special_method")) {
                List<String> lines = wrapDescription(recipe.chanceDescription, 168);
                for (int index = 0; index < lines.size() && index < 6; index++) {
                    graphics.drawString(Minecraft.getInstance().font, Component.literal(lines.get(index)), 8, 48 + index * 11, 0x404040, false);
                }
            } else {
                String count = recipe.quantityVariable
                    ? (recipe.minCount == recipe.maxCount
                        ? "Quantity: roll-dependent"
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount + " per roll")
                    : (recipe.minCount == recipe.maxCount
                        ? "Quantity: " + recipe.minCount
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount);
                graphics.drawString(Minecraft.getInstance().font, Component.literal(count), 8, 57, 0x404040, false);
                String detailsText = obtainingDetails(recipe);
                if (!detailsText.isBlank()) {
                    List<String> details = wrapDescription(detailsText, 168);
                    for (int index = 0; index < details.size() && index < 4; index++) {
                        graphics.drawString(Minecraft.getInstance().font, Component.literal(details.get(index)), 8, 68 + index * 10, 0x404040, false);
                    }
                }
            }
        }
    }
}
"#;
    let data_builders = format!(
        "{}\n{}\n{}",
        machine_definitions_java(definitions),
        machine_recipes_java(mod_id, recipes),
        acquisition_java(acquisitions),
    );
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@DATA_BUILDERS@", &data_builders)
}

fn generate_emi_plugin(
    package: &str,
    mod_id: &str,
    definitions: &[MachineDefinition],
    recipes: &[NativeMachineRecipePlan],
    acquisitions: &[AcquisitionEntry],
) -> String {
    let data_builders = format!(
        "{}\n{}\n{}",
        machine_definitions_java(definitions),
        machine_recipes_java(mod_id, recipes),
        acquisition_java(acquisitions),
    );

    let template = r#"package @PACKAGE@.client.compat.emi;

import java.util.ArrayList;
import java.util.List;

import dev.emi.emi.api.EmiEntrypoint;
import dev.emi.emi.api.EmiPlugin;
import dev.emi.emi.api.EmiRegistry;
import dev.emi.emi.api.recipe.EmiRecipe;
import dev.emi.emi.api.recipe.EmiRecipeCategory;
import dev.emi.emi.api.stack.EmiIngredient;
import dev.emi.emi.api.stack.EmiStack;
import dev.emi.emi.api.widget.WidgetHolder;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

@EmiEntrypoint
public final class ModportEmiPlugin implements EmiPlugin {
    private static final String MOD_ID = "@MOD_ID@";
    private static final List<MachineDefinition> MACHINE_DEFINITIONS = createMachineDefinitions();
    private static final List<MachineRecipe> MACHINE_RECIPES = createMachineRecipes();
    private static final List<ObtainingRecipe> OBTAINING_RECIPES = createObtainingRecipes();

    @DATA_BUILDERS@

    private static final EmiRecipeCategory MOB_DROPS = new TitledCategory("obtaining/mob_drops", "Mob Drops", Items.SPAWNER);
    private static final EmiRecipeCategory BLOCK_DROPS = new TitledCategory("obtaining/block_drops", "Block Drops", Items.STONE);
    private static final EmiRecipeCategory OTHER_LOOT = new TitledCategory("obtaining/other_loot", "Other Loot", Items.CHEST);
    private static final EmiRecipeCategory SPECIAL_METHODS = new TitledCategory("obtaining/special_methods", "Special Methods", Items.BOOK);

    @Override
    public void register(EmiRegistry registry) {
        List<MachineDefinition> definitions = new ArrayList<>();
        for (MachineDefinition definition : MACHINE_DEFINITIONS) {
            MachineDefinition registered = definition.withCategory();
            definitions.add(registered);
            registry.addCategory(registered.category);
            for (String blockId : registered.blockItems) {
                ItemStack block = stack(blockId, 1);
                if (!block.isEmpty()) registry.addWorkstation(registered.category, EmiStack.of(block));
            }
        }

        for (MachineRecipe recipe : MACHINE_RECIPES) {
            MachineDefinition definition = definitions.stream()
                .filter(candidate -> candidate.id.equals(recipe.machineId)).findFirst().orElse(null);
            if (definition != null) registry.addRecipe(new EmiMachineRecipe(definition, recipe));
        }

        if (hasKind("mob_drop")) {
            registry.addCategory(MOB_DROPS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("mob_drop")) registry.addRecipe(new EmiObtainingRecipe(MOB_DROPS, recipe));
        }
        if (hasKind("block_drop")) {
            registry.addCategory(BLOCK_DROPS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("block_drop")) registry.addRecipe(new EmiObtainingRecipe(BLOCK_DROPS, recipe));
        }
        if (hasKind("other_loot")) {
            registry.addCategory(OTHER_LOOT);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("other_loot")) registry.addRecipe(new EmiObtainingRecipe(OTHER_LOOT, recipe));
        }
        if (hasKind("special_method")) {
            registry.addCategory(SPECIAL_METHODS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("special_method")) registry.addRecipe(new EmiObtainingRecipe(SPECIAL_METHODS, recipe));
        }
    }

    private static boolean hasKind(String kind) {
        return OBTAINING_RECIPES.stream().anyMatch(recipe -> recipe.kind.equals(kind));
    }

    private static List<String> wrapDescription(String value, int maximumWidth) {
        List<String> lines = new ArrayList<>();
        StringBuilder line = new StringBuilder();
        var font = Minecraft.getInstance().font;
        for (String word : value.split("\\s+")) {
            if (word.isBlank()) continue;
            if (line.length() > 0 && font.width(line.toString() + " " + word) > maximumWidth) {
                lines.add(line.toString());
                line.setLength(0);
            }
            if (font.width(word) <= maximumWidth) {
                if (line.length() > 0) line.append(' ');
                line.append(word);
                continue;
            }
            for (int index = 0; index < word.length();) {
                int codePoint = word.codePointAt(index);
                String character = new String(Character.toChars(codePoint));
                if (line.length() > 0 && font.width(line.toString() + character) > maximumWidth) {
                    lines.add(line.toString());
                    line.setLength(0);
                }
                line.append(character);
                index += Character.charCount(codePoint);
            }
        }
        if (line.length() > 0) lines.add(line.toString());
        return lines;
    }

    private static ItemStack stack(String id, int count) {
        if (id == null || id.isBlank()) return ItemStack.EMPTY;
        ResourceLocation location = ResourceLocation.tryParse(id);
        if (location == null) return ItemStack.EMPTY;
        Item item = BuiltInRegistries.ITEM.get(location);
        if (item == Items.AIR) return ItemStack.EMPTY;
        return new ItemStack(item, Math.max(1, count));
    }

    private static ItemStack sourceStack(ObtainingRecipe recipe) {
        return stack(recipe.sourceItemId, 1);
    }

    private static String obtainingSourceLabel(ObtainingRecipe recipe) {
        if (!recipe.kind.equals("block_drop")) return recipe.sourceLabel;
        ResourceLocation location = ResourceLocation.tryParse(recipe.sourceId);
        if (location == null || !BuiltInRegistries.BLOCK.containsKey(location)) return recipe.sourceLabel;
        String display = BuiltInRegistries.BLOCK.get(location).getName().getString();
        if (display.isBlank()) return recipe.sourceLabel;
        int separator = recipe.sourceLabel.indexOf("·");
        return separator < 0 ? display : recipe.sourceLabel.substring(0, separator + 1) + " " + display;
    }

    private static String obtainingDetails(ObtainingRecipe recipe) {
        String details = recipe.chanceDescription == null ? "" : recipe.chanceDescription;
        if (!recipe.kind.equals("block_drop") || recipe.requiredItemId.isBlank()) return details;
        ItemStack required = stack(recipe.requiredItemId, 1);
        if (required.isEmpty()) return details;
        String requirement = "Required tool: " + required.getHoverName().getString();
        return details.isBlank() ? requirement : details + " · " + requirement;
    }

    private record MachineDefinition(String id, String title, String iconItem, String[] blockItems, EmiRecipeCategory category) {
        private MachineDefinition(String id, String title, String iconItem, String[] blockItems) {
            this(id, title, iconItem, blockItems, null);
        }
        private MachineDefinition withCategory() {
            ItemStack iconStack = stack(iconItem, 1);
            EmiStack icon = iconStack.isEmpty() ? EmiStack.of(Items.CRAFTING_TABLE) : EmiStack.of(iconStack);
            EmiRecipeCategory category = new TitledCategory("machine/" + id, title, icon);
            return new MachineDefinition(id, title, iconItem, blockItems, category);
        }
    }

    private record MachineRecipe(String machineId, String id, String[] ingredients, int[] counts,
                                 String catalyst, String fuel, String result, int resultCount,
                                 String matching, int cookTicks, int fuelTicks, boolean runtimeSupported) {}

    private record ObtainingRecipe(String id, String kind, String sourceId, String sourceLabel,
                                   String sourceItemId, String requiredItemId, String chanceDescription,
                                   String itemId, int minCount, int maxCount, boolean quantityVariable) {}

    private static final class TitledCategory extends EmiRecipeCategory {
        private final Component title;
        private TitledCategory(String path, String title, Item icon) {
            this(path, title, EmiStack.of(new ItemStack(icon)));
        }
        private TitledCategory(String path, String title, EmiStack icon) {
            super(ResourceLocation.fromNamespaceAndPath(MOD_ID, path), icon);
            this.title = Component.literal(title);
        }
        @Override public Component getName() { return title; }
    }

    private static final class EmiMachineRecipe implements EmiRecipe {
        private final MachineDefinition definition;
        private final MachineRecipe recipe;
        private EmiMachineRecipe(MachineDefinition definition, MachineRecipe recipe) {
            this.definition = definition;
            this.recipe = recipe;
        }
        @Override public EmiRecipeCategory getCategory() { return definition.category; }
        @Override public ResourceLocation getId() {
            return ResourceLocation.fromNamespaceAndPath(MOD_ID, "/machine/" + recipe.machineId + "/" + recipe.id);
        }
        @Override public List<EmiIngredient> getInputs() {
            List<EmiIngredient> ingredients = new ArrayList<>();
            for (int index = 0; index < recipe.ingredients.length; index++) {
                String id = recipe.ingredients[index];
                if (id == null || id.isBlank()) continue;
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack item = stack(id, count);
                if (!item.isEmpty()) ingredients.add(EmiStack.of(item));
            }
            if (!recipe.fuel.isBlank()) {
                ItemStack fuel = stack(recipe.fuel, 1);
                if (!fuel.isEmpty()) ingredients.add(EmiStack.of(fuel));
            }
            return ingredients;
        }
        @Override public List<EmiIngredient> getCatalysts() {
            if (recipe.catalyst.isBlank()) return List.of();
            ItemStack catalyst = stack(recipe.catalyst, 1);
            return catalyst.isEmpty() ? List.of() : List.of(EmiStack.of(catalyst));
        }
        @Override public List<EmiStack> getOutputs() {
            ItemStack output = stack(recipe.result, recipe.resultCount);
            return output.isEmpty() ? List.of() : List.of(EmiStack.of(output));
        }
        @Override public int getDisplayWidth() { return 184; }
        @Override public int getDisplayHeight() { return 116; }
        @Override public void addWidgets(WidgetHolder widgets) {
            boolean sequence = recipe.matching.equals("sequence");
            for (int index = 0; index < recipe.ingredients.length && index < 16; index++) {
                String id = recipe.ingredients[index];
                int x = sequence ? 8 + (index % 3) * 27 : 8 + (index % 4) * 22;
                int y = sequence ? 18 + (index / 3) * 24 : 8 + (index / 4) * 22;
                if (sequence && index < 9) {
                    widgets.addText(Component.literal(Integer.toString(index + 1)), x + 5, y - 10, 0x404040, false);
                }
                if (id == null || id.isBlank()) {
                    // Keep the positional slot visible without making it a recipe ingredient.
                    widgets.addSlot(EmiStack.EMPTY, x, y).drawBack(true);
                    continue;
                }
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack ingredient = stack(id, count);
                if (ingredient.isEmpty()) widgets.addSlot(EmiStack.EMPTY, x, y).drawBack(true);
                else widgets.addSlot(EmiStack.of(ingredient), x, y).drawBack(true);
            }
            if (sequence) {
                widgets.addText(Component.literal("3 inputs"), 104, 8, 0x404040, false);
                for (int inputSlot = 0; inputSlot < 3; inputSlot++) {
                    widgets.addSlot(EmiStack.EMPTY, 104, 18 + inputSlot * 24).drawBack(true);
                }
                widgets.addText(Component.literal("Out"), 156, 8, 0x404040, false);
                widgets.addText(Component.literal("Select the matching input each step"), 8, 85, 0x404040, false);
            } else {
                if (!recipe.catalyst.isBlank()) {
                    ItemStack catalyst = stack(recipe.catalyst, 1);
                    if (!catalyst.isEmpty()) widgets.addSlot(EmiStack.of(catalyst), 104, 8).drawBack(true);
                }
                if (!recipe.fuel.isBlank()) {
                    ItemStack fuel = stack(recipe.fuel, 1);
                    if (!fuel.isEmpty()) widgets.addSlot(EmiStack.of(fuel), 104, 38).drawBack(true);
                }
                if (recipe.fuelTicks > 0) {
                    widgets.addText(Component.literal("Fuel burn: " + recipe.fuelTicks + " ticks"), 8, 85, 0x404040, false);
                }
            }
            ItemStack output = stack(recipe.result, recipe.resultCount);
            int outputY = sequence ? 42 : 30;
            if (!output.isEmpty()) widgets.addSlot(EmiStack.of(output), 156, outputY).drawBack(true).recipeContext(this);
            widgets.addText(Component.literal("Mode: " + recipe.matching), 8, 96, 0x404040, false);
            if (!recipe.runtimeSupported) {
                widgets.addText(Component.literal("Recovered only — runtime adapter incomplete"), 8, 72, 0xAA5500, false);
            }
            if (recipe.cookTicks > 0) widgets.addText(Component.literal("Time: " + recipe.cookTicks + " ticks"), 8, 107, 0x404040, false);
        }
    }

    private static final class EmiObtainingRecipe implements EmiRecipe {
        private final EmiRecipeCategory category;
        private final ObtainingRecipe recipe;
        private EmiObtainingRecipe(EmiRecipeCategory category, ObtainingRecipe recipe) {
            this.category = category;
            this.recipe = recipe;
        }
        @Override public EmiRecipeCategory getCategory() { return category; }
        @Override public ResourceLocation getId() {
            return ResourceLocation.fromNamespaceAndPath(MOD_ID, "/obtaining/" + recipe.kind + "/" + recipe.id);
        }
        @Override public List<EmiIngredient> getInputs() {
            if (recipe.requiredItemId.isBlank()) return List.of();
            ItemStack required = stack(recipe.requiredItemId, 1);
            return required.isEmpty() ? List.of() : List.of(EmiStack.of(required));
        }
        @Override public List<EmiIngredient> getCatalysts() {
            ItemStack source = sourceStack(recipe);
            return source.isEmpty() ? List.of() : List.of(EmiStack.of(source));
        }
        @Override public List<EmiStack> getOutputs() {
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            return output.isEmpty() ? List.of() : List.of(EmiStack.of(output));
        }
        @Override public int getDisplayWidth() { return 184; }
        @Override public int getDisplayHeight() { return 120; }
        @Override public void addWidgets(WidgetHolder widgets) {
            ItemStack source = sourceStack(recipe);
            if (!source.isEmpty()) widgets.addSlot(EmiStack.of(source), 8, 32);
            if (!recipe.requiredItemId.isBlank()) {
                ItemStack required = stack(recipe.requiredItemId, 1);
                if (!required.isEmpty()) widgets.addSlot(EmiStack.of(required), 42, 32);
            }
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            if (!output.isEmpty()) widgets.addSlot(EmiStack.of(output), 132, 32).recipeContext(this);
            List<String> titleLines = wrapDescription(obtainingSourceLabel(recipe), 168);
            for (int index = 0; index < titleLines.size() && index < 2; index++) {
                widgets.addText(Component.literal(titleLines.get(index)), 8, 7 + index * 10, 0x404040, false);
            }
            if (recipe.kind.equals("special_method")) {
                List<String> lines = wrapDescription(recipe.chanceDescription, 168);
                for (int index = 0; index < lines.size() && index < 6; index++) {
                    widgets.addText(Component.literal(lines.get(index)), 8, 48 + index * 11, 0x404040, false);
                }
            } else {
                String count = recipe.quantityVariable
                    ? (recipe.minCount == recipe.maxCount
                        ? "Quantity: roll-dependent"
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount + " per roll")
                    : (recipe.minCount == recipe.maxCount
                        ? "Quantity: " + recipe.minCount
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount);
                widgets.addText(Component.literal(count), 8, 57, 0x404040, false);
                String detailsText = obtainingDetails(recipe);
                if (!detailsText.isBlank()) {
                    List<String> details = wrapDescription(detailsText, 168);
                    for (int index = 0; index < details.size() && index < 4; index++) {
                        widgets.addText(Component.literal(details.get(index)), 8, 68 + index * 10, 0x404040, false);
                    }
                }
            }
        }
    }
}
"#;
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@DATA_BUILDERS@", &data_builders)
}

pub fn write_recipe_viewer_plugins(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    machine_recipes: &[NativeMachineRecipePlan],
    fluids: &[NativeFluidSource],
    registered_content_candidates: &BTreeMap<String, String>,
    entities: &[EntityMetadata],
    mining_bonus_drops: &[crate::conversion::combat::plan::NativeMiningBonusDropRule],
    legacy_mob_interactions: &LegacyMobInteractionReport,
) -> Result<RecipeViewerWriteResult> {
    let mut acquisitions = BTreeMap::<(String, String, String, String), AcquisitionEntry>::new();
    let entity_names = entities.iter()
        .map(|entity| (qualified_id(&entity.registry_name, mod_id), entity.display_name.clone()))
        .collect::<BTreeMap<_, _>>();
    let block_names = legacy_acquisition_block_ids(resources_root, mod_id, mining_bonus_drops, legacy_mob_interactions);
    scan_loot_tables(resources_root, &entity_names, &mut acquisitions)?;
    scan_legacy_flat_loot_tables(resources_root, &entity_names, &block_names, &mut acquisitions)?;
    scan_legacy_jei_descriptions(resources_root, fluids, registered_content_candidates, &mut acquisitions)?;
    scan_legacy_mob_drops(output_root, package, mod_id, entities, &mut acquisitions)?;
    scan_legacy_chest_hooks(output_root, package, mod_id, &mut acquisitions)?;
    add_mining_bonus_drops(mod_id, mining_bonus_drops, &mut acquisitions);
    add_legacy_block_acquisitions(mod_id, legacy_mob_interactions, &mut acquisitions);
    let acquisitions = acquisitions.into_values().collect::<Vec<_>>();
    let definitions = machine_definitions(mod_id, machine_recipes);
    let supported_machine_recipes = machine_recipes.iter().filter(|recipe| recipe.runtime_supported).count();
    let unsupported_machine_recipes = machine_recipes.len().saturating_sub(supported_machine_recipes);

    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("client/compat");
    let jei_path = java_root.join("jei/ModportJeiPlugin.java");
    let emi_path = java_root.join("emi/ModportEmiPlugin.java");
    fs::create_dir_all(jei_path.parent().expect("JEI source path has a parent"))?;
    fs::create_dir_all(emi_path.parent().expect("EMI source path has a parent"))?;
    fs::write(&jei_path, generate_jei_plugin(package, mod_id, &definitions, machine_recipes, &acquisitions))?;
    fs::write(&emi_path, generate_emi_plugin(package, mod_id, &definitions, machine_recipes, &acquisitions))?;

    let catalog_path = resources_root.join("data").join(mod_id).join("modport/acquisition_catalog.json");
    if let Some(parent) = catalog_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let catalog = json!({
        "format_version": 1,
        "machine_recipes": machine_recipes,
        "obtaining_methods": acquisitions,
        "viewer_plugins": {
            "jei": "optional",
            "emi": "optional"
        },
        "notes": [
            "Standard crafting, cooking, brewing, smithing, and stonecutting JSON recipes remain native datapack recipes and are displayed by viewer built-ins.",
            "All recovered machine recipes are listed in JEI/EMI; entries marked runtime_supported=false are informational until their machine runtime adapter is complete.",
            "Loot-table conditions and roll probabilities are retained by their original loot tables; the catalog lists possible item outputs and count ranges without inventing drop chances."
        ]
    });
    fs::write(&catalog_path, format!("{}\n", serde_json::to_string_pretty(&catalog)?))?;

    let mob_drop_entries = acquisitions.iter().filter(|entry| entry.kind == "mob_drop").count();
    let block_drop_entries = acquisitions.iter().filter(|entry| entry.kind == "block_drop").count();
    let other_loot_entries = acquisitions.iter().filter(|entry| entry.kind == "other_loot").count();
    let special_method_entries = acquisitions.iter().filter(|entry| entry.kind == "special_method").count();
    let machine_categories = definitions.len();
    let acquisition_categories = ["mob_drop", "block_drop", "other_loot", "special_method"]
        .iter().filter(|kind| acquisitions.iter().any(|entry| entry.kind.as_str() == **kind)).count();
    let catalog_relative = catalog_path.strip_prefix(resources_root).unwrap_or(&catalog_path)
        .to_string_lossy().replace('\\', "/");

    Ok(RecipeViewerWriteResult {
        report: NativeRecipeViewerReport {
            jei_categories: machine_categories + acquisition_categories,
            emi_categories: machine_categories + acquisition_categories,
            machine_categories,
            machine_recipes_registered: machine_recipes.len(),
            unsupported_machine_recipes,
            mob_drop_entries,
            block_drop_entries,
            other_loot_entries,
            special_method_entries,
            acquisition_catalog: catalog_relative.clone(),
        },
        generated_java_files: vec![
            jei_path.strip_prefix(output_root).unwrap_or(&jei_path).to_string_lossy().replace('\\', "/"),
            emi_path.strip_prefix(output_root).unwrap_or(&emi_path).to_string_lossy().replace('\\', "/"),
        ],
        generated_resource_files: vec![catalog_relative],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::recipes::machine_recipes::NativeMachineIngredient;
    use tempfile::tempdir;

    #[test]
    fn direct_mob_drops_resolve_fully_qualified_entity_classes_and_keep_a_visible_source() {
        let temp = tempdir().unwrap();
        let output = temp.path().join("output");
        let entity_dir = output.join("src/main/java/com/example/entity");
        fs::create_dir_all(&entity_dir).unwrap();
        fs::write(
            entity_dir.join("ConvertedEntityOzor.java"),
            r#"public final class ConvertedEntityOzor {
                void drops() {
                    LegacyDrops.drop(this, "lostinfinity:ozor_shard", 2);
                }
            }"#,
        ).unwrap();

        let entity = EntityMetadata {
            class_name: "xol.lostinfinity.mob.entity.boss.EntityOzor".to_owned(),
            display_name: "Ozor".to_owned(),
            registry_name: "lostinfinity:ozor".to_owned(),
            superclass: "EntityMultipleLives".to_owned(),
            width: 1.0,
            height: 2.0,
            health: 100.0,
            movement_speed: 0.3,
            attack_damage: 1.0,
            armor: 0.0,
            follow_range: 64.0,
            xp: 1,
            fire_immune: false,
            water_mob: false,
            flying_mob: true,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        };
        let mut entries = BTreeMap::new();
        let recovered = scan_legacy_mob_drops(
            &output,
            "com.example",
            "lostinfinity",
            &[entity],
            &mut entries,
        ).unwrap();

        assert_eq!(recovered, 1);
        let entry = entries.values().next().unwrap();
        assert_eq!(entry.kind, "mob_drop");
        assert_eq!(entry.source_id, "lostinfinity:ozor");
        assert_eq!(entry.source_item_id, "lostinfinity:ozor_spawn_egg");
        assert_eq!(entry.item_id, "lostinfinity:ozor_shard");
        assert_eq!(entry.min_count, 2);
        assert_eq!(entry.max_count, 2);

        let jei = generate_jei_plugin("com.example", "lostinfinity", &[], &[], &[entry.clone()]);
        let emi = generate_emi_plugin("com.example", "lostinfinity", &[], &[], &[entry.clone()]);
        for generated in [&jei, &emi] {
            assert!(generated.contains("if (source.isEmpty() && recipe.kind.equals(\\"mob_drop\\"))"));
            assert!(generated.contains("new ItemStack(Items.SPAWNER)"));
        }
    }

    #[test]
    fn legacy_grouped_entity_loot_tables_are_exposed_as_mob_drops() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let path = resources.join("assets/lostinfinity/loot_tables/entities/crabulon.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:crabulon_chitin"}]}]}"#).unwrap();
        let entities = BTreeMap::from([
            ("lostinfinity:crabulon".to_owned(), "Abyssal Crabulon".to_owned()),
        ]);
        let mut entries = BTreeMap::new();
        let scanned = scan_legacy_flat_loot_tables(&resources, &entities, &BTreeSet::new(), &mut entries).unwrap();
        assert_eq!(scanned, 1);
        let entry = entries.values().next().unwrap();
        assert_eq!(entry.kind, "mob_drop");
        assert_eq!(entry.source_id, "lostinfinity:entities/crabulon");
        assert_eq!(entry.source_item_id, "lostinfinity:crabulon_spawn_egg");
        assert_eq!(entry.item_id, "lostinfinity:crabulon_chitin");
        assert!(entry.source_label.contains("Abyssal Crabulon"));
    }

    #[test]
    fn legacy_flat_loot_tables_are_classified_using_entity_and_block_registries() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write("assets/lostinfinity/loot_tables/crabulon.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:crabulon_chitin"}]}]}"#);
        write("assets/lostinfinity/loot_tables/ancient_ore.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:ancient_fragment"}]}]}"#);
        write("assets/lostinfinity/loot_tables/other_cache.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:cache_key"}]}]}"#);

        let entities = BTreeMap::from([
            ("lostinfinity:crabulon".to_owned(), "Crabulon".to_owned()),
        ]);
        let blocks = BTreeSet::from(["lostinfinity:ancient_ore".to_owned()]);
        let mut entries = BTreeMap::new();
        let tables = scan_legacy_flat_loot_tables(&resources, &entities, &blocks, &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();

        assert_eq!(tables, 3);
        assert_eq!(values.iter().filter(|entry| entry.kind == "mob_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "block_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "other_loot").count(), 1);
        let mob = values.iter().find(|entry| entry.kind == "mob_drop").unwrap();
        assert_eq!(mob.source_item_id, "lostinfinity:crabulon_spawn_egg");
        assert_eq!(mob.item_id, "lostinfinity:crabulon_chitin");
    }

    #[test]
    fn legacy_jei_descriptions_resolve_registered_content_without_assets_or_translations() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("assets/lostinfinity/lang");
        fs::create_dir_all(&resources).unwrap();
        fs::write(
            resources.join("en_us.lang"),
            "description.lostinfinity.jei.unknown.translationbook=Win the ancient symbol interpreter game",
        ).unwrap();
        let registry = BTreeMap::from([(
            "lostinfinity:translation_book".to_owned(),
            "Translation Book".to_owned(),
        )]);
        let mut entries = BTreeMap::new();

        let recovered = scan_legacy_jei_descriptions(
            temp.path(), &[], &registry, &mut entries
        ).unwrap();

        assert_eq!(recovered, 1);
        let entry = entries.values().next().unwrap();
        assert_eq!(entry.item_id, "lostinfinity:translation_book");
        assert_eq!(entry.kind, "special_method");
    }

    #[test]
    fn legacy_jei_description_keys_become_special_method_entries_for_the_matching_items() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let lang = resources.join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, r#"
            item.incarnation_of_the_knife.name=Incarnation of the Knife
            item.colixium_catenation_pouch.name=Catenation Pouch (Colixium)
            item.colixium.name=Colixium
            description.lostinfinity.jei.misc.knifeincarnation=Click the Knife Icon, then defeat the Galaxy Spire.
            description.lostinfinity.jei.chemistryclays.colixium=Drop the ingredients into Concentrated Acid, then use the Colixium Catenation Pouch.
            description.lostinfinity.jei.misc.acidbucket=Collect Concentrated Acid in Nonexistence near Mossy Astro Rock.
        "#).unwrap();
        let knife_model = resources.join("assets/lostinfinity/models/item/incarnation_of_the_knife.json");
        let pouch_model = resources.join("assets/lostinfinity/models/item/colixium_catenation_pouch.json");
        let clay_model = resources.join("assets/lostinfinity/models/item/colixium.json");
        let acid_bucket_model = resources.join("assets/lostinfinity/models/item/concentrated_acid_bucket.json");
        for path in [&knife_model, &pouch_model, &clay_model, &acid_bucket_model] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{}").unwrap();
        }

        let fluids = vec![NativeFluidSource {
            registry_name: "concentrated_acid".into(),
            block_registry_name: "acid".into(),
            bucket_registry_name: "concentrated_acid_bucket".into(),
            source_class: "AcidFluidBlock".into(),
            source_path: "FluidInit.java".into(),
            still_texture: "blocks/concentrated_acid_still".into(),
            flowing_texture: "blocks/concentrated_acid_flow".into(),
            overlay_texture: None,
            warnings: Vec::new(),
        }];
        let mut entries = BTreeMap::new();
        let recovered = scan_legacy_jei_descriptions(&resources, &fluids, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(recovered, 3);
        assert_eq!(values.len(), 3);
        let knife = values.iter().find(|entry| entry.item_id == "lostinfinity:incarnation_of_the_knife").unwrap();
        assert_eq!(knife.kind, "special_method");
        assert!(knife.chance_description.contains("Galaxy Spire"));
        let pouch = values.iter().find(|entry| entry.item_id == "lostinfinity:colixium_catenation_pouch").unwrap();
        assert_eq!(pouch.kind, "special_method");
        assert!(pouch.chance_description.contains("Concentrated Acid"));
        let acid_bucket = values.iter().find(|entry| entry.source_id.ends_with(".acidbucket")).unwrap();
        assert_eq!(acid_bucket.item_id, "lostinfinity:concentrated_acid_bucket");
        assert!(acid_bucket.chance_description.contains("Mossy Astro Rock"));
    }

    #[test]
    fn legacy_jei_group_methods_expand_to_every_matching_registry_item() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let lang = resources.join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, r#"
            description.lostinfinity.jei.minigames.map.ingenuity=Win the Blue Labyrinth.
            description.lostinfinity.jei.minigames=Obtained by right-clicking the (minigame) starter block with (item used) and winning the mini-game.
            description.lostinfinity.jei.ingots=Ingots can be forged through the Ingot refinery within Nonexistence.
            description.lostinfinity.jei.unknown.watchfuleye=Throw Spike Balls at the corresponding Colored Tentacle Eyes.
            description.lostinfinity.jei.unknown.droidlocation=Data of Droid death.
            description.lostinfinity.jei.unknown.fossils=Use a Fossil Finder to discover these fossils.
            description.lostinfinity.jei.unknown.scroll=Given to you when the Screamer escapes.
            description.lostinfinity.jei.misc.claysupports=Use the Clay Terraformer to complete patterns.
            description.lostinfinity.jei.misc.essence=Activate Idol in Nonexistence with Illumination Stone.
            description.lostinfinity.jei.ingots.kyvorium=Create with the Meta Materializer.
            description.lostinfinity.jei.machines.irg=Portal opens around an Inter-dimensional Rift Generator.
        "#).unwrap();

        let paths = [
            "map_ingenuity",
            "watchful_eye_blue", "watchful_eye_pink", "watchful_eye_purple",
            "droidlocationdata_d", "droidlocationdata_e", "droidlocationdata_n", "droidlocationdata_o",
            "fossil_eel_botjaw", "fossil_eel_topjaw", "fossil_ribbed_tail", "fossil_small_ribs", "fossil_track",
            "fossil_finder", "fossil_combiner", "scroll_of_redirection",
            "clay_support_base", "clay_support_cap", "clay_reinforcement",
            "luminescent_cubes", "gloominessence_cubes", "kyvorium_ingot",
        ];
        for path in paths {
            let model = resources.join(format!("assets/lostinfinity/models/item/{path}.json"));
            fs::create_dir_all(model.parent().unwrap()).unwrap();
            fs::write(model, "{}").unwrap();
        }
        let blockstate = resources.join("assets/lostinfinity/blockstates/cthulhu_spawner.json");
        fs::create_dir_all(blockstate.parent().unwrap()).unwrap();
        fs::write(&blockstate, "{}").unwrap();

        let lang = fs::read_to_string(&lang).unwrap() + "\ntile.cthulhu_spawner.name=Inter-dimensional Rift Generator\n";
        fs::write(&resources.join("assets/lostinfinity/lang/en_us.lang"), lang).unwrap();

        let mut entries = BTreeMap::new();
        let recovered = scan_legacy_jei_descriptions(&resources, &[], &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        let ids = values.iter().map(|entry| entry.item_id.as_str()).collect::<BTreeSet<_>>();
        assert_eq!(recovered, 21);
        assert!(ids.contains("lostinfinity:map_ingenuity"));
        let map_entry = values.iter().find(|entry| entry.item_id == "lostinfinity:map_ingenuity").unwrap();
        assert_eq!(map_entry.chance_description, "Win the Blue Labyrinth.");
        assert!(!map_entry.chance_description.contains("(minigame)"));
        let ingot_entry = values.iter().find(|entry| entry.item_id == "lostinfinity:kyvorium_ingot").unwrap();
        assert!(ingot_entry.chance_description.contains("Ingots can be forged through the Ingot refinery"));
        assert!(ids.contains("lostinfinity:watchful_eye_blue"));
        assert!(ids.contains("lostinfinity:watchful_eye_pink"));
        assert!(ids.contains("lostinfinity:watchful_eye_purple"));
        assert!(ids.contains("lostinfinity:droidlocationdata_d"));
        assert!(ids.contains("lostinfinity:droidlocationdata_e"));
        assert!(ids.contains("lostinfinity:droidlocationdata_n"));
        assert!(ids.contains("lostinfinity:droidlocationdata_o"));
        assert!(ids.contains("lostinfinity:scroll_of_redirection"));
        assert!(ids.contains("lostinfinity:clay_support_base"));
        assert!(ids.contains("lostinfinity:clay_support_cap"));
        assert!(ids.contains("lostinfinity:clay_reinforcement"));
        assert!(ids.contains("lostinfinity:luminescent_cubes"));
        assert!(ids.contains("lostinfinity:gloominessence_cubes"));
        assert!(ids.contains("lostinfinity:kyvorium_ingot"));
        assert!(ids.contains("lostinfinity:cthulhu_spawner"));
        assert!(!ids.contains("lostinfinity:fossil_finder"));
        assert!(!ids.contains("lostinfinity:fossil_combiner"));
    }

    #[test]
    fn loot_catalog_separates_mobs_blocks_and_other_sources_and_keeps_count_ranges() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_shard","functions":[{"function":"minecraft:set_count","count":{"min":2,"max":5}}]}]}]}"#,
        );
        write(
            "data/lostinfinity/loot_table/blocks/void_ore.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_ore"}]}]}"#,
        );
        write(
            "data/lostinfinity/loot_table/chests/void_cache.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_key"}]}]}"#,
        );

        let entity_names = BTreeMap::from([
            ("lostinfinity:void_stalker".to_owned(), "Void Stalker".to_owned()),
        ]);
        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &entity_names, &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.iter().filter(|entry| entry.kind == "mob_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "block_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "other_loot").count(), 1);
        let mob = values.iter().find(|entry| entry.kind == "mob_drop").unwrap();
        assert_eq!((mob.min_count, mob.max_count), (2, 5));
        assert_eq!(mob.source_item_id, "lostinfinity:void_stalker_spawn_egg");
        assert_eq!(mob.source_label, "Mob drops · Void Stalker");
    }

    #[test]
    fn nested_loot_table_entries_are_followed_with_cycle_protection_and_parent_source() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[
                {"type":"minecraft:item","name":"lostinfinity:direct_shard"},
                {"type":"minecraft:loot_table","name":"sharedloot:mob_fragments"}
            ]}]}"#,
        );
        write(
            "data/sharedloot/loot_table/mob_fragments.json",
            r#"{"pools":[{"entries":[
                {"type":"minecraft:item","name":"sharedloot:fragment"},
                {"type":"minecraft:loot_table","name":"lostinfinity:entities/void_stalker"}
            ]}]}"#,
        );

        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        assert!(values.iter().any(|entry| entry.item_id == "lostinfinity:direct_shard"));
        let nested = values.iter().find(|entry| entry.item_id == "sharedloot:fragment").unwrap();
        assert_eq!(nested.kind, "mob_drop");
        assert_eq!(nested.source_id, "lostinfinity:entities/void_stalker");
        assert_eq!(nested.source_item_id, "lostinfinity:void_stalker_spawn_egg");
    }

    #[test]
    fn loot_table_item_tags_expand_nested_cross_namespace_values_without_recursing_forever() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:tag","name":"sharedtags:mob_drops"}]}]}"#,
        );
        write(
            "data/sharedtags/tags/item/mob_drops.json",
            r##"{"values":["sharedtags:shard_a","#lostinfinity:rare_drops"]}"##,
        );
        write(
            "data/lostinfinity/tags/item/rare_drops.json",
            r##"{"values":["lostinfinity:shard_b","#sharedtags:mob_drops"]}"##,
        );

        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        assert!(values.iter().any(|entry| entry.item_id == "sharedtags:shard_a"));
        assert!(values.iter().any(|entry| entry.item_id == "lostinfinity:shard_b"));
        assert!(values.iter().all(|entry| entry.source_id == "lostinfinity:entities/void_stalker"));
    }

    #[test]
    fn legacy_special_harvest_and_block_interaction_rewards_are_catalogued() {
        use crate::conversion::entities::legacy_interactions::{
            LegacyBlockInteractionReward, LegacyProjectileBlockDrop, LegacySpecificBlockInteraction,
            LegacySpecialHarvest,
        };

        let mut interactions = LegacyMobInteractionReport::default();
        interactions.special_harvests.push(LegacySpecialHarvest {
            registry_name: "lostinfinity:ancient_ore".into(),
            block_class: "BlockAncientOre".into(),
            source_path: "source/BlockAncientOre.java".into(),
            required_item: Some("minecraft:diamond_pickaxe".into()),
            required_item_offhand: true,
            output_item: Some("lostinfinity:star_fragment".into()),
            output_min_count: 2,
            output_max_count: 4,
            replacement_block: None,
            always_harvestable: false,
            required_metadata: None,
            required_state_property: None,
            required_state_value: None,
            replacement_chance_denominator: 1,
            replacement_chance_numerator: 1,
            runtime_supported: true,
        });
        interactions.block_interactions.push(LegacySpecificBlockInteraction {
            registry_name: "lostinfinity:reward_crystal".into(),
            block_class: "BlockRewardCrystal".into(),
            source_path: "source/BlockRewardCrystal.java".into(),
            required_item: Some("lostinfinity:crystal_key".into()),
            output_item: None,
            output_count: 1,
            output_items: vec![
                LegacyBlockInteractionReward { item: "lostinfinity:void_key".into(), count: 1 },
                LegacyBlockInteractionReward { item: "lostinfinity:void_shard".into(), count: 3 },
            ],
            replacement_block: None,
            removes_block: true,
            consumes_item: true,
            requires_not_sneaking: true,
        });
        interactions.projectile_block_drops.push(LegacyProjectileBlockDrop {
            projectile_class: "EntityStarBolt".into(),
            projectile_registry_name: "lostinfinity:star_bolt".into(),
            required_block_registry_name: "lostinfinity:cracked_asteroid".into(),
            drop_item_registry_name: "lostinfinity:asteroid_core".into(),
            drop_count: 2,
            removes_block: true,
        });

        let mut entries = BTreeMap::new();
        add_legacy_block_acquisitions("lostinfinity", &interactions, &mut entries);
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 4);

        let harvest = values.iter().find(|entry| entry.item_id == "lostinfinity:star_fragment").unwrap();
        assert_eq!(harvest.kind, "block_drop");
        assert_eq!(harvest.source_item_id, "lostinfinity:ancient_ore");
        assert_eq!(harvest.required_item_id, "minecraft:diamond_pickaxe");
        assert_eq!((harvest.min_count, harvest.max_count), (2, 4));
        assert!(harvest.chance_description.contains("offhand"));

        let interaction = values.iter().find(|entry| entry.item_id == "lostinfinity:void_shard").unwrap();
        assert_eq!(interaction.source_item_id, "lostinfinity:reward_crystal");
        assert_eq!(interaction.required_item_id, "lostinfinity:crystal_key");
        assert!(interaction.chance_description.contains("Consumes"));
        assert!(interaction.chance_description.contains("sneaking"));

        let projectile = values.iter().find(|entry| entry.item_id == "lostinfinity:asteroid_core").unwrap();
        assert_eq!(projectile.source_item_id, "lostinfinity:cracked_asteroid");
        assert_eq!((projectile.min_count, projectile.max_count), (2, 2));
        assert!(projectile.chance_description.contains("star_bolt"));
    }

    #[test]
    fn legacy_chest_hook_rewards_are_exposed_as_other_loot() {
        let temp = tempdir().unwrap();
        let output = temp.path();
        let source = output.join("src/main/java/example/ported/registry/LegacyChestHooks.java");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(
            &source,
            r#"static {
    add("minecraft:chests/simple_dungeon", "lostinfinity:star_fragment", 2, 5, 3);
    add("minecraft:chests/simple_dungeon", "lostinfinity:void_key", 1, 1, 7);
}"#,
        ).unwrap();

        let mut entries = BTreeMap::new();
        let scanned = scan_legacy_chest_hooks(output, "example.ported", "lostinfinity", &mut entries).unwrap();
        assert_eq!(scanned, 2);
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        let shard = values.iter().find(|entry| entry.item_id == "lostinfinity:star_fragment").unwrap();
        assert_eq!(shard.kind, "other_loot");
        assert_eq!(shard.source_item_id, "minecraft:chest");
        assert_eq!((shard.min_count, shard.max_count), (2, 5));
        assert!(shard.chance_description.contains("3 of 10"));
    }

    #[test]
    fn mining_bonus_drop_records_tool_and_recovered_chance() {
        let rule = crate::conversion::combat::plan::NativeMiningBonusDropRule {
            tool_registry_name: "lostinfinity:starforge_pickaxe".into(),
            block_registry_names: vec!["lostinfinity:ancient_ore".into()],
            drop_registry_name: "lostinfinity:star_fragment".into(),
            chance_denominator: 7,
            chance_numerator: 3,
            quantity: 2,
        };
        let mut entries = BTreeMap::new();
        add_mining_bonus_drops("lostinfinity", &[rule], &mut entries);
        let entry = entries.into_values().next().unwrap();
        assert_eq!(entry.kind, "block_drop");
        assert_eq!(entry.source_item_id, "lostinfinity:ancient_ore");
        assert_eq!(entry.required_item_id, "lostinfinity:starforge_pickaxe");
        assert_eq!(entry.item_id, "lostinfinity:star_fragment");
        assert_eq!((entry.min_count, entry.max_count), (2, 2));
        assert!(entry.chance_description.contains("1 in 7"));
        assert!(!entry.chance_description.contains("Starforge Pickaxe"));
        let generated_jei = generate_jei_plugin("com.example", "example", &[], &[], &[entry.clone()]);
        let generated_emi = generate_emi_plugin("com.example", "example", &[], &[], &[entry]);
        for generated in [generated_jei, generated_emi] {
            assert!(generated.contains("obtainingSourceLabel(ObtainingRecipe recipe)"));
            assert!(generated.contains("required.getHoverName().getString()"));
        }
    }

    #[test]
    fn writer_lists_recovered_recipes_and_marks_unsupported_runtime_adapters() {
        let temp = tempdir().unwrap();
        let output = temp.path().join("port");
        let resources = output.join("src/main/resources");
        fs::create_dir_all(&resources).unwrap();
        let recipes = vec![
            NativeMachineRecipePlan {
                machine_id: "chemical_table".into(),
                source_recipe_class: "ChemicalRecipe".into(),
                source_path: "src/ChemicalRecipe.java".into(),
                recipe_id: "void_shard".into(),
                ingredients: vec![],
                result_item: "lostinfinity:void_shard".into(),
                result_count: 1,
                matching_mode: "ordered_selection".into(),
                catalyst_item: None,
                fuel_item: None,
                fuel_burn_ticks: 0,
                cook_ticks: 20,
                associated_blocks: vec!["chemical_table".into()],
                gui_slot_count: 3,
                runtime_supported: true,
                warnings: vec![],
            },
            NativeMachineRecipePlan {
                machine_id: "chemical_table".into(),
                source_recipe_class: "UnsupportedRecipe".into(),
                source_path: "src/UnsupportedRecipe.java".into(),
                recipe_id: "unknown".into(),
                ingredients: vec![],
                result_item: "lostinfinity:unknown".into(),
                result_count: 1,
                matching_mode: "unknown".into(),
                catalyst_item: None,
                fuel_item: None,
                fuel_burn_ticks: 0,
                cook_ticks: 0,
                associated_blocks: vec!["chemical_table".into()],
                gui_slot_count: 0,
                runtime_supported: false,
                warnings: vec!["not implemented".into()],
            },
        ];
        let result = write_recipe_viewer_plugins(
            &output, &resources, "example.ported", "lostinfinity", &recipes, &[], &BTreeMap::new(), &[], &[],
            &LegacyMobInteractionReport::default(),
        ).unwrap();

        assert_eq!(result.report.machine_categories, 1);
        assert_eq!(result.report.machine_recipes_registered, 2);
        assert_eq!(result.report.unsupported_machine_recipes, 1);
        let jei = fs::read_to_string(output.join("src/main/java/example/ported/client/compat/jei/ModportJeiPlugin.java")).unwrap();
        let emi = fs::read_to_string(output.join("src/main/java/example/ported/client/compat/emi/ModportEmiPlugin.java")).unwrap();
        let catalog = fs::read_to_string(resources.join("data/lostinfinity/modport/acquisition_catalog.json")).unwrap();
        assert!(jei.contains("@JeiPlugin"));
        assert!(emi.contains("@EmiEntrypoint"));
        assert!(jei.contains("void_shard"));
        assert!(emi.contains("void_shard"));
        assert!(jei.contains("\"unknown\""));
        assert!(emi.contains("\"unknown\""));
        assert!(jei.contains("runtimeSupported"));
        assert!(emi.contains("runtime adapter incomplete"));
        assert!(jei.contains(r#"font.width(line.toString() + " " + word) > maximumWidth"#));
        assert!(emi.contains(r#"font.width(line.toString() + " " + word) > maximumWidth"#));
        assert!(jei.contains("wrapDescription(obtainingSourceLabel(recipe), 168)"));
        assert!(emi.contains("wrapDescription(obtainingSourceLabel(recipe), 168)"));
        assert!(jei.contains("wrapDescription(recipe.chanceDescription, 168)"));
        assert!(emi.contains("wrapDescription(recipe.chanceDescription, 168)"));
        assert!(catalog.contains("\"runtime_supported\": false"));
    }

    #[test]
    fn machine_viewers_preserve_empty_slots_sequence_order_and_fuel_burn_duration() {
        let fossil = NativeMachineRecipePlan {
            machine_id: "fossil_combiner".into(),
            source_recipe_class: "FossilCombinerRecipes".into(),
            source_path: "FossilCombinerRecipes.class".into(),
            recipe_id: "fossil_combiner_test".into(),
            ingredients: (0..15).map(|index| NativeMachineIngredient {
                item: if index == 2 || index == 9 {
                    None
                } else {
                    Some(format!("newmod:fossil_input_{index}"))
                },
                count: if index == 2 || index == 9 { 0 } else { 1 },
            }).collect(),
            result_item: "newmod:fossil_output".into(),
            result_count: 1,
            matching_mode: "ordered".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: vec!["fossil_combiner".into()],
            gui_slot_count: 16,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let chemistry = NativeMachineRecipePlan {
            machine_id: "chemistry_table".into(),
            source_recipe_class: "ChemistryTableRecipes".into(),
            source_path: "ChemistryTableRecipes.class".into(),
            recipe_id: "chemistry_sequence_test".into(),
            ingredients: (0..9).map(|index| NativeMachineIngredient {
                item: Some(format!("newmod:sequence_step_{index}")),
                count: 1,
            }).collect(),
            result_item: "newmod:chemistry_output".into(),
            result_count: 1,
            matching_mode: "sequence".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 20,
            associated_blocks: vec!["chemistry_table".into()],
            gui_slot_count: 4,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let infuser = NativeMachineRecipePlan {
            machine_id: "nicronium_infuser".into(),
            source_recipe_class: "NicroniumInfuserRecipes".into(),
            source_path: "NicroniumInfuserRecipes.class".into(),
            recipe_id: "infuser_fuel_test".into(),
            ingredients: vec![NativeMachineIngredient {
                item: Some("newmod:nicronium".into()),
                count: 1,
            }],
            result_item: "newmod:infused_nicronium".into(),
            result_count: 1,
            matching_mode: "fuel_smelting".into(),
            catalyst_item: None,
            fuel_item: Some("newmod:powerful_polarcronite".into()),
            fuel_burn_ticks: 1000,
            cook_ticks: 1500,
            associated_blocks: vec!["nicronium_infuser".into()],
            gui_slot_count: 3,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let recipes = vec![fossil, chemistry, infuser];
        let jei = generate_jei_plugin("com.example", "newmod", &[], &recipes, &[]);
        let emi = generate_emi_plugin("com.example", "newmod", &[], &recipes, &[]);
        let machine_data = machine_recipes_java("newmod", &recipes);

        // The fifteen-element data array retains blanks at their original positions.
        assert!(machine_data.contains("\"newmod:fossil_input_1\", \"\", \"newmod:fossil_input_3\""));
        for generated in [&jei, &emi] {
            assert!(generated.contains("recipe.matching.equals(\"sequence\")"));
            assert!(generated.contains("Integer.toString(index + 1)"));
            assert!(generated.contains("3 inputs"));
            assert!(generated.contains("Select the matching input each step"));
            assert!(generated.contains("Fuel burn: \" + recipe.fuelTicks + \" ticks"));
            assert!(generated.contains("sequence ? 8 + (index % 3) * 27"));
        }
        assert!(jei.contains("setStandardSlotBackground()"));
        assert!(emi.contains("EmiStack.EMPTY"));
        assert!(emi.contains(".drawBack(true)"));
    }

    #[test]
    fn large_viewer_tables_are_split_across_bounded_java_methods() {
        let rows = (0..60)
            .map(|index| format!("java.lang.String.valueOf({index})"))
            .collect::<Vec<_>>();
        let builder = java_list_builder("createObtainingRecipes", "String", &rows);
        assert!(builder.contains("appendObtainingRecipes0(entries);"));
        assert!(builder.contains("appendObtainingRecipes1(entries);"));
        assert!(builder.contains("appendObtainingRecipes2(entries);"));
        assert_eq!(
            builder.matches("private static void appendObtainingRecipes").count(),
            3
        );

        let acquisitions = (0..60).map(|index| AcquisitionEntry {
            id: format!("mob_drop/mob_{index}/item_{index}"),
            kind: "mob_drop".to_owned(),
            source_id: format!("test:mob_{index}"),
            source_label: format!("Mob drops {index}"),
            source_item_id: format!("test:mob_{index}_spawn_egg"),
            required_item_id: String::new(),
            chance_description: String::new(),
            item_id: format!("test:item_{index}"),
            min_count: 1,
            max_count: 1,
            quantity_variable: false,
        }).collect::<Vec<_>>();
        let jei = generate_jei_plugin("example.test", "test", &[], &[], &acquisitions);
        let emi = generate_emi_plugin("example.test", "test", &[], &[], &acquisitions);
        for generated in [&jei, &emi] {
            assert!(generated.contains("OBTAINING_RECIPES = createObtainingRecipes();"));
            assert!(generated.contains("appendObtainingRecipes0(entries);"));
            assert!(generated.contains("appendObtainingRecipes2(entries);"));
            assert!(!generated.contains("OBTAINING_RECIPES = List.of("));
        }
    }

}
]).next().unwrap_or(&entity.class_name);
        let path = entity_dir.join(format!("Converted{simple_class}.java"));
        let Ok(source) = fs::read_to_string(&path) else { continue };
        let source_id = qualified_id(&entity.registry_name, mod_id);
        let source_item_id = format!("{source_id}_spawn_egg");
        for capture in drop_pattern.captures_iter(&source) {
            let Some(item_name) = capture.get(1).map(|value| value.as_str()) else { continue };
            let item_id = qualified_id(item_name, mod_id);
            let count_expression = capture.get(2).map(|value| value.as_str().trim()).unwrap_or("1");
            let fixed_count = count_expression.parse::<u32>().ok();
            let count = fixed_count.unwrap_or(1);
            let id = safe_path(&format!("legacy_mob/{source_id}/{item_id}"));
            merge_acquisition(entries, AcquisitionEntry {
                id,
                kind: "mob_drop".to_owned(),
                source_id: source_id.clone(),
                source_label: if fixed_count.is_some() {
                    format!("Mob drops · {}", entity.display_name)
                } else {
                    format!("Mob drops · {} (dynamic count)", entity.display_name)
                },
                source_item_id: source_item_id.clone(),
                required_item_id: String::new(),
                chance_description: String::new(),
                item_id,
                min_count: count,
                max_count: count,
                quantity_variable: fixed_count.is_none(),
            });
            recovered += 1;
        }
    }
    Ok(recovered)
}

fn scan_legacy_chest_hooks(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) -> Result<usize> {
    let path = output_root
        .join("src/main/java")
        .join(package.replace('.', "/"))
        .join("registry/LegacyChestHooks.java");
    let Ok(source) = fs::read_to_string(path) else {
        return Ok(0);
    };
    let pattern = Regex::new(
        r#"add\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\);"#,
    )?;
    let mut rows = Vec::new();
    let mut total_weights = BTreeMap::<String, u32>::new();
    for capture in pattern.captures_iter(&source) {
        let table = capture[1].to_owned();
        let item = capture[2].to_owned();
        let minimum = capture[3].parse::<u32>().unwrap_or(1).max(1);
        let maximum = capture[4].parse::<u32>().unwrap_or(minimum).max(minimum);
        let weight = capture[5].parse::<u32>().unwrap_or(1).max(1);
        *total_weights.entry(table.clone()).or_insert(0) += weight;
        rows.push((table, item, minimum, maximum, weight));
    }

    for (table, item, minimum, maximum, weight) in &rows {
        let item_id = qualified_id(item, mod_id);
        let table_name = table.rsplit('/').next().unwrap_or(table);
        let total = total_weights.get(table).copied().unwrap_or(*weight);
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("legacy_chest/{table}/{item_id}")),
            kind: "other_loot".to_owned(),
            source_id: table.to_owned(),
            source_label: format!("Legacy chest loot · {}", title_case(table_name)),
            source_item_id: "minecraft:chest".to_owned(),
            required_item_id: String::new(),
            chance_description: format!("Weighted custom pool: {weight} of {total}"),
            item_id,
            min_count: *minimum,
            max_count: *maximum,
            quantity_variable: minimum != maximum,
        });
    }

    Ok(rows.len())
}

fn add_mining_bonus_drops(
    mod_id: &str,
    rules: &[crate::conversion::combat::plan::NativeMiningBonusDropRule],
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    for rule in rules {
        let tool_id = qualified_id(&rule.tool_registry_name, mod_id);
        let drop_id = qualified_id(&rule.drop_registry_name, mod_id);
        let denominator = rule.chance_denominator.max(1);
        let chance_description = if denominator == 1 {
            "Chance: guaranteed".to_owned()
        } else {
            format!("Chance: 1 in {denominator}")
        };
        for block in &rule.block_registry_names {
            let block_id = qualified_id(block, mod_id);
            let source_name = title_case(block_id.rsplit(':').next().unwrap_or(&block_id));
            merge_acquisition(entries, AcquisitionEntry {
                id: safe_path(&format!("mining_bonus/{block_id}/{tool_id}/{drop_id}")),
                kind: "block_drop".to_owned(),
                source_id: block_id.clone(),
                source_label: format!("Bonus mining drop · {source_name}"),
                source_item_id: block_id,
                required_item_id: tool_id.clone(),
                chance_description: chance_description.clone(),
                item_id: drop_id.clone(),
                min_count: rule.quantity.max(1),
                max_count: rule.quantity.max(1),
                quantity_variable: false,
            });
        }
    }
}

fn add_legacy_block_acquisitions(
    mod_id: &str,
    interactions: &LegacyMobInteractionReport,
    entries: &mut BTreeMap<(String, String, String, String), AcquisitionEntry>,
) {
    for harvest in &interactions.special_harvests {
        let Some(output_item) = harvest.output_item.as_deref() else { continue };
        let source_id = qualified_id(&harvest.registry_name, mod_id);
        let item_id = qualified_id(output_item, mod_id);
        let required_item_id = harvest.required_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        if harvest.output_max_count == 0 {
            continue;
        }
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("special_harvest/{source_id}/{required_item_id}/{item_id}")),
            kind: "block_drop".to_owned(),
            source_id: source_id.clone(),
            source_label: format!(
                "Special harvest · {}",
                title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
            ),
            source_item_id: source_id,
            required_item_id,
            chance_description: if harvest.required_item_offhand {
                "Requires the tool in the offhand".to_owned()
            } else {
                String::new()
            },
            item_id,
            min_count: harvest.output_min_count,
            max_count: harvest.output_max_count.max(harvest.output_min_count),
            quantity_variable: harvest.output_min_count != harvest.output_max_count,
        });
    }

    for interaction in &interactions.block_interactions {
        let source_id = qualified_id(&interaction.registry_name, mod_id);
        let required_item_id = interaction.required_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        let rewards = if interaction.output_items.is_empty() {
            interaction.output_item.as_deref()
                .map(|item| vec![(item.to_owned(), interaction.output_count)])
                .unwrap_or_default()
        } else {
            interaction.output_items.iter()
                .map(|reward| (reward.item.clone(), reward.count))
                .collect::<Vec<_>>()
        };
        for (output_item, count) in rewards {
            if count == 0 {
                continue;
            }
            let item_id = qualified_id(&output_item, mod_id);
            let mut details = Vec::new();
            if interaction.consumes_item && !required_item_id.is_empty() {
                details.push("Consumes the required item");
            }
            if interaction.requires_not_sneaking {
                details.push("Cannot be sneaking");
            }
            merge_acquisition(entries, AcquisitionEntry {
                id: safe_path(&format!("block_interaction/{source_id}/{required_item_id}/{item_id}")),
                kind: "block_drop".to_owned(),
                source_id: source_id.clone(),
                source_label: format!(
                    "Block interaction · {}",
                    title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
                ),
                source_item_id: source_id.clone(),
                required_item_id: required_item_id.clone(),
                chance_description: details.join(" · "),
                item_id,
                min_count: count,
                max_count: count,
                quantity_variable: false,
            });
        }
    }

    for drop in &interactions.projectile_block_drops {
        let source_id = qualified_id(&drop.required_block_registry_name, mod_id);
        let item_id = qualified_id(&drop.drop_item_registry_name, mod_id);
        if drop.drop_count == 0 {
            continue;
        }
        merge_acquisition(entries, AcquisitionEntry {
            id: safe_path(&format!("projectile_block/{source_id}/{}/{item_id}", drop.projectile_registry_name)),
            kind: "block_drop".to_owned(),
            source_id: source_id.clone(),
            source_label: format!(
                "Projectile block drop · {}",
                title_case(source_id.rsplit(':').next().unwrap_or(&source_id))
            ),
            source_item_id: source_id,
            required_item_id: String::new(),
            chance_description: format!("Triggered by {}", drop.projectile_registry_name),
            item_id,
            min_count: drop.drop_count,
            max_count: drop.drop_count,
            quantity_variable: false,
        });
    }
}

fn machine_definitions(
    mod_id: &str,
    recipes: &[NativeMachineRecipePlan],
) -> Vec<MachineDefinition> {
    let mut definitions = BTreeMap::<String, MachineDefinition>::new();
    for recipe in recipes {
        let id = safe_path(&recipe.machine_id);
        let block_items = if recipe.associated_blocks.is_empty() {
            vec![qualified_id(&recipe.machine_id, mod_id)]
        } else {
            recipe.associated_blocks.iter()
                .map(|block| qualified_id(block, mod_id))
                .collect()
        };
        let icon_item = block_items.first().cloned()
            .unwrap_or_else(|| qualified_id(&recipe.machine_id, mod_id));
        definitions.entry(id.clone()).or_insert_with(|| MachineDefinition {
            id,
            title: title_case(recipe.machine_id.rsplit(':').next().unwrap_or(&recipe.machine_id)),
            icon_item,
            block_items,
        });
    }
    definitions.into_values().collect()
}

fn java_list_builder(method_name: &str, element_type: &str, entries: &[String]) -> String {
    // Keep every generated method well below the JVM's 64 KiB bytecode limit.
    // A single static List.of(...) initializer grows into one oversized <clinit>
    // when mods have thousands of loot/acquisition entries.
    const ENTRIES_PER_METHOD: usize = 24;
    let suffix = method_name.strip_prefix("create").unwrap_or(method_name);
    let mut output = format!(
        "private static List<{element_type}> {method_name}() {{\n    List<{element_type}> entries = new ArrayList<>();\n"
    );
    for chunk_index in 0..entries.len().div_ceil(ENTRIES_PER_METHOD) {
        output.push_str(&format!(
            "    append{suffix}{chunk_index}(entries);\n"
        ));
    }
    output.push_str("    return List.copyOf(entries);\n}\n\n");

    for (chunk_index, chunk) in entries.chunks(ENTRIES_PER_METHOD).enumerate() {
        output.push_str(&format!(
            "private static void append{suffix}{chunk_index}(List<{element_type}> entries) {{\n"
        ));
        for entry in chunk {
            output.push_str(&format!("    entries.add({entry});\n"));
        }
        output.push_str("}\n\n");
    }
    output
}

fn machine_definitions_java(definitions: &[MachineDefinition]) -> String {
    let entries = definitions.iter().map(|definition| {
        let block_items = definition.block_items.iter()
            .map(|item| java_quote(item))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "new MachineDefinition({}, {}, {}, new String[]{{{}}})",
            java_quote(&definition.id),
            java_quote(&definition.title),
            java_quote(&definition.icon_item),
            block_items
        )
    }).collect::<Vec<_>>();
    java_list_builder("createMachineDefinitions", "MachineDefinition", &entries)
}

fn machine_recipes_java(mod_id: &str, recipes: &[NativeMachineRecipePlan]) -> String {
    let entries = recipes.iter().map(|recipe| {
        let ingredients = recipe.ingredients.iter()
            .map(|ingredient| ingredient.item.as_deref().map(|item| qualified_id(item, mod_id)).unwrap_or_default())
            .map(|item| java_quote(&item))
            .collect::<Vec<_>>()
            .join(", ");
        let counts = recipe.ingredients.iter()
            .map(|ingredient| ingredient.count.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let catalyst = recipe.catalyst_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        let fuel = recipe.fuel_item.as_deref()
            .map(|item| qualified_id(item, mod_id))
            .unwrap_or_default();
        format!(
            "new MachineRecipe({}, {}, new String[]{{{}}}, new int[]{{{}}}, {}, {}, {}, {}, {}, {}, {}, {})",
            java_quote(&safe_path(&recipe.machine_id)),
            java_quote(&safe_path(&recipe.recipe_id)),
            ingredients,
            counts,
            java_quote(&catalyst),
            java_quote(&fuel),
            java_quote(&qualified_id(&recipe.result_item, mod_id)),
            recipe.result_count,
            java_quote(&recipe.matching_mode),
            recipe.cook_ticks,
            recipe.fuel_burn_ticks,
            recipe.runtime_supported,
        )
    }).collect::<Vec<_>>();
    java_list_builder("createMachineRecipes", "MachineRecipe", &entries)
}

fn acquisition_java(entries: &[AcquisitionEntry]) -> String {
    let entries = entries.iter().map(|entry| format!(
        "new ObtainingRecipe({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
        java_quote(&entry.id),
        java_quote(&entry.kind),
        java_quote(&entry.source_id),
        java_quote(&entry.source_label),
        java_quote(&entry.source_item_id),
        java_quote(&entry.required_item_id),
        java_quote(&entry.chance_description),
        java_quote(&entry.item_id),
        entry.min_count,
        entry.max_count,
        entry.quantity_variable,
    )).collect::<Vec<_>>();
    java_list_builder("createObtainingRecipes", "ObtainingRecipe", &entries)
}

fn generate_jei_plugin(
    package: &str,
    mod_id: &str,
    definitions: &[MachineDefinition],
    recipes: &[NativeMachineRecipePlan],
    acquisitions: &[AcquisitionEntry],
) -> String {
    let template = r#"package @PACKAGE@.client.compat.jei;

import java.util.ArrayList;
import java.util.List;

import mezz.jei.api.IModPlugin;
import mezz.jei.api.JeiPlugin;
import mezz.jei.api.gui.builder.IRecipeLayoutBuilder;
import mezz.jei.api.gui.drawable.IDrawable;
import mezz.jei.api.helpers.IGuiHelper;
import mezz.jei.api.recipe.IFocusGroup;
import mezz.jei.api.recipe.RecipeIngredientRole;
import mezz.jei.api.recipe.RecipeType;
import mezz.jei.api.recipe.category.IRecipeCategory;
import mezz.jei.api.registration.IRecipeCatalystRegistration;
import mezz.jei.api.registration.IRecipeCategoryRegistration;
import mezz.jei.api.registration.IRecipeRegistration;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

@JeiPlugin
public final class ModportJeiPlugin implements IModPlugin {
    private static final String MOD_ID = "@MOD_ID@";
    private static final List<MachineDefinition> MACHINE_DEFINITIONS = createMachineDefinitions();
    private static final List<MachineRecipe> MACHINE_RECIPES = createMachineRecipes();
    private static final List<ObtainingRecipe> OBTAINING_RECIPES = createObtainingRecipes();

    @DATA_BUILDERS@

    private static final RecipeType<ObtainingRecipe> MOB_DROPS = RecipeType.create(MOD_ID, "obtaining/mob_drops", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> BLOCK_DROPS = RecipeType.create(MOD_ID, "obtaining/block_drops", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> OTHER_LOOT = RecipeType.create(MOD_ID, "obtaining/other_loot", ObtainingRecipe.class);
    private static final RecipeType<ObtainingRecipe> SPECIAL_METHODS = RecipeType.create(MOD_ID, "obtaining/special_methods", ObtainingRecipe.class);

    private final List<MachineCategory> machineCategories = new ArrayList<>();

    @Override
    public ResourceLocation getPluginUid() {
        return ResourceLocation.fromNamespaceAndPath(MOD_ID, "recipe_viewer");
    }

    @Override
    public void registerCategories(IRecipeCategoryRegistration registration) {
        IGuiHelper gui = registration.getJeiHelpers().getGuiHelper();
        machineCategories.clear();
        for (MachineDefinition definition : MACHINE_DEFINITIONS) {
            MachineCategory category = new MachineCategory(gui, definition);
            machineCategories.add(category);
            registration.addRecipeCategories(category);
        }
        if (hasKind("mob_drop")) registration.addRecipeCategories(new ObtainingCategory(gui, MOB_DROPS, "Mob Drops", Items.SPAWNER));
        if (hasKind("block_drop")) registration.addRecipeCategories(new ObtainingCategory(gui, BLOCK_DROPS, "Block Drops", Items.STONE));
        if (hasKind("other_loot")) registration.addRecipeCategories(new ObtainingCategory(gui, OTHER_LOOT, "Other Loot", Items.CHEST));
        if (hasKind("special_method")) registration.addRecipeCategories(new ObtainingCategory(gui, SPECIAL_METHODS, "Special Methods", Items.BOOK));
    }

    @Override
    public void registerRecipes(IRecipeRegistration registration) {
        for (MachineCategory category : machineCategories) {
            registration.addRecipes(category.recipeType, MACHINE_RECIPES.stream()
                .filter(recipe -> recipe.machineId.equals(category.definition.id)).toList());
        }
        if (hasKind("mob_drop")) registration.addRecipes(MOB_DROPS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("mob_drop")).toList());
        if (hasKind("block_drop")) registration.addRecipes(BLOCK_DROPS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("block_drop")).toList());
        if (hasKind("other_loot")) registration.addRecipes(OTHER_LOOT, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("other_loot")).toList());
        if (hasKind("special_method")) registration.addRecipes(SPECIAL_METHODS, OBTAINING_RECIPES.stream().filter(recipe -> recipe.kind.equals("special_method")).toList());
    }

    @Override
    public void registerRecipeCatalysts(IRecipeCatalystRegistration registration) {
        for (MachineCategory category : machineCategories) {
            for (String blockId : category.definition.blockItems) {
                ItemStack block = stack(blockId, 1);
                if (!block.isEmpty()) registration.addRecipeCatalysts(category.recipeType, block);
            }
        }
    }

    private static boolean hasKind(String kind) {
        return OBTAINING_RECIPES.stream().anyMatch(recipe -> recipe.kind.equals(kind));
    }

    private static List<String> wrapDescription(String value, int maximumWidth) {
        List<String> lines = new ArrayList<>();
        StringBuilder line = new StringBuilder();
        var font = Minecraft.getInstance().font;
        for (String word : value.split("\\s+")) {
            if (word.isBlank()) continue;
            if (line.length() > 0 && font.width(line.toString() + " " + word) > maximumWidth) {
                lines.add(line.toString());
                line.setLength(0);
            }
            if (font.width(word) <= maximumWidth) {
                if (line.length() > 0) line.append(' ');
                line.append(word);
                continue;
            }
            for (int index = 0; index < word.length();) {
                int codePoint = word.codePointAt(index);
                String character = new String(Character.toChars(codePoint));
                if (line.length() > 0 && font.width(line.toString() + character) > maximumWidth) {
                    lines.add(line.toString());
                    line.setLength(0);
                }
                line.append(character);
                index += Character.charCount(codePoint);
            }
        }
        if (line.length() > 0) lines.add(line.toString());
        return lines;
    }

    private static ItemStack stack(String id, int count) {
        if (id == null || id.isBlank()) return ItemStack.EMPTY;
        ResourceLocation location = ResourceLocation.tryParse(id);
        if (location == null) return ItemStack.EMPTY;
        Item item = BuiltInRegistries.ITEM.get(location);
        if (item == Items.AIR) return ItemStack.EMPTY;
        return new ItemStack(item, Math.max(1, count));
    }

    private static ItemStack sourceStack(ObtainingRecipe recipe) {
        return stack(recipe.sourceItemId, 1);
    }

    private static String obtainingSourceLabel(ObtainingRecipe recipe) {
        if (!recipe.kind.equals("block_drop")) return recipe.sourceLabel;
        ResourceLocation location = ResourceLocation.tryParse(recipe.sourceId);
        if (location == null || !BuiltInRegistries.BLOCK.containsKey(location)) return recipe.sourceLabel;
        String display = BuiltInRegistries.BLOCK.get(location).getName().getString();
        if (display.isBlank()) return recipe.sourceLabel;
        int separator = recipe.sourceLabel.indexOf("·");
        return separator < 0 ? display : recipe.sourceLabel.substring(0, separator + 1) + " " + display;
    }

    private static String obtainingDetails(ObtainingRecipe recipe) {
        String details = recipe.chanceDescription == null ? "" : recipe.chanceDescription;
        if (!recipe.kind.equals("block_drop") || recipe.requiredItemId.isBlank()) return details;
        ItemStack required = stack(recipe.requiredItemId, 1);
        if (required.isEmpty()) return details;
        String requirement = "Required tool: " + required.getHoverName().getString();
        return details.isBlank() ? requirement : details + " · " + requirement;
    }

    private record MachineDefinition(String id, String title, String iconItem, String[] blockItems) {}
    private record MachineRecipe(String machineId, String id, String[] ingredients, int[] counts,
                                 String catalyst, String fuel, String result, int resultCount,
                                 String matching, int cookTicks, int fuelTicks, boolean runtimeSupported) {}
    private record ObtainingRecipe(String id, String kind, String sourceId, String sourceLabel,
                                   String sourceItemId, String requiredItemId, String chanceDescription,
                                   String itemId, int minCount, int maxCount, boolean quantityVariable) {}

    private static final class MachineCategory implements IRecipeCategory<MachineRecipe> {
        private final MachineDefinition definition;
        private final RecipeType<MachineRecipe> recipeType;
        private final IDrawable background;

        private MachineCategory(IGuiHelper gui, MachineDefinition definition) {
            this.definition = definition;
            this.recipeType = RecipeType.create(MOD_ID, "machine/" + definition.id, MachineRecipe.class);
            this.background = gui.createBlankDrawable(184, 116);
            this.gui = gui;
        }

        private final IGuiHelper gui;
        @Override public RecipeType<MachineRecipe> getRecipeType() { return recipeType; }
        @Override public Component getTitle() { return Component.literal(definition.title); }
        @Override public IDrawable getBackground() { return background; }
        @Override public IDrawable getIcon() {
            ItemStack icon = stack(definition.iconItem, 1);
            return gui.createDrawableItemStack(icon.isEmpty() ? new ItemStack(Items.CRAFTING_TABLE) : icon);
        }

        @Override
        public void setRecipe(IRecipeLayoutBuilder builder, MachineRecipe recipe, IFocusGroup focuses) {
            boolean sequence = recipe.matching.equals("sequence");
            for (int index = 0; index < recipe.ingredients.length && index < 16; index++) {
                int x = sequence ? 8 + (index % 3) * 27 : 8 + (index % 4) * 22;
                int y = sequence ? 18 + (index / 3) * 24 : 8 + (index / 4) * 22;
                var slot = builder.addSlot(RecipeIngredientRole.INPUT, x, y).setStandardSlotBackground();
                String itemId = recipe.ingredients[index];
                if (itemId == null || itemId.isBlank()) continue;
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack ingredient = stack(itemId, count);
                if (!ingredient.isEmpty()) slot.addItemStack(ingredient);
            }
            if (sequence) {
                // These are the three physical inventory slots. Each numbered
                // recipe step may select whichever physical slot holds its item.
                for (int inputSlot = 0; inputSlot < 3; inputSlot++) {
                    builder.addSlot(RecipeIngredientRole.INPUT, 104, 18 + inputSlot * 24)
                        .setStandardSlotBackground();
                }
            } else {
                if (!recipe.catalyst.isBlank()) {
                    ItemStack catalyst = stack(recipe.catalyst, 1);
                    if (!catalyst.isEmpty()) builder.addSlot(RecipeIngredientRole.CATALYST, 104, 8).addItemStack(catalyst);
                }
                if (!recipe.fuel.isBlank()) {
                    ItemStack fuel = stack(recipe.fuel, 1);
                    if (!fuel.isEmpty()) builder.addSlot(RecipeIngredientRole.INPUT, 104, 38).addItemStack(fuel);
                }
            }
            ItemStack output = stack(recipe.result, recipe.resultCount);
            int outputY = sequence ? 42 : 30;
            if (!output.isEmpty()) builder.addSlot(RecipeIngredientRole.OUTPUT, 156, outputY).addItemStack(output);
        }

        @Override
        public void draw(MachineRecipe recipe, mezz.jei.api.gui.ingredient.IRecipeSlotsView slots,
                         net.minecraft.client.gui.GuiGraphics graphics, double mouseX, double mouseY) {
            if (recipe.matching.equals("sequence")) {
                for (int index = 0; index < recipe.ingredients.length && index < 9; index++) {
                    int x = 8 + (index % 3) * 27;
                    int y = 8 + (index / 3) * 24;
                    graphics.drawString(Minecraft.getInstance().font,
                        Component.literal(Integer.toString(index + 1)), x + 5, y, 0x404040, false);
                }
                graphics.drawString(Minecraft.getInstance().font, Component.literal("3 inputs"), 104, 8, 0x404040, false);
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Out"), 156, 8, 0x404040, false);
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Select the matching input each step"), 8, 85, 0x404040, false);
            } else if (recipe.fuelTicks > 0) {
                graphics.drawString(Minecraft.getInstance().font,
                    Component.literal("Fuel burn: " + recipe.fuelTicks + " ticks"), 8, 85, 0x404040, false);
            }
            graphics.drawString(Minecraft.getInstance().font, Component.literal("Mode: " + recipe.matching), 8, 96, 0x404040, false);
            if (!recipe.runtimeSupported) {
                graphics.drawString(Minecraft.getInstance().font,
                    Component.literal("Recovered only — runtime adapter incomplete"), 8, 72, 0xAA5500, false);
            }
            if (recipe.cookTicks > 0) {
                graphics.drawString(Minecraft.getInstance().font, Component.literal("Time: " + recipe.cookTicks + " ticks"), 8, 107, 0x404040, false);
            }
        }
    }

    private static final class ObtainingCategory implements IRecipeCategory<ObtainingRecipe> {
        private final IGuiHelper gui;
        private final RecipeType<ObtainingRecipe> recipeType;
        private final String title;
        private final Item iconItem;
        private final IDrawable background;

        private ObtainingCategory(IGuiHelper gui, RecipeType<ObtainingRecipe> recipeType, String title, Item iconItem) {
            this.gui = gui;
            this.recipeType = recipeType;
            this.title = title;
            this.iconItem = iconItem;
            this.background = gui.createBlankDrawable(184, 120);
        }

        @Override public RecipeType<ObtainingRecipe> getRecipeType() { return recipeType; }
        @Override public Component getTitle() { return Component.literal(title); }
        @Override public IDrawable getBackground() { return background; }
        @Override public IDrawable getIcon() { return gui.createDrawableItemStack(new ItemStack(iconItem)); }

        @Override
        public void setRecipe(IRecipeLayoutBuilder builder, ObtainingRecipe recipe, IFocusGroup focuses) {
            ItemStack source = sourceStack(recipe);
            ItemStack required = stack(recipe.requiredItemId, 1);
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            if (!required.isEmpty()) builder.addSlot(RecipeIngredientRole.INPUT, 42, 32).addItemStack(required);
            if (!source.isEmpty()) builder.addSlot(RecipeIngredientRole.CATALYST, 8, 32).addItemStack(source);
            if (!output.isEmpty()) builder.addSlot(RecipeIngredientRole.OUTPUT, 132, 32).addItemStack(output);
        }

        @Override
        public void draw(ObtainingRecipe recipe, mezz.jei.api.gui.ingredient.IRecipeSlotsView slots,
                         net.minecraft.client.gui.GuiGraphics graphics, double mouseX, double mouseY) {
            List<String> titleLines = wrapDescription(obtainingSourceLabel(recipe), 168);
            for (int index = 0; index < titleLines.size() && index < 2; index++) {
                graphics.drawString(Minecraft.getInstance().font, Component.literal(titleLines.get(index)), 8, 7 + index * 10, 0x404040, false);
            }
            if (recipe.kind.equals("special_method")) {
                List<String> lines = wrapDescription(recipe.chanceDescription, 168);
                for (int index = 0; index < lines.size() && index < 6; index++) {
                    graphics.drawString(Minecraft.getInstance().font, Component.literal(lines.get(index)), 8, 48 + index * 11, 0x404040, false);
                }
            } else {
                String count = recipe.quantityVariable
                    ? (recipe.minCount == recipe.maxCount
                        ? "Quantity: roll-dependent"
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount + " per roll")
                    : (recipe.minCount == recipe.maxCount
                        ? "Quantity: " + recipe.minCount
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount);
                graphics.drawString(Minecraft.getInstance().font, Component.literal(count), 8, 57, 0x404040, false);
                String detailsText = obtainingDetails(recipe);
                if (!detailsText.isBlank()) {
                    List<String> details = wrapDescription(detailsText, 168);
                    for (int index = 0; index < details.size() && index < 4; index++) {
                        graphics.drawString(Minecraft.getInstance().font, Component.literal(details.get(index)), 8, 68 + index * 10, 0x404040, false);
                    }
                }
            }
        }
    }
}
"#;
    let data_builders = format!(
        "{}\n{}\n{}",
        machine_definitions_java(definitions),
        machine_recipes_java(mod_id, recipes),
        acquisition_java(acquisitions),
    );
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@DATA_BUILDERS@", &data_builders)
}

fn generate_emi_plugin(
    package: &str,
    mod_id: &str,
    definitions: &[MachineDefinition],
    recipes: &[NativeMachineRecipePlan],
    acquisitions: &[AcquisitionEntry],
) -> String {
    let data_builders = format!(
        "{}\n{}\n{}",
        machine_definitions_java(definitions),
        machine_recipes_java(mod_id, recipes),
        acquisition_java(acquisitions),
    );

    let template = r#"package @PACKAGE@.client.compat.emi;

import java.util.ArrayList;
import java.util.List;

import dev.emi.emi.api.EmiEntrypoint;
import dev.emi.emi.api.EmiPlugin;
import dev.emi.emi.api.EmiRegistry;
import dev.emi.emi.api.recipe.EmiRecipe;
import dev.emi.emi.api.recipe.EmiRecipeCategory;
import dev.emi.emi.api.stack.EmiIngredient;
import dev.emi.emi.api.stack.EmiStack;
import dev.emi.emi.api.widget.WidgetHolder;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

@EmiEntrypoint
public final class ModportEmiPlugin implements EmiPlugin {
    private static final String MOD_ID = "@MOD_ID@";
    private static final List<MachineDefinition> MACHINE_DEFINITIONS = createMachineDefinitions();
    private static final List<MachineRecipe> MACHINE_RECIPES = createMachineRecipes();
    private static final List<ObtainingRecipe> OBTAINING_RECIPES = createObtainingRecipes();

    @DATA_BUILDERS@

    private static final EmiRecipeCategory MOB_DROPS = new TitledCategory("obtaining/mob_drops", "Mob Drops", Items.SPAWNER);
    private static final EmiRecipeCategory BLOCK_DROPS = new TitledCategory("obtaining/block_drops", "Block Drops", Items.STONE);
    private static final EmiRecipeCategory OTHER_LOOT = new TitledCategory("obtaining/other_loot", "Other Loot", Items.CHEST);
    private static final EmiRecipeCategory SPECIAL_METHODS = new TitledCategory("obtaining/special_methods", "Special Methods", Items.BOOK);

    @Override
    public void register(EmiRegistry registry) {
        List<MachineDefinition> definitions = new ArrayList<>();
        for (MachineDefinition definition : MACHINE_DEFINITIONS) {
            MachineDefinition registered = definition.withCategory();
            definitions.add(registered);
            registry.addCategory(registered.category);
            for (String blockId : registered.blockItems) {
                ItemStack block = stack(blockId, 1);
                if (!block.isEmpty()) registry.addWorkstation(registered.category, EmiStack.of(block));
            }
        }

        for (MachineRecipe recipe : MACHINE_RECIPES) {
            MachineDefinition definition = definitions.stream()
                .filter(candidate -> candidate.id.equals(recipe.machineId)).findFirst().orElse(null);
            if (definition != null) registry.addRecipe(new EmiMachineRecipe(definition, recipe));
        }

        if (hasKind("mob_drop")) {
            registry.addCategory(MOB_DROPS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("mob_drop")) registry.addRecipe(new EmiObtainingRecipe(MOB_DROPS, recipe));
        }
        if (hasKind("block_drop")) {
            registry.addCategory(BLOCK_DROPS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("block_drop")) registry.addRecipe(new EmiObtainingRecipe(BLOCK_DROPS, recipe));
        }
        if (hasKind("other_loot")) {
            registry.addCategory(OTHER_LOOT);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("other_loot")) registry.addRecipe(new EmiObtainingRecipe(OTHER_LOOT, recipe));
        }
        if (hasKind("special_method")) {
            registry.addCategory(SPECIAL_METHODS);
            for (ObtainingRecipe recipe : OBTAINING_RECIPES) if (recipe.kind.equals("special_method")) registry.addRecipe(new EmiObtainingRecipe(SPECIAL_METHODS, recipe));
        }
    }

    private static boolean hasKind(String kind) {
        return OBTAINING_RECIPES.stream().anyMatch(recipe -> recipe.kind.equals(kind));
    }

    private static List<String> wrapDescription(String value, int maximumWidth) {
        List<String> lines = new ArrayList<>();
        StringBuilder line = new StringBuilder();
        var font = Minecraft.getInstance().font;
        for (String word : value.split("\\s+")) {
            if (word.isBlank()) continue;
            if (line.length() > 0 && font.width(line.toString() + " " + word) > maximumWidth) {
                lines.add(line.toString());
                line.setLength(0);
            }
            if (font.width(word) <= maximumWidth) {
                if (line.length() > 0) line.append(' ');
                line.append(word);
                continue;
            }
            for (int index = 0; index < word.length();) {
                int codePoint = word.codePointAt(index);
                String character = new String(Character.toChars(codePoint));
                if (line.length() > 0 && font.width(line.toString() + character) > maximumWidth) {
                    lines.add(line.toString());
                    line.setLength(0);
                }
                line.append(character);
                index += Character.charCount(codePoint);
            }
        }
        if (line.length() > 0) lines.add(line.toString());
        return lines;
    }

    private static ItemStack stack(String id, int count) {
        if (id == null || id.isBlank()) return ItemStack.EMPTY;
        ResourceLocation location = ResourceLocation.tryParse(id);
        if (location == null) return ItemStack.EMPTY;
        Item item = BuiltInRegistries.ITEM.get(location);
        if (item == Items.AIR) return ItemStack.EMPTY;
        return new ItemStack(item, Math.max(1, count));
    }

    private static ItemStack sourceStack(ObtainingRecipe recipe) {
        return stack(recipe.sourceItemId, 1);
    }

    private static String obtainingSourceLabel(ObtainingRecipe recipe) {
        if (!recipe.kind.equals("block_drop")) return recipe.sourceLabel;
        ResourceLocation location = ResourceLocation.tryParse(recipe.sourceId);
        if (location == null || !BuiltInRegistries.BLOCK.containsKey(location)) return recipe.sourceLabel;
        String display = BuiltInRegistries.BLOCK.get(location).getName().getString();
        if (display.isBlank()) return recipe.sourceLabel;
        int separator = recipe.sourceLabel.indexOf("·");
        return separator < 0 ? display : recipe.sourceLabel.substring(0, separator + 1) + " " + display;
    }

    private static String obtainingDetails(ObtainingRecipe recipe) {
        String details = recipe.chanceDescription == null ? "" : recipe.chanceDescription;
        if (!recipe.kind.equals("block_drop") || recipe.requiredItemId.isBlank()) return details;
        ItemStack required = stack(recipe.requiredItemId, 1);
        if (required.isEmpty()) return details;
        String requirement = "Required tool: " + required.getHoverName().getString();
        return details.isBlank() ? requirement : details + " · " + requirement;
    }

    private record MachineDefinition(String id, String title, String iconItem, String[] blockItems, EmiRecipeCategory category) {
        private MachineDefinition(String id, String title, String iconItem, String[] blockItems) {
            this(id, title, iconItem, blockItems, null);
        }
        private MachineDefinition withCategory() {
            ItemStack iconStack = stack(iconItem, 1);
            EmiStack icon = iconStack.isEmpty() ? EmiStack.of(Items.CRAFTING_TABLE) : EmiStack.of(iconStack);
            EmiRecipeCategory category = new TitledCategory("machine/" + id, title, icon);
            return new MachineDefinition(id, title, iconItem, blockItems, category);
        }
    }

    private record MachineRecipe(String machineId, String id, String[] ingredients, int[] counts,
                                 String catalyst, String fuel, String result, int resultCount,
                                 String matching, int cookTicks, int fuelTicks, boolean runtimeSupported) {}

    private record ObtainingRecipe(String id, String kind, String sourceId, String sourceLabel,
                                   String sourceItemId, String requiredItemId, String chanceDescription,
                                   String itemId, int minCount, int maxCount, boolean quantityVariable) {}

    private static final class TitledCategory extends EmiRecipeCategory {
        private final Component title;
        private TitledCategory(String path, String title, Item icon) {
            this(path, title, EmiStack.of(new ItemStack(icon)));
        }
        private TitledCategory(String path, String title, EmiStack icon) {
            super(ResourceLocation.fromNamespaceAndPath(MOD_ID, path), icon);
            this.title = Component.literal(title);
        }
        @Override public Component getName() { return title; }
    }

    private static final class EmiMachineRecipe implements EmiRecipe {
        private final MachineDefinition definition;
        private final MachineRecipe recipe;
        private EmiMachineRecipe(MachineDefinition definition, MachineRecipe recipe) {
            this.definition = definition;
            this.recipe = recipe;
        }
        @Override public EmiRecipeCategory getCategory() { return definition.category; }
        @Override public ResourceLocation getId() {
            return ResourceLocation.fromNamespaceAndPath(MOD_ID, "/machine/" + recipe.machineId + "/" + recipe.id);
        }
        @Override public List<EmiIngredient> getInputs() {
            List<EmiIngredient> ingredients = new ArrayList<>();
            for (int index = 0; index < recipe.ingredients.length; index++) {
                String id = recipe.ingredients[index];
                if (id == null || id.isBlank()) continue;
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack item = stack(id, count);
                if (!item.isEmpty()) ingredients.add(EmiStack.of(item));
            }
            if (!recipe.fuel.isBlank()) {
                ItemStack fuel = stack(recipe.fuel, 1);
                if (!fuel.isEmpty()) ingredients.add(EmiStack.of(fuel));
            }
            return ingredients;
        }
        @Override public List<EmiIngredient> getCatalysts() {
            if (recipe.catalyst.isBlank()) return List.of();
            ItemStack catalyst = stack(recipe.catalyst, 1);
            return catalyst.isEmpty() ? List.of() : List.of(EmiStack.of(catalyst));
        }
        @Override public List<EmiStack> getOutputs() {
            ItemStack output = stack(recipe.result, recipe.resultCount);
            return output.isEmpty() ? List.of() : List.of(EmiStack.of(output));
        }
        @Override public int getDisplayWidth() { return 184; }
        @Override public int getDisplayHeight() { return 116; }
        @Override public void addWidgets(WidgetHolder widgets) {
            boolean sequence = recipe.matching.equals("sequence");
            for (int index = 0; index < recipe.ingredients.length && index < 16; index++) {
                String id = recipe.ingredients[index];
                int x = sequence ? 8 + (index % 3) * 27 : 8 + (index % 4) * 22;
                int y = sequence ? 18 + (index / 3) * 24 : 8 + (index / 4) * 22;
                if (sequence && index < 9) {
                    widgets.addText(Component.literal(Integer.toString(index + 1)), x + 5, y - 10, 0x404040, false);
                }
                if (id == null || id.isBlank()) {
                    // Keep the positional slot visible without making it a recipe ingredient.
                    widgets.addSlot(EmiStack.EMPTY, x, y).drawBack(true);
                    continue;
                }
                int count = index < recipe.counts.length ? recipe.counts[index] : 1;
                ItemStack ingredient = stack(id, count);
                if (ingredient.isEmpty()) widgets.addSlot(EmiStack.EMPTY, x, y).drawBack(true);
                else widgets.addSlot(EmiStack.of(ingredient), x, y).drawBack(true);
            }
            if (sequence) {
                widgets.addText(Component.literal("3 inputs"), 104, 8, 0x404040, false);
                for (int inputSlot = 0; inputSlot < 3; inputSlot++) {
                    widgets.addSlot(EmiStack.EMPTY, 104, 18 + inputSlot * 24).drawBack(true);
                }
                widgets.addText(Component.literal("Out"), 156, 8, 0x404040, false);
                widgets.addText(Component.literal("Select the matching input each step"), 8, 85, 0x404040, false);
            } else {
                if (!recipe.catalyst.isBlank()) {
                    ItemStack catalyst = stack(recipe.catalyst, 1);
                    if (!catalyst.isEmpty()) widgets.addSlot(EmiStack.of(catalyst), 104, 8).drawBack(true);
                }
                if (!recipe.fuel.isBlank()) {
                    ItemStack fuel = stack(recipe.fuel, 1);
                    if (!fuel.isEmpty()) widgets.addSlot(EmiStack.of(fuel), 104, 38).drawBack(true);
                }
                if (recipe.fuelTicks > 0) {
                    widgets.addText(Component.literal("Fuel burn: " + recipe.fuelTicks + " ticks"), 8, 85, 0x404040, false);
                }
            }
            ItemStack output = stack(recipe.result, recipe.resultCount);
            int outputY = sequence ? 42 : 30;
            if (!output.isEmpty()) widgets.addSlot(EmiStack.of(output), 156, outputY).drawBack(true).recipeContext(this);
            widgets.addText(Component.literal("Mode: " + recipe.matching), 8, 96, 0x404040, false);
            if (!recipe.runtimeSupported) {
                widgets.addText(Component.literal("Recovered only — runtime adapter incomplete"), 8, 72, 0xAA5500, false);
            }
            if (recipe.cookTicks > 0) widgets.addText(Component.literal("Time: " + recipe.cookTicks + " ticks"), 8, 107, 0x404040, false);
        }
    }

    private static final class EmiObtainingRecipe implements EmiRecipe {
        private final EmiRecipeCategory category;
        private final ObtainingRecipe recipe;
        private EmiObtainingRecipe(EmiRecipeCategory category, ObtainingRecipe recipe) {
            this.category = category;
            this.recipe = recipe;
        }
        @Override public EmiRecipeCategory getCategory() { return category; }
        @Override public ResourceLocation getId() {
            return ResourceLocation.fromNamespaceAndPath(MOD_ID, "/obtaining/" + recipe.kind + "/" + recipe.id);
        }
        @Override public List<EmiIngredient> getInputs() {
            if (recipe.requiredItemId.isBlank()) return List.of();
            ItemStack required = stack(recipe.requiredItemId, 1);
            return required.isEmpty() ? List.of() : List.of(EmiStack.of(required));
        }
        @Override public List<EmiIngredient> getCatalysts() {
            ItemStack source = sourceStack(recipe);
            return source.isEmpty() ? List.of() : List.of(EmiStack.of(source));
        }
        @Override public List<EmiStack> getOutputs() {
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            return output.isEmpty() ? List.of() : List.of(EmiStack.of(output));
        }
        @Override public int getDisplayWidth() { return 184; }
        @Override public int getDisplayHeight() { return 120; }
        @Override public void addWidgets(WidgetHolder widgets) {
            ItemStack source = sourceStack(recipe);
            if (!source.isEmpty()) widgets.addSlot(EmiStack.of(source), 8, 32);
            if (!recipe.requiredItemId.isBlank()) {
                ItemStack required = stack(recipe.requiredItemId, 1);
                if (!required.isEmpty()) widgets.addSlot(EmiStack.of(required), 42, 32);
            }
            ItemStack output = stack(recipe.itemId, recipe.maxCount);
            if (!output.isEmpty()) widgets.addSlot(EmiStack.of(output), 132, 32).recipeContext(this);
            List<String> titleLines = wrapDescription(obtainingSourceLabel(recipe), 168);
            for (int index = 0; index < titleLines.size() && index < 2; index++) {
                widgets.addText(Component.literal(titleLines.get(index)), 8, 7 + index * 10, 0x404040, false);
            }
            if (recipe.kind.equals("special_method")) {
                List<String> lines = wrapDescription(recipe.chanceDescription, 168);
                for (int index = 0; index < lines.size() && index < 6; index++) {
                    widgets.addText(Component.literal(lines.get(index)), 8, 48 + index * 11, 0x404040, false);
                }
            } else {
                String count = recipe.quantityVariable
                    ? (recipe.minCount == recipe.maxCount
                        ? "Quantity: roll-dependent"
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount + " per roll")
                    : (recipe.minCount == recipe.maxCount
                        ? "Quantity: " + recipe.minCount
                        : "Quantity: " + recipe.minCount + "–" + recipe.maxCount);
                widgets.addText(Component.literal(count), 8, 57, 0x404040, false);
                String detailsText = obtainingDetails(recipe);
                if (!detailsText.isBlank()) {
                    List<String> details = wrapDescription(detailsText, 168);
                    for (int index = 0; index < details.size() && index < 4; index++) {
                        widgets.addText(Component.literal(details.get(index)), 8, 68 + index * 10, 0x404040, false);
                    }
                }
            }
        }
    }
}
"#;
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@DATA_BUILDERS@", &data_builders)
}

pub fn write_recipe_viewer_plugins(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    machine_recipes: &[NativeMachineRecipePlan],
    fluids: &[NativeFluidSource],
    registered_content_candidates: &BTreeMap<String, String>,
    entities: &[EntityMetadata],
    mining_bonus_drops: &[crate::conversion::combat::plan::NativeMiningBonusDropRule],
    legacy_mob_interactions: &LegacyMobInteractionReport,
) -> Result<RecipeViewerWriteResult> {
    let mut acquisitions = BTreeMap::<(String, String, String, String), AcquisitionEntry>::new();
    let entity_names = entities.iter()
        .map(|entity| (qualified_id(&entity.registry_name, mod_id), entity.display_name.clone()))
        .collect::<BTreeMap<_, _>>();
    let block_names = legacy_acquisition_block_ids(resources_root, mod_id, mining_bonus_drops, legacy_mob_interactions);
    scan_loot_tables(resources_root, &entity_names, &mut acquisitions)?;
    scan_legacy_flat_loot_tables(resources_root, &entity_names, &block_names, &mut acquisitions)?;
    scan_legacy_jei_descriptions(resources_root, fluids, registered_content_candidates, &mut acquisitions)?;
    scan_legacy_mob_drops(output_root, package, mod_id, entities, &mut acquisitions)?;
    scan_legacy_chest_hooks(output_root, package, mod_id, &mut acquisitions)?;
    add_mining_bonus_drops(mod_id, mining_bonus_drops, &mut acquisitions);
    add_legacy_block_acquisitions(mod_id, legacy_mob_interactions, &mut acquisitions);
    let acquisitions = acquisitions.into_values().collect::<Vec<_>>();
    let definitions = machine_definitions(mod_id, machine_recipes);
    let supported_machine_recipes = machine_recipes.iter().filter(|recipe| recipe.runtime_supported).count();
    let unsupported_machine_recipes = machine_recipes.len().saturating_sub(supported_machine_recipes);

    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("client/compat");
    let jei_path = java_root.join("jei/ModportJeiPlugin.java");
    let emi_path = java_root.join("emi/ModportEmiPlugin.java");
    fs::create_dir_all(jei_path.parent().expect("JEI source path has a parent"))?;
    fs::create_dir_all(emi_path.parent().expect("EMI source path has a parent"))?;
    fs::write(&jei_path, generate_jei_plugin(package, mod_id, &definitions, machine_recipes, &acquisitions))?;
    fs::write(&emi_path, generate_emi_plugin(package, mod_id, &definitions, machine_recipes, &acquisitions))?;

    let catalog_path = resources_root.join("data").join(mod_id).join("modport/acquisition_catalog.json");
    if let Some(parent) = catalog_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let catalog = json!({
        "format_version": 1,
        "machine_recipes": machine_recipes,
        "obtaining_methods": acquisitions,
        "viewer_plugins": {
            "jei": "optional",
            "emi": "optional"
        },
        "notes": [
            "Standard crafting, cooking, brewing, smithing, and stonecutting JSON recipes remain native datapack recipes and are displayed by viewer built-ins.",
            "All recovered machine recipes are listed in JEI/EMI; entries marked runtime_supported=false are informational until their machine runtime adapter is complete.",
            "Loot-table conditions and roll probabilities are retained by their original loot tables; the catalog lists possible item outputs and count ranges without inventing drop chances."
        ]
    });
    fs::write(&catalog_path, format!("{}\n", serde_json::to_string_pretty(&catalog)?))?;

    let mob_drop_entries = acquisitions.iter().filter(|entry| entry.kind == "mob_drop").count();
    let block_drop_entries = acquisitions.iter().filter(|entry| entry.kind == "block_drop").count();
    let other_loot_entries = acquisitions.iter().filter(|entry| entry.kind == "other_loot").count();
    let special_method_entries = acquisitions.iter().filter(|entry| entry.kind == "special_method").count();
    let machine_categories = definitions.len();
    let acquisition_categories = ["mob_drop", "block_drop", "other_loot", "special_method"]
        .iter().filter(|kind| acquisitions.iter().any(|entry| entry.kind.as_str() == **kind)).count();
    let catalog_relative = catalog_path.strip_prefix(resources_root).unwrap_or(&catalog_path)
        .to_string_lossy().replace('\\', "/");

    Ok(RecipeViewerWriteResult {
        report: NativeRecipeViewerReport {
            jei_categories: machine_categories + acquisition_categories,
            emi_categories: machine_categories + acquisition_categories,
            machine_categories,
            machine_recipes_registered: machine_recipes.len(),
            unsupported_machine_recipes,
            mob_drop_entries,
            block_drop_entries,
            other_loot_entries,
            special_method_entries,
            acquisition_catalog: catalog_relative.clone(),
        },
        generated_java_files: vec![
            jei_path.strip_prefix(output_root).unwrap_or(&jei_path).to_string_lossy().replace('\\', "/"),
            emi_path.strip_prefix(output_root).unwrap_or(&emi_path).to_string_lossy().replace('\\', "/"),
        ],
        generated_resource_files: vec![catalog_relative],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::recipes::machine_recipes::NativeMachineIngredient;
    use tempfile::tempdir;

    #[test]
    fn legacy_grouped_entity_loot_tables_are_exposed_as_mob_drops() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let path = resources.join("assets/lostinfinity/loot_tables/entities/crabulon.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:crabulon_chitin"}]}]}"#).unwrap();
        let entities = BTreeMap::from([
            ("lostinfinity:crabulon".to_owned(), "Abyssal Crabulon".to_owned()),
        ]);
        let mut entries = BTreeMap::new();
        let scanned = scan_legacy_flat_loot_tables(&resources, &entities, &BTreeSet::new(), &mut entries).unwrap();
        assert_eq!(scanned, 1);
        let entry = entries.values().next().unwrap();
        assert_eq!(entry.kind, "mob_drop");
        assert_eq!(entry.source_id, "lostinfinity:entities/crabulon");
        assert_eq!(entry.source_item_id, "lostinfinity:crabulon_spawn_egg");
        assert_eq!(entry.item_id, "lostinfinity:crabulon_chitin");
        assert!(entry.source_label.contains("Abyssal Crabulon"));
    }

    #[test]
    fn legacy_flat_loot_tables_are_classified_using_entity_and_block_registries() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write("assets/lostinfinity/loot_tables/crabulon.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:crabulon_chitin"}]}]}"#);
        write("assets/lostinfinity/loot_tables/ancient_ore.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:ancient_fragment"}]}]}"#);
        write("assets/lostinfinity/loot_tables/other_cache.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:cache_key"}]}]}"#);

        let entities = BTreeMap::from([
            ("lostinfinity:crabulon".to_owned(), "Crabulon".to_owned()),
        ]);
        let blocks = BTreeSet::from(["lostinfinity:ancient_ore".to_owned()]);
        let mut entries = BTreeMap::new();
        let tables = scan_legacy_flat_loot_tables(&resources, &entities, &blocks, &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();

        assert_eq!(tables, 3);
        assert_eq!(values.iter().filter(|entry| entry.kind == "mob_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "block_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "other_loot").count(), 1);
        let mob = values.iter().find(|entry| entry.kind == "mob_drop").unwrap();
        assert_eq!(mob.source_item_id, "lostinfinity:crabulon_spawn_egg");
        assert_eq!(mob.item_id, "lostinfinity:crabulon_chitin");
    }

    #[test]
    fn legacy_jei_descriptions_resolve_registered_content_without_assets_or_translations() {
        let temp = tempfile::tempdir().unwrap();
        let resources = temp.path().join("assets/lostinfinity/lang");
        fs::create_dir_all(&resources).unwrap();
        fs::write(
            resources.join("en_us.lang"),
            "description.lostinfinity.jei.unknown.translationbook=Win the ancient symbol interpreter game",
        ).unwrap();
        let registry = BTreeMap::from([(
            "lostinfinity:translation_book".to_owned(),
            "Translation Book".to_owned(),
        )]);
        let mut entries = BTreeMap::new();

        let recovered = scan_legacy_jei_descriptions(
            temp.path(), &[], &registry, &mut entries
        ).unwrap();

        assert_eq!(recovered, 1);
        let entry = entries.values().next().unwrap();
        assert_eq!(entry.item_id, "lostinfinity:translation_book");
        assert_eq!(entry.kind, "special_method");
    }

    #[test]
    fn legacy_jei_description_keys_become_special_method_entries_for_the_matching_items() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let lang = resources.join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, r#"
            item.incarnation_of_the_knife.name=Incarnation of the Knife
            item.colixium_catenation_pouch.name=Catenation Pouch (Colixium)
            item.colixium.name=Colixium
            description.lostinfinity.jei.misc.knifeincarnation=Click the Knife Icon, then defeat the Galaxy Spire.
            description.lostinfinity.jei.chemistryclays.colixium=Drop the ingredients into Concentrated Acid, then use the Colixium Catenation Pouch.
            description.lostinfinity.jei.misc.acidbucket=Collect Concentrated Acid in Nonexistence near Mossy Astro Rock.
        "#).unwrap();
        let knife_model = resources.join("assets/lostinfinity/models/item/incarnation_of_the_knife.json");
        let pouch_model = resources.join("assets/lostinfinity/models/item/colixium_catenation_pouch.json");
        let clay_model = resources.join("assets/lostinfinity/models/item/colixium.json");
        let acid_bucket_model = resources.join("assets/lostinfinity/models/item/concentrated_acid_bucket.json");
        for path in [&knife_model, &pouch_model, &clay_model, &acid_bucket_model] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{}").unwrap();
        }

        let fluids = vec![NativeFluidSource {
            registry_name: "concentrated_acid".into(),
            block_registry_name: "acid".into(),
            bucket_registry_name: "concentrated_acid_bucket".into(),
            source_class: "AcidFluidBlock".into(),
            source_path: "FluidInit.java".into(),
            still_texture: "blocks/concentrated_acid_still".into(),
            flowing_texture: "blocks/concentrated_acid_flow".into(),
            overlay_texture: None,
            warnings: Vec::new(),
        }];
        let mut entries = BTreeMap::new();
        let recovered = scan_legacy_jei_descriptions(&resources, &fluids, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(recovered, 3);
        assert_eq!(values.len(), 3);
        let knife = values.iter().find(|entry| entry.item_id == "lostinfinity:incarnation_of_the_knife").unwrap();
        assert_eq!(knife.kind, "special_method");
        assert!(knife.chance_description.contains("Galaxy Spire"));
        let pouch = values.iter().find(|entry| entry.item_id == "lostinfinity:colixium_catenation_pouch").unwrap();
        assert_eq!(pouch.kind, "special_method");
        assert!(pouch.chance_description.contains("Concentrated Acid"));
        let acid_bucket = values.iter().find(|entry| entry.source_id.ends_with(".acidbucket")).unwrap();
        assert_eq!(acid_bucket.item_id, "lostinfinity:concentrated_acid_bucket");
        assert!(acid_bucket.chance_description.contains("Mossy Astro Rock"));
    }

    #[test]
    fn legacy_jei_group_methods_expand_to_every_matching_registry_item() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let lang = resources.join("assets/lostinfinity/lang/en_us.lang");
        fs::create_dir_all(lang.parent().unwrap()).unwrap();
        fs::write(&lang, r#"
            description.lostinfinity.jei.minigames.map.ingenuity=Win the Blue Labyrinth.
            description.lostinfinity.jei.minigames=Obtained by right-clicking the (minigame) starter block with (item used) and winning the mini-game.
            description.lostinfinity.jei.ingots=Ingots can be forged through the Ingot refinery within Nonexistence.
            description.lostinfinity.jei.unknown.watchfuleye=Throw Spike Balls at the corresponding Colored Tentacle Eyes.
            description.lostinfinity.jei.unknown.droidlocation=Data of Droid death.
            description.lostinfinity.jei.unknown.fossils=Use a Fossil Finder to discover these fossils.
            description.lostinfinity.jei.unknown.scroll=Given to you when the Screamer escapes.
            description.lostinfinity.jei.misc.claysupports=Use the Clay Terraformer to complete patterns.
            description.lostinfinity.jei.misc.essence=Activate Idol in Nonexistence with Illumination Stone.
            description.lostinfinity.jei.ingots.kyvorium=Create with the Meta Materializer.
            description.lostinfinity.jei.machines.irg=Portal opens around an Inter-dimensional Rift Generator.
        "#).unwrap();

        let paths = [
            "map_ingenuity",
            "watchful_eye_blue", "watchful_eye_pink", "watchful_eye_purple",
            "droidlocationdata_d", "droidlocationdata_e", "droidlocationdata_n", "droidlocationdata_o",
            "fossil_eel_botjaw", "fossil_eel_topjaw", "fossil_ribbed_tail", "fossil_small_ribs", "fossil_track",
            "fossil_finder", "fossil_combiner", "scroll_of_redirection",
            "clay_support_base", "clay_support_cap", "clay_reinforcement",
            "luminescent_cubes", "gloominessence_cubes", "kyvorium_ingot",
        ];
        for path in paths {
            let model = resources.join(format!("assets/lostinfinity/models/item/{path}.json"));
            fs::create_dir_all(model.parent().unwrap()).unwrap();
            fs::write(model, "{}").unwrap();
        }
        let blockstate = resources.join("assets/lostinfinity/blockstates/cthulhu_spawner.json");
        fs::create_dir_all(blockstate.parent().unwrap()).unwrap();
        fs::write(&blockstate, "{}").unwrap();

        let lang = fs::read_to_string(&lang).unwrap() + "\ntile.cthulhu_spawner.name=Inter-dimensional Rift Generator\n";
        fs::write(&resources.join("assets/lostinfinity/lang/en_us.lang"), lang).unwrap();

        let mut entries = BTreeMap::new();
        let recovered = scan_legacy_jei_descriptions(&resources, &[], &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        let ids = values.iter().map(|entry| entry.item_id.as_str()).collect::<BTreeSet<_>>();
        assert_eq!(recovered, 21);
        assert!(ids.contains("lostinfinity:map_ingenuity"));
        let map_entry = values.iter().find(|entry| entry.item_id == "lostinfinity:map_ingenuity").unwrap();
        assert_eq!(map_entry.chance_description, "Win the Blue Labyrinth.");
        assert!(!map_entry.chance_description.contains("(minigame)"));
        let ingot_entry = values.iter().find(|entry| entry.item_id == "lostinfinity:kyvorium_ingot").unwrap();
        assert!(ingot_entry.chance_description.contains("Ingots can be forged through the Ingot refinery"));
        assert!(ids.contains("lostinfinity:watchful_eye_blue"));
        assert!(ids.contains("lostinfinity:watchful_eye_pink"));
        assert!(ids.contains("lostinfinity:watchful_eye_purple"));
        assert!(ids.contains("lostinfinity:droidlocationdata_d"));
        assert!(ids.contains("lostinfinity:droidlocationdata_e"));
        assert!(ids.contains("lostinfinity:droidlocationdata_n"));
        assert!(ids.contains("lostinfinity:droidlocationdata_o"));
        assert!(ids.contains("lostinfinity:scroll_of_redirection"));
        assert!(ids.contains("lostinfinity:clay_support_base"));
        assert!(ids.contains("lostinfinity:clay_support_cap"));
        assert!(ids.contains("lostinfinity:clay_reinforcement"));
        assert!(ids.contains("lostinfinity:luminescent_cubes"));
        assert!(ids.contains("lostinfinity:gloominessence_cubes"));
        assert!(ids.contains("lostinfinity:kyvorium_ingot"));
        assert!(ids.contains("lostinfinity:cthulhu_spawner"));
        assert!(!ids.contains("lostinfinity:fossil_finder"));
        assert!(!ids.contains("lostinfinity:fossil_combiner"));
    }

    #[test]
    fn loot_catalog_separates_mobs_blocks_and_other_sources_and_keeps_count_ranges() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_shard","functions":[{"function":"minecraft:set_count","count":{"min":2,"max":5}}]}]}]}"#,
        );
        write(
            "data/lostinfinity/loot_table/blocks/void_ore.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_ore"}]}]}"#,
        );
        write(
            "data/lostinfinity/loot_table/chests/void_cache.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:item","name":"lostinfinity:void_key"}]}]}"#,
        );

        let entity_names = BTreeMap::from([
            ("lostinfinity:void_stalker".to_owned(), "Void Stalker".to_owned()),
        ]);
        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &entity_names, &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.iter().filter(|entry| entry.kind == "mob_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "block_drop").count(), 1);
        assert_eq!(values.iter().filter(|entry| entry.kind == "other_loot").count(), 1);
        let mob = values.iter().find(|entry| entry.kind == "mob_drop").unwrap();
        assert_eq!((mob.min_count, mob.max_count), (2, 5));
        assert_eq!(mob.source_item_id, "lostinfinity:void_stalker_spawn_egg");
        assert_eq!(mob.source_label, "Mob drops · Void Stalker");
    }

    #[test]
    fn nested_loot_table_entries_are_followed_with_cycle_protection_and_parent_source() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[
                {"type":"minecraft:item","name":"lostinfinity:direct_shard"},
                {"type":"minecraft:loot_table","name":"sharedloot:mob_fragments"}
            ]}]}"#,
        );
        write(
            "data/sharedloot/loot_table/mob_fragments.json",
            r#"{"pools":[{"entries":[
                {"type":"minecraft:item","name":"sharedloot:fragment"},
                {"type":"minecraft:loot_table","name":"lostinfinity:entities/void_stalker"}
            ]}]}"#,
        );

        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        assert!(values.iter().any(|entry| entry.item_id == "lostinfinity:direct_shard"));
        let nested = values.iter().find(|entry| entry.item_id == "sharedloot:fragment").unwrap();
        assert_eq!(nested.kind, "mob_drop");
        assert_eq!(nested.source_id, "lostinfinity:entities/void_stalker");
        assert_eq!(nested.source_item_id, "lostinfinity:void_stalker_spawn_egg");
    }

    #[test]
    fn loot_table_item_tags_expand_nested_cross_namespace_values_without_recursing_forever() {
        let temp = tempdir().unwrap();
        let resources = temp.path().join("resources");
        let write = |path: &str, body: &str| {
            let path = resources.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        write(
            "data/lostinfinity/loot_table/entities/void_stalker.json",
            r#"{"pools":[{"entries":[{"type":"minecraft:tag","name":"sharedtags:mob_drops"}]}]}"#,
        );
        write(
            "data/sharedtags/tags/item/mob_drops.json",
            r##"{"values":["sharedtags:shard_a","#lostinfinity:rare_drops"]}"##,
        );
        write(
            "data/lostinfinity/tags/item/rare_drops.json",
            r##"{"values":["lostinfinity:shard_b","#sharedtags:mob_drops"]}"##,
        );

        let mut entries = BTreeMap::new();
        scan_loot_tables(&resources, &BTreeMap::new(), &mut entries).unwrap();
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        assert!(values.iter().any(|entry| entry.item_id == "sharedtags:shard_a"));
        assert!(values.iter().any(|entry| entry.item_id == "lostinfinity:shard_b"));
        assert!(values.iter().all(|entry| entry.source_id == "lostinfinity:entities/void_stalker"));
    }

    #[test]
    fn legacy_special_harvest_and_block_interaction_rewards_are_catalogued() {
        use crate::conversion::entities::legacy_interactions::{
            LegacyBlockInteractionReward, LegacyProjectileBlockDrop, LegacySpecificBlockInteraction,
            LegacySpecialHarvest,
        };

        let mut interactions = LegacyMobInteractionReport::default();
        interactions.special_harvests.push(LegacySpecialHarvest {
            registry_name: "lostinfinity:ancient_ore".into(),
            block_class: "BlockAncientOre".into(),
            source_path: "source/BlockAncientOre.java".into(),
            required_item: Some("minecraft:diamond_pickaxe".into()),
            required_item_offhand: true,
            output_item: Some("lostinfinity:star_fragment".into()),
            output_min_count: 2,
            output_max_count: 4,
            replacement_block: None,
            always_harvestable: false,
            required_metadata: None,
            required_state_property: None,
            required_state_value: None,
            replacement_chance_denominator: 1,
            replacement_chance_numerator: 1,
            runtime_supported: true,
        });
        interactions.block_interactions.push(LegacySpecificBlockInteraction {
            registry_name: "lostinfinity:reward_crystal".into(),
            block_class: "BlockRewardCrystal".into(),
            source_path: "source/BlockRewardCrystal.java".into(),
            required_item: Some("lostinfinity:crystal_key".into()),
            output_item: None,
            output_count: 1,
            output_items: vec![
                LegacyBlockInteractionReward { item: "lostinfinity:void_key".into(), count: 1 },
                LegacyBlockInteractionReward { item: "lostinfinity:void_shard".into(), count: 3 },
            ],
            replacement_block: None,
            removes_block: true,
            consumes_item: true,
            requires_not_sneaking: true,
        });
        interactions.projectile_block_drops.push(LegacyProjectileBlockDrop {
            projectile_class: "EntityStarBolt".into(),
            projectile_registry_name: "lostinfinity:star_bolt".into(),
            required_block_registry_name: "lostinfinity:cracked_asteroid".into(),
            drop_item_registry_name: "lostinfinity:asteroid_core".into(),
            drop_count: 2,
            removes_block: true,
        });

        let mut entries = BTreeMap::new();
        add_legacy_block_acquisitions("lostinfinity", &interactions, &mut entries);
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 4);

        let harvest = values.iter().find(|entry| entry.item_id == "lostinfinity:star_fragment").unwrap();
        assert_eq!(harvest.kind, "block_drop");
        assert_eq!(harvest.source_item_id, "lostinfinity:ancient_ore");
        assert_eq!(harvest.required_item_id, "minecraft:diamond_pickaxe");
        assert_eq!((harvest.min_count, harvest.max_count), (2, 4));
        assert!(harvest.chance_description.contains("offhand"));

        let interaction = values.iter().find(|entry| entry.item_id == "lostinfinity:void_shard").unwrap();
        assert_eq!(interaction.source_item_id, "lostinfinity:reward_crystal");
        assert_eq!(interaction.required_item_id, "lostinfinity:crystal_key");
        assert!(interaction.chance_description.contains("Consumes"));
        assert!(interaction.chance_description.contains("sneaking"));

        let projectile = values.iter().find(|entry| entry.item_id == "lostinfinity:asteroid_core").unwrap();
        assert_eq!(projectile.source_item_id, "lostinfinity:cracked_asteroid");
        assert_eq!((projectile.min_count, projectile.max_count), (2, 2));
        assert!(projectile.chance_description.contains("star_bolt"));
    }

    #[test]
    fn legacy_chest_hook_rewards_are_exposed_as_other_loot() {
        let temp = tempdir().unwrap();
        let output = temp.path();
        let source = output.join("src/main/java/example/ported/registry/LegacyChestHooks.java");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(
            &source,
            r#"static {
    add("minecraft:chests/simple_dungeon", "lostinfinity:star_fragment", 2, 5, 3);
    add("minecraft:chests/simple_dungeon", "lostinfinity:void_key", 1, 1, 7);
}"#,
        ).unwrap();

        let mut entries = BTreeMap::new();
        let scanned = scan_legacy_chest_hooks(output, "example.ported", "lostinfinity", &mut entries).unwrap();
        assert_eq!(scanned, 2);
        let values = entries.into_values().collect::<Vec<_>>();
        assert_eq!(values.len(), 2);
        let shard = values.iter().find(|entry| entry.item_id == "lostinfinity:star_fragment").unwrap();
        assert_eq!(shard.kind, "other_loot");
        assert_eq!(shard.source_item_id, "minecraft:chest");
        assert_eq!((shard.min_count, shard.max_count), (2, 5));
        assert!(shard.chance_description.contains("3 of 10"));
    }

    #[test]
    fn mining_bonus_drop_records_tool_and_recovered_chance() {
        let rule = crate::conversion::combat::plan::NativeMiningBonusDropRule {
            tool_registry_name: "lostinfinity:starforge_pickaxe".into(),
            block_registry_names: vec!["lostinfinity:ancient_ore".into()],
            drop_registry_name: "lostinfinity:star_fragment".into(),
            chance_denominator: 7,
            chance_numerator: 3,
            quantity: 2,
        };
        let mut entries = BTreeMap::new();
        add_mining_bonus_drops("lostinfinity", &[rule], &mut entries);
        let entry = entries.into_values().next().unwrap();
        assert_eq!(entry.kind, "block_drop");
        assert_eq!(entry.source_item_id, "lostinfinity:ancient_ore");
        assert_eq!(entry.required_item_id, "lostinfinity:starforge_pickaxe");
        assert_eq!(entry.item_id, "lostinfinity:star_fragment");
        assert_eq!((entry.min_count, entry.max_count), (2, 2));
        assert!(entry.chance_description.contains("1 in 7"));
        assert!(!entry.chance_description.contains("Starforge Pickaxe"));
        let generated_jei = generate_jei_plugin("com.example", "example", &[], &[], &[entry.clone()]);
        let generated_emi = generate_emi_plugin("com.example", "example", &[], &[], &[entry]);
        for generated in [generated_jei, generated_emi] {
            assert!(generated.contains("obtainingSourceLabel(ObtainingRecipe recipe)"));
            assert!(generated.contains("required.getHoverName().getString()"));
        }
    }

    #[test]
    fn writer_lists_recovered_recipes_and_marks_unsupported_runtime_adapters() {
        let temp = tempdir().unwrap();
        let output = temp.path().join("port");
        let resources = output.join("src/main/resources");
        fs::create_dir_all(&resources).unwrap();
        let recipes = vec![
            NativeMachineRecipePlan {
                machine_id: "chemical_table".into(),
                source_recipe_class: "ChemicalRecipe".into(),
                source_path: "src/ChemicalRecipe.java".into(),
                recipe_id: "void_shard".into(),
                ingredients: vec![],
                result_item: "lostinfinity:void_shard".into(),
                result_count: 1,
                matching_mode: "ordered_selection".into(),
                catalyst_item: None,
                fuel_item: None,
                fuel_burn_ticks: 0,
                cook_ticks: 20,
                associated_blocks: vec!["chemical_table".into()],
                gui_slot_count: 3,
                runtime_supported: true,
                warnings: vec![],
            },
            NativeMachineRecipePlan {
                machine_id: "chemical_table".into(),
                source_recipe_class: "UnsupportedRecipe".into(),
                source_path: "src/UnsupportedRecipe.java".into(),
                recipe_id: "unknown".into(),
                ingredients: vec![],
                result_item: "lostinfinity:unknown".into(),
                result_count: 1,
                matching_mode: "unknown".into(),
                catalyst_item: None,
                fuel_item: None,
                fuel_burn_ticks: 0,
                cook_ticks: 0,
                associated_blocks: vec!["chemical_table".into()],
                gui_slot_count: 0,
                runtime_supported: false,
                warnings: vec!["not implemented".into()],
            },
        ];
        let result = write_recipe_viewer_plugins(
            &output, &resources, "example.ported", "lostinfinity", &recipes, &[], &BTreeMap::new(), &[], &[],
            &LegacyMobInteractionReport::default(),
        ).unwrap();

        assert_eq!(result.report.machine_categories, 1);
        assert_eq!(result.report.machine_recipes_registered, 2);
        assert_eq!(result.report.unsupported_machine_recipes, 1);
        let jei = fs::read_to_string(output.join("src/main/java/example/ported/client/compat/jei/ModportJeiPlugin.java")).unwrap();
        let emi = fs::read_to_string(output.join("src/main/java/example/ported/client/compat/emi/ModportEmiPlugin.java")).unwrap();
        let catalog = fs::read_to_string(resources.join("data/lostinfinity/modport/acquisition_catalog.json")).unwrap();
        assert!(jei.contains("@JeiPlugin"));
        assert!(emi.contains("@EmiEntrypoint"));
        assert!(jei.contains("void_shard"));
        assert!(emi.contains("void_shard"));
        assert!(jei.contains("\"unknown\""));
        assert!(emi.contains("\"unknown\""));
        assert!(jei.contains("runtimeSupported"));
        assert!(emi.contains("runtime adapter incomplete"));
        assert!(jei.contains(r#"font.width(line.toString() + " " + word) > maximumWidth"#));
        assert!(emi.contains(r#"font.width(line.toString() + " " + word) > maximumWidth"#));
        assert!(jei.contains("wrapDescription(obtainingSourceLabel(recipe), 168)"));
        assert!(emi.contains("wrapDescription(obtainingSourceLabel(recipe), 168)"));
        assert!(jei.contains("wrapDescription(recipe.chanceDescription, 168)"));
        assert!(emi.contains("wrapDescription(recipe.chanceDescription, 168)"));
        assert!(catalog.contains("\"runtime_supported\": false"));
    }

    #[test]
    fn machine_viewers_preserve_empty_slots_sequence_order_and_fuel_burn_duration() {
        let fossil = NativeMachineRecipePlan {
            machine_id: "fossil_combiner".into(),
            source_recipe_class: "FossilCombinerRecipes".into(),
            source_path: "FossilCombinerRecipes.class".into(),
            recipe_id: "fossil_combiner_test".into(),
            ingredients: (0..15).map(|index| NativeMachineIngredient {
                item: if index == 2 || index == 9 {
                    None
                } else {
                    Some(format!("newmod:fossil_input_{index}"))
                },
                count: if index == 2 || index == 9 { 0 } else { 1 },
            }).collect(),
            result_item: "newmod:fossil_output".into(),
            result_count: 1,
            matching_mode: "ordered".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: vec!["fossil_combiner".into()],
            gui_slot_count: 16,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let chemistry = NativeMachineRecipePlan {
            machine_id: "chemistry_table".into(),
            source_recipe_class: "ChemistryTableRecipes".into(),
            source_path: "ChemistryTableRecipes.class".into(),
            recipe_id: "chemistry_sequence_test".into(),
            ingredients: (0..9).map(|index| NativeMachineIngredient {
                item: Some(format!("newmod:sequence_step_{index}")),
                count: 1,
            }).collect(),
            result_item: "newmod:chemistry_output".into(),
            result_count: 1,
            matching_mode: "sequence".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 20,
            associated_blocks: vec!["chemistry_table".into()],
            gui_slot_count: 4,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let infuser = NativeMachineRecipePlan {
            machine_id: "nicronium_infuser".into(),
            source_recipe_class: "NicroniumInfuserRecipes".into(),
            source_path: "NicroniumInfuserRecipes.class".into(),
            recipe_id: "infuser_fuel_test".into(),
            ingredients: vec![NativeMachineIngredient {
                item: Some("newmod:nicronium".into()),
                count: 1,
            }],
            result_item: "newmod:infused_nicronium".into(),
            result_count: 1,
            matching_mode: "fuel_smelting".into(),
            catalyst_item: None,
            fuel_item: Some("newmod:powerful_polarcronite".into()),
            fuel_burn_ticks: 1000,
            cook_ticks: 1500,
            associated_blocks: vec!["nicronium_infuser".into()],
            gui_slot_count: 3,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let recipes = vec![fossil, chemistry, infuser];
        let jei = generate_jei_plugin("com.example", "newmod", &[], &recipes, &[]);
        let emi = generate_emi_plugin("com.example", "newmod", &[], &recipes, &[]);
        let machine_data = machine_recipes_java("newmod", &recipes);

        // The fifteen-element data array retains blanks at their original positions.
        assert!(machine_data.contains("\"newmod:fossil_input_1\", \"\", \"newmod:fossil_input_3\""));
        for generated in [&jei, &emi] {
            assert!(generated.contains("recipe.matching.equals(\"sequence\")"));
            assert!(generated.contains("Integer.toString(index + 1)"));
            assert!(generated.contains("3 inputs"));
            assert!(generated.contains("Select the matching input each step"));
            assert!(generated.contains("Fuel burn: \" + recipe.fuelTicks + \" ticks"));
            assert!(generated.contains("sequence ? 8 + (index % 3) * 27"));
        }
        assert!(jei.contains("setStandardSlotBackground()"));
        assert!(emi.contains("EmiStack.EMPTY"));
        assert!(emi.contains(".drawBack(true)"));
    }

    #[test]
    fn large_viewer_tables_are_split_across_bounded_java_methods() {
        let rows = (0..60)
            .map(|index| format!("java.lang.String.valueOf({index})"))
            .collect::<Vec<_>>();
        let builder = java_list_builder("createObtainingRecipes", "String", &rows);
        assert!(builder.contains("appendObtainingRecipes0(entries);"));
        assert!(builder.contains("appendObtainingRecipes1(entries);"));
        assert!(builder.contains("appendObtainingRecipes2(entries);"));
        assert_eq!(
            builder.matches("private static void appendObtainingRecipes").count(),
            3
        );

        let acquisitions = (0..60).map(|index| AcquisitionEntry {
            id: format!("mob_drop/mob_{index}/item_{index}"),
            kind: "mob_drop".to_owned(),
            source_id: format!("test:mob_{index}"),
            source_label: format!("Mob drops {index}"),
            source_item_id: format!("test:mob_{index}_spawn_egg"),
            required_item_id: String::new(),
            chance_description: String::new(),
            item_id: format!("test:item_{index}"),
            min_count: 1,
            max_count: 1,
            quantity_variable: false,
        }).collect::<Vec<_>>();
        let jei = generate_jei_plugin("example.test", "test", &[], &[], &acquisitions);
        let emi = generate_emi_plugin("example.test", "test", &[], &[], &acquisitions);
        for generated in [&jei, &emi] {
            assert!(generated.contains("OBTAINING_RECIPES = createObtainingRecipes();"));
            assert!(generated.contains("appendObtainingRecipes0(entries);"));
            assert!(generated.contains("appendObtainingRecipes2(entries);"));
            assert!(!generated.contains("OBTAINING_RECIPES = List.of("));
        }
    }

}
