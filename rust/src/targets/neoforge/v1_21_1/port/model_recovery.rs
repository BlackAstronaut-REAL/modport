//! NeoForge 1.21.1 model and entity visual recovery.
//!
//! Owns target-facing armor/entity/projectile records and links recovered
//! source classes to their model/texture resources. Java emitters remain in
//! the feature-specific `*_emit` modules.

use super::*;

pub(super) fn armor_model_fallback_piece(slots: &BTreeSet<String>) -> Option<&str> {
    if slots.len() == 1 {
        slots.iter().next().map(String::as_str)
    } else {
        None
    }
}

pub(super) fn shared_armor_class_model_fallback(
    fields: &BTreeMap<String, String>,
    piece_class: &str,
    models: &[String],
) -> Option<String> {
    let all_pieces_share_this_class = !fields.is_empty()
        && fields.values().all(|class| class == piece_class);
    (all_pieces_share_this_class && models.len() == 1).then(|| models[0].clone())
}

pub(super) fn collect_native_armor_models(
    armors: &[ArmorSetRecord],
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeArmorModelSource> {
    let mut model_slots = BTreeMap::<String, BTreeSet<String>>::new();
    for armor in armors {
        for piece in &armor.pieces {
            if let Some(source_path) = piece.model_source_path.as_ref() {
                model_slots.entry(source_path.clone()).or_default().insert(piece.part.clone());
            }
        }
    }

    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    for armor in armors {
        for piece in &armor.pieces {
            let (Some(source_path), Some(generated_class)) = (
                piece.model_source_path.as_ref(),
                piece.generated_model_class.as_ref(),
            ) else { continue; };
            if !seen.insert(source_path.clone()) { continue; }
            let model_path = Path::new(source_path);
            let parsed = match crate::targets::mcreator::models::parse_model_source_with_args(model_path, &[]) {
                Ok(parsed) => parsed,
                Err(error) => {
                    warnings.push(format!(
                        "Custom armor model '{}' was discovered but could not be reconstructed: {error:#}",
                        model_path.display()
                    ));
                    continue;
                }
            };
            let fallback_piece = model_slots.get(source_path)
                .and_then(armor_model_fallback_piece);
            let generated = match crate::targets::neoforge::v1_21_1::models::generate_neoforge_armor_model_sources_for_slot(
                &parsed, generated_class, mod_id, package, fallback_piece
            ) {
                Ok(generated) => generated,
                Err(error) => {
                    warnings.push(format!(
                        "Custom armor model '{}' could not be emitted as a NeoForge model: {error:#}",
                        model_path.display()
                    ));
                    continue;
                }
            };
            output.push(NativeArmorModelSource {
                source_path: source_path.clone(),
                generated_class: generated.class_name,
                model_java: generated.source,
                animation_java: generated.animation_source,
            });
        }
    }
    output.sort_by(|a, b| a.generated_class.cmp(&b.generated_class));
    output
}


pub(super) fn collect_native_projectiles(
    sources: &[ProjectileSource],
    equipment: &[EquipmentSource],
    launchable_item_ids: &BTreeSet<String>,
    effect_registry_names: &BTreeMap<String, String>,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<ProjectileRecord> {
    let projectile_inputs = sources.iter().map(|source| ProjectileSourceInput {
        class_name: source.class_name.clone(),
        superclass: source.superclass.clone(),
        registry_name: source.registry_name.clone(),
        source_path: source.source_path.clone(),
        source_text: source.source_text.clone(),
    }).collect::<Vec<_>>();
    let launcher_inputs = equipment.iter().map(|item| ProjectileLauncherInput {
        class_name: item.class_name.clone(),
        registry_name: item.registry_name.clone(),
        source_text: item.source_text.clone(),
        is_tool: item.tool_type.is_some(),
    }).collect::<Vec<_>>();
    recover_projectile_records(
        &projectile_inputs,
        &launcher_inputs,
        launchable_item_ids,
        effect_registry_names,
        class_files,
    )
}


pub(super) fn raw_cube_item_registry_ids(
    equipment: &[EquipmentSource],
    items: &[ItemRecord],
) -> Vec<String> {
    let available: BTreeSet<String> = items.iter().map(|item| item.id.clone()).collect();
    let ids: BTreeSet<String> = equipment.iter()
        .filter(|source| {
            let class = compact(&source.class_name);
            source.element_type.eq_ignore_ascii_case("item")
                && class.contains("raw")
                && (class.contains("stone") || class.contains("gem"))
        })
        .map(|source| normalized_id(&source.registry_name))
        .filter(|id| id.starts_with("cube_") && available.contains(id))
        .filter(|id| valid_registry_name_for_cube(id))
        .collect();
    ids.into_iter().collect()
}

pub(super) fn valid_registry_name_for_cube(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '-')
}

pub(super) fn entity_has_raw_cube_pickup_shape(
    graph: &crate::discovery::mod_graph::ModGraph,
    entity: &EntityMetadata,
) -> bool {
    let source_path = graph.java_files.iter()
        .find(|(name, _)| compact(name) == compact(&entity.class_name))
        .map(|(_, path)| path);
    if let Some(path) = source_path {
        if let Ok(source) = fs::read_to_string(path) {
            let lower = source.to_ascii_lowercase();
            if lower.contains("getstonenum")
                && lower.contains("setstonenum")
                && lower.contains("getstoneitem")
                && lower.contains("itemstack")
            {
                return true;
            }
        }
    }

    let Some(path) = graph.class_files.iter()
        .find(|(name, _)| compact(name) == compact(&entity.class_name))
        .map(|(_, path)| path) else {
            return false;
        };
    let Some(bytes) = read_compiled_source_bytes(&path.to_string_lossy()) else {
        return false;
    };
    let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else {
        return false;
    };
    let methods: BTreeSet<String> = class.methods.iter()
        .map(|method| method.name.to_ascii_lowercase())
        .collect();
    methods.contains("getstonenum")
        && methods.contains("setstonenum")
        && methods.contains("getstoneitem")
}

pub(super) fn raw_cube_texture_path(
    item_id: &str,
    texture_refs: &[String],
) -> Option<String> {
    let wanted = compact(item_id);
    for reference in texture_refs {
        let mut value = reference.trim().replace('\\', "/");
        if let Some((_, path)) = value.split_once(':') {
            value = path.to_owned();
        }
        let normalized = value.trim_start_matches('/');
        let Some(stem) = Path::new(normalized).file_stem()
            .and_then(|stem| stem.to_str())
            .map(compact) else { continue; };
        if stem != wanted {
            continue;
        }
        let lower = normalized.to_ascii_lowercase();
        let Some(texture_start) = lower.find("textures/") else { continue; };
        return Some(normalized[texture_start..].to_owned());
    }
    None
}

pub(super) fn collect_native_raw_cube_pickups(
    graph: &crate::discovery::mod_graph::ModGraph,
    entities: &[EntityMetadata],
    equipment: &[EquipmentSource],
    items: &[ItemRecord],
) -> Vec<NativeRawCubePickupPlan> {
    let item_ids = raw_cube_item_registry_ids(equipment, items);
    if item_ids.is_empty() {
        return Vec::new();
    }
    let Some(entity) = entities.iter().find(|entity| entity_has_raw_cube_pickup_shape(graph, entity)) else {
        return Vec::new();
    };
    let Some(registration) = graph.registrations.iter().find(|registration| {
        compact(&registration.entity_class) == compact(&entity.class_name)
            && compact(&registration.model_class).contains("cube")
    }) else {
        return Vec::new();
    };

    let mut texture_paths = BTreeMap::new();
    let mut warnings = Vec::new();
    for item_id in &item_ids {
        let path = raw_cube_texture_path(item_id, &registration.texture_refs)
            .unwrap_or_else(|| {
                warnings.push(format!(
                    "The cube renderer did not expose a texture constant for '{}'; the native renderer will use textures/stone/{}.png.",
                    item_id, item_id
                ));
                format!("textures/stone/{item_id}.png")
            });
        texture_paths.insert(item_id.clone(), path);
    }
    vec![NativeRawCubePickupPlan {
        entity_registry_name: normalized_id(&entity.registry_name),
        source_entity_class: entity.class_name.clone(),
        item_ids,
        texture_paths,
        visual_scale: if registration.visual_scale.is_finite() && registration.visual_scale > 0.0 {
            registration.visual_scale.clamp(0.01, 8.0)
        } else {
            0.25
        },
        generated_as: "native variant cube entity spawned by raw gem items; synced and saved item variant; explicit right-click inventory pickup".to_owned(),
        warnings,
    }]
}

pub(super) fn collect_native_entities(source: &BTreeMap<String, EntityMetadata>) -> Vec<EntityMetadata> {
    let mut entities = Vec::new();
    let mut seen_ids = BTreeSet::new();

    for metadata in source.values() {
        let class_and_parent = format!("{} {}", metadata.class_name, metadata.superclass).to_ascii_lowercase();
        if ["projectile", "arrow", "fireball", "throwable", "trident"]
            .iter().any(|token| class_and_parent.contains(token)) {
            continue;
        }

        let mut entity = metadata.clone();
        let id = normalized_id(&entity.registry_name);
        entity.registry_name = if id.is_empty() {
            slug_from_class_name(&entity.class_name)
        } else {
            id
        };
        if entity.registry_name.is_empty() || !seen_ids.insert(entity.registry_name.clone()) {
            continue;
        }
        entities.push(entity);
    }
    entities.sort_by(|a, b| a.registry_name.cmp(&b.registry_name).then(a.class_name.cmp(&b.class_name)));
    entities
}

pub(super) fn slug_from_class_name(value: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                result.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
        }
    }
    if result.is_empty() { "converted_entity".to_owned() } else { result }
}

