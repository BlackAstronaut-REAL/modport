use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::discovery::mod_graph::{ModGraph, RendererRegistration};
use crate::model::{Cube, ParsedModel, Part};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProjectileVisualKind {
    ItemSprite,
    Arrow,
    CustomModel,
    CustomSprite,
}

#[derive(Debug, Clone, Default)]
pub struct ProjectileVisualReport {
    pub updated: usize,
    pub item_sprites: usize,
    pub arrows: usize,
    pub custom_models: usize,
    pub custom_sprites: usize,
    pub warnings: Vec<String>,
}

fn simple_name(value: &str) -> &str {
    value.rsplit(['.', '/', '$']).next().unwrap_or(value)
}

fn compact(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

fn slug(value: &str) -> String {
    let mut output = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_lowercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    let output = output.trim_matches('_').to_owned();
    if output.is_empty() { "projectile".to_owned() } else { output }
}

fn pascal(value: &str) -> String {
    let mut output = String::new();
    let mut upper = true;
    for ch in value.chars() {
        if !ch.is_ascii_alphanumeric() {
            upper = true;
        } else if upper {
            output.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            output.push(ch);
        }
    }
    if output.is_empty() { "ConvertedProjectile".to_owned() } else { output }
}

fn workspace_file(root: &Path) -> Result<PathBuf> {
    for entry in fs::read_dir(root).with_context(|| format!("Reading workspace {}", root.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|value| value.to_str()) != Some("mcreator") { continue; }
        let Ok(bytes) = fs::read(&path) else { continue };
        let Ok(value) = serde_json::from_slice::<Value>(&bytes) else { continue };
        if value.get("workspaceSettings").is_some_and(Value::is_object)
            && value.get("mod_elements").is_some_and(Value::is_array) {
            return Ok(path);
        }
    }
    anyhow::bail!("No valid .mcreator workspace descriptor found in {}", root.display())
}

fn find_class_path(graph: &ModGraph, class_name: &str) -> Option<PathBuf> {
    let name = simple_name(class_name);
    graph.java_files.get(name).or_else(|| graph.class_files.get(name)).cloned()
        .or_else(|| graph.java_files.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, path)| path.clone()))
        .or_else(|| graph.class_files.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, path)| path.clone()))
        .or_else(|| {
            let target = compact(name);
            graph.java_files.iter().find(|(key, _)| compact(key) == target).map(|(_, path)| path.clone())
        })
        .or_else(|| {
            let target = compact(name);
            graph.class_files.iter().find(|(key, _)| compact(key) == target).map(|(_, path)| path.clone())
        })
}

fn class_superclass(graph: &ModGraph, class_name: &str) -> Option<String> {
    let path = find_class_path(graph, class_name)?;
    match path.extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "java" => {
            let text = fs::read_to_string(path).ok()?;
            let class_re = crate::parsing::regex_cache::cached_regex(
                r"(?s)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*(?:\s*<[^>{}]*>)?\s+extends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
            ).ok()?;
            class_re.captures(&text).and_then(|capture| capture.get(1))
                .map(|value| simple_name(value.as_str()).to_owned())
        }
        "class" => {
            let bytes = fs::read(path).ok()?;
            crate::bytecode::ClassFile::parse(&bytes).ok()?
                .super_name().map(|value| simple_name(value).to_owned())
        }
        _ => None,
    }
}

fn has_arrow_hierarchy(graph: &ModGraph, class_name: &str) -> bool {
    let mut current = class_name.to_owned();
    let mut visited = HashSet::new();
    for _ in 0..16 {
        if !visited.insert(compact(&current)) { break; }
        let parent = match class_superclass(graph, &current) {
            Some(parent) => parent,
            None => break,
        };
        let lower = parent.to_ascii_lowercase();
        if [
            "entityarrow", "abstractarrow", "arrowentity", "abstractarrowentity",
            "tippedarrow", "spectralarrow",
        ].iter().any(|token| lower.contains(token)) {
            return true;
        }
        current = parent;
    }
    false
}

