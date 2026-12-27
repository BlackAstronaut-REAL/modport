//! Source preparation and independent discovery for the NeoForge 1.21.1 port.
//!
//! This stage owns input staging, project/entity scans, MCreator-side source
//! collection, source release detection, registry-field indexing, and offline
//! NeoForge documentation guidance. It creates no output files.

use super::*;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use walkdir::WalkDir;

pub(super) struct PreparedSources {
    pub(super) roots: Vec<PathBuf>,
    origins: Vec<PreparedSourceOrigin>,
    // Keep extracted JARs alive until every source/bytecode pass has completed.
    _temporary_roots: Vec<TempDir>,
    pub(super) warnings: Vec<String>,
}

struct PreparedSourceOrigin {
    staged_root: PathBuf,
    original: PathBuf,
    is_archive_or_loose_file: bool,
}

impl PreparedSources {
    pub(super) fn display_source_path(&self, source_path: &str) -> String {
        let path = Path::new(source_path);
        for origin in &self.origins {
            let Ok(relative) = path.strip_prefix(&origin.staged_root) else { continue };
            let relative = relative.to_string_lossy().replace('\\', "/");
            if origin.is_archive_or_loose_file {
                return format!("{}!/{relative}", origin.original.display());
            }
            return origin.original.join(relative).to_string_lossy().replace('\\', "/");
        }
        source_path.to_owned()
    }
}

fn prepare_sources(inputs: &[PathBuf]) -> Result<PreparedSources> {
    let mut roots = Vec::new();
    let mut origins = Vec::new();
    let mut temporary_roots = Vec::new();
    let mut warnings = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        if input.is_dir() {
            let root = fs::canonicalize(input).unwrap_or_else(|_| input.clone());
            roots.push(root.clone());
            origins.push(PreparedSourceOrigin {
                staged_root: root,
                original: input.clone(),
                is_archive_or_loose_file: false,
            });
            continue;
        }
        if !input.is_file() { bail!("Source input does not exist: {}", input.display()); }
        let extension = input.extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase();
        let temp = tempfile::tempdir().context("creating temporary source staging directory")?;
        let root = temp.path().join(format!("source_{index}"));
        match extension.as_str() {
            "jar" | "zip" => {
                extract_archive(input, &root).with_context(|| format!("extracting {}", input.display()))?;
            }
            "java" | "class" => {
                fs::create_dir_all(&root)?;
                fs::copy(input, root.join(input.file_name().context("source file has no filename")?))?;
                warnings.push(format!("Only the loose file {} was supplied; companion sources/resources may be missing.", input.display()));
            }
            _ => bail!("Unsupported source input {}; expected a directory, JAR, ZIP, Java or class file", input.display()),
        }
        roots.push(root.clone());
        origins.push(PreparedSourceOrigin {
            staged_root: root,
            original: input.clone(),
            is_archive_or_loose_file: true,
        });
        temporary_roots.push(temp);
    }
    Ok(PreparedSources { roots, origins, _temporary_roots: temporary_roots, warnings })
}

pub(super) fn infer_namespace(root: &Path) -> Option<String> {
    let assets = WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok())
        .find(|entry| entry.file_type().is_dir() && entry.file_name().to_string_lossy().eq_ignore_ascii_case("assets"))?;
    let mut namespaces: Vec<String> = fs::read_dir(assets.path()).ok()?.flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name != "minecraft" && name != "forge" && !name.is_empty())
        .collect();
    namespaces.sort();
    namespaces.into_iter().next()
}

pub(super) fn normalize_mod_id(value: &str) -> String {
    let mut result = String::new();
    let mut separator = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
            separator = false;
        } else if !result.is_empty() && !separator {
            result.push('_');
            separator = true;
        }
        if result.len() >= 64 { break; }
    }
    while result.ends_with('_') { result.pop(); }
    if result.is_empty() { result = "converted_mod".to_owned(); }
    if !result.as_bytes()[0].is_ascii_lowercase() { result.insert_str(0, "mod_"); }
    if result.len() == 1 { result.push_str("_mod"); }
    result
}