pub(super) fn java_type_identifier(value: &str) -> String {
    let mut result = String::new();
    let mut capitalize = true;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(if capitalize { ch.to_ascii_uppercase() } else { ch });
            capitalize = false;
        } else {
            capitalize = true;
        }
    }
    if result.is_empty() { result = "ConvertedEntity".to_owned(); }
    if result.as_bytes()[0].is_ascii_digit() { result.insert_str(0, "Entity"); }
    result
}

pub(super) fn native_projectile_sprite_model(
    class_name: &str,
    width: u32,
    height: u32,
) -> crate::model::ParsedModel {
    let height = height.max(1) as f64;
    let width = width.max(1) as f64;
    let side_y = 16.0;
    let side_x = (16.0 * width / height).clamp(6.0, 32.0);
    let cube = crate::model::Cube {
        x: -side_x / 2.0,
        y: -side_y / 2.0,
        z: -0.35,
        dx: side_x,
        dy: side_y,
        dz: 0.7,
        uv_x: 0,
        uv_y: 0,
        mirror: false,
        inflate: 0.0,
        name: "projectile_sprite".to_owned(),
    };
    let make_part = |name: &str, rotation: [f64; 3], index: usize| crate::model::Part {
        name: name.to_owned(),
        variable: name.to_owned(),
        parent_variable: "root".to_owned(),
        offset: [0.0; 3],
        rotation,
        cubes: vec![cube.clone()],
        parent: None,
        children: Vec::new(),
        source_index: index,
        source_name: name.to_owned(),
        render_instance_index: 0,
        render_instance_spec: Value::Null,
        origin: [0.0; 3],
        group_uuid: String::new(),
    };
    crate::model::ParsedModel::new(
        class_name.to_owned(),
        width as u32,
        height as u32,
        vec![
            make_part("projectile_front_back", [0.0, 0.0, 0.0], 0),
            make_part("projectile_cross_plane", [0.0, std::f64::consts::FRAC_PI_2, 0.0], 1),
        ],
        Vec::new(),
    )
}

