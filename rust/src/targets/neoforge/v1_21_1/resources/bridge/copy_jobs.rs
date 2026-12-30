//! Parallel resource copy workers and legacy structure-template migration.

use super::*;

pub(super) enum ResourceJobKind {
    /// Legacy `.lang` file merged into a `<locale>.json` destination.
    Lang,
    /// Asset JSON: namespace rewrite (+ language / sounds.json handling).
    AssetJson { is_language_file: bool, is_sounds_json: bool },
    /// Data JSON: namespace rewrite, biome-modifier and recipe migration.
    DataJson { is_recipe: bool },
    /// Legacy Forge asset loot table migrated to a modern datapack loot table.
    LegacyLootTableJson,
    /// Plain copy-if-missing.
    Plain,
}

pub(super) struct ResourceJob {
    pub(super) index: usize,
    pub(super) source: PathBuf,
    pub(super) destination: PathBuf,
    pub(super) kind: ResourceJobKind,
}

pub(super) fn run_resource_job(job: &ResourceJob, source_modid: &str, target_modid: &str) -> Result<usize> {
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
        ResourceJobKind::LegacyLootTableJson => {
            if let Some(payload) = read_json(source) {
                let payload = migrate_legacy_loot_table(payload, source_modid, target_modid);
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
pub(super) fn migrate_legacy_structure_resources(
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

