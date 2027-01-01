//! Source-backed recovery for legacy octave-noise chunk generators.
//!
//! This is intentionally separate from the empty/grid generator: a terrain
//! generator writes the chunk primer itself and must not be flattened into a
//! template-only dimension. The first supported profile is the classic
//! 5x33x5 octave-noise terrain pipeline (NoiseGeneratorOctaves +
//! generateHeightMap + setBlocksInChunk + replaceBiomeBlocks). Unknown
//! imperative generators continue to use the conservative dimension fallback.

use anyhow::{Context, Result};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile};
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::worldgen::biomes::LegacyBiome;
use crate::source::forge::common::dimensions::providers::LegacyDimension;

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyNoiseBand {
    pub biome_slug: String,
    pub biome_id: String,
    pub terrain_block: String,
    pub top_block: String,
    pub filler_block: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyCavePlan {
    pub generator_class: String,
    pub cave_class: String,
    pub carver_id: String,
    pub threshold_block_x: i32,
    pub floor_y: i32,
    pub replaceable_block: String,
    pub below_floor_block: String,
    pub west: LegacyNoiseBand,
    pub east: LegacyNoiseBand,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyNoisePlan {
    pub generator_class: String,
    pub west: LegacyNoiseBand,
    pub east: LegacyNoiseBand,
    /// Boundary in block coordinates. Legacy getBiomeByCoords receives chunk X,
    /// while the 1.21 biome resolver receives quart coordinates.
    pub threshold_block_x: i32,
    pub base_height: i32,
    pub height_amplitude: f64,
    pub noise_scale: i32,
    pub sea_level: i32,
    pub min_y: i32,
    pub world_height: i32,
    pub coordinate_scale: f64,
    pub main_noise_scale_y: f64,
    pub main_noise_scale_z: f64,
    pub depth_noise_scale_x: f64,
    pub depth_noise_scale_z: f64,
    pub base_size: f64,
    pub lower_limit_scale: f64,
    pub upper_limit_scale: f64,
    pub biome_base_height: f64,
    pub biome_height_variation: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct NoiseSourceHeader {
    west_field: Option<String>,
    east_field: Option<String>,
    threshold_block_x: Option<i32>,
    base_height: i32,
    height_amplitude: f64,
    noise_scale: i32,
    sea_level: i32,
    min_y: i32,
    world_height: i32,
    coordinate_scale: f64,
    main_noise_scale_y: f64,
    main_noise_scale_z: f64,
    depth_noise_scale_x: f64,
    depth_noise_scale_z: f64,
    base_size: f64,
    lower_limit_scale: f64,
    upper_limit_scale: f64,
    biome_base_height: f64,
    biome_height_variation: f64,
}

fn simple_name(value: &str) -> &str {
    value.rsplit('/').next().unwrap_or(value).rsplit('$').next().unwrap_or(value)
}

/// Extract a decompiled Java method body without depending on formatting or
/// obfuscated parameter names. The supported legacy generator methods do not
/// contain anonymous classes in their declaration.
fn java_method_body<'a>(source: &'a str, method_name: &str) -> Option<&'a str> {
    let pattern = format!(r"\b{}\s*\([^)]*\)\s*\{{", regex::escape(method_name));
    let re = crate::parsing::regex_cache::cached_regex(&pattern).ok()?;
    let matched = re.find(source)?;
    let open = source[matched.start()..matched.end()].rfind('{')? + matched.start();
    let mut depth = 0usize;
    for (offset, ch) in source[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return source.get(open + 1..open + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn numeric_field(source: &str, name: &str) -> Option<f64> {
    let pattern = format!(
        r"(?m)\b{}\s*=\s*(?:\(\s*(?:double|float|int)\s*\)\s*)?\(?\s*(-?\d+(?:\.\d+)?)(?:[fFdD])?\s*\)?\s*;",
        regex::escape(name)
    );
    crate::parsing::regex_cache::cached_regex(&pattern).ok()?
        .captures(source)?
        .get(1)?
        .as_str()
        .parse()
        .ok()
}

fn parse_source_header(source: &str) -> Option<NoiseSourceHeader> {
    // This recognizer is deliberately narrower than "contains a noise class":
    // it requires the complete legacy octave-heightmap + chunk fill + surface
    // replacement pipeline, so other custom generators are not misclassified.
    if !source.contains("NoiseGeneratorOctaves")
        || java_method_body(source, "generateHeightMap").is_none()
        || java_method_body(source, "setBlocksInChunk").is_none()
        || java_method_body(source, "replaceBiomeBlocks").is_none()
    {
        return None;
    }

    let selection = java_method_body(source, "getBiomeByCoords");
    let returned_fields_re = crate::parsing::regex_cache::cached_regex(r"this\.([A-Za-z_$][A-Za-z0-9_$]*)").ok()?;
    let mut returned_fields = Vec::new();
    if let Some(body) = selection {
        for captures in returned_fields_re.captures_iter(body) {
            let field = captures.get(1)?.as_str().to_owned();
            if !returned_fields.contains(&field) {
                returned_fields.push(field);
            }
        }
    }

    let threshold_block_x = selection.and_then(|body| {
        crate::parsing::regex_cache::cached_regex(r"chunkX\s*<\s*(-?\d+)")
            .ok()?
            .captures(body)?
            .get(1)?
            .as_str()
            .parse::<i32>()
            .ok()
            .map(|chunk_x| chunk_x.saturating_mul(16))
    });

    let assignment_re = crate::parsing::regex_cache::cached_regex(
        r"this\.([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*([A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z_$][A-Za-z0-9_$]*)+)\s*;"
    ).ok()?;
    let mut assigned_static_fields = BTreeMap::<String, String>::new();
    for captures in assignment_re.captures_iter(source) {
        assigned_static_fields.insert(
            captures.get(1)?.as_str().to_owned(),
            captures.get(2)?.as_str().to_owned(),
        );
    }

    let resolve_biome_field = |field: Option<&String>| -> Option<String> {
        let expression = assigned_static_fields.get(field?)?;
        let (owner, name) = expression.rsplit_once('.')?;
        let owner = owner.rsplit('.').next()?;
        Some(format!("{owner}.{name}"))
    };

    let west_field = returned_fields.first().and_then(|field| resolve_biome_field(Some(field)));
    let east_field = returned_fields.get(1).and_then(|field| resolve_biome_field(Some(field)));

    let base_size = numeric_field(source, "baseSize").unwrap_or(8.5);
    let height_stretch = numeric_field(source, "heightStretch").unwrap_or(30.0);
    let noise_scale = numeric_field(source, "mainNoiseScaleX").unwrap_or(80.0)
        .round()
        .clamp(8.0, 512.0) as i32;
    let coordinate_scale = numeric_field(source, "coordScale")
        .or_else(|| numeric_field(source, "heightScale")).unwrap_or(684.412);
    let main_noise_scale_y = numeric_field(source, "mainNoiseScaleY").unwrap_or(350.0);
    let main_noise_scale_z = numeric_field(source, "mainNoiseScaleZ").unwrap_or(30.0);
    let depth_noise_scale_x = numeric_field(source, "depthNoiseScaleX").unwrap_or(200.0);
    let depth_noise_scale_z = numeric_field(source, "depthNoiseScaleZ").unwrap_or(200.0);
    let base_size = base_size.clamp(1.0, 32.0);
    let lower_limit_scale = numeric_field(source, "lowerLimitScale").unwrap_or(512.0).max(1.0);
    let upper_limit_scale = numeric_field(source, "upperLimitScale").unwrap_or(512.0).max(1.0);
    // BiomeGenBase defaults are inherited by legacy biome subclasses unless
    // their constructors explicitly mutate the protected terrain fields.
    let biome_base_height = numeric_field(source, "biomeBaseHeight").unwrap_or(0.1);
    let biome_height_variation = numeric_field(source, "biomeHeightVariation").unwrap_or(0.3);
    let sea_level = crate::parsing::regex_cache::cached_regex(r"func_181544_b\s*\(\s*(-?\d+)\s*\)")
        .ok()
        .and_then(|re| re.captures(source))
        .and_then(|c| c.get(1))
        .and_then(|v| v.as_str().parse::<i32>().ok())
        .unwrap_or(0);
    let old_max_y = crate::parsing::regex_cache::cached_regex(r"for\s*\(\s*int\s+\w+\s*=\s*(\d+)\s*;[^;]*>=\s*0")
        .ok()
        .and_then(|re| re.captures(source))
        .and_then(|c| c.get(1))
        .and_then(|v| v.as_str().parse::<i32>().ok())
        .unwrap_or(255);

    Some(NoiseSourceHeader {
        west_field,
        east_field,
        threshold_block_x,
        // The legacy terrain loop interpolates 8 vertical samples per density
        // cell. baseSize therefore maps to approximately baseSize * 8 blocks.
        base_height: (base_size * 8.0).round() as i32,
        height_amplitude: height_stretch.max(1.0).min(96.0),
        noise_scale,
        sea_level,
        min_y: 0,
        world_height: old_max_y.saturating_add(1).clamp(64, 1024),
        coordinate_scale,
        main_noise_scale_y,
        main_noise_scale_z,
        depth_noise_scale_x,
        depth_noise_scale_z,
        base_size,
        lower_limit_scale,
        upper_limit_scale,
        biome_base_height,
        biome_height_variation,
    })
}

/// Recover the registry name from the static content-holder initializer.
/// Legacy blocks often share one implementation class (for example every
/// BlockBasic instance), so a class-to-registry map alone cannot distinguish
/// the individual fields. The holder's constructor argument is field-specific.
pub(crate) fn source_static_block_registry_id(
    roots: &[PathBuf],
    owner: &str,
    field: &str,
) -> Option<String> {
    let owner_simple = simple_name(owner);
    let pattern = format!(
        r#"(?m)\b{}\s*=\s*\(?\s*new\s+[A-Za-z0-9_.$]+\s*\(\s*"([^"]+)""#,
        regex::escape(field)
    );
    let re = crate::parsing::regex_cache::cached_regex(&pattern).ok()?;
    let mut candidates = Vec::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("java"))
                || !entry.path().file_stem().and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(owner_simple))
            {
                continue;
            }
            candidates.push(entry.into_path());
        }
    }
    candidates.sort();
    for path in candidates {
        let Ok(source) = fs::read_to_string(path) else { continue };
        if let Some(captures) = re.captures(&source) {
            let id = captures.get(1)?.as_str().trim();
            if !id.is_empty() {
                return Some(id.to_ascii_lowercase());
            }
        }
    }
    None
}