pub(super) fn write_projectile_placeholder_texture(path: &Path) -> Result<()> {
    let width = 16u32;
    let height = 16u32;
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let index = ((y * width + x) * 4) as usize;
            let value = if (x / 4 + y / 4) % 2 == 0 { 170 } else { 85 };
            pixels[index..index + 4].copy_from_slice(&[value, value, value, 255]);
        }
    }
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    Ok(())
}

pub(super) fn legacy_projectile_renderer_rotations(source: &str) -> Vec<[f32; 4]> {
    let source = crate::source::java::strip_java_comments(source);
    let render_method = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:doRender|func_76986_a|render)\s*\([^)]*\)\s*\{"
    ).ok().and_then(|pattern| pattern.find(&source));
    let render_body = render_method.and_then(|matched| {
        let open = matched.end().checked_sub(1)?;
        crate::source::java::extract_balanced(&source, open, '{', '}')
            .ok().map(|(body, _)| body)
    }).unwrap_or_else(|| source.clone());
    let Ok(rotations) = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:GL11\s*\.\s*glRotatef|GlStateManager\s*\.\s*rotatef?)\s*\(([^)]*)\)"
    ) else { return Vec::new(); };
    let mut result = Vec::new();
    let numeric = crate::parsing::regex_cache::cached_regex(r"(?is)^[-+]?\d+(?:\.\d+)?$").expect("static rotation number regex");
    for capture in rotations.captures_iter(&render_body) {
        let Some(arguments) = capture.get(1) else { continue; };
        let arguments = crate::source::java::split_top_level(arguments.as_str(), ',');
        if arguments.len() < 4 { continue; }
        let parse = |value: &str| -> Option<f32> {
            let cleaned = value.trim()
                .trim_start_matches("(float)").trim_start_matches("(double)")
                .trim_end_matches(&['f', 'F', 'd', 'D'][..]).trim();
            numeric.is_match(cleaned).then(|| cleaned.parse::<f32>().ok()).flatten()
        };
        let (Some(degrees), Some(x), Some(y), Some(z)) = (
            parse(&arguments[0]), parse(&arguments[1]),
            parse(&arguments[2]), parse(&arguments[3])
        ) else { continue; };
        let length = (x * x + y * y + z * z).sqrt();
        if !degrees.is_finite() || degrees.abs() > 3600.0
            || !length.is_finite() || !(0.99..=1.01).contains(&length)
        { continue; }
        result.push([degrees, x / length, y / length, z / length]);
    }
    result
}

#[cfg(test)]
mod projectile_renderer_tests {
    use super::{legacy_projectile_renderer_rotations, legacy_projectile_renderer_texture_refs};

    #[test]
    fn recovers_static_projectile_model_rotations_from_renderer_code() {
        let source = r#"
            public void doRender(EntityProjectile projectile, double x, double y, double z,
                    float yaw, float partialTicks) {
                GlStateManager.pushMatrix();
                GlStateManager.rotate(90.0F, 1.0F, 0.0F, 0.0F);
                GL11.glRotatef(-45.0F, 0.0F, 1.0F, 0.0F);
                GlStateManager.popMatrix();
            }
        "#;
        assert_eq!(
            legacy_projectile_renderer_rotations(source),
            vec![[90.0, 1.0, 0.0, 0.0], [-45.0, 0.0, 1.0, 0.0]]
        );
    }
}

