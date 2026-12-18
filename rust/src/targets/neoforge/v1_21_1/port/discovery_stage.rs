//! Source preparation and independent discovery for the NeoForge 1.21.1 port.
//!
//! This stage owns input staging, project/entity scans, MCreator-side source
//! collection, source release detection, registry-field indexing, and offline
//! NeoForge documentation guidance. It creates no output files.

use super::*;

pub(super) struct PortSourceStage {
    pub(super) prepared: PreparedSources,
    pub(super) scan: crate::discovery::project_scan::ProjectScan,
    pub(super) source_metadata: ModMetadata,
    pub(super) graph: crate::mod_graph::ModGraph,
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
    pub(super) detected_domains: BTreeSet<String>,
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

    let mut native_registry_fields = crate::recipe_bridge::source_field_registered_names(roots, &source_mod_id);
    // Compiled-only inputs have no Java field declarations to feed the source
    // registry map. Merge registered static fields from bytecode as well, while
    // retaining the existing ambiguity handling downstream.
    if let Ok(compiled_index) = crate::compiled_registry::scan_compiled_registrations(roots) {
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