fn is_item_sprite_renderer(renderer: &str) -> bool {
    let lower = renderer.to_ascii_lowercase();
    [
        "snowball", "thrownitem", "renderentityitem", "renderitemprojectile",
        "enderpearl", "renderegg", "thrownpotion", "potionprojectile",
    ].iter().any(|token| lower.contains(token))
}

fn is_arrow_renderer(renderer: &str) -> bool {
    let lower = renderer.to_ascii_lowercase();
    lower.contains("arrow") || lower.contains("spectralarrow") || lower.contains("tippedarrow")
}

fn select_registration<'a>(
    registrations: &'a [RendererRegistration],
    projectile_class: &str,
    graph: &ModGraph,
) -> Option<&'a RendererRegistration> {
    registrations.iter()
        .filter(|entry| compact(&entry.entity_class) == compact(projectile_class))
        .max_by_key(|entry| {
            let model_path = if entry.model_class.is_empty() { None } else { find_class_path(graph, &entry.model_class) };
            (
                model_path.is_some() as u8,
                !entry.texture_refs.is_empty() as u8,
                !entry.renderer_class.is_empty() as u8,
            )
        })
}

fn texture_candidates(reference: &str, roots: &[PathBuf], source_modid: &str) -> Vec<PathBuf> {
    let mut raw = reference.trim().replace('\\', "/");
    let mut result = Vec::new();
    if raw.is_empty() { return result; }
    if Path::new(&raw).is_file() { result.push(PathBuf::from(&raw)); }
    let namespace = if let Some((namespace, rest)) = raw.split_once(':') {
        let namespace = namespace.to_owned();
        let rest = rest.to_owned();
        raw = rest;
        Some(namespace)
    } else {
        None
    };
    while raw.starts_with("./") { raw = raw[2..].to_owned(); }
    if let Some(rest) = raw.strip_prefix("assets/") { raw = rest.to_owned(); }
    let clean = raw.trim_start_matches('/');
    let mut relative = PathBuf::from(clean);
    if relative.extension().and_then(|value| value.to_str()).is_none() {
        relative.set_extension("png");
    }

    for root in roots {
        let mut candidates = vec![
            root.join(&relative),
            root.join("assets").join(namespace.as_deref().unwrap_or(source_modid)).join(&relative),
            root.join("src/main/resources").join(&relative),
            root.join("src/main/resources/assets").join(namespace.as_deref().unwrap_or(source_modid)).join(&relative),
            root.join("assets").join(source_modid).join(&relative),
            root.join("src/main/resources/assets").join(source_modid).join(&relative),
        ];
        let texture_relative = relative.clone();
        if texture_relative.starts_with("textures") {
            let stripped = texture_relative.strip_prefix("textures").unwrap_or(&texture_relative);
            candidates.push(root.join("assets").join(namespace.as_deref().unwrap_or(source_modid)).join("textures").join(stripped));
        } else {
            candidates.push(root.join("assets").join(namespace.as_deref().unwrap_or(source_modid)).join("textures").join(&texture_relative));
            candidates.push(root.join("src/main/resources/assets").join(namespace.as_deref().unwrap_or(source_modid)).join("textures").join(&texture_relative));
        }
        for candidate in candidates {
            if candidate.is_file() && !result.contains(&candidate) { result.push(candidate); }
        }
    }
    result
}

fn resolve_texture(
    references: &[String],
    roots: &[PathBuf],
    source_modid: &str,
) -> Option<PathBuf> {
    for reference in references {
        if !reference.to_ascii_lowercase().ends_with(".png")
            && !reference.contains(':') { continue; }
        if let Some(path) = texture_candidates(reference, roots, source_modid).into_iter().next() {
            return Some(path);
        }
    }
    // Some legacy renderers keep only a short basename in a static field.
    let names: BTreeSet<String> = references.iter().filter_map(|value| {
        let clean = value.split(':').last()?.replace('\\', "/");
        let file = Path::new(&clean).file_name()?.to_str()?;
        file.to_ascii_lowercase().ends_with(".png").then(|| file.to_ascii_lowercase())
    }).collect();
    if names.is_empty() { return None; }
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() { continue; }
            let Some(file) = entry.path().file_name().and_then(|value| value.to_str()) else { continue };
            if names.contains(&file.to_ascii_lowercase()) { return Some(entry.into_path()); }
        }
    }
    None
}