pub(super) fn compiled_legacy_projectile_renderer_rotations(
    class: &crate::bytecode::ClassFile,
) -> Vec<[f32; 4]> {
    let mut result = Vec::new();
    for method in class.methods.iter().filter(|method| {
        matches!(method.name.as_str(), "doRender" | "func_76986_a" | "render")
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((owner, name, _)) =
                crate::conversion::projectiles::compiled_instruction_member(class, instruction)
            else { continue; };
            if !matches!(name.as_str(), "glRotatef" | "rotate" | "rotatef")
                || !(owner.contains("GL11") || owner.contains("GlStateManager") || owner.contains("PoseStack"))
            {
                continue;
            }
            let start = index.saturating_sub(16);
            let values = instructions[start..index].iter()
                .filter_map(|candidate| crate::conversion::projectiles::compiled_instruction_number(class, candidate))
                .filter(|value| value.is_finite() && value.abs() <= 3600.0)
                .collect::<Vec<_>>();
            if values.len() < 4 { continue; }
            let values = &values[values.len() - 4..];
            let (degrees, x, y, z) = (values[0] as f32, values[1] as f32, values[2] as f32, values[3] as f32);
            let length = (x * x + y * y + z * z).sqrt();
            if !degrees.is_finite() || !length.is_finite() || !(0.99..=1.01).contains(&length) {
                continue;
            }
            result.push([degrees, x / length, y / length, z / length]);
        }
    }
    result
}