fn static_block_registry_id(
    index: &CompiledRegistryIndex,
    roots: &[PathBuf],
    owner: &str,
    field: &str,
) -> Option<String> {
    if let Some(id) = source_static_block_registry_id(roots, owner, field) {
        return Some(id);
    }
    let class_name = index.field_classes.get(&format!("{owner}#{field}"))?;
    let names = index.registries.get(class_name)?;
    // A shared concrete class can own many registry entries. Only use the
    // bytecode class mapping when it identifies one unambiguous registry name.
    if names.len() == 1 {
        return names.iter().next().cloned();
    }
    None
}

fn block_role(field: &str) -> Option<&'static str> {
    match field {
        "field_76752_A" | "topBlock" => Some("top"),
        "field_76753_B" | "fillerBlock" => Some("filler"),
        "terrainBlock" => Some("terrain"),
        _ => None,
    }
}

fn biome_block_palette(
    index: &CompiledRegistryIndex,
    roots: &[PathBuf],
    biome: &LegacyBiome,
    target_modid: &str,
) -> Option<(String, String, String)> {
    let class = index.parsed_classes.values().find(|class| {
        class.this_name().is_some_and(|name| simple_name(name) == biome.class_name)
    })?;
    let mut fields = BTreeMap::<&'static str, String>::new();

    for method in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut last_static_field: Option<(String, String)> = None;
        for instruction in instructions {
            if instruction.opcode == 0xb2 && instruction.operands.len() >= 2 {
                let index_value = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((owner, field, _)) = class.member_reference(index_value) {
                    last_static_field = Some((owner, field));
                }
            } else if instruction.opcode == 0xb5 && instruction.operands.len() >= 2 {
                let index_value = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((_, destination_field, _)) = class.member_reference(index_value) else {
                    last_static_field = None;
                    continue;
                };
                let role = block_role(&destination_field);
                let static_source = last_static_field.take();
                if let (Some(role), Some((owner, source_field))) = (role, static_source) {
                    if let Some(registry_id) = static_block_registry_id(index, roots, &owner, &source_field) {
                        fields.insert(role, format!("{target_modid}:{registry_id}"));
                    }
                }
            }
        }
    }

    let terrain = fields.get("terrain")?.clone();
    let top = fields.get("top").cloned().unwrap_or_else(|| terrain.clone());
    let filler = fields.get("filler").cloned().unwrap_or_else(|| terrain.clone());
    Some((terrain, top, filler))
}

fn make_band(
    index: &CompiledRegistryIndex,
    roots: &[PathBuf],
    biomes: &[LegacyBiome],
    slug: &str,
    target_modid: &str,
) -> Option<LegacyNoiseBand> {
    let biome = biomes.iter().find(|biome| biome.slug == slug)?;
    let (terrain_block, top_block, filler_block) =
        biome_block_palette(index, roots, biome, target_modid)?;
    Some(LegacyNoiseBand {
        biome_slug: slug.to_owned(),
        biome_id: format!("{target_modid}:{slug}"),
        terrain_block,
        top_block,
        filler_block,
    })
}

fn plan_from_source(
    source: &str,
    generator_class: &str,
    roots: &[PathBuf],
    dim: &LegacyDimension,
    index: &CompiledRegistryIndex,
    biomes: &[LegacyBiome],
    biome_fields: &BTreeMap<String, String>,
    target_modid: &str,
) -> Option<LegacyNoisePlan> {
    let header = parse_source_header(source)?;
    let fallback_slug = dim.biome_slug.as_deref();

    let resolve_slug = |field: Option<&String>| -> Option<String> {
        field.and_then(|field| biome_fields.get(field).cloned())
            .or_else(|| fallback_slug.map(str::to_owned))
    };

    let west_slug = resolve_slug(header.west_field.as_ref())?;
    let west = make_band(index, roots, biomes, &west_slug, target_modid)?;
    let east_slug = resolve_slug(header.east_field.as_ref()).unwrap_or_else(|| west_slug.clone());
    let east = make_band(index, roots, biomes, &east_slug, target_modid).unwrap_or_else(|| west.clone());

    Some(LegacyNoisePlan {
        generator_class: generator_class.to_owned(),
        west,
        east,
        threshold_block_x: header.threshold_block_x.unwrap_or(i32::MAX),
        base_height: header.base_height,
        height_amplitude: header.height_amplitude,
        noise_scale: header.noise_scale,
        sea_level: header.sea_level,
        min_y: header.min_y,
        world_height: header.world_height,
        coordinate_scale: header.coordinate_scale,
        main_noise_scale_y: header.main_noise_scale_y,
        main_noise_scale_z: header.main_noise_scale_z,
        depth_noise_scale_x: header.depth_noise_scale_x,
        depth_noise_scale_z: header.depth_noise_scale_z,
        base_size: header.base_size,
        lower_limit_scale: header.lower_limit_scale,
        upper_limit_scale: header.upper_limit_scale,
        biome_base_height: header.biome_base_height,
        biome_height_variation: header.biome_height_variation,
    })
}

pub fn scan_legacy_noise_generators(
    roots: &[PathBuf],
    _source_modid: &str,
    target_modid: &str,
    index: &CompiledRegistryIndex,
    dimensions: &[LegacyDimension],
    biomes: &[LegacyBiome],
    biome_fields: &BTreeMap<String, String>,
) -> Vec<LegacyNoisePlan> {
    let classes = dimensions.iter()
        .filter(|dimension| !dimension.void_terrain)
        .filter_map(|dimension| dimension.chunk_generator.clone())
        .collect::<BTreeSet<_>>();
    let dimensions_by_generator = dimensions.iter()
        .filter_map(|dimension| dimension.chunk_generator.as_deref().map(|class| (class, dimension)))
        .collect::<BTreeMap<_, _>>();
    let mut plans = Vec::new();

    for class_name in classes {
        let Some(dim) = dimensions_by_generator.get(class_name.as_str()).copied() else { continue };
        let mut sources = Vec::<PathBuf>::new();
        for root in roots {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if !entry.file_type().is_file()
                    || !entry.path().extension().and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("java"))
                {
                    continue;
                }
                if entry.path().file_stem().and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&class_name))
                {
                    sources.push(entry.into_path());
                }
            }
        }
        sources.sort();
        for path in sources {
            let Ok(source) = fs::read_to_string(&path) else { continue };
            if let Some(plan) = plan_from_source(
                &source, &class_name, roots, dim, index, biomes, biome_fields, target_modid
            ) {
                plans.push(plan);
                break;
            }
        }
    }
    plans.sort_by(|left, right| left.generator_class.cmp(&right.generator_class));
    plans
}

pub(crate) fn block_init_owner(source: &str) -> Option<String> {
    let captures = crate::parsing::regex_cache::cached_regex(r"(?m)^\s*import\s+([A-Za-z0-9_$.]+)\.BlockInit\s*;")
        .ok()?.captures(source)?;
    Some(captures.get(1)?.as_str().replace('.', "/") + "/BlockInit")
}

fn cave_registry_id(class_name: &str) -> String {
    let simple = simple_name(class_name).trim_start_matches("CaveGenerator");
    let mut out = String::from("legacy_");
    for (index, ch) in simple.chars().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            out.push('_');
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_owned()
}

fn fallback_block_field_id(field: &str) -> String {
    let mut value = String::new();
    for (index, ch) in field.chars().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            value.push('_');
        }
        if ch.is_ascii_alphanumeric() {
            value.push(ch.to_ascii_lowercase());
        } else if !value.ends_with('_') {
            value.push('_');
        }
    }
    value.trim_matches('_').to_owned()
}