pub(super) struct PortSourceStage {
    pub(super) prepared: PreparedSources,
    pub(super) scan: crate::discovery::project_scan::ProjectScan,
    pub(super) source_metadata: ModMetadata,
    pub(super) graph: crate::discovery::mod_graph::ModGraph,
    pub(super) source_version: SourceVersionDetection,
    pub(super) equipment: Vec<EquipmentSource>,
    pub(super) block_sources: Vec<BlockSource>,
    pub(super) armor_sources: Vec<ArmorSetSource>,
    pub(super) projectile_sources: Vec<ProjectileSource>,
    pub(super) source_mod_id: String,
    pub(super) target_mod_id: String,
    pub(super) target_mod_name: String,
    pub(super) target_package: String,
    pub(super) native_registry_fields: BTreeMap<String, BTreeSet<String>>,
    pub(super) docs_guidance: BTreeMap<String, Vec<DocSearchResult>>,
    pub(super) detected_domains: Vec<String>,
    pub(super) warnings: Vec<String>,
}

pub(super) fn discover_port_sources(
    input_roots: &[PathBuf],
    mod_id_override: Option<&str>,
    mod_name_override: Option<&str>,
    package_override: Option<&str>,
    docs_root: Option<&Path>,
) -> Result<PortSourceStage> {
    // Documentation loading is independent of the source scans. Join it before
    // the output project is created, preserving the no-partial-output behavior.
    let docs_path = docs_root.map(Path::to_path_buf).unwrap_or_else(default_docs_root);
    let docs_loader = std::thread::spawn(move || NeoForgeDocsIndex::load(docs_path));

    let prepared = prepare_sources(input_roots)?;
    let roots = &prepared.roots;
    let primary = roots.first().context("No prepared source root")?;
    let (scan_result, graph_result) = rayon::join(
        || scan_project(roots),
        || scan_mod_graph(primary, &roots[1..]),
    );
    let scan = scan_result?;
    let source_metadata = scan.metadata.clone();
    let source_version = detect_source_version(roots, Some(&source_metadata));
    let graph = graph_result?;

    let ((equipment_result, block_result), (armor_result, projectile_result)) = rayon::join(
        || rayon::join(|| discover_equipment_sources(roots), || discover_block_sources(roots)),
        || rayon::join(|| discover_armor_sources(roots), || discover_projectile_sources(roots)),
    );
    let equipment = equipment_result?;
    let block_sources = block_result?;
    let armor_sources = armor_result?;
    let projectile_sources = projectile_result?;

    let source_mod_id = if !source_metadata.modid.trim().is_empty() {
        source_metadata.modid.trim().to_owned()
    } else {
        infer_namespace(primary).unwrap_or_default()
    };
    let target_mod_id = mod_id_override
        .map(str::to_owned)
        .unwrap_or_else(|| normalize_mod_id(if source_mod_id.is_empty() {
            primary.file_name().and_then(|value| value.to_str()).unwrap_or("converted_mod")
        } else {
            &source_mod_id
        }));
    let target_mod_name = mod_name_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .or_else(|| (!source_metadata.name.trim().is_empty()).then(|| source_metadata.name.trim().to_owned()))
        .unwrap_or_else(|| display_name_from_id(&target_mod_id));
    let target_package = package_override
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("com.modport.{}", target_mod_id));

    let mut native_registry_fields = crate::targets::mcreator::recipes::source_field_registered_names(roots, &source_mod_id);
    // Compiled-only inputs have no Java field declarations to feed the source
    // registry map. Merge registered static fields from bytecode as well, while
    // retaining the existing ambiguity handling downstream.
    if let Ok(compiled_index) = crate::discovery::compiled_registry::scan_compiled_registrations(roots) {
        for (owner_field, registry_name) in compiled_index.field_registry {
            if let Some((_, field_name)) = owner_field.rsplit_once('#') {
                native_registry_fields
                    .entry(field_name.to_owned())
                    .or_default()
                    .insert(registry_name);
            }
        }
    }

    let docs = docs_loader.join()
        .map_err(|_| anyhow::anyhow!("NeoForge docs loader thread panicked"))??;
    let detected_domains = detect_domains(
        roots, &scan, &graph, &equipment, &block_sources, &armor_sources, &projectile_sources,
    );
    let mut docs_guidance = BTreeMap::new();
    for domain in &detected_domains {
        let guidance = docs.guide(domain, None, 8);
        if !guidance.is_empty() {
            docs_guidance.insert(domain.clone(), guidance);
        }
    }

    let mut warnings = prepared.warnings.clone();
    warnings.extend(scan.notes.iter().cloned());
    warnings.extend(graph.warnings.iter().cloned());

    Ok(PortSourceStage {
        prepared,
        scan,
        source_metadata,
        graph,
        source_version,
        equipment,
        block_sources,
        armor_sources,
        projectile_sources,
        source_mod_id,
        target_mod_id,
        target_mod_name,
        target_package,
        native_registry_fields,
        docs_guidance,
        detected_domains,
        warnings,
    })
}