fn copy_texture(
    source: &Path,
    workspace_root: &Path,
    modid: &str,
    element_name: &str,
) -> Result<(String, Vec<String>)> {
    let filename = format!("{}_model.png", slug(element_name));
    let destination = workspace_root.join("src/main/resources/assets")
        .join(modid).join("textures/entities/projectiles").join(&filename);
    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::copy(source, &destination)
        .with_context(|| format!("Copying projectile texture {} to {}", source.display(), destination.display()))?;
    let source_meta = PathBuf::from(format!("{}.mcmeta", source.to_string_lossy()));
    let target_meta = PathBuf::from(format!("{}.mcmeta", destination.to_string_lossy()));
    let mut files = Vec::new();
    files.push(relative(workspace_root, &destination));
    if source_meta.is_file() {
        fs::copy(&source_meta, &target_meta)?;
        files.push(relative(workspace_root, &target_meta));
    }
    let texture_ref = format!("projectiles/{filename}");
    Ok((texture_ref, files))
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let file = fs::File::create(path).with_context(|| format!("Creating {}", path.display()))?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    Ok(())
}

fn arrow_texture() -> (u32, u32, Vec<u8>) {
    let width = 32u32;
    let height = 32u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let mut rect = |x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]| {
        for y in y0..y1.min(height) {
            for x in x0..x1.min(width) {
                let index = ((y * width + x) * 4) as usize;
                pixels[index..index + 4].copy_from_slice(&color);
            }
        }
    };
    // Wood shaft, shaded edges, iron arrowhead, and crossed pale fletching.
    rect(14, 5, 18, 27, [123, 83, 43, 255]);
    rect(15, 5, 16, 27, [191, 143, 83, 255]);
    rect(14, 5, 15, 27, [77, 51, 30, 255]);
    rect(12, 1, 20, 7, [167, 174, 181, 255]);
    rect(13, 0, 19, 3, [218, 222, 226, 255]);
    rect(14, 1, 18, 6, [104, 111, 119, 255]);
    rect(11, 24, 21, 31, [224, 224, 213, 255]);
    rect(13, 23, 19, 31, [170, 174, 164, 255]);
    rect(14, 24, 18, 30, [246, 244, 228, 255]);
    (width, height, pixels)
}