/// Recover a custom MapGenCaves subclass that is declared beside a recovered
/// octave-noise generator. This is source-driven: class names are only used to
/// locate the companion file; the replacement/floor behavior comes from the
/// method bodies and block-holder constructor arguments.
pub fn scan_legacy_cave_generators(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    noise_plans: &[LegacyNoisePlan],
    target_modid: &str,
) -> Vec<LegacyCavePlan> {
    let mut plans = BTreeMap::<String, LegacyCavePlan>::new();
    for noise_plan in noise_plans {
        let mut generator_sources = Vec::<PathBuf>::new();
        for root in roots {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if !entry.file_type().is_file()
                    || !entry.path().extension().and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("java"))
                    || !entry.path().file_stem().and_then(|name| name.to_str())
                        .is_some_and(|name| name.eq_ignore_ascii_case(&noise_plan.generator_class))
                {
                    continue;
                }
                generator_sources.push(entry.into_path());
            }
        }
        generator_sources.sort();

        for generator_path in generator_sources {
            let Some(parent) = generator_path.parent() else { continue };
            let Ok(entries) = fs::read_dir(parent) else { continue };
            let mut companions = entries.filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|path| path.is_file()
                    && path.extension().and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("java")))
                .collect::<Vec<_>>();
            companions.sort();

            for path in companions {
                let Ok(source) = fs::read_to_string(&path) else { continue };
                if !source.contains("extends MapGenCaves") {
                    continue;
                }
                let Some(predicate) = java_method_body(&source, "func_175793_a")
                    .or_else(|| java_method_body(&source, "canReplaceBlock"))
                else { continue };
                let Some(dig_body) = java_method_body(&source, "digBlock") else { continue };
                let Some(owner) = block_init_owner(&source) else { continue };

                let allowed_field = crate::parsing::regex_cache::cached_regex(r"BlockInit\.([A-Za-z_$][A-Za-z0-9_$]*)")
                    .ok()
                    .and_then(|regex| regex.captures(predicate))
                    .and_then(|captures| captures.get(1))
                    .map(|capture| capture.as_str().to_owned());
                let floor_field_and_y = crate::parsing::regex_cache::cached_regex(
                    r"(?s)if\s*\(\s*y\s*<\s*(-?\d+)\s*\)\s*\{.*?BlockInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
                ).ok().and_then(|regex| regex.captures(dig_body))
                    .and_then(|captures| Some((
                        captures.get(1)?.as_str().parse::<i32>().ok()?,
                        captures.get(2)?.as_str().to_owned(),
                    )));
                let (Some(allowed_field), Some((floor_y, floor_field))) =
                    (allowed_field, floor_field_and_y) else { continue };

                let allowed_block = static_block_registry_id(index, roots, &owner, &allowed_field)
                    .unwrap_or_else(|| fallback_block_field_id(&allowed_field));
                let below_floor_block = static_block_registry_id(index, roots, &owner, &floor_field)
                    .unwrap_or_else(|| fallback_block_field_id(&floor_field));
                if allowed_block.is_empty() || below_floor_block.is_empty() {
                    continue;
                }

                let class_name = path.file_stem().and_then(|name| name.to_str())
                    .unwrap_or("LegacyCaveGenerator").to_owned();
                let cave_plan = LegacyCavePlan {
                    generator_class: noise_plan.generator_class.clone(),
                    cave_class: class_name.clone(),
                    carver_id: cave_registry_id(&class_name),
                    threshold_block_x: noise_plan.threshold_block_x,
                    floor_y,
                    replaceable_block: format!("{target_modid}:{allowed_block}"),
                    below_floor_block: format!("{target_modid}:{below_floor_block}"),
                    west: noise_plan.west.clone(),
                    east: noise_plan.east.clone(),
                };
                plans.entry(noise_plan.generator_class.clone()).or_insert(cave_plan);
                break;
            }
        }
    }
    plans.into_values().collect()
}

fn java_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn cave_methods_java(plan: Option<&LegacyCavePlan>) -> String {
    let Some(plan) = plan else {
        return r#"    @Override
    public void applyCarvers(WorldGenRegion level, long seed, RandomState random,
            net.minecraft.world.level.biome.BiomeManager biomeManager,
            StructureManager structureManager, ChunkAccess chunk, GenerationStep.Carving step) {}
"#.to_owned();
    };
    format!(r#"    private static final int CAVE_THRESHOLD_X = {threshold};
    private static final int CAVE_FLOOR_Y = {floor};
    private static final String CAVE_REPLACEABLE = {replaceable};
    private static final String CAVE_MURKCORE = {murkcore};
    private static final String CAVE_WEST_TOP = {west_top};
    private static final String CAVE_WEST_FILLER = {west_filler};
    private static final String CAVE_EAST_TOP = {east_top};
    private static final String CAVE_EAST_FILLER = {east_filler};

    @Override
    public void applyCarvers(WorldGenRegion level, long seed, RandomState random,
            net.minecraft.world.level.biome.BiomeManager biomeManager,
            StructureManager structureManager, ChunkAccess chunk, GenerationStep.Carving step) {{
        if (step != GenerationStep.Carving.AIR) return;
        this.carveLegacySeaCaves(level, seed, chunk);
    }}

    private static BlockState caveState(String id) {{
        ResourceLocation key = ResourceLocation.tryParse(id);
        if (key == null) return Blocks.AIR.defaultBlockState();
        return BuiltInRegistries.BLOCK.getOptional(key)
            .map(Block::defaultBlockState).orElse(Blocks.AIR.defaultBlockState());
    }}

    private static boolean isLegacyBlock(BlockState state, String id) {{
        ResourceLocation key = ResourceLocation.tryParse(id);
        return key != null && BuiltInRegistries.BLOCK.getOptional(key)
            .map(state::is).orElse(false);
    }}

    private void carveLegacySeaCaves(WorldGenRegion level, long worldSeed, ChunkAccess chunk) {{
        ChunkPos target = chunk.getPos();
        int targetMinX = target.getMinBlockX();
        int targetMinZ = target.getMinBlockZ();
        Random seeder = new Random(worldSeed);
        long xSeed = seeder.nextLong();
        long zSeed = seeder.nextLong();
        for (int sourceX = target.x - 8; sourceX <= target.x + 8; sourceX++) {{
            for (int sourceZ = target.z - 8; sourceZ <= target.z + 8; sourceZ++) {{
                Random random = new Random((long)sourceX * xSeed ^ (long)sourceZ * zSeed ^ worldSeed);
                int tunnels = random.nextInt(random.nextInt(random.nextInt(15) + 1) + 1);
                if (random.nextInt(7) != 0) tunnels = 0;
                for (int tunnel = 0; tunnel < tunnels; tunnel++) {{
                    double x = (double)(sourceX * 16 + random.nextInt(16));
                    double y = (double)random.nextInt(random.nextInt(120) + 8);
                    double z = (double)(sourceZ * 16 + random.nextInt(16));
                    int length = 48 + random.nextInt(65);
                    float yaw = random.nextFloat() * (float)(Math.PI * 2.0D);
                    float pitch = (random.nextFloat() - 0.5F) * 0.25F;
                    double width = random.nextFloat() * 2.0D + random.nextFloat();
                    if (random.nextInt(10) == 0) width *= random.nextFloat() * random.nextFloat() * 3.0D + 1.0D;
                    long tunnelSeed = random.nextLong();
                    if (random.nextInt(4) == 0) {{
                        this.carveLegacyTunnel(tunnelSeed, chunk, targetMinX, targetMinZ,
                            x, y, z, yaw, pitch, 4.5D + width, length, false);
                    }} else {{
                        this.carveLegacyTunnel(tunnelSeed, chunk, targetMinX, targetMinZ,
                            x, y, z, yaw, pitch, width, length, true);
                    }}
                }}
            }}
        }}
    }}

    private void carveLegacyTunnel(long tunnelSeed, ChunkAccess chunk, int targetMinX,
            int targetMinZ, double x, double y, double z, float yaw, float pitch,
            double width, int length, boolean allowBranch) {{
        Random random = new Random(tunnelSeed);
        float yawDrift = 0.0F;
        float pitchDrift = 0.0F;
        int minBuildY = Math.max(this.minY, chunk.getMinBuildHeight());
        int maxBuildY = Math.min(this.minY + this.worldHeight, chunk.getMaxBuildHeight());
        BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
        for (int step = 0; step < length; step++) {{
            double progress = (double)step / (double)Math.max(1, length);
            double radius = 1.25D + Math.sin(Math.PI * progress) * width;
            double verticalRadius = Math.max(1.0D, radius * 0.55D);
            if (allowBranch && step == length / 2 && width > 1.5D) {{
                this.carveLegacyTunnel(tunnelSeed + 1L, chunk, targetMinX, targetMinZ,
                    x, y, z, yaw - (float)Math.PI / 2.0F, pitch / 3.0F,
                    width * 0.62D, Math.max(8, length / 2), false);
                this.carveLegacyTunnel(tunnelSeed + 2L, chunk, targetMinX, targetMinZ,
                    x, y, z, yaw + (float)Math.PI / 2.0F, pitch / 3.0F,
                    width * 0.62D, Math.max(8, length / 2), false);
                break;
            }}

            int minX = Math.max(targetMinX, (int)Math.floor(x - radius));
            int maxX = Math.min(targetMinX + 15, (int)Math.floor(x + radius));
            int minZ = Math.max(targetMinZ, (int)Math.floor(z - radius));
            int maxZ = Math.min(targetMinZ + 15, (int)Math.floor(z + radius));
            int minY = Math.max(minBuildY + 1, (int)Math.floor(y - verticalRadius));
            int maxY = Math.min(maxBuildY - 1, (int)Math.floor(y + verticalRadius));
            if (minX <= maxX && minZ <= maxZ && minY <= maxY) {{
                for (int worldX = minX; worldX <= maxX; worldX++) {{
                    double dx = ((double)worldX + 0.5D - x) / radius;
                    if (dx * dx >= 1.0D) continue;
                    for (int worldZ = minZ; worldZ <= maxZ; worldZ++) {{
                        double dz = ((double)worldZ + 0.5D - z) / radius;
                        if (dx * dx + dz * dz >= 1.0D) continue;
                        boolean foundTop = false;
                        // The legacy CaveGenerator's biome provider is a fixed-biome
                        // BiomeProviderSingle, independent of the chunk generator's X split.
                        String topId = CAVE_WEST_TOP;
                        String fillerId = CAVE_WEST_FILLER;
                        for (int worldY = maxY; worldY >= minY; worldY--) {{
                            double dy = ((double)worldY + 0.5D - y) / verticalRadius;
                            if (dx * dx + dz * dz + dy * dy >= 1.0D) continue;
                            pos.set(worldX, worldY, worldZ);
                            BlockState state = chunk.getBlockState(pos);
                            if (isLegacyBlock(state, topId)) foundTop = true;
                            boolean replace = isLegacyBlock(state, CAVE_REPLACEABLE)
                                || isLegacyBlock(state, topId) || isLegacyBlock(state, fillerId);
                            if (!replace) continue;
                            chunk.setBlockState(pos, worldY < CAVE_FLOOR_Y
                                ? caveState(CAVE_MURKCORE) : Blocks.AIR.defaultBlockState(), false);
                            if (worldY > minBuildY && foundTop) {{
                                BlockPos below = pos.below();
                                BlockState belowState = chunk.getBlockState(below);
                                if (isLegacyBlock(belowState, fillerId)) {{
                                    chunk.setBlockState(below, caveState(topId), false);
                                }}
                            }}
                        }}
                    }}
                }}
            }}

            x += Math.cos((double)yaw) * Math.cos((double)pitch) * 1.8D;
            y += Math.sin((double)pitch) * 1.8D;
            z += Math.sin((double)yaw) * Math.cos((double)pitch) * 1.8D;
            yaw += yawDrift * 0.1F;
            pitch += pitchDrift * 0.1F;
            pitchDrift *= 0.75F;
            yawDrift *= 0.75F;
            pitchDrift += (random.nextFloat() - random.nextFloat()) * random.nextFloat() * 2.0F;
            yawDrift += (random.nextFloat() - random.nextFloat()) * random.nextFloat() * 4.0F;
            if (random.nextInt(4) == 0) continue;
        }}
    }}

"#,
        threshold = plan.threshold_block_x,
        floor = plan.floor_y,
        replaceable = java_literal(&plan.replaceable_block),
        murkcore = java_literal(&plan.below_floor_block),
        west_top = java_literal(&plan.west.top_block),
        west_filler = java_literal(&plan.west.filler_block),
        east_top = java_literal(&plan.east.top_block),
        east_filler = java_literal(&plan.east.filler_block),
    )
}