pub(super) fn legacy_projectile_renderer_texture_refs(source: &str, default_namespace: &str) -> Vec<String> {
    let source = crate::source::java::strip_java_comments(source);
    let mut references = Vec::new();
    let two = crate::parsing::regex_cache::cached_regex(r#"(?is)new\s+(?:ResourceLocation|ResourceLocationAccessor)\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)"#).ok();
    if let Some(pattern) = two {
        for capture in pattern.captures_iter(&source) {
            let namespace = capture.get(1).map(|v| v.as_str()).unwrap_or(default_namespace);
            let path = capture.get(2).map(|v| v.as_str()).unwrap_or_default();
            if path.to_ascii_lowercase().contains("textures/") || path.to_ascii_lowercase().ends_with(".png") {
                references.push(format!("{}:{}", namespace.trim_matches('/'), path.trim_start_matches('/')));
            }
        }
    }
    let single = crate::parsing::regex_cache::cached_regex(r#"(?is)new\s+(?:ResourceLocation|ResourceLocationAccessor)\s*\(\s*"([^"]+)"\s*\)"#).ok();
    if let Some(pattern) = single {
        for capture in pattern.captures_iter(&source) {
            let raw = capture.get(1).map(|v| v.as_str()).unwrap_or_default();
            if raw.to_ascii_lowercase().contains("textures/") || raw.to_ascii_lowercase().ends_with(".png") {
                references.push(if raw.contains(':') { raw.to_owned() } else {
                    format!("{}:{}", default_namespace, raw.trim_start_matches('/'))
                });
            }
        }
    }
    let literal = crate::parsing::regex_cache::cached_regex(r#"(?is)"([^"]*(?:textures/)[^"]+\.png)"#).ok();
    if let Some(pattern) = literal {
        for capture in pattern.captures_iter(&source) {
            let raw = capture.get(1).map(|v| v.as_str()).unwrap_or_default();
            references.push(if raw.contains(':') { raw.to_owned() } else {
                format!("{}:{}", default_namespace, raw.trim_start_matches('/'))
            });
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    references.retain(|value| seen.insert(value.clone()));
    references
}

pub(super) fn compiled_projectile_renderer_texture_refs(class: &crate::bytecode::ClassFile, default_namespace: &str) -> Vec<String> {
    let mut references = Vec::new();
    for method in class.methods.iter().filter(|method| matches!(
        method.name.as_str(), "getEntityTexture" | "func_110775_a" | "getTextureLocation" | "getTexture" | "<clinit>" | "<init>"
    )) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for instruction in instructions {
            if !matches!(instruction.opcode, 0x12 | 0x13) { continue; }
            let index = if instruction.opcode == 0x12 {
                let Some(value) = instruction.operands.first() else { continue; };
                *value as u16
            } else {
                if instruction.operands.len() < 2 { continue; }
                u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])
            };
            let Some(raw) = class.string_constant(index) else { continue; };
            let lower = raw.to_ascii_lowercase();
            if !lower.contains("textures/") && !lower.ends_with(".png") { continue; }
            references.push(if raw.contains(':') { raw.to_owned() } else {
                format!("{}:{}", default_namespace, raw.trim_start_matches('/'))
            });
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    references.retain(|value| seen.insert(value.clone()));
    references
}

pub(super) fn collect_native_projectile_models(
    graph: &crate::discovery::mod_graph::ModGraph,
    projectiles: &[ProjectileRecord],
    roots: &[PathBuf],
    resources_root: &Path,
    source_modid: &str,
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeProjectileModelSource> {
    crate::targets::neoforge::v1_21_1::runtime::model_motion::scan_model_ctor_args(&graph.class_files);
    let texture_index = crate::texture::TextureIndex::new(roots, &graph.source_roots).ok();
    let mut output = Vec::new();
    for projectile in projectiles {
        let registration = graph.registrations.iter()
            .filter(|entry| compact(&entry.entity_class) == compact(&projectile.class_name))
            .max_by_key(|entry| {
                (
                    (!entry.model_class.is_empty()) as u8,
                    (!entry.texture_refs.is_empty()) as u8,
                )
            });
        let Some(registration) = registration else { continue; };
        let renderer_source = graph.java_files.iter()
            .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
            .and_then(|(_, path)| fs::read_to_string(path).ok())
            .unwrap_or_default();
        let mut renderer_rotations = legacy_projectile_renderer_rotations(&renderer_source);
        let compiled_renderer = graph.class_files.iter()
            .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
            .and_then(|(_, path)| fs::read(path).ok())
            .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok());
        if renderer_rotations.is_empty() {
            if let Some(class) = compiled_renderer.as_ref() {
                renderer_rotations = compiled_legacy_projectile_renderer_rotations(class);
            }
        }
        let mut model_class = registration.model_class.clone();
        if model_class.is_empty() && !renderer_source.is_empty() {
            let regex = crate::parsing::regex_cache::cached_regex(
                r"(?i)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*Model[A-Za-z0-9_$]*)\s*\("
            ).expect("static projectile renderer model regex");
            if let Some(capture) = regex.captures(&renderer_source).and_then(|capture| capture.get(1)) {
                model_class = capture.as_str().rsplit('.').next().unwrap_or(capture.as_str()).to_owned();
            }
        }
        if model_class.is_empty() {
            let compiled_info = compiled_renderer.as_ref()
                .map(|class| crate::discovery::mod_graph::renderer_model_info(class));
            if let Some((Some(model), _)) = compiled_info {
                model_class = model.rsplit(['/', '.']).next().unwrap_or(&model).to_owned();
            }
        }
        let source_model = if model_class.is_empty() {
            None
        } else {
            graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&model_class))
                .map(|(_, path)| path.clone())
                .or_else(|| graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&model_class))
                    .map(|(_, path)| path.clone()))
        };

        let explicit_texture = registration.texture_refs.iter().find_map(|reference| {
            let (namespace, raw) = reference.split_once(':')
                .map(|(namespace, value)| (namespace, value))
                .unwrap_or((source_modid, reference.as_str()));
            let mut relative = raw.replace('\\', "/");
            while relative.starts_with("./") { relative = relative[2..].to_owned(); }
            if let Some(rest) = relative.strip_prefix("assets/") {
                relative = rest.split_once('/').map(|(_, tail)| tail).unwrap_or(rest).to_owned();
            }
            if Path::new(&relative).extension().is_none() {
                relative.push_str(".png");
            }
            roots.iter().flat_map(|root| [
                root.join("assets").join(namespace).join(&relative),
                root.join("src/main/resources/assets").join(namespace).join(&relative),
                root.join(&relative),
            ]).find(|candidate| candidate.is_file())
        });
        let mut renderer_texture_refs = legacy_projectile_renderer_texture_refs(&renderer_source, source_modid);
        if let Some(class) = compiled_renderer.as_ref() {
            renderer_texture_refs.extend(compiled_projectile_renderer_texture_refs(class, source_modid));
            let mut seen = std::collections::BTreeSet::new();
            renderer_texture_refs.retain(|reference| seen.insert(reference.clone()));
        }
        let renderer_texture = renderer_texture_refs.iter().find_map(|reference| {
            let (namespace, raw) = reference.split_once(':')
                .map(|(namespace, value)| (namespace, value))
                .unwrap_or((source_modid, reference.as_str()));
            let mut relative = raw.replace('\\', "/");
            while relative.starts_with("./") { relative = relative[2..].to_owned(); }
            if let Some(rest) = relative.strip_prefix("assets/") {
                relative = rest.split_once('/').map(|(_, tail)| tail).unwrap_or(rest).to_owned();
            }
            if Path::new(&relative).extension().is_none() { relative.push_str(".png"); }
            roots.iter().flat_map(|root| [
                root.join("assets").join(namespace).join(&relative),
                root.join("src/main/resources/assets").join(namespace).join(&relative),
                root.join(&relative),
            ]).find(|candidate| candidate.is_file())
        });
        let used_renderer_texture = renderer_texture.is_some();
        let resolved_texture = renderer_texture.or(explicit_texture).or_else(|| {
            source_model.as_ref().and_then(|model_path| texture_index.as_ref()
                .and_then(|index| index.resolve_set(model_path, &model_class, None, 16)
                    .ok().and_then(|textures| textures.primary))
            )
        });
        if used_renderer_texture {
            let item_ids = if projectile.bound_items.is_empty() {
                "unlinked launcher".to_owned()
            } else {
                projectile.bound_items.join(", ")
            };
            warnings.push(format!(
                "Renderer-bound texture selected for projectile '{}' from weapon item(s) [{}].",
                projectile.id, item_ids
            ));
        }

        let generated_class = format!(
            "ConvertedProjectile{}Model", java_type_identifier(&projectile.class_name)
        );
        let parsed = if let Some(source_model) = source_model.as_ref() {
            match crate::targets::mcreator::models::parse_model_source_with_args(
                source_model, &registration.model_args
            ) {
                Ok(model) => model,
                Err(error) => {
                    warnings.push(format!(
                        "Projectile model '{}' for '{}' could not be parsed: {error:#}",
                        model_class, projectile.class_name
                    ));
                    continue;
                }
            }
        } else if resolved_texture.is_some() {
            let (width, height) = resolved_texture.as_ref()
                .and_then(|path| png_dimensions(path))
                .unwrap_or((16, 16));
            native_projectile_sprite_model(&generated_class, width, height)
        } else {
            if !model_class.is_empty() {
                warnings.push(format!(
                    "Projectile renderer model '{}' for '{}' was not found and no texture was resolved.",
                    model_class, projectile.class_name
                ));
            }
            continue;
        };

        let legacy_class = source_model.as_ref().and_then(|source| {
            graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&model_class))
                .and_then(|(_, path)| fs::read(path).ok())
                .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
        });
        let generated = match crate::targets::neoforge::v1_21_1::models::generate_neoforge_entity_model_sources_with_motion(
            &parsed, &generated_class, mod_id, package, legacy_class.as_ref()
        ) {
            Ok(generated) => generated,
            Err(error) => {
                warnings.push(format!(
                    "Projectile model '{}' for '{}' could not be emitted for NeoForge: {error:#}",
                    model_class, projectile.class_name
                ));
                continue;
            }
        };

        let file_stem = normalized_id(&projectile.class_name)
            .replace('/', "_").replace('-', "_");
        let texture_relative = format!("textures/entity/projectiles/{file_stem}.png");
        let target_texture = resources_root.join("assets").join(mod_id).join(&texture_relative);
        if let Some(source_texture) = resolved_texture.as_ref() {
            if let Some(parent) = target_texture.parent() {
                if let Err(error) = fs::create_dir_all(parent) {
                    warnings.push(format!("Could not create projectile texture directory for '{}': {error}", projectile.class_name));
                    continue;
                }
            }
            if let Err(error) = fs::copy(source_texture, &target_texture) {
                warnings.push(format!("Could not copy projectile texture for '{}': {error}", projectile.class_name));
                continue;
            }
            let source_meta = PathBuf::from(format!("{}.mcmeta", source_texture.to_string_lossy()));
            if source_meta.is_file() {
                if let Err(error) = fs::copy(
                    &source_meta, PathBuf::from(format!("{}.mcmeta", target_texture.to_string_lossy()))
                ) {
                    warnings.push(format!("Could not copy projectile animation metadata for '{}': {error}", projectile.class_name));
                }
            }
        } else {
            if let Err(error) = write_projectile_placeholder_texture(&target_texture) {
                warnings.push(format!("Could not write a placeholder projectile texture for '{}': {error}", projectile.class_name));
                continue;
            }
            warnings.push(format!(
                "Projectile model '{}' for '{}' has no texture mapping; a checker texture was written so the recovered geometry remains visible.",
                model_class, projectile.class_name
            ));
        }
        output.push(NativeProjectileModelSource {
            registry_name: projectile.id.clone(),
            generated_class: generated.class_name,
            texture_path: texture_relative,
            renderer_rotations,
            model_java: generated.source,
            animation_java: generated.animation_source,
        });
    }
    output.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    output
}