fn arrow_model(uv_scale: u32) -> ParsedModel {
    let uv = |value: usize| {
        value.saturating_mul(uv_scale as usize)
            .min(i32::MAX as usize) as i32
    };
    let part = |name: &str, cube: Cube, index: usize, rotation: [f64; 3]| Part {
        name: name.to_owned(),
        variable: name.to_owned(),
        parent_variable: "root".to_owned(),
        offset: [0.0; 3],
        rotation,
        cubes: vec![cube],
        parent: None,
        children: Vec::new(),
        source_index: index,
        source_name: name.to_owned(),
        render_instance_index: 0,
        render_instance_spec: Value::Null,
        origin: [0.0; 3],
        group_uuid: String::new(),
    };
    let cubes = vec![
        part("arrow_shaft", Cube {
            x: -0.5, y: -13.0, z: -0.5, dx: 1.0, dy: 23.0, dz: 1.0,
            uv_x: uv(14), uv_y: uv(5), mirror: false, inflate: 0.0, name: "shaft".to_owned(),
        }, 0, [0.0; 3]),
        part("arrow_head_base", Cube {
            x: -1.75, y: -14.2, z: -1.75, dx: 3.5, dy: 1.8, dz: 3.5,
            uv_x: uv(12), uv_y: uv(1), mirror: false, inflate: 0.0, name: "head_base".to_owned(),
        }, 1, [0.0; 3]),
        part("arrow_head_mid", Cube {
            x: -1.1, y: -15.4, z: -1.1, dx: 2.2, dy: 1.4, dz: 2.2,
            uv_x: uv(13), uv_y: uv(2), mirror: false, inflate: 0.0, name: "head_mid".to_owned(),
        }, 2, [0.0; 3]),
        part("arrow_head_tip", Cube {
            x: -0.45, y: -16.4, z: -0.45, dx: 0.9, dy: 1.2, dz: 0.9,
            uv_x: uv(14), uv_y: uv(3), mirror: false, inflate: 0.0, name: "head_tip".to_owned(),
        }, 3, [0.0; 3]),
        part("arrow_fletching_a", Cube {
            x: -2.5, y: 7.0, z: -0.25, dx: 5.0, dy: 3.0, dz: 0.5,
            uv_x: uv(11), uv_y: uv(23), mirror: false, inflate: 0.0, name: "fletching_a".to_owned(),
        }, 4, [0.0, 0.0, 0.65]),
        part("arrow_fletching_b", Cube {
            x: -2.5, y: 7.0, z: -0.25, dx: 5.0, dy: 3.0, dz: 0.5,
            uv_x: uv(11), uv_y: uv(23), mirror: false, inflate: 0.0, name: "fletching_b".to_owned(),
        }, 5, [0.0, 0.0, -0.65]),
        part("arrow_fletching_c", Cube {
            x: -0.25, y: 7.0, z: -2.5, dx: 0.5, dy: 3.0, dz: 5.0,
            uv_x: uv(11), uv_y: uv(23), mirror: false, inflate: 0.0, name: "fletching_c".to_owned(),
        }, 6, [0.65, 0.0, 0.0]),
        part("arrow_fletching_d", Cube {
            x: -0.25, y: 7.0, z: -2.5, dx: 0.5, dy: 3.0, dz: 5.0,
            uv_x: uv(11), uv_y: uv(23), mirror: false, inflate: 0.0, name: "fletching_d".to_owned(),
        }, 7, [-0.65, 0.0, 0.0]),
    ];
    let texture_size = 32u32.saturating_mul(uv_scale.max(1));
    ParsedModel::new("ConvertedArrowProjectile".to_owned(), texture_size, texture_size, cubes, Vec::new())
}

fn sprite_model(class_name: &str, texture_width: u32, texture_height: u32, scale: f64) -> ParsedModel {
    let side = (16.0 * scale.clamp(0.5, 4.0)).clamp(8.0, 64.0);
    let cube = Cube {
        x: -side / 2.0, y: -side / 2.0, z: -0.35,
        dx: side, dy: side, dz: 0.7, uv_x: 0, uv_y: 0,
        mirror: false, inflate: 0.0, name: "projectile_sprite".to_owned(),
    };
    let make_part = |name: &str, rotation: [f64; 3], index: usize| Part {
        name: name.to_owned(), variable: name.to_owned(), parent_variable: "root".to_owned(),
        offset: [0.0; 3], rotation, cubes: vec![cube.clone()], parent: None, children: Vec::new(),
        source_index: index, source_name: name.to_owned(), render_instance_index: 0,
        render_instance_spec: Value::Null, origin: [0.0; 3], group_uuid: String::new(),
    };
    ParsedModel::new(
        class_name.to_owned(), texture_width.max(1), texture_height.max(1),
        vec![
            make_part("projectile_front_back", [0.0, 0.0, 0.0], 0),
            make_part("projectile_cross_plane", [0.0, std::f64::consts::FRAC_PI_2, 0.0], 1),
        ], Vec::new()
    )
}

fn png_dimensions(path: &Path) -> Result<(u32, u32)> {
    let file = fs::File::open(path)?;
    let decoder = png::Decoder::new(BufReader::new(file));
    let reader = decoder.read_info()?;
    Ok((reader.info().width, reader.info().height))
}