pub fn write_legacy_noise_generator_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    cave_plan: Option<&LegacyCavePlan>,
) -> Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let worldgen_dir = java_root.join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    let path = worldgen_dir.join("LegacyNoiseChunkGenerator.java");
    fs::write(&path, generate_legacy_noise_generator_java(package, mod_id, cave_plan))
        .with_context(|| format!("writing {}", path.display()))?;

    let entrypoint = java_root.join("NeoForgeMod.java");
    let mut entry_source = fs::read_to_string(&entrypoint)
        .with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.LegacyNoiseChunkGenerator;\n");
    if !entry_source.contains(&import) {
        let marker = format!("package {package};\n");
        entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry_source.contains("LegacyNoiseChunkGenerator.register(modEventBus);") {
        if !entry_source.contains(constructor) {
            anyhow::bail!("NeoForgeMod constructor marker was not found; cannot register legacy noise generator safely");
        }
        entry_source = entry_source.replacen(
            constructor,
            &format!("{constructor}\n        LegacyNoiseChunkGenerator.register(modEventBus);"),
            1,
        );
    }
    fs::write(&entrypoint, entry_source)?;
    Ok(vec![
        format!("src/main/java/{}/worldgen/LegacyNoiseChunkGenerator.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ])
}

fn generate_legacy_noise_generator_java(package: &str, mod_id: &str, cave_plan: Option<&LegacyCavePlan>) -> String {
    let template = r#"package @PACKAGE@.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.LevelHeightAccessor;
import net.minecraft.world.level.NoiseColumn;
import net.minecraft.world.level.StructureManager;
import net.minecraft.server.level.WorldGenRegion;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.BiomeGenerationSettings;
import net.minecraft.world.level.biome.BiomeSource;
import net.minecraft.world.level.biome.Climate;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.levelgen.GenerationStep;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.PositionalRandomFactory;
import net.minecraft.world.level.levelgen.RandomState;
import net.minecraft.world.level.levelgen.blending.Blender;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.core.registries.BuiltInRegistries;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.RegisterEvent;

import java.util.Arrays;
import java.util.List;
import java.util.Random;
import java.util.concurrent.CompletableFuture;
import java.util.stream.Stream;

public final class LegacyNoiseChunkGenerator extends ChunkGenerator {
    private record LegacyNoiseProfile(double coordinateScale, double mainNoiseScaleX,
            double mainNoiseScaleY, double mainNoiseScaleZ, double depthNoiseScaleX,
            double depthNoiseScaleZ, double baseSize, double heightStretch,
            double lowerLimitScale, double upperLimitScale, double biomeBaseHeight,
            double biomeHeightVariation) {
        static final LegacyNoiseProfile DEFAULT = new LegacyNoiseProfile(
            684.412D, 80.0D, 350.0D, 30.0D, 200.0D, 200.0D,
            8.5D, 30.0D, 512.0D, 512.0D, 0.1D, 0.2D);
        static final Codec<LegacyNoiseProfile> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.DOUBLE.optionalFieldOf("coordinate_scale", 684.412D).forGetter(LegacyNoiseProfile::coordinateScale),
            Codec.DOUBLE.optionalFieldOf("main_noise_scale_x", 80.0D).forGetter(LegacyNoiseProfile::mainNoiseScaleX),
            Codec.DOUBLE.optionalFieldOf("main_noise_scale_y", 350.0D).forGetter(LegacyNoiseProfile::mainNoiseScaleY),
            Codec.DOUBLE.optionalFieldOf("main_noise_scale_z", 30.0D).forGetter(LegacyNoiseProfile::mainNoiseScaleZ),
            Codec.DOUBLE.optionalFieldOf("depth_noise_scale_x", 200.0D).forGetter(LegacyNoiseProfile::depthNoiseScaleX),
            Codec.DOUBLE.optionalFieldOf("depth_noise_scale_z", 200.0D).forGetter(LegacyNoiseProfile::depthNoiseScaleZ),
            Codec.DOUBLE.optionalFieldOf("base_size", 8.5D).forGetter(LegacyNoiseProfile::baseSize),
            Codec.DOUBLE.optionalFieldOf("height_stretch", 30.0D).forGetter(LegacyNoiseProfile::heightStretch),
            Codec.DOUBLE.optionalFieldOf("lower_limit_scale", 512.0D).forGetter(LegacyNoiseProfile::lowerLimitScale),
            Codec.DOUBLE.optionalFieldOf("upper_limit_scale", 512.0D).forGetter(LegacyNoiseProfile::upperLimitScale),
            Codec.DOUBLE.optionalFieldOf("biome_base_height", 0.1D).forGetter(LegacyNoiseProfile::biomeBaseHeight),
            Codec.DOUBLE.optionalFieldOf("biome_height_variation", 0.3D).forGetter(LegacyNoiseProfile::biomeHeightVariation)
        ).apply(instance, LegacyNoiseProfile::new));
    }

    public record TerrainBand(Holder<Biome> biome, String terrainBlock, String topBlock, String fillerBlock) {
        static final Codec<TerrainBand> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Biome.CODEC.fieldOf("biome").forGetter(TerrainBand::biome),
            Codec.STRING.fieldOf("terrain_block").forGetter(TerrainBand::terrainBlock),
            Codec.STRING.fieldOf("top_block").forGetter(TerrainBand::topBlock),
            Codec.STRING.fieldOf("filler_block").forGetter(TerrainBand::fillerBlock)
        ).apply(instance, TerrainBand::new));

        BlockState terrainState() {
            return resolve(terrainBlock, Blocks.STONE.defaultBlockState());
        }

        BlockState topState() {
            return resolve(topBlock, terrainState());
        }

        BlockState fillerState() {
            return resolve(fillerBlock, terrainState());
        }

        private static BlockState resolve(String id, BlockState fallback) {
            ResourceLocation key = ResourceLocation.tryParse(id);
            if (key == null) return fallback;
            return BuiltInRegistries.BLOCK.getOptional(key)
                .map(Block::defaultBlockState)
                .orElse(fallback);
        }
    }

    private static final class LegacySplitBiomeSource extends BiomeSource {
        private static final MapCodec<LegacySplitBiomeSource> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
            Biome.CODEC.fieldOf("west").forGetter(source -> source.west),
            Biome.CODEC.fieldOf("east").forGetter(source -> source.east),
            Codec.INT.fieldOf("threshold_quart").forGetter(source -> source.thresholdQuart)
        ).apply(instance, LegacySplitBiomeSource::new));

        private final Holder<Biome> west;
        private final Holder<Biome> east;
        private final int thresholdQuart;

        LegacySplitBiomeSource(Holder<Biome> west, Holder<Biome> east, int thresholdQuart) {
            this.west = west;
            this.east = east;
            this.thresholdQuart = thresholdQuart;
        }

        @Override
        protected MapCodec<? extends BiomeSource> codec() {
            return CODEC;
        }

        @Override
        protected Stream<Holder<Biome>> collectPossibleBiomes() {
            return Stream.of(this.west, this.east).distinct();
        }

        @Override
        public Holder<Biome> getNoiseBiome(int quartX, int quartY, int quartZ, Climate.Sampler sampler) {
            return quartX < this.thresholdQuart ? this.west : this.east;
        }
    }

    public static final MapCodec<LegacyNoiseChunkGenerator> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
        TerrainBand.CODEC.fieldOf("west").forGetter(generator -> generator.west),
        TerrainBand.CODEC.fieldOf("east").forGetter(generator -> generator.east),
        Codec.INT.optionalFieldOf("biome_x_threshold", 2147483647).forGetter(generator -> generator.biomeThresholdX),
        Codec.INT.optionalFieldOf("base_height", 68).forGetter(generator -> generator.baseHeight),
        Codec.DOUBLE.optionalFieldOf("height_amplitude", 30.0D).forGetter(generator -> generator.heightAmplitude),
        Codec.INT.optionalFieldOf("noise_scale", 80).forGetter(generator -> generator.noiseScale),
        Codec.INT.optionalFieldOf("sea_level", 0).forGetter(generator -> generator.seaLevel),
        Codec.INT.optionalFieldOf("min_y", 0).forGetter(generator -> generator.minY),
        Codec.INT.optionalFieldOf("world_height", 256).forGetter(generator -> generator.worldHeight),
        LegacyNoiseProfile.CODEC.optionalFieldOf("profile", LegacyNoiseProfile.DEFAULT).forGetter(generator -> generator.profile)
    ).apply(instance, LegacyNoiseChunkGenerator::new));

    private final TerrainBand west;
    private final TerrainBand east;
    private final int biomeThresholdX;
    private final int baseHeight;
    private final double heightAmplitude;
    private final int noiseScale;
    private final int seaLevel;
    private final int minY;
    private final int worldHeight;
    private final LegacyNoiseProfile profile;
    private volatile LegacyNoiseData cachedNoise;

    public LegacyNoiseChunkGenerator(TerrainBand west, TerrainBand east,
            int biomeThresholdX, int baseHeight, double heightAmplitude, int noiseScale,
            int seaLevel, int minY, int worldHeight, LegacyNoiseProfile profile) {
        super(new LegacySplitBiomeSource(west.biome(), east.biome(),
            Math.floorDiv(biomeThresholdX, 4)), biome -> biome.value().getGenerationSettings());
        this.west = west;
        this.east = east;
        this.biomeThresholdX = biomeThresholdX;
        this.baseHeight = baseHeight;
        this.heightAmplitude = heightAmplitude;
        this.noiseScale = Math.max(8, noiseScale);
        this.seaLevel = seaLevel;
        this.minY = minY;
        this.worldHeight = Math.max(64, Math.min(1024, worldHeight));
        this.profile = profile == null ? LegacyNoiseProfile.DEFAULT : profile;
    }

    public static void register(IEventBus modEventBus) {
        modEventBus.addListener(LegacyNoiseChunkGenerator::onRegister);
    }

    private static void onRegister(RegisterEvent event) {
        event.register(Registries.CHUNK_GENERATOR, helper -> helper.register(
            ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise"), CODEC));
    }

    @Override
    protected MapCodec<? extends ChunkGenerator> codec() {
        return CODEC;
    }

    @Override
    public CompletableFuture<ChunkAccess> createBiomes(RandomState randomState, Blender blender,
            StructureManager structureManager, ChunkAccess chunk) {
        chunk.fillBiomesFromNoise(this.getBiomeSource()::getNoiseBiome, randomState.sampler());
        return CompletableFuture.completedFuture(chunk);
    }

    @Override
    public CompletableFuture<ChunkAccess> fillFromNoise(Blender blender, RandomState randomState,
            StructureManager structureManager, ChunkAccess chunk) {
        LegacyNoiseData noise = this.noiseData(randomState);
        ChunkPos chunkPos = chunk.getPos();
        double[] heightMap = this.generateHeightMap(noise, chunkPos.x, chunkPos.z);
        int minBuildY = Math.max(this.minY, chunk.getMinBuildHeight());
        int maxBuildY = Math.min(this.minY + this.worldHeight, chunk.getMaxBuildHeight());
        BlockState terrain = (chunkPos.getMinBlockX() < this.biomeThresholdX
            ? this.west : this.east).terrainState();
        BlockPos.MutableBlockPos position = new BlockPos.MutableBlockPos();
        for (int localX = 0; localX < 16; localX++) {
            int worldX = chunkPos.getMinBlockX() + localX;
            for (int localZ = 0; localZ < 16; localZ++) {
                int worldZ = chunkPos.getMinBlockZ() + localZ;
                for (int y = minBuildY; y < maxBuildY; y++) {
                    if (this.densityAt(heightMap, localX, y - this.minY, localZ) > 0.0D) {
                        position.set(worldX, y, worldZ);
                        chunk.setBlockState(position, terrain, false);
                    } else if (y < this.seaLevel) {
                        position.set(worldX, y, worldZ);
                        chunk.setBlockState(position, Blocks.WATER.defaultBlockState(), false);
                    }
                }
            }
        }
        return CompletableFuture.completedFuture(chunk);
    }

    @Override
    public void buildSurface(WorldGenRegion level, StructureManager structureManager,
            RandomState randomState, ChunkAccess chunk) {
        LegacyNoiseData noise = this.noiseData(randomState);
        ChunkPos chunkPos = chunk.getPos();
        double[] heightMap = this.generateHeightMap(noise, chunkPos.x, chunkPos.z);
        double[] surface = noise.surface.region(chunkPos.getMinBlockX(), chunkPos.getMinBlockZ(),
            16, 16, 0.0625D, 0.0625D, 1.0D);
        Random chunkRandom = new Random((long)chunkPos.x * 341873128712L
            + (long)chunkPos.z * 132897987541L);
        int minBuildY = chunk.getMinBuildHeight();
        int maxBuildY = chunk.getMaxBuildHeight();
        TerrainBand band = chunkPos.getMinBlockX() < this.biomeThresholdX ? this.west : this.east;
        BlockState terrain = band.terrainState();
        BlockState top = band.topState();
        BlockState filler = band.fillerState();
        BlockPos.MutableBlockPos position = new BlockPos.MutableBlockPos();
        for (int localX = 0; localX < 16; localX++) {
            for (int localZ = 0; localZ < 16; localZ++) {
                double randomValue = chunkRandom.nextDouble();
                double noiseValue = surface[localZ + localX * 16];
                BlockState[] column = this.legacyColumnStates(heightMap, localX, localZ,
                    chunkPos.getMinBlockX() + localX, chunkPos.getMinBlockZ() + localZ,
                    noiseValue, randomValue, minBuildY, maxBuildY, terrain, top, filler);
                int worldX = chunkPos.getMinBlockX() + localX;
                int worldZ = chunkPos.getMinBlockZ() + localZ;
                for (int y = minBuildY; y < maxBuildY; y++) {
                    BlockState state = column[y - minBuildY];
                    position.set(worldX, y, worldZ);
                    chunk.setBlockState(position, state, false);
                }
            }
        }
    }

    private BlockState[] legacyColumnStates(double[] heightMap, int localX, int localZ,
            int worldX, int worldZ, double surfaceNoise, double randomValue,
            int minBuildY, int maxBuildY, BlockState terrain, BlockState biomeTop,
            BlockState biomeFiller) {
        BlockState[] states = new BlockState[maxBuildY - minBuildY];
        Arrays.fill(states, Blocks.AIR.defaultBlockState());
        int maxTerrainY = Math.min(this.minY + this.worldHeight, maxBuildY);
        for (int y = Math.max(this.minY, minBuildY); y < maxTerrainY; y++) {
            if (this.densityAt(heightMap, localX, y - this.minY, localZ) > 0.0D) {
                states[y - minBuildY] = terrain;
            } else if (y < this.seaLevel) {
                states[y - minBuildY] = Blocks.WATER.defaultBlockState();
            }
        }

        int remaining = -1;
        int depth = (int)(surfaceNoise / 3.0D + 3.0D + randomValue * 0.25D);
        BlockState top = biomeTop;
        BlockState filler = biomeFiller;
        for (int y = maxBuildY - 1; y >= minBuildY; y--) {
            int index = y - minBuildY;
            if (y <= 0) {
                states[index] = Blocks.BEDROCK.defaultBlockState();
                continue;
            }
            BlockState state = states[index];
            if (state.isAir()) {
                remaining = -1;
            } else if (state.equals(terrain)) {
                if (remaining == -1) {
                    if (depth <= 0) {
                        top = Blocks.AIR.defaultBlockState();
                        filler = biomeFiller;
                    } else if (y >= this.seaLevel - 4 && y <= this.seaLevel + 1) {
                        top = biomeTop;
                        filler = biomeFiller;
                    }
                    if (y < this.seaLevel && top.isAir()) {
                        BlockPos.MutableBlockPos temperaturePos =
                            new BlockPos.MutableBlockPos(worldX, y, worldZ);
                        top = this.west.biome().value().coldEnoughToSnow(temperaturePos)
                            ? Blocks.ICE.defaultBlockState() : terrain;
                    }
                    remaining = depth;
                    if (y >= this.seaLevel - 1) {
                        // Legacy generateBiomeTerrain writes the biome's top block
                        // here even when the local topBlock variable was cleared
                        // because surface noise produced a depth <= 0.
                        states[index] = biomeTop;
                    } else if (y < this.seaLevel - 7 - depth) {
                        top = Blocks.AIR.defaultBlockState();
                        filler = biomeFiller;
                        states[index] = filler;
                    } else {
                        states[index] = filler;
                    }
                } else if (remaining > 0) {
                    remaining--;
                    states[index] = filler;
                }
            }
        }
        return states;
    }

    private double densityAt(double[] heightMap, int localX, int y, int localZ) {
        if (y < 0 || y >= this.worldHeight) return -1.0D;
        int gridX = Math.min(3, localX >> 2);
        int gridZ = Math.min(3, localZ >> 2);
        int inX = localX & 3;
        int inZ = localZ & 3;
        int gridY = Math.min(31, y >> 3);
        int inY = y & 7;
        int a = (gridX * 5 + gridZ) * 33 + gridY;
        int b = (gridX * 5 + gridZ + 1) * 33 + gridY;
        int c = ((gridX + 1) * 5 + gridZ) * 33 + gridY;
        int d = ((gridX + 1) * 5 + gridZ + 1) * 33 + gridY;
        double h00 = lerp((double)inY / 8.0D, heightMap[a], heightMap[a + 1]);
        double h01 = lerp((double)inY / 8.0D, heightMap[b], heightMap[b + 1]);
        double h10 = lerp((double)inY / 8.0D, heightMap[c], heightMap[c + 1]);
        double h11 = lerp((double)inY / 8.0D, heightMap[d], heightMap[d + 1]);
        double x0 = lerp((double)inX / 4.0D, h00, h10);
        double x1 = lerp((double)inX / 4.0D, h01, h11);
        return lerp((double)inZ / 4.0D, x0, x1);
    }

    private double[] generateHeightMap(LegacyNoiseData noise, int chunkX, int chunkZ) {
        int offsetX = chunkX * 4;
        int offsetZ = chunkZ * 4;
        double[] depth = noise.depth.generate(offsetX, 10, offsetZ, 5, 1, 5,
            this.profile.depthNoiseScaleX, 1.0D, this.profile.depthNoiseScaleZ);
        double mainX = this.profile.coordinateScale / this.profile.mainNoiseScaleX;
        double mainY = this.profile.coordinateScale / this.profile.mainNoiseScaleY;
        double mainZ = this.profile.coordinateScale / this.profile.mainNoiseScaleZ;
        double[] main = noise.main.generate(offsetX, 0, offsetZ, 5, 33, 5, mainX, mainY, mainZ);
        double[] min = noise.minLimit.generate(offsetX, 0, offsetZ, 5, 33, 5,
            this.profile.coordinateScale, this.profile.coordinateScale, this.profile.coordinateScale);
        double[] max = noise.maxLimit.generate(offsetX, 0, offsetZ, 5, 33, 5,
            this.profile.coordinateScale, this.profile.coordinateScale, this.profile.coordinateScale);

        double[] result = new double[825];
        int index = 0;
        int depthIndex = 0;
        float baseHeight = (float)this.profile.biomeBaseHeight;
        float biomeVariation = (float)this.profile.biomeHeightVariation;
        for (int x = 0; x < 5; x++) {
            for (int z = 0; z < 5; z++) {
                float accumulatedVariation = 0.0F;
                float accumulatedHeight = 0.0F;
                float accumulatedWeight = 0.0F;
                for (int dx = -2; dx <= 2; dx++) {
                    for (int dz = -2; dz <= 2; dz++) {
                        float heightVariation = biomeVariation;
                        float weight = 10.0F / (float)Math.sqrt((double)(dx * dx + dz * dz) + 0.2D);
                        weight /= baseHeight + 2.0F;
                        accumulatedVariation += heightVariation * weight;
                        accumulatedHeight += baseHeight * weight;
                        accumulatedWeight += weight;
                    }
                }
                accumulatedVariation = accumulatedVariation / accumulatedWeight * 0.9F + 0.1F;
                accumulatedHeight = (accumulatedHeight / accumulatedWeight * 4.0F - 1.0F) / 8.0F;
                double depthValue = depth[depthIndex++] / 8000.0D;
                if (depthValue < 0.0D) depthValue = -depthValue * 0.3D;
                depthValue = depthValue * 3.0D - 2.0D;
                if (depthValue < 0.0D) {
                    depthValue /= 2.0D;
                    if (depthValue < -1.0D) depthValue = -1.0D;
                    depthValue /= 2.8D;
                } else {
                    if (depthValue > 1.0D) depthValue = 1.0D;
                    depthValue /= 8.0D;
                }
                double heightAverage = this.profile.baseSize
                    + (accumulatedHeight + depthValue * 0.2D)
                        * this.profile.baseSize / 8.0D * 4.0D;
                for (int y = 0; y < 33; y++) {
                    double densityOffset = ((double)y - heightAverage)
                        * this.profile.heightStretch * 128.0D / 256.0D / accumulatedVariation;
                    if (densityOffset < 0.0D) densityOffset *= 4.0D;
                    double lower = min[index] / this.profile.lowerLimitScale;
                    double upper = max[index] / this.profile.upperLimitScale;
                    double blend = (main[index] / 10.0D + 1.0D) / 2.0D;
                    double density = lerp(Math.max(0.0D, Math.min(1.0D, blend)), lower, upper) - densityOffset;
                    if (y > 29) {
                        double fade = (double)(y - 29) / 3.0D;
                        density = density * (1.0D - fade) + -10.0D * fade;
                    }
                    result[index++] = density;
                }
            }
        }
        return result;
    }

    private static double lerp(double amount, double start, double end) {
        return start + amount * (end - start);
    }

    private LegacyNoiseData noiseData(RandomState randomState) {
        LegacyNoiseData result = this.cachedNoise;
        if (result != null) return result;
        synchronized (this) {
            result = this.cachedNoise;
            if (result == null) {
                RandomSource worldSeeded = randomState.getOrCreateRandomFactory(
                    ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise_seed")
                ).at(0, 0, 0);
                this.cachedNoise = result = new LegacyNoiseData(worldSeeded.nextLong());
            }
        }
        return result;
    }



    @Override
    public void applyCarvers(WorldGenRegion level, long seed, RandomState random,
            net.minecraft.world.level.biome.BiomeManager biomeManager,
            StructureManager structureManager, ChunkAccess chunk, GenerationStep.Carving step) {}

    @Override
    public void spawnOriginalMobs(WorldGenRegion level) {}

    @Override
    public int getGenDepth() {
        return this.worldHeight;
    }

    @Override
    public int getMinY() {
        return this.minY;
    }

    @Override
    public int getSeaLevel() {
        return this.seaLevel;
    }

    @Override
    public int getBaseHeight(int x, int z, Heightmap.Types type,
            LevelHeightAccessor height, RandomState random) {
        NoiseColumn column = this.getBaseColumn(x, z, height, random);
        int min = height.getMinBuildHeight();
        for (int y = height.getMaxBuildHeight() - 1; y >= min; y--) {
            if (type.isOpaque().test(column.getBlock(y))) return y + 1;
        }
        return min;
    }

    @Override
    public NoiseColumn getBaseColumn(int x, int z, LevelHeightAccessor height, RandomState random) {
        int min = height.getMinBuildHeight();
        int max = height.getMaxBuildHeight();
        BlockState[] states = new BlockState[max - min];
        Arrays.fill(states, Blocks.AIR.defaultBlockState());
        int chunkX = Math.floorDiv(x, 16);
        int chunkZ = Math.floorDiv(z, 16);
        int localX = Math.floorMod(x, 16);
        int localZ = Math.floorMod(z, 16);
        LegacyNoiseData noise = this.noiseData(random);
        double[] heightMap = this.generateHeightMap(noise, chunkX, chunkZ);
        double[] surface = noise.surface.region(chunkX * 16, chunkZ * 16, 16, 16,
            0.0625D, 0.0625D, 1.0D);
        Random chunkRandom = new Random((long)chunkX * 341873128712L
            + (long)chunkZ * 132897987541L);
        int targetDraw = localX * 16 + localZ;
        for (int i = 0; i < targetDraw; i++) chunkRandom.nextDouble();
        double randomValue = chunkRandom.nextDouble();
        TerrainBand band = x < this.biomeThresholdX ? this.west : this.east;
        BlockState[] column = this.legacyColumnStates(heightMap, localX, localZ,
            x, z, surface[localZ + localX * 16], randomValue, min, max,
            band.terrainState(), band.topState(), band.fillerState());
        return new NoiseColumn(min, column);
    }


    private static final class LegacyNoiseData {
        final LegacyOctaves minLimit;
        final LegacyOctaves maxLimit;
        final LegacyOctaves main;
        final LegacySimplexPerlin surface;
        final LegacyOctaves scale;
        final LegacyOctaves depth;

        LegacyNoiseData(long seed) {
            Random random = new Random(seed);
            this.minLimit = new LegacyOctaves(random, 16);
            this.maxLimit = new LegacyOctaves(random, 16);
            this.main = new LegacyOctaves(random, 8);
            this.surface = new LegacySimplexPerlin(random, 4);
            this.scale = new LegacyOctaves(random, 10);
            this.depth = new LegacyOctaves(random, 16);
        }
    }

    private static final class LegacyOctaves {
        private final LegacyImprovedNoise[] levels;

        LegacyOctaves(Random random, int count) {
            this.levels = new LegacyImprovedNoise[count];
            for (int i = 0; i < count; i++) this.levels[i] = new LegacyImprovedNoise(random);
        }

        double[] generate(int xOffset, int yOffset, int zOffset, int xSize, int ySize, int zSize,
                double xScale, double yScale, double zScale) {
            double[] values = new double[xSize * ySize * zSize];
            double frequency = 1.0D;
            for (LegacyImprovedNoise level : this.levels) {
                double x = (double)xOffset * frequency * xScale;
                double y = (double)yOffset * frequency * yScale;
                double z = (double)zOffset * frequency * zScale;
                long floorX = (long)Math.floor(x);
                long floorZ = (long)Math.floor(z);
                x = x - (double)floorX;
                z = z - (double)floorZ;
                floorX %= 16777216L;
                floorZ %= 16777216L;
                x += (double)floorX;
                z += (double)floorZ;
                level.add(values, x, y, z, xSize, ySize, zSize,
                    xScale * frequency, yScale * frequency, zScale * frequency, frequency);
                frequency /= 2.0D;
            }
            return values;
        }
    }

    private static final class LegacyImprovedNoise {
        private final int[] permutation = new int[512];
        private final double xOffset;
        private final double yOffset;
        private final double zOffset;

        LegacyImprovedNoise(Random random) {
            this.xOffset = random.nextDouble() * 256.0D;
            this.yOffset = random.nextDouble() * 256.0D;
            this.zOffset = random.nextDouble() * 256.0D;
            for (int i = 0; i < 256; i++) this.permutation[i] = i;
            for (int i = 0; i < 256; i++) {
                int selected = random.nextInt(256 - i) + i;
                int value = this.permutation[i];
                this.permutation[i] = this.permutation[selected];
                this.permutation[selected] = value;
                this.permutation[i + 256] = this.permutation[i];
            }
        }

        void add(double[] output, double xBase, double yBase, double zBase,
                int xSize, int ySize, int zSize, double xScale, double yScale,
                double zScale, double noiseScale) {
            int index = 0;
            double amplitude = 1.0D / noiseScale;
            if (ySize == 1) {
                for (int xIndex = 0; xIndex < xSize; xIndex++) {
                    double x = xBase + (double)xIndex * xScale + this.xOffset;
                    int floorX = fastFloor(x);
                    int latticeX = floorX & 255;
                    x -= floorX;
                    double fadeX = fade(x);
                    for (int zIndex = 0; zIndex < zSize; zIndex++) {
                        double z = zBase + (double)zIndex * zScale + this.zOffset;
                        int floorZ = fastFloor(z);
                        int latticeZ = floorZ & 255;
                        z -= floorZ;
                        double fadeZ = fade(z);
                        int a = this.permutation[latticeX] + latticeZ;
                        int b = this.permutation[latticeX + 1] + latticeZ;
                        double lower = lerp(fadeX,
                            grad2(this.permutation[a], x, z),
                            grad(this.permutation[b], x - 1.0D, 0.0D, z));
                        double upper = lerp(fadeX,
                            grad(this.permutation[a + 1], x, 0.0D, z - 1.0D),
                            grad(this.permutation[b + 1], x - 1.0D, 0.0D, z - 1.0D));
                        output[index++] += lerp(fadeZ, lower, upper) * amplitude;
                    }
                }
                return;
            }

            int cachedY = -1;
            int xA = 0, xB = 0, xC = 0, xD = 0, xE = 0, xF = 0;
            double n00 = 0.0D, n01 = 0.0D, n10 = 0.0D, n11 = 0.0D;
            for (int xIndex = 0; xIndex < xSize; xIndex++) {
                double x = xBase + (double)xIndex * xScale + this.xOffset;
                int floorX = fastFloor(x);
                int latticeX = floorX & 255;
                x -= floorX;
                double fadeX = fade(x);
                for (int zIndex = 0; zIndex < zSize; zIndex++) {
                    double z = zBase + (double)zIndex * zScale + this.zOffset;
                    int floorZ = fastFloor(z);
                    int latticeZ = floorZ & 255;
                    z -= floorZ;
                    double fadeZ = fade(z);
                    for (int yIndex = 0; yIndex < ySize; yIndex++) {
                        double y = yBase + (double)yIndex * yScale + this.yOffset;
                        int floorY = fastFloor(y);
                        int latticeY = floorY & 255;
                        y -= floorY;
                        double fadeY = fade(y);
                        if (yIndex == 0 || latticeY != cachedY) {
                            cachedY = latticeY;
                            int a = this.permutation[latticeX] + latticeY;
                            int b = this.permutation[latticeX + 1] + latticeY;
                            xA = this.permutation[a] + latticeZ;
                            xB = this.permutation[a + 1] + latticeZ;
                            xC = this.permutation[b] + latticeZ;
                            xD = this.permutation[b + 1] + latticeZ;
                            n00 = lerp(fadeX,
                                grad(this.permutation[xA], x, y, z),
                                grad(this.permutation[xC], x - 1.0D, y, z));
                            n01 = lerp(fadeX,
                                grad(this.permutation[xB], x, y - 1.0D, z),
                                grad(this.permutation[xD], x - 1.0D, y - 1.0D, z));
                            n10 = lerp(fadeX,
                                grad(this.permutation[xA + 1], x, y, z - 1.0D),
                                grad(this.permutation[xC + 1], x - 1.0D, y, z - 1.0D));
                            n11 = lerp(fadeX,
                                grad(this.permutation[xB + 1], x, y - 1.0D, z - 1.0D),
                                grad(this.permutation[xD + 1], x - 1.0D, y - 1.0D, z - 1.0D));
                        }
                        double lower = lerp(fadeY, n00, n01);
                        double upper = lerp(fadeY, n10, n11);
                        output[index++] += lerp(fadeZ, lower, upper) * amplitude;
                    }
                }
            }
        }

        private static int fastFloor(double value) {
            int integer = (int)value;
            return value < (double)integer ? integer - 1 : integer;
        }

        private static double fade(double value) {
            return value * value * value * (value * (value * 6.0D - 15.0D) + 10.0D);
        }

        private static double grad(int hash, double x, double y, double z) {
            int h = hash & 15;
            double u = h < 8 ? x : y;
            double v = h < 4 ? y : (h == 12 || h == 14 ? x : z);
            return ((h & 1) == 0 ? u : -u) + ((h & 2) == 0 ? v : -v);
        }

        private static double grad2(int hash, double x, double z) {
            int h = hash & 15;
            double gx = switch (h) {
                case 0, 2, 4, 6, 12 -> 1.0D;
                case 1, 3, 5, 7, 14 -> -1.0D;
                default -> 0.0D;
            };
            double gz = switch (h) {
                case 4, 5, 8, 9, 13 -> 1.0D;
                case 6, 7, 10, 11, 15 -> -1.0D;
                default -> 0.0D;
            };
            return gx * x + gz * z;
        }
    }

    private static final class LegacySimplexPerlin {
        private final LegacySimplexNoise[] levels;

        LegacySimplexPerlin(Random random, int count) {
            this.levels = new LegacySimplexNoise[count];
            for (int i = 0; i < count; i++) this.levels[i] = new LegacySimplexNoise(random);
        }

        double[] region(double x, double z, int xSize, int zSize,
                double xScale, double zScale, double scaleMultiplier) {
            double[] values = new double[xSize * zSize];
            double frequency = 1.0D;
            double octaveScale = 1.0D;
            for (LegacySimplexNoise level : this.levels) {
                level.add(values, x, z, xSize, zSize,
                    xScale * octaveScale * frequency,
                    zScale * octaveScale * frequency, 0.55D / frequency);
                octaveScale *= scaleMultiplier;
                frequency *= 0.5D;
            }
            return values;
        }
    }

    private static final class LegacySimplexNoise {
        private static final int[][] GRADIENTS = {
            {1, 1, 0}, {-1, 1, 0}, {1, -1, 0}, {-1, -1, 0},
            {1, 0, 1}, {-1, 0, 1}, {1, 0, -1}, {-1, 0, -1},
            {0, 1, 1}, {0, -1, 1}, {0, 1, -1}, {0, -1, -1}
        };
        private static final double SQRT_3 = Math.sqrt(3.0D);
        private static final double F2 = 0.5D * (SQRT_3 - 1.0D);
        private static final double G2 = (3.0D - SQRT_3) / 6.0D;
        private final int[] permutation = new int[512];
        private final double xOffset;
        private final double yOffset;

        LegacySimplexNoise(Random random) {
            this.xOffset = random.nextDouble() * 256.0D;
            this.yOffset = random.nextDouble() * 256.0D;
            random.nextDouble(); // Legacy SimplexNoise consumes the third offset for z.
            for (int i = 0; i < 256; i++) this.permutation[i] = i;
            for (int i = 0; i < 256; i++) {
                int selected = random.nextInt(256 - i) + i;
                int value = this.permutation[i];
                this.permutation[i] = this.permutation[selected];
                this.permutation[selected] = value;
                this.permutation[i + 256] = this.permutation[i];
            }
        }

        void add(double[] output, double xOffset, double zOffset,
                int xSize, int zSize, double xScale, double zScale, double amplitude) {
            int index = 0;
            for (int zIndex = 0; zIndex < zSize; zIndex++) {
                double y = (zOffset + (double)zIndex) * zScale + this.yOffset;
                for (int xIndex = 0; xIndex < xSize; xIndex++) {
                    double x = (xOffset + (double)xIndex) * xScale + this.xOffset;
                    double skew = (x + y) * F2;
                    int cellX = fastFloor(x + skew);
                    int cellY = fastFloor(y + skew);
                    double unskew = (double)(cellX + cellY) * G2;
                    double x0 = x - ((double)cellX - unskew);
                    double y0 = y - ((double)cellY - unskew);
                    int offsetX = x0 > y0 ? 1 : 0;
                    int offsetY = x0 > y0 ? 0 : 1;
                    double x1 = x0 - (double)offsetX + G2;
                    double y1 = y0 - (double)offsetY + G2;
                    double x2 = x0 - 1.0D + 2.0D * G2;
                    double y2 = y0 - 1.0D + 2.0D * G2;
                    int ix = cellX & 255;
                    int iy = cellY & 255;
                    int g0 = this.permutation[ix + this.permutation[iy]] % 12;
                    int g1 = this.permutation[ix + offsetX + this.permutation[iy + offsetY]] % 12;
                    int g2 = this.permutation[ix + 1 + this.permutation[iy + 1]] % 12;
                    double n0 = contribution(g0, x0, y0);
                    double n1 = contribution(g1, x1, y1);
                    double n2 = contribution(g2, x2, y2);
                    output[index++] += 70.0D * (n0 + n1 + n2) * amplitude;
                }
            }
        }

        private static double contribution(int gradient, double x, double y) {
            double attenuation = 0.5D - x * x - y * y;
            if (attenuation < 0.0D) return 0.0D;
            attenuation *= attenuation;
            int[] g = GRADIENTS[gradient];
            return attenuation * attenuation * ((double)g[0] * x + (double)g[1] * y);
        }

        private static int fastFloor(double value) {
            return value > 0.0D ? (int)value : (int)value - 1;
        }
    }

    @Override
    public void addDebugScreenInfo(List<String> info, RandomState random, BlockPos pos) {
        info.add("Legacy octave-noise terrain: " + this.baseHeight + " +/- " + this.heightAmplitude);
        info.add("Legacy biome boundary X: " + this.biomeThresholdX);
    }
}
"#;
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@CAVE_METHODS@", &cave_methods_java(cave_plan))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_classic_octave_heightmap_terrain_and_biome_split() {
        let source = r#"
            private static final int mainNoiseScaleX = 80;
            private static final double heightStretch = (double)30.0F;
            private static final double baseSize = (double)8.5F;
            protected ChunkGeneratorShadowSea(World world) {
                this.biome = DimensionInit.biomeShadowSea;
                this.biome2 = DimensionInit.biomeMoltenSea;
                this.world.func_181544_b(0);
            }
            private Biome getBiomeByCoords(int chunkX, int chunkZ) {
                return chunkX < 100 ? this.biome : this.biome2;
            }
            private void generateHeightMap() {}
            private void setBlocksInChunk(int x, int z) {}
            private void replaceBiomeBlocks() {}
            private void build() { NoiseGeneratorOctaves noise; }
            public void generateBiomeTerrain() {
                for (int y = 255; y >= 0; --y) {}
            }
        "#;
        let header = parse_source_header(source).expect("recognized legacy octave profile");
        assert_eq!(header.west_field.as_deref(), Some("DimensionInit.biomeShadowSea"));
        assert_eq!(header.east_field.as_deref(), Some("DimensionInit.biomeMoltenSea"));
        assert_eq!(header.threshold_block_x, Some(1600));
        assert_eq!(header.base_height, 68);
        assert_eq!(header.height_amplitude, 30.0);
        assert_eq!(header.noise_scale, 80);
        assert_eq!(header.sea_level, 0);
        assert_eq!(header.min_y, 0);
        assert_eq!(header.world_height, 256);
    }

    #[test]
    fn rejects_noise_classes_without_the_legacy_surface_pipeline() {
        let source = r#"
            private NoiseGeneratorOctaves noise;
            public void generateChunk() {}
        "#;
        assert!(parse_source_header(source).is_none());
    }

    #[test]
    fn resolves_legacy_block_holder_registry_names_from_constructor_arguments() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("BlockInit.java"),
            r#"
                public class BlockInit {
                    public static Block seastone;
                    public static Block sandySeastone;
                    static {
                        seastone = new BlockBasic("seastone");
                        sandySeastone = new BlockBasic("sandy_seastone");
                    }
                }
            "#,
        ).unwrap();
        let roots = vec![temp.path().to_path_buf()];
        assert_eq!(
            source_static_block_registry_id(&roots, "xol/lostinfinity/init/BlockInit", "seastone").as_deref(),
            Some("seastone")
        );
        assert_eq!(
            source_static_block_registry_id(&roots, "xol/lostinfinity/init/BlockInit", "sandySeastone").as_deref(),
            Some("sandy_seastone")
        );
    }

    #[test]
    fn recovers_real_lost_infinity_shadow_sea_generator_from_compiled_classes() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost_infinity_shadow_sea");
        let roots = vec![root];

        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&roots)
            .expect("scan real Shadow Sea class files");
        let dimensions = crate::source::forge::common::dimensions::providers::scan_legacy_dimensions(&index);
        let biomes = crate::source::forge::common::worldgen::biomes::scan_legacy_biomes(&index);
        let biome_fields = crate::source::forge::common::worldgen::biomes::biome_static_fields(&index, &biomes);

        let shadow_dimension = dimensions.iter()
            .find(|dimension| dimension.provider_class == "WorldProviderShadowSea")
            .expect("recover Shadow Sea dimension provider");
        assert_eq!(shadow_dimension.chunk_generator.as_deref(), Some("ChunkGeneratorShadowSea"));
        assert_eq!(shadow_dimension.biome_provider.as_deref(), Some("BiomeProviderShadowSea"));

        let shadow_biome = biomes.iter()
            .find(|biome| biome.class_name == "BiomeShadowSea")
            .expect("recover Shadow Sea biome");
        let molten_biome = biomes.iter()
            .find(|biome| biome.class_name == "BiomeMoltenSea")
            .expect("recover Molten Sea biome");
        assert_eq!(
            biome_fields.get("DimensionInit.biomeShadowSea"),
            Some(&shadow_biome.slug)
        );
        assert_eq!(
            biome_fields.get("DimensionInit.biomeMoltenSea"),
            Some(&molten_biome.slug)
        );

        let plans = scan_legacy_noise_generators(
            &roots, "lostinfinity", "lostinfinity", &index, &dimensions, &biomes, &biome_fields
        );
        assert_eq!(plans.len(), 1, "real Shadow Sea octave-noise source must be recognized");
        let plan = &plans[0];
        assert_eq!(plan.generator_class, "ChunkGeneratorShadowSea");
        assert_eq!(plan.threshold_block_x, 1600);
        assert_eq!(plan.west.biome_slug, shadow_biome.slug);
        assert_eq!(plan.east.biome_slug, molten_biome.slug);
        assert_eq!(plan.west.terrain_block, "lostinfinity:seastone");
        assert_eq!(plan.west.top_block, "lostinfinity:seasand");
        assert_eq!(plan.west.filler_block, "lostinfinity:sandy_seastone");
        assert_eq!(plan.east.terrain_block, "lostinfinity:igneous_seastone");
        assert_eq!(plan.east.top_block, "lostinfinity:heatsand");
        assert_eq!(plan.east.filler_block, "lostinfinity:molten_seastone");
    }

    #[test]
    fn generated_native_generator_uses_world_seeded_noise_and_chunk_biome_split() {
        let source = generate_legacy_noise_generator_java("com.example.demo", "demo", None);
        assert!(source.contains("public static void register(IEventBus modEventBus)"));
        assert!(source.contains("randomState.getOrCreateRandomFactory"));
        assert!(source.contains("LegacyOctaves"));
        assert!(source.contains("generateHeightMap"));
        assert!(source.contains("depthNoiseScaleX"));
        assert!(source.contains("LegacySimplexPerlin"));
        assert!(source.contains("legacyColumnStates"));
        assert!(source.contains("coldEnoughToSnow"));
        assert!(source.contains("type.isOpaque().test"));
        assert!(source.contains("LegacySplitBiomeSource"));
        assert!(source.contains("collectPossibleBiomes"));
        assert!(source.contains("getNoiseBiome(int quartX, int quartY, int quartZ"));
        assert!(source.contains("Math.floorDiv(biomeThresholdX, 4)"));
        assert!(source.contains("chunk.fillBiomesFromNoise"));
        assert!(source.contains("CompletableFuture<ChunkAccess> createBiomes"));
        assert!(source.contains("chunk.setBlockState(position, terrain, false)"));
        assert!(source.contains("import net.minecraft.server.level.WorldGenRegion;"));
        assert!(source.contains("ResourceLocation.fromNamespaceAndPath(\"demo\", \"legacy_noise\")"));
    }
}