pub(super) fn detect_domains(
    roots: &[PathBuf],
    scan: &crate::discovery::project_scan::ProjectScan,
    graph: &crate::discovery::mod_graph::ModGraph,
    items: &[EquipmentSource],
    blocks: &[BlockSource],
    armor: &[ArmorSetSource],
    projectiles: &[ProjectileSource],
) -> Vec<String> {
    let mut domains = BTreeSet::from(["project_setup".to_owned(), "registries".to_owned()]);
    if !items.is_empty() { domains.insert("items".to_owned()); }
    if !blocks.is_empty() { domains.insert("blocks".to_owned()); }
    if !armor.is_empty() { domains.insert("items".to_owned()); domains.insert("enchantments".to_owned()); }
    if !graph.entities.is_empty() || !projectiles.is_empty() { domains.insert("entities".to_owned()); }
    if !graph.registrations.is_empty() || !scan.merged_model_roots.is_empty() {
        domains.insert("models".to_owned());
        domains.insert("rendering".to_owned());
    }
    if !scan.merged_resource_roots.is_empty() { domains.insert("resources".to_owned()); }
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase();
            if path.contains("/recipes/") { domains.insert("recipes".to_owned()); }
            if path.contains("/loot_tables/") || path.contains("/loottables/") { domains.insert("loot_tables".to_owned()); }
            if path.contains("/worldgen/") || path.contains("/biomes/") || path.contains("/dimensions/") {
                domains.insert("worldgen".to_owned());
            }
            if path.contains("/network/") || path.contains("/packets/") || path.contains("/payloads/") {
                domains.insert("networking".to_owned());
            }
            if path.contains("/blockentities/") || path.contains("/block_entities/") {
                domains.insert("blockentities".to_owned());
            }
        }
    }
    domains.into_iter().collect()
}

// Version-aware legacy API method recognition belongs to source discovery;
// the normalized mapping records are consumed later by report plan assembly.
pub(super) fn detect_legacy_api_methods(roots: &[PathBuf], version: Option<&str>) -> Vec<LegacyApiMethodMapping> {
    let mut methods = BTreeMap::<(String, String), LegacyApiMethodMapping>::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let mappings = map_legacy_api_methods(&source, version)
                .into_iter()
                .chain(map_legacy_api_usages(&source, version));
            for mapping in mappings {
                methods.entry((mapping.source_owner.clone(), mapping.source_method.clone()))
                    .or_insert(mapping);
            }
        }
    }
    methods.into_values().collect()
}
