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
use crate::compiled_registry::CompiledRegistryIndex;
use crate::legacy_biome::LegacyBiome;
use crate::legacy_dimension::LegacyDimension;

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyNoiseBand {
    pub biome_slug: String,
    pub biome_id: String,
    pub terrain_block: String,
    pub top_block: String,
    pub filler_block: String,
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
    let re = Regex::new(&pattern).ok()?;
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
    Regex::new(&pattern).ok()?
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
    let returned_fields_re = Regex::new(r"this\.([A-Za-z_$][A-Za-z0-9_$]*)").ok()?;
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
        Regex::new(r"chunkX\s*<\s*(-?\d+)")
            .ok()?
            .captures(body)?
            .get(1)?
            .as_str()
            .parse::<i32>()
            .ok()
            .map(|chunk_x| chunk_x.saturating_mul(16))
    });

    let assignment_re = Regex::new(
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
    let biome_height_variation = numeric_field(source, "biomeHeightVariation").unwrap_or(0.2);
    let sea_level = Regex::new(r"func_181544_b\s*\(\s*(-?\d+)\s*\)")
        .ok()
        .and_then(|re| re.captures(source))
        .and_then(|c| c.get(1))
        .and_then(|v| v.as_str().parse::<i32>().ok())
        .unwrap_or(0);
    let old_max_y = Regex::new(r"for\s*\(\s*int\s+\w+\s*=\s*(\d+)\s*;[^;]*>=\s*0")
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
fn source_static_block_registry_id(
    roots: &[PathBuf],
    owner: &str,
    field: &str,
) -> Option<String> {
    let owner_simple = simple_name(owner);
    let pattern = format!(
        r#"(?m)\b{}\s*=\s*\(?\s*new\s+[A-Za-z0-9_.$]+\s*\(\s*"([^"]+)""#,
        regex::escape(field)
    );
    let re = Regex::new(&pattern).ok()?;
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

pub fn write_legacy_noise_generator_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
) -> Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let worldgen_dir = java_root.join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    let path = worldgen_dir.join("LegacyNoiseChunkGenerator.java");
    fs::write(&path, generate_legacy_noise_generator_java(package, mod_id))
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

fn generate_legacy_noise_generator_java(package: &str, mod_id: &str) -> String {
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
import java.util.concurrent.CompletableFuture;
import java.util.stream.Stream;

public final class LegacyNoiseChunkGenerator extends ChunkGenerator {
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

    public static final MapCodec<LegacyNoiseChunkGenerator> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
        BiomeSource.CODEC.fieldOf("biome_source").forGetter(LegacyNoiseChunkGenerator::getBiomeSource),
        TerrainBand.CODEC.fieldOf("west").forGetter(generator -> generator.west),
        TerrainBand.CODEC.fieldOf("east").forGetter(generator -> generator.east),
        Codec.INT.optionalFieldOf("biome_x_threshold", 2147483647).forGetter(generator -> generator.biomeThresholdX),
        Codec.INT.optionalFieldOf("base_height", 68).forGetter(generator -> generator.baseHeight),
        Codec.DOUBLE.optionalFieldOf("height_amplitude", 30.0D).forGetter(generator -> generator.heightAmplitude),
        Codec.INT.optionalFieldOf("noise_scale", 80).forGetter(generator -> generator.noiseScale),
        Codec.INT.optionalFieldOf("sea_level", 0).forGetter(generator -> generator.seaLevel),
        Codec.INT.optionalFieldOf("min_y", 0).forGetter(generator -> generator.minY),
        Codec.INT.optionalFieldOf("world_height", 256).forGetter(generator -> generator.worldHeight)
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

    public LegacyNoiseChunkGenerator(BiomeSource biomeSource, TerrainBand west, TerrainBand east,
            int biomeThresholdX, int baseHeight, double heightAmplitude, int noiseScale,
            int seaLevel, int minY, int worldHeight) {
        super(biomeSource, biome -> biome.value().getGenerationSettings());
        this.west = west;
        this.east = east;
        this.biomeThresholdX = biomeThresholdX;
        this.baseHeight = baseHeight;
        this.heightAmplitude = heightAmplitude;
        this.noiseScale = Math.max(8, noiseScale);
        this.seaLevel = seaLevel;
        this.minY = minY;
        this.worldHeight = Math.max(64, Math.min(1024, worldHeight));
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
        int thresholdQuart = Math.floorDiv(this.biomeThresholdX, 4);
        chunk.fillBiomesFromNoise(
            (quartX, quartY, quartZ, sampler) ->
                quartX < thresholdQuart ? this.west.biome() : this.east.biome(),
            randomState.sampler()
        );
        return CompletableFuture.completedFuture(chunk);
    }

    @Override
    public CompletableFuture<ChunkAccess> fillFromNoise(Blender blender, RandomState randomState,
            StructureManager structureManager, ChunkAccess chunk) {
        PositionalRandomFactory randomFactory = randomState.getOrCreateRandomFactory(
            ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise")
        );
        ChunkPos chunkPos = chunk.getPos();
        BlockPos.MutableBlockPos position = new BlockPos.MutableBlockPos();
        int minBuildY = Math.max(this.minY, chunk.getMinBuildHeight());
        int maxBuildY = Math.min(this.minY + this.worldHeight, chunk.getMaxBuildHeight());
        for (int localX = 0; localX < 16; localX++) {
            int worldX = chunkPos.getMinBlockX() + localX;
            TerrainBand band = worldX < this.biomeThresholdX ? this.west : this.east;
            BlockState terrain = band.terrainState();
            BlockState top = band.topState();
            BlockState filler = band.fillerState();
            for (int localZ = 0; localZ < 16; localZ++) {
                int worldZ = chunkPos.getMinBlockZ() + localZ;
                int surfaceY = this.surfaceHeight(randomFactory, worldX, worldZ);
                RandomSource surfaceRandom = randomFactory.at(worldX, 91, worldZ);
                int surfaceDepth = 3 + surfaceRandom.nextInt(4);
                for (int y = minBuildY; y <= surfaceY && y < maxBuildY; y++) {
                    position.set(worldX, y, worldZ);
                    BlockState state;
                    if (y == minBuildY) {
                        state = Blocks.BEDROCK.defaultBlockState();
                    } else if (y == surfaceY) {
                        state = top;
                    } else if (y >= surfaceY - surfaceDepth) {
                        state = filler;
                    } else {
                        state = terrain;
                    }
                    chunk.setBlockState(position, state, false);
                }
            }
        }
        return CompletableFuture.completedFuture(chunk);
    }

    private int surfaceHeight(PositionalRandomFactory randomFactory, int x, int z) {
        double noise = 0.0D;
        double weight = 0.0D;
        double amplitude = 1.0D;
        for (int octave = 0; octave < 5; octave++) {
            int scale = Math.max(8, this.noiseScale >> octave);
            noise += valueNoise(randomFactory, x, z, scale, octave) * amplitude;
            weight += amplitude;
            amplitude *= 0.5D;
        }
        double normalized = noise / weight;
        return Math.max(this.minY + 1, Math.min(this.minY + this.worldHeight - 2,
            this.baseHeight + (int)Math.round(normalized * this.heightAmplitude)));
    }

    private static double valueNoise(PositionalRandomFactory factory, int x, int z,
            int scale, int octave) {
        int cellX = Math.floorDiv(x, scale);
        int cellZ = Math.floorDiv(z, scale);
        double fractionX = smooth((double)Math.floorMod(x, scale) / (double)scale);
        double fractionZ = smooth((double)Math.floorMod(z, scale) / (double)scale);
        double a = lattice(factory, cellX, cellZ, octave);
        double b = lattice(factory, cellX + 1, cellZ, octave);
        double c = lattice(factory, cellX, cellZ + 1, octave);
        double d = lattice(factory, cellX + 1, cellZ + 1, octave);
        double north = a + (b - a) * fractionX;
        double south = c + (d - c) * fractionX;
        return north + (south - north) * fractionZ;
    }

    private static double lattice(PositionalRandomFactory factory, int x, int z, int octave) {
        return factory.at(x, octave, z).nextDouble() * 2.0D - 1.0D;
    }

    private static double smooth(double value) {
        return value * value * (3.0D - 2.0D * value);
    }

    @Override
    public void buildSurface(WorldGenRegion level, StructureManager structureManager,
            RandomState random, ChunkAccess chunk) {}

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
        return this.surfaceHeight(
            random.getOrCreateRandomFactory(ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise")),
            x, z
        ) + 1;
    }

    @Override
    public NoiseColumn getBaseColumn(int x, int z, LevelHeightAccessor height, RandomState random) {
        int min = Math.max(this.minY, height.getMinBuildHeight());
        int max = Math.min(this.minY + this.worldHeight, height.getMaxBuildHeight());
        BlockState[] states = new BlockState[max - min];
        Arrays.fill(states, Blocks.AIR.defaultBlockState());
        TerrainBand band = x < this.biomeThresholdX ? this.west : this.east;
        BlockState terrain = band.terrainState();
        BlockState top = band.topState();
        BlockState filler = band.fillerState();
        int surface = this.surfaceHeight(
            random.getOrCreateRandomFactory(ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise")),
            x, z
        );
        int depth = 3 + random.getOrCreateRandomFactory(
            ResourceLocation.fromNamespaceAndPath("@MOD_ID@", "legacy_noise")
        ).at(x, 91, z).nextInt(4);
        for (int y = min; y <= surface && y < max; y++) {
            states[y - min] = y == min ? Blocks.BEDROCK.defaultBlockState()
                : y == surface ? top
                : y >= surface - depth ? filler
                : terrain;
        }
        return new NoiseColumn(min, states);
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

        let index = crate::compiled_registry::scan_compiled_registrations(&roots)
            .expect("scan real Shadow Sea class files");
        let dimensions = crate::legacy_dimension::scan_legacy_dimensions(&index);
        let biomes = crate::legacy_biome::scan_legacy_biomes(&index);
        let biome_fields = crate::legacy_biome::biome_static_fields(&index, &biomes);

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
        let source = generate_legacy_noise_generator_java("com.example.demo", "demo");
        assert!(source.contains("public static void register(IEventBus modEventBus)"));
        assert!(source.contains("randomState.getOrCreateRandomFactory"));
        assert!(source.contains("chunk.fillBiomesFromNoise"));
        assert!(source.contains("CompletableFuture<ChunkAccess> createBiomes"));
        assert!(source.contains("chunk.setBlockState(position, state, false)"));
        assert!(source.contains("import net.minecraft.server.level.WorldGenRegion;"));
        assert!(source.contains("ResourceLocation.fromNamespaceAndPath(\"demo\", \"legacy_noise\")"));
    }
}