pub(super) fn collect_native_entity_models(
    graph: &crate::discovery::mod_graph::ModGraph,
    entities: &[EntityMetadata],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    mod_id: &str,
    package: &str,
    warnings: &mut Vec<String>,
) -> Vec<NativeEntityModelSource> {
    crate::targets::neoforge::v1_21_1::runtime::model_motion::scan_model_ctor_args(&graph.class_files);
    // Every entity's model is parsed and emitted independently, so they run on all cores; per-entity warnings are
    // merged back in entity order.
    use rayon::prelude::*;
    let per_entity: Vec<(Vec<NativeEntityModelSource>, Vec<String>)> = entities.par_iter().map(|entity| {
        let mut output = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let registrations: Vec<&crate::discovery::mod_graph::RendererRegistration> = graph.registrations.iter()
            .filter(|registration| compact(&registration.entity_class) == compact(&entity.class_name))
            .collect();
        let mut recovered = false;
        for registration in registrations {
            let mut resolved_model_class = registration.model_class.clone();
            if resolved_model_class.is_empty() {
                let renderer_path = graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
                    .map(|(_, path)| path);
                if let Some(renderer_path) = renderer_path {
                    if let Ok(renderer_source) = fs::read_to_string(renderer_path) {
                        let model_reference = crate::parsing::regex_cache::cached_regex(r"(?i)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*Model[A-Za-z0-9_$]*)\s*\(")
                            .expect("static renderer model fallback regex");
                        if let Some(found) = model_reference.captures(&renderer_source)
                            .and_then(|capture| capture.get(1)) {
                            resolved_model_class = found.as_str().rsplit('.').next().unwrap_or(found.as_str()).to_owned();
                        }
                    }
                }
            }
            if resolved_model_class.is_empty() {
                // Compiled renderer: its constructor builds the model.
                let compiled_info = graph.class_files.iter()
                    .find(|(name, _)| compact(name) == compact(&registration.renderer_class))
                    .and_then(|(_, path)| fs::read(path).ok())
                    .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
                    .map(|class| crate::discovery::mod_graph::renderer_model_info(&class));
                if let Some((Some(model), _)) = compiled_info { resolved_model_class = model; }
            }
            if resolved_model_class.is_empty() {
                warnings.push(format!(
                    "Renderer '{}' was linked to entity '{}', but no model class reference could be recovered.",
                    registration.renderer_class, entity.registry_name
                ));
                continue;
            }
            // Prefer the compiled class: only it yields the keyframe clips and the motion translation, and
            // the decompiled .java supplies identical cubes.
            let source = graph.class_files.iter()
                .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                .map(|(_, path)| path)
                .or_else(|| graph.java_files.iter()
                    .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                    .map(|(_, path)| path));
            let Some(source) = source else {
                warnings.push(format!(
                    "Renderer '{}' references model '{}' for entity '{}', but that source/class file was not found.",
                    registration.renderer_class, resolved_model_class, entity.registry_name
                ));
                continue;
            };
            let parsed = match crate::targets::mcreator::models::parse_model_source_with_args(source, &registration.model_args) {
                Ok(model) => model,
                Err(error) => {
                    warnings.push(format!(
                        "Mob model '{}' for entity '{}' was discovered but could not be parsed: {error:#}",
                        resolved_model_class, entity.registry_name
                    ));
                    continue;
                }
            };
            let generated_class = format!("{}Model", generated_entity_class(entity));
            let legacy_class = if source.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("class")) {
                fs::read(source).ok().and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
            } else {
                // A decompiled .java model supplies the cubes, but its motion code is only translated from
                // the compiled class, so look that up as well when both roots were supplied.
                graph.class_files.iter()
                    .find(|(name, _)| compact(name) == compact(&resolved_model_class))
                    .and_then(|(_, path)| fs::read(path).ok())
                    .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
            };
            let is_raw_cube_pickup = raw_cube_pickups.iter().any(|pickup| {
                pickup.entity_registry_name == normalized_id(&entity.registry_name)
            });
            let generated_result = if is_raw_cube_pickup {
                crate::targets::neoforge::v1_21_1::models::generate_neoforge_static_entity_model_sources(
                    &parsed, &generated_class, mod_id, package
                )
            } else {
                crate::targets::neoforge::v1_21_1::models::generate_neoforge_entity_model_sources_with_motion(
                    &parsed, &generated_class, mod_id, package, legacy_class.as_ref()
                )
            };
            let generated = match generated_result {
                Ok(generated) => generated,
                Err(error) => {
                    warnings.push(format!(
                        "Mob model '{}' for entity '{}' could not be emitted as a NeoForge model: {error:#}",
                        resolved_model_class, entity.registry_name
                    ));
                    continue;
                }
            };
            let mut model_warnings = Vec::new();
            if is_raw_cube_pickup {
                model_warnings.push("Raw-cube pickup renderer is intentionally static; entity motion is gravity-driven and has no model animation.".to_owned());
            } else if generated.animation_records.is_empty() {
                model_warnings.push("No translatable keyframe animation clips were recovered; the generated model retains its recovered bind pose and any procedural root rotations.".to_owned());
            }
            let plan = NativeEntityModelPlan {
                entity_registry_name: normalized_id(&entity.registry_name),
                source_entity_class: registration.entity_class.clone(),
                source_renderer_class: registration.renderer_class.clone(),
                source_model_class: resolved_model_class.clone(),
                source_path: source.to_string_lossy().to_string(),
                generated_class: generated.class_name.clone(),
                animation_count: generated.animation_records.len(),
                part_count: generated.part_count,
                cube_count: generated.cube_count,
                warnings: model_warnings,
            };
            output.push(NativeEntityModelSource {
                plan,
                shadow_size: registration.shadow_size,
                model_java: generated.source,
                animation_java: generated.animation_source,
                mutation_texture_refs: registration.mutation_texture_refs.clone(),
            });
            recovered = true;
            break;
        }
        if !recovered && !graph.registrations.iter()
            .any(|registration| compact(&registration.entity_class) == compact(&entity.class_name)) {
            warnings.push(format!(
                "No renderer registration was found for mob '{}'; generated a generic fallback renderer.",
                entity.registry_name
            ));
        }
        (output, warnings)
    }).collect();
    let mut output = Vec::new();
    for (sources, entity_warnings) in per_entity {
        output.extend(sources);
        warnings.extend(entity_warnings);
    }
    output.sort_by(|a, b| a.plan.entity_registry_name.cmp(&b.plan.entity_registry_name));
    output
}