fn classify(
    source_superclass_arrow: bool,
    class_name: &str,
    registration: Option<&RendererRegistration>,
    has_parseable_model: bool,
    has_texture: bool,
) -> ProjectileVisualKind {
    if has_parseable_model { return ProjectileVisualKind::CustomModel; }
    let renderer = registration.map(|entry| entry.renderer_class.as_str()).unwrap_or("");
    if source_superclass_arrow || is_arrow_renderer(renderer)
        || class_name.to_ascii_lowercase().contains("arrow") {
        return ProjectileVisualKind::Arrow;
    }
    if registration.is_some_and(|entry| is_item_sprite_renderer(&entry.renderer_class)) {
        return ProjectileVisualKind::ItemSprite;
    }
    if has_texture { return ProjectileVisualKind::CustomSprite; }
    ProjectileVisualKind::ItemSprite
}

fn model_texture_path(
    workspace_root: &Path,
    modid: &str,
    element_name: &str,
) -> (PathBuf, String) {
    let filename = format!("{}_model.png", slug(element_name));
    (
        workspace_root.join("src/main/resources/assets").join(modid)
            .join("textures/entities/projectiles").join(&filename),
        format!("projectiles/{filename}"),
    )
}

fn append_metadata_files(descriptor: &mut Value, files: &[String]) {
    let object = descriptor.as_object_mut().expect("descriptor is an object");
    let metadata = object.entry("metadata".to_owned()).or_insert_with(|| json!({}));
    if !metadata.is_object() { *metadata = json!({}); }
    let files_value = metadata.as_object_mut().unwrap()
        .entry("files".to_owned()).or_insert_with(|| json!([]));
    if !files_value.is_array() { *files_value = json!([]); }
    let list = files_value.as_array_mut().unwrap();
    for file in files {
        let value = Value::String(file.clone());
        if !list.contains(&value) { list.push(value); }
    }
}

fn set_custom_model(
    element: &mut Value,
    model_class: &str,
    texture_ref: &str,
    scale: f64,
) {
    let definition = element.get_mut("definition").and_then(Value::as_object_mut)
        .expect("projectile element has definition");
    definition.insert("entityModel".to_owned(), json!(model_class));
    definition.insert("customModelTexture".to_owned(), json!(texture_ref));
    let size = (0.5 * scale.clamp(0.1, 16.0)).clamp(0.1, 8.0);
    definition.insert("modelWidth".to_owned(), json!(size));
    definition.insert("modelHeight".to_owned(), json!(size));
}

fn has_custom_model(element: &Value) -> bool {
    element.get("definition").is_some_and(|definition| {
        let model = definition.get("entityModel").and_then(Value::as_str).unwrap_or("Default");
        let texture = definition.get("customModelTexture").and_then(Value::as_str).unwrap_or("");
        !model.is_empty() && model != "Default" && !texture.is_empty()
    })
}

fn reset_item_sprite(element: &mut Value) {
    let definition = element.get_mut("definition").and_then(Value::as_object_mut)
        .expect("projectile element has definition");
    definition.insert("entityModel".to_owned(), json!("Default"));
    definition.insert("customModelTexture".to_owned(), json!(""));
}

fn write_visual_model(
    model: &ParsedModel,
    model_source: &Path,
    workspace_root: &Path,
    modid: &str,
    element_name: &str,
    target_generator: &str,
) -> Result<(String, Vec<String>)> {
    let class_name = format!("Model{}Projectile", pascal(element_name));
    let exported = crate::targets::mcreator::models::export_parsed_model_sources(
        model, model_source, workspace_root, modid, Some(&class_name), target_generator, true
    )?;
    let mut files = Vec::new();
    files.push(relative(workspace_root, &exported.model_path));
    if let Some(path) = exported.animation_path.as_ref() {
        files.push(relative(workspace_root, path));
    }
    Ok((exported.class_name, files))
}