/// Width and height from a PNG's IHDR chunk.
pub(super) fn png_dimensions(path: &Path) -> Option<(u32, u32)> {
    use std::io::Read;
    let mut header = [0u8; 24];
    fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
    if &header[..8] != b"\x89PNG\r\n\x1a\n" || &header[12..16] != b"IHDR" { return None; }
    Some((
        u32::from_be_bytes([header[16], header[17], header[18], header[19]]),
        u32::from_be_bytes([header[20], header[21], header[22], header[23]]),
    ))
}

/// Texture named by the mod's own renderer, if that file was copied into assets.
/// Legacy mods often keep mob skins loose in `assets/<modid>/` with mixed-case names, which
/// 1.21 cannot load (paths must be lowercase and normally live under `textures/`). Copy such a
/// skin to `textures/entity/<lowercase>.png` and return the new resource path.
pub(super) fn stage_loose_entity_texture(namespace_root: &Path, source: &Path) -> Option<String> {
    let file_name = source.file_name()?.to_str()?.to_ascii_lowercase().replace(' ', "_");
    let relative = format!("textures/entity/{file_name}");
    let destination = namespace_root.join(&relative);
    if !destination.is_file() {
        fs::create_dir_all(destination.parent()?).ok()?;
        fs::copy(source, &destination).ok()?;
    }
    Some(relative)
}