/// Correct projectile visuals after the core element exporter has established
/// projectile/item links. Renderer registrations are shared with the mob
/// exporter so legacy and modern client registration patterns use one model.
pub fn apply_projectile_visuals(
    source_roots: &[PathBuf],
    workspace_root: &Path,
    source_modid: &str,
) -> Result<ProjectileVisualReport> {
    let workspace_root = fs::canonicalize(workspace_root)
        .unwrap_or_else(|_| workspace_root.to_path_buf());
    let descriptor_path = workspace_file(&workspace_root)?;
    let mut workspace: Value = serde_json::from_slice(&fs::read(&descriptor_path)?)
        .context("Parsing projectile workspace descriptor")?;
    let root = source_roots.first()
        .ok_or_else(|| anyhow::anyhow!("Projectile visual recovery requires a source root"))?;
    let graph = crate::discovery::mod_graph::scan_mod_graph(root, source_roots)?;
    let target_modid = workspace.get("workspaceSettings").and_then(|value| value.get("modid"))
        .and_then(Value::as_str).filter(|value| !value.trim().is_empty())
        .unwrap_or("converted_mod").to_owned();
    let target_generator = workspace.get("workspaceSettings").and_then(|value| value.get("currentGenerator"))
        .and_then(Value::as_str).filter(|value| !value.trim().is_empty())
        .unwrap_or("neoforge-1.21.1").to_owned();
    if !matches!(target_generator.as_str(), "neoforge-1.21.1" | "forge-1.20.1") {
        return Ok(ProjectileVisualReport {
            warnings: vec![format!(
                "Renderer-backed projectile model recovery is not yet available for MCreator target '{}'; the original version-compatible projectile exporter output was preserved.",
                target_generator
            )],
            ..ProjectileVisualReport::default()
        });
    }
    let descriptors = workspace.get("mod_elements").and_then(Value::as_array)
        .cloned().unwrap_or_default();
    let roots: Vec<PathBuf> = graph.source_roots.iter().cloned()
        .chain(std::iter::once(graph.root.clone())).collect();
    let texture_index = crate::texture::TextureIndex::new(&roots, &roots).ok();

    let mut report = ProjectileVisualReport::default();
    let elements_dir = workspace_root.join("elements");
    let mut updated_workspace = false;

    for descriptor in descriptors {
        if descriptor.get("type").and_then(Value::as_str) != Some("projectile") { continue; }
        let element_name = descriptor.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
        let source_class = descriptor.get("mojmodelbridge_source_class")
            .and_then(Value::as_str).unwrap_or("").to_owned();
        if element_name.is_empty() || source_class.is_empty() { continue; }
        let element_path = elements_dir.join(format!("{element_name}.mod.json"));
        let Ok(bytes) = fs::read(&element_path) else { continue };
        let Ok(mut element) = serde_json::from_slice::<Value>(&bytes) else { continue };

        let registration = select_registration(&graph.registrations, &source_class, &graph);
        let is_arrow = has_arrow_hierarchy(&graph, &source_class);
        let model_path = registration.and_then(|entry| {
            if entry.model_class.is_empty() { None } else { find_class_path(&graph, &entry.model_class) }
        });
        let parsed_model = model_path.as_ref().and_then(|path| {
            let args = registration.map(|entry| entry.model_args.as_slice()).unwrap_or(&[]);
            crate::targets::mcreator::models::parse_model_source_with_args(path, args).ok()
        });
        let texture_source = registration.and_then(|entry| {
            let explicit = resolve_texture(&entry.texture_refs, &roots, source_modid);
            let resolved = texture_index.as_ref().and_then(|index| {
                let model_source = find_class_path(&graph, &entry.model_class)?;
                index.resolve_set(
                    &model_source, &entry.model_class, explicit.as_deref(), 16
                ).ok().and_then(|textures| textures.primary)
            });
            explicit.or(resolved)
        });
        // The legacy exporter already handles some non-standard renderer patterns.
        // Do not erase its recovered model when the shared graph cannot identify a
        // renderer registration (common in older obfuscated client proxies).
        if registration.is_none() && !is_arrow && parsed_model.is_none() && texture_source.is_none() {
            continue;
        }
        let kind = classify(is_arrow, &source_class, registration, parsed_model.is_some(), texture_source.is_some());
        let scale = registration.map(|entry| entry.visual_scale)
            .filter(|value| value.is_finite() && *value > 0.0).unwrap_or(1.0);

        match kind {
            ProjectileVisualKind::ItemSprite => {
                let explicit_item_renderer = registration.is_some_and(|entry| {
                    is_item_sprite_renderer(&entry.renderer_class)
                });
                if has_custom_model(&element) && !explicit_item_renderer {
                    continue;
                }
                reset_item_sprite(&mut element);
                report.item_sprites += 1;
                updated_workspace = true;
            }
            ProjectileVisualKind::Arrow => {
                // Some legacy arrow renderers expose their own 32x32/64x64 UV atlas.
                // Reuse that exact texture when its dimensions match the generated mesh.
                if let Some(source_texture) = texture_source.as_ref() {
                    let (width, height) = png_dimensions(source_texture)?;
                    if width == height && width >= 32 && width % 32 == 0 {
                        let (texture_ref, texture_files) = copy_texture(
                            source_texture, &workspace_root, &target_modid, &element_name
                        )?;
                        let model = arrow_model(width / 32);
                        let model_source = Path::new("generated-arrow-projectile");
                        let exported = crate::targets::mcreator::models::export_parsed_model_sources(
                            &model, model_source, &workspace_root, &target_modid,
                            Some(&format!("Model{}Projectile", pascal(&element_name))),
                            &target_generator, true
                        )?;
                        set_custom_model(&mut element, &exported.class_name, &texture_ref, scale);
                        let mut files = texture_files;
                        files.push(relative(&workspace_root, &exported.model_path));
                        if let Some(path) = exported.animation_path.as_ref() {
                            files.push(relative(&workspace_root, path));
                        }
                        if let Some(metadata_descriptor) = workspace["mod_elements"].as_array_mut().unwrap()
                            .iter_mut().find(|item| item.get("name").and_then(Value::as_str) == Some(element_name.as_str())) {
                            append_metadata_files(metadata_descriptor, &files);
                        }
                        report.arrows += 1;
                        updated_workspace = true;
                        fs::write(&element_path, format!("{}\\n", serde_json::to_string_pretty(&element)?))
                            .with_context(|| format!("Writing projectile visual settings {}", element_path.display()))?;
                        report.updated += 1;
                        continue;
                    }
                }

                let (texture_path, texture_ref) = model_texture_path(
                    &workspace_root, &target_modid, &element_name
                );
                let (width, height, pixels) = arrow_texture();
                write_png(&texture_path, width, height, &pixels)?;
                let model = arrow_model(1);
                let model_source = Path::new("generated-arrow-projectile");
                let exported = crate::targets::mcreator::models::export_parsed_model_sources(
                    &model, model_source, &workspace_root, &target_modid,
                    Some(&format!("Model{}Projectile", pascal(&element_name))),
                    &target_generator, true
                )?;
                set_custom_model(&mut element, &exported.class_name, &texture_ref, scale);
                let mut files = vec![
                    relative(&workspace_root, &texture_path),
                    relative(&workspace_root, &exported.model_path),
                ];
                if let Some(path) = exported.animation_path.as_ref() {
                    files.push(relative(&workspace_root, path));
                }
                if let Some(metadata_descriptor) = workspace["mod_elements"].as_array_mut().unwrap()
                    .iter_mut().find(|item| item.get("name").and_then(Value::as_str) == Some(element_name.as_str())) {
                    append_metadata_files(metadata_descriptor, &files);
                }
                report.arrows += 1;
                updated_workspace = true;
            }
            ProjectileVisualKind::CustomModel => {
                let Some(path) = model_path.as_ref() else { continue };
                let Some(texture_source) = texture_source.as_ref() else {
                    report.warnings.push(format!(
                        "{source_class}: renderer model {} was recovered, but no source texture was resolved; retaining its original model settings.",
                        registration.map(|entry| entry.model_class.as_str()).unwrap_or("unknown")
                    ));
                    continue;
                };
                let parsed = parsed_model.as_ref().expect("custom model selected after successful parse");
                let (class_name, model_files) = write_visual_model(
                    parsed, path, &workspace_root, &target_modid, &element_name, &target_generator
                )?;
                let (texture_ref, mut texture_files) = copy_texture(texture_source, &workspace_root, &target_modid, &element_name)?;
                let files: Vec<String> = model_files.into_iter().chain(texture_files.drain(..)).collect();
                set_custom_model(&mut element, &class_name, &texture_ref, scale);
                if let Some(metadata_descriptor) = workspace["mod_elements"].as_array_mut().unwrap()
                    .iter_mut().find(|item| item.get("name").and_then(Value::as_str) == Some(element_name.as_str())) {
                    append_metadata_files(metadata_descriptor, &files);
                }
                report.custom_models += 1;
                updated_workspace = true;
            }
            ProjectileVisualKind::CustomSprite => {
                // Keep the legacy multi-frame atlas when the first-stage exporter
                // already recovered one; this path fills gaps the older scanner missed.
                if has_custom_model(&element) { continue; }
                let Some(texture_source) = texture_source.as_ref() else { continue };
                let (texture_ref, texture_files) = copy_texture(texture_source, &workspace_root, &target_modid, &element_name)?;
                let (width, height) = png_dimensions(texture_source)?;
                let model = sprite_model(
                    &format!("Model{}Projectile", pascal(&element_name)), width, height, scale
                );
                let model_source = Path::new("generated-projectile-sprite");
                let exported = crate::targets::mcreator::models::export_parsed_model_sources(
                    &model, model_source, &workspace_root, &target_modid,
                    Some(&format!("Model{}Projectile", pascal(&element_name))),
                    &target_generator, true
                )?;
                set_custom_model(&mut element, &exported.class_name, &texture_ref, scale);
                let mut files = texture_files;
                files.push(relative(&workspace_root, &exported.model_path));
                if let Some(path) = exported.animation_path.as_ref() { files.push(relative(&workspace_root, path)); }
                if let Some(metadata_descriptor) = workspace["mod_elements"].as_array_mut().unwrap()
                    .iter_mut().find(|item| item.get("name").and_then(Value::as_str) == Some(element_name.as_str())) {
                    append_metadata_files(metadata_descriptor, &files);
                }
                report.custom_sprites += 1;
                updated_workspace = true;
            }
        }

        fs::write(&element_path, format!("{}\n", serde_json::to_string_pretty(&element)?))
            .with_context(|| format!("Writing projectile visual settings {}", element_path.display()))?;
        report.updated += 1;
    }

    if updated_workspace {
        fs::write(&descriptor_path, format!("{}\n", serde_json::to_string_pretty(&workspace)?))
            .with_context(|| format!("Writing projectile visual manifest {}", descriptor_path.display()))?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_arrow_custom_and_item_sprite_projectile_renderers() {
        let snowball = RendererRegistration {
            entity_class: "SnowballEntity".to_owned(),
            renderer_class: "ThrownItemRenderer".to_owned(),
            model_class: String::new(),
            model_args: Vec::new(),
            renderer_args: Vec::new(),
            shadow_size: 0.0,
            visual_scale: 1.0,
            texture_refs: Vec::new(),
            mutation_texture_refs: Default::default(),
            source_class: "ClientRenderers".to_owned(),
            source_offset: 0,
            hidden: false,
        };
        let arrow = RendererRegistration {
            entity_class: "ModArrowEntity".to_owned(),
            renderer_class: "ArrowRenderer".to_owned(),
            ..snowball.clone()
        };
        assert_eq!(
            classify(false, "SnowballEntity", Some(&snowball), false, false),
            ProjectileVisualKind::ItemSprite
        );
        assert_eq!(
            classify(false, "ModArrowEntity", Some(&arrow), false, false),
            ProjectileVisualKind::Arrow
        );
        assert_eq!(
            classify(false, "EnergyBolt", None, false, true),
            ProjectileVisualKind::CustomSprite
        );
        assert_eq!(
            classify(false, "EnergyBolt", None, true, true),
            ProjectileVisualKind::CustomModel
        );
    }

    #[test]
    fn generated_arrow_is_a_three_dimensional_model_not_a_billboard() {
        let model = arrow_model(1);
        assert_eq!(model.parts.len(), 8);
        assert!(model.cube_count() >= 6);
        assert_eq!(model.texture_width, 32);
        assert_eq!(model.texture_height, 32);
    }
}