pub(super) fn find_case_insensitive_file(directory: &Path, wanted_name: &str) -> Option<PathBuf> {
    let wanted = wanted_name.to_ascii_lowercase();
    fs::read_dir(directory).ok()?.filter_map(|entry| entry.ok()).map(|entry| entry.path())
        .find(|path| path.is_file() && path.file_name().and_then(|n| n.to_str())
            .is_some_and(|name| name.to_ascii_lowercase() == wanted))
}

pub(super) fn entity_texture_from_hint(resources_root: &Path, mod_id: &str, entity: &EntityMetadata) -> Option<String> {
    let hint = entity.behavior.texture_hint.as_deref()?.replace('\\', "/");
    let raw = hint.split_once(':').map(|(_, rest)| rest).unwrap_or(&hint).to_owned();
    let path = raw.to_ascii_lowercase();
    let root = resources_root.join("assets").join(mod_id);
    if root.join(&path).is_file() && path.starts_with("textures/") { return Some(path); }
    // Loose or mixed-case skin: look beside the namespace root and in legacy texture folders.
    let trimmed = raw.trim_start_matches("textures/");
    let (directory, name) = match trimmed.rsplit_once('/') {
        Some((dir, name)) => (root.join(dir), name),
        None => (root.clone(), trimmed),
    };
    let source = find_case_insensitive_file(&directory, name)
        .or_else(|| find_case_insensitive_file(&root.join("textures"), name))?;
    stage_loose_entity_texture(&root, &source)
}

pub(super) fn find_entity_texture(resources_root: &Path, mod_id: &str, entity: &EntityMetadata) -> Option<String> {
    let namespace_root = resources_root.join("assets").join(mod_id);
    let texture_root = namespace_root.join("textures/entity");
    let wanted = BTreeSet::from([compact(&entity.registry_name), compact(&entity.class_name)]);
    let loose_wanted: BTreeSet<String> = wanted.iter()
        .flat_map(|stem| [stem.clone(), format!("{stem}texture"), format!("{stem}1")]).collect();
    let loose = fs::read_dir(&namespace_root).ok().and_then(|entries| {
        let mut files: Vec<PathBuf> = entries.filter_map(|entry| entry.ok()).map(|entry| entry.path())
            .filter(|path| path.is_file() && path.extension().and_then(|v| v.to_str())
                .is_some_and(|v| v.eq_ignore_ascii_case("png")))
            .filter(|path| loose_wanted.contains(&compact(path.file_stem().and_then(|v| v.to_str()).unwrap_or(""))))
            .collect();
        files.sort();
        files.into_iter().next()
    });
    if !texture_root.is_dir() {
        return loose.and_then(|path| stage_loose_entity_texture(&namespace_root, &path));
    }
    let mut paths: Vec<PathBuf> = WalkDir::new(&texture_root).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case("png")))
        .filter(|entry| wanted.contains(&compact(entry.path().file_stem().and_then(|value| value.to_str()).unwrap_or(""))))
        .map(|entry| entry.into_path()).collect();
    paths.sort();
    let Some(path) = paths.first() else {
        return loose.and_then(|path| stage_loose_entity_texture(&namespace_root, &path));
    };
    Some(path.strip_prefix(&namespace_root).ok()?.to_string_lossy().replace('\\', "/"))
}

