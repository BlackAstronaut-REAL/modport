//! Recover and translate legacy dimensions whose empty chunks are populated by
//! mirroring the matching Overworld chunk immediately before transmission to a
//! watching client.
//!
//! Infinite Murk is the motivating pattern: the legacy generator creates an
//! empty chunk, then a server-side chunk-watch handler copies the matching
//! Overworld chunk and remaps its blocks. This module recognizes that behavior
//! from source or bytecode and emits a native NeoForge handler.

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile};
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::dimensions::providers::LegacyDimension;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyDimensionMirrorPlan {
    pub dimension_slug: String,
    pub handler_class: String,
    /// Canonical Murk role -> registered target block path (without namespace).
    pub target_blocks: BTreeMap<String, String>,
    /// Legacy blocks implementing the source mod's special Murk metadata hook.
    pub preserve_source_blocks: BTreeSet<String>,
}

fn simple(value: &str) -> &str {
    value.rsplit('/').next().unwrap_or(value).rsplit('$').next().unwrap_or(value)
}

fn snake(value: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = value.chars().collect();
    for (i, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
            let prev = chars[i - 1];
            if prev.is_ascii_lowercase() || prev.is_ascii_digit() {
                out.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_owned()
}

fn compact(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn java_method_body<'a>(source: &'a str, method_name: &str) -> Option<&'a str> {
    let pattern = format!(r"\b{}\s*\([^)]*\)\s*\{{", regex::escape(method_name));
    let matched = crate::parsing::regex_cache::cached_regex(&pattern).ok()?.find(source)?;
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

fn source_files(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = BTreeSet::new();
    for root in roots {
        if root.is_file() && root.extension().and_then(|v| v.to_str()) == Some("java") {
            files.insert(root.clone());
            continue;
        }
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            let path = entry.path();
            if entry.file_type().is_file()
                && path.extension().and_then(|v| v.to_str()).is_some_and(|v| v.eq_ignore_ascii_case("java"))
            {
                files.insert(path.to_path_buf());
            }
        }
    }
    files.into_iter().collect()
}

fn block_init_fields(source: &str) -> BTreeSet<String> {
    crate::parsing::regex_cache::cached_regex(r"\bBlockInit\.([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("static BlockInit field regex")
        .captures_iter(source)
        .filter_map(|c| c.get(1).map(|v| v.as_str().to_owned()))
        .collect()
}

fn dimension_init_fields(source: &str) -> BTreeSet<String> {
    crate::parsing::regex_cache::cached_regex(r"\bDimensionInit\.([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("static DimensionInit field regex")
        .captures_iter(source)
        .filter_map(|c| c.get(1).map(|v| v.as_str().to_owned()))
        .collect()
}

fn find_dimension<'a>(field: &str, dimensions: &'a [LegacyDimension]) -> Option<&'a LegacyDimension> {
    let field_slug = snake(field);
    let field_compact = compact(field);
    dimensions.iter().find(|dim| {
        dim.slug == field_slug || compact(&dim.slug) == field_compact
    })
}

fn role_for_field(field: &str) -> Option<&'static str> {
    match compact(field).as_str() {
        "murksoil" => Some("murksoil"),
        "murkdirt" => Some("murkdirt"),
        "murkstone" => Some("murkstone"),
        "murkcore" => Some("murkcore"),
        "darksteelore" => Some("darksteel_ore"),
        "atomiteore" => Some("atomite_ore"),
        "logsmurk" => Some("logs_murk"),
        "leavesmurk" => Some("leaves_murk"),
        "murkglass" => Some("murkglass"),
        "murkplanks" => Some("murkplanks"),
        "murkbricks" => Some("murkbricks"),
        "murkplankstairs" => Some("murkplank_stairs"),
        "murkbrickstairs" => Some("murkbrick_stairs"),
        "murkplankhalf" => Some("murkplank_half"),
        "murkbrickhalf" => Some("murkbrick_half"),
        "murkice" => Some("murkice"),
        "igneousmurkstone" => Some("igneous_murkstone"),
        "multiversitemurk" => Some("multiversite_murk"),
        "voidflower" => Some("void_flower"),
        _ => None,
    }
}

fn registered_block_fields(index: &CompiledRegistryIndex) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    for (key, registry) in &index.field_registry {
        let Some((owner, field)) = key.rsplit_once('#') else { continue };
        if !simple(owner).eq_ignore_ascii_case("BlockInit") { continue; }
        let registry = registry.rsplit(':').next().unwrap_or(registry).trim_matches('/').to_owned();
        if !registry.is_empty() {
            fields.insert(field.to_owned(), registry);
        }
    }
    fields
}

fn special_murk_block_ids(index: &CompiledRegistryIndex, block_fields: &BTreeMap<String, String>) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    for (key, class_name) in &index.field_classes {
        let Some((owner, field)) = key.rsplit_once('#') else { continue };
        if !simple(owner).eq_ignore_ascii_case("BlockInit") { continue; }
        let registered = block_fields.get(field).cloned().unwrap_or_else(|| snake(field));
        let class = index.parsed_classes.values().find(|class| {
            class.this_name().is_some_and(|name| name == class_name || simple(name) == simple(class_name))
        });
        if class.is_some_and(|class| class.interfaces.iter().filter_map(|i| class.class_name(*i))
            .any(|name| simple(name).eq_ignore_ascii_case("ISpecialMurkMeta")))
        {
            result.insert(registered);
        }
    }
    result
}

fn build_plan(
    dimension_field: &str,
    handler_class: &str,
    index: &CompiledRegistryIndex,
    dimensions: &[LegacyDimension],
    referenced_fields: &BTreeSet<String>,
) -> Option<LegacyDimensionMirrorPlan> {
    let dim = find_dimension(dimension_field, dimensions)?;
    let fields = registered_block_fields(index);
    let mut roles = BTreeMap::new();
    for (field, registry) in &fields {
        if let Some(role) = role_for_field(field) {
            roles.entry(role.to_owned()).or_insert_with(|| registry.clone());
        }
    }
    // If a registration field is not indexed (for example, a partially
    // decompiled source tree), derive only its conventional registry path.
    for field in referenced_fields {
        if let Some(role) = role_for_field(field) {
            roles.entry(role.to_owned()).or_insert_with(|| snake(field));
        }
    }
    let required = ["murksoil", "murkdirt", "murkstone", "murkcore", "darksteel_ore", "atomite_ore"];
    if required.iter().any(|key| !roles.contains_key(*key)) {
        return None;
    }
    let preserve_source_blocks = special_murk_block_ids(index, &fields);
    Some(LegacyDimensionMirrorPlan {
        dimension_slug: dim.slug.clone(),
        handler_class: handler_class.to_owned(),
        target_blocks: roles,
        preserve_source_blocks,
    })
}

fn scan_source_plans(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    dimensions: &[LegacyDimension],
) -> Vec<LegacyDimensionMirrorPlan> {
    let files = source_files(roots);
    let mut output = Vec::new();
    for path in &files {
        let Ok(source) = fs::read_to_string(path) else { continue };
        if !(source.contains("ChunkEvent.Load") || source.contains("ChunkEvent$Load"))
            || !source.contains("getBlockToPlace")
            || !source.contains("DimensionInit.")
            || !(source.contains("getWorld(0)") || source.contains("func_71218_a(0)"))
            || !(source.contains("getChunkFromChunkCoords") || source.contains("func_72964_e") || source.contains(".getChunk("))
            || !(source.contains("setBlockState") || source.contains("func_177436_a"))
        {
            continue;
        }
        let dimension_fields = dimension_init_fields(&source);
        if dimension_fields.is_empty() { continue; }
        let mut helper_text = String::new();
        for helper_path in &files {
            let Ok(helper_source) = fs::read_to_string(helper_path) else { continue };
            if let Some(body) = java_method_body(&helper_source, "getBlockToPlace") {
                helper_text.push_str(body);
                helper_text.push('\n');
            }
        }
        let referenced = block_init_fields(&helper_text);
        let class_name = crate::parsing::regex_cache::cached_regex(r"\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)")
            .expect("static class declaration regex")
            .captures(&source)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_owned())
            .or_else(|| path.file_stem().and_then(|v| v.to_str()).map(str::to_owned))
            .unwrap_or_else(|| "LegacyMurkChunkHandler".to_owned());
        for field in dimension_fields {
            if let Some(plan) = build_plan(&field, &class_name, index, dimensions, &referenced) {
                if !output.iter().any(|p: &LegacyDimensionMirrorPlan| p.dimension_slug == plan.dimension_slug) {
                    output.push(plan);
                }
            }
        }
    }
    output
}

fn class_member_refs(class: &ClassFile, method_index: usize) -> Vec<(u8, String, String, String)> {
    let Some(code) = class.methods.get(method_index).and_then(|m| m.code.as_ref()) else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    instructions.into_iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0xb2..=0xb9) || instruction.operands.len() < 2 { return None; }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let (owner, name, descriptor) = class.member_reference(index)?;
        Some((instruction.opcode, owner, name, descriptor))
    }).collect()
}

fn scan_bytecode_plans(
    index: &CompiledRegistryIndex,
    dimensions: &[LegacyDimension],
) -> Vec<LegacyDimensionMirrorPlan> {
    let mut output = Vec::new();
    for class in index.parsed_classes.values() {
        let class_name = class.this_name().unwrap_or("LegacyMurkChunkHandler");
        for (method_index, method) in class.methods.iter().enumerate() {
            if !method.descriptor.contains("ChunkEvent$Load") { continue; }
            let refs = class_member_refs(class, method_index);
            let dimension_field = refs.iter()
                .find(|(_, owner, _, _)| simple(owner).eq_ignore_ascii_case("DimensionInit"))
                .map(|(_, _, field, _)| field.clone());
            let calls_world = refs.iter().any(|(_, owner, name, _)| {
                (simple(owner).contains("MinecraftServer") || simple(owner).contains("Server"))
                    && matches!(name.as_str(), "getWorld" | "func_71218_a")
            });
            let calls_chunk = refs.iter().any(|(_, _, name, _)| matches!(name.as_str(), "getChunkFromChunkCoords" | "func_72964_e" | "getChunk"));
            let writes_chunk = refs.iter().any(|(_, _, name, _)| matches!(name.as_str(), "setBlockState" | "func_177436_a"));
            let calls_helper = refs.iter().any(|(_, _, name, _)| name == "getBlockToPlace");
            let dimension_field = match dimension_field { Some(field) => field, None => continue };
            if !calls_world || !calls_chunk || !writes_chunk || !calls_helper { continue; }

            let mut helper_fields = BTreeSet::new();
            for helper_class in index.parsed_classes.values() {
                for (helper_index, helper_method) in helper_class.methods.iter().enumerate() {
                    if helper_method.name != "getBlockToPlace" { continue; }
                    for (_, owner, field, _) in class_member_refs(helper_class, helper_index) {
                        if simple(&owner).eq_ignore_ascii_case("BlockInit") {
                            helper_fields.insert(field);
                        }
                    }
                }
            }
            if let Some(plan) = build_plan(&dimension_field, simple(class_name), index, dimensions, &helper_fields) {
                if !output.iter().any(|p: &LegacyDimensionMirrorPlan| p.dimension_slug == plan.dimension_slug) {
                    output.push(plan);
                }
            }
        }
    }
    output
}

pub fn scan_legacy_dimension_mirror_plans(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    dimensions: &[LegacyDimension],
) -> Vec<LegacyDimensionMirrorPlan> {
    let mut plans = scan_source_plans(roots, index, dimensions);
    for plan in scan_bytecode_plans(index, dimensions) {
        if !plans.iter().any(|existing| existing.dimension_slug == plan.dimension_slug) {
            plans.push(plan);
        }
    }
    plans.sort_by(|a, b| a.dimension_slug.cmp(&b.dimension_slug));
    plans
}

/// Emit the chunk handler that converts each newly generated chunk of a mirrored dimension to its murk blocks.
pub fn write_legacy_dimension_mirror_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    plans: &[LegacyDimensionMirrorPlan],
) -> Result<Vec<String>> {
    if plans.is_empty() { return Ok(Vec::new()); }
    let java_dir = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::create_dir_all(&java_dir)?;
    let source = generate_handler(package, mod_id, plans);
    let handler_path = java_dir.join("worldgen/LegacyDimensionMirrorHandler.java");
    if let Some(parent) = handler_path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&handler_path, source).with_context(|| format!("writing {}", handler_path.display()))?;

    let entrypoint = java_dir.join("NeoForgeMod.java");
    let mut entry_source = fs::read_to_string(&entrypoint)
        .with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.LegacyDimensionMirrorHandler;\n");
    if !entry_source.contains(&import) {
        let marker = format!("package {package};\n");
        entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    if !entry_source.contains("LegacyDimensionMirrorHandler.register();") {
        let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
        let position = entry_source.find(constructor)
            .context("Could not locate NeoForgeMod constructor for legacy dimension mirror registration")?;
        let insert_at = position + constructor.len();
        entry_source.insert_str(insert_at, "\n        LegacyDimensionMirrorHandler.register();");
    }
    fs::write(&entrypoint, entry_source)?;
    Ok(vec![
        format!("src/main/java/{}/worldgen/LegacyDimensionMirrorHandler.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ])
}

fn java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn generate_handler(package: &str, mod_id: &str, plans: &[LegacyDimensionMirrorPlan]) -> String {
    let mut spec_entries = Vec::new();
    for plan in plans {
        let block_entries = plan.target_blocks.iter().map(|(role, id)| {
            format!("Map.entry({}, {})", java_string(role), java_string(&format!("{mod_id}:{id}")))
        }).collect::<Vec<_>>().join(", ");
        let preserve = plan.preserve_source_blocks.iter().map(|id| {
            java_string(&format!("{mod_id}:{id}"))
        }).collect::<Vec<_>>().join(", ");
        spec_entries.push(format!(
            "Map.entry({}, new MirrorSpec(Map.ofEntries({}), Set.of({})))",
            java_string(&format!("{mod_id}:{}", plan.dimension_slug)),
            block_entries,
            preserve
        ));
    }
    let specs = spec_entries.join(",\n        ");
    format!(r#"package {package}.worldgen;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.IntegerProperty;
import net.minecraft.world.level.block.state.properties.Property;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.ChunkPos;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.ChunkWatchEvent;
import net.minecraft.world.level.levelgen.Heightmap;
import java.util.EnumSet;

import java.util.HashMap;
import java.util.IdentityHashMap;
import java.util.Map;
import java.util.Set;

public final class LegacyDimensionMirrorHandler {{
    private record MirrorSpec(Map<String, String> blocks, Set<String> preserveSourceBlocks) {{}}
    private record SourceRule(
            String path, String fullId, boolean stairs, boolean slabs, boolean glass,
            boolean woodenStairs, boolean woodenSlabs, boolean leaves, boolean logs,
            boolean planks, boolean ice, boolean grass, boolean dirt, boolean brick,
            boolean obsidian, boolean bedrock, boolean moonFlower
    ) {{}}

    private static final Map<String, MirrorSpec> SPECS = Map.ofEntries(
        {specs}
    );
    private LegacyDimensionMirrorHandler() {{}}

    public static void register() {{
        NeoForge.EVENT_BUS.addListener(LegacyDimensionMirrorHandler::onChunkWatch);
    }}

    /**
     * This callback runs after the watched chunk has reached FULL and before its packet is sent.
     * Reuse the LevelChunk carried by the event instead of requesting the same chunk during promotion.
     */
    private static void onChunkWatch(ChunkWatchEvent.Watch event) {{
        ServerLevel level = event.getLevel();
        MirrorSpec spec = SPECS.get(level.dimension().location().toString());
        if (spec == null) return;
        LevelChunk chunk = event.getChunk();

        ChunkPos pos = event.getPos();
        ServerLevel overworld = level.getServer().getLevel(Level.OVERWORLD);
        if (overworld == null) return;
        mirrorChunk(level, overworld, pos, chunk, spec);
    }}

    private static boolean isEntirelyAir(LevelChunk chunk) {{
        for (LevelChunkSection section : chunk.getSections()) {{
            if (section != null && !section.hasOnlyAir()) return false;
        }}
        return true;
    }}

    private static void mirrorChunk(
            ServerLevel level, ServerLevel overworld, ChunkPos pos, LevelChunk chunk, MirrorSpec spec
    ) {{
        // The dimension generator is configured with the same Overworld noise settings. Its non-empty
        // sections are already the matching source terrain, so transform them in place. If a legacy
        // void chunk is encountered, only mirror an Overworld chunk that is already loaded; never
        // force-load one from a watch callback.
        LevelChunk source = isEntirelyAir(chunk)
            ? overworld.getChunkSource().getChunkNow(pos.x, pos.z)
            : chunk;
        if (source == null) return;

        RandomSource random = RandomSource.create(level.getSeed()
            ^ ((long) pos.x * 341873128712L) ^ ((long) pos.z * 132897987541L));
        Map<String, Block> targetBlocks = resolveTargets(spec);
        Map<Block, SourceRule> sourceRules = new IdentityHashMap<>();
        Map<BlockState, BlockState> baseConversions = new HashMap<>();
        BlockPos.MutableBlockPos blockPos = new BlockPos.MutableBlockPos();

        int targetMinSectionY = chunk.getMinBuildHeight() >> 4;
        int sourceMinSectionY = source.getMinBuildHeight() >> 4;
        LevelChunkSection[] targetSections = chunk.getSections();
        LevelChunkSection[] sourceSections = source.getSections();

        for (int targetIndex = 0; targetIndex < targetSections.length; targetIndex++) {{
            LevelChunkSection targetSection = targetSections[targetIndex];
            if (targetSection == null) continue;
            int sectionMinY = (targetMinSectionY + targetIndex) << 4;
            int sourceIndex = targetMinSectionY + targetIndex - sourceMinSectionY;
            if (sourceIndex < 0 || sourceIndex >= sourceSections.length) continue;
            LevelChunkSection sourceSection = sourceSections[sourceIndex];
            if (sourceSection == null || sourceSection.hasOnlyAir()) continue;

            for (int ly = 0; ly < 16; ly++) {{
                int y = sectionMinY + ly;
                for (int lx = 0; lx < 16; lx++) {{
                    for (int lz = 0; lz < 16; lz++) {{
                        BlockState original = sourceSection.getBlockState(lx, ly, lz);
                        if (original.isAir()) continue;
                        BlockState converted;
                        if (original.hasBlockEntity()) {{
                            converted = Blocks.AIR.defaultBlockState();
                            chunk.removeBlockEntity(blockPos.set(pos.getMinBlockX() + lx, y, pos.getMinBlockZ() + lz));
                        }} else {{
                            converted = convert(original, y, random, spec, targetBlocks, sourceRules, baseConversions);
                        }}
                        if (converted != targetSection.getBlockState(lx, ly, lz)) {{
                            targetSection.setBlockState(lx, ly, lz, converted, false);
                        }}
                    }}
                }}
            }}
        }}

        Heightmap.primeHeightmaps(chunk, EnumSet.allOf(Heightmap.Types.class));
        chunk.setUnsaved(true);
    }}

    private static Map<String, Block> resolveTargets(MirrorSpec spec) {{
        Map<String, Block> resolved = new HashMap<>();
        for (Map.Entry<String, String> entry : spec.blocks().entrySet()) {{
            ResourceLocation id = ResourceLocation.parse(entry.getValue());
            resolved.put(entry.getKey(), BuiltInRegistries.BLOCK.getOptional(id).orElse(Blocks.AIR));
        }}
        return resolved;
    }}

    private static SourceRule sourceRule(Block block) {{
        ResourceLocation id = BuiltInRegistries.BLOCK.getKey(block);
        String path = id.getPath();
        BlockState defaults = block.defaultBlockState();
        return new SourceRule(
            path, id.toString(), block instanceof StairBlock, block instanceof SlabBlock,
            path.contains("glass"), defaults.is(BlockTags.WOODEN_STAIRS),
            defaults.is(BlockTags.WOODEN_SLABS),
            path.contains("leaves") && defaults.is(BlockTags.LEAVES),
            path.contains("log") && defaults.is(BlockTags.LOGS),
            path.contains("planks"), path.contains("ice"), path.contains("grass"),
            defaults.is(BlockTags.DIRT), path.contains("brick"), path.contains("obsidian"),
            path.contains("bedrock"), path.endsWith("moon_flower")
        );
    }}

    private static BlockState convert(
            BlockState state, int y, RandomSource random, MirrorSpec spec,
            Map<String, Block> targetBlocks, Map<Block, SourceRule> sourceRules,
            Map<BlockState, BlockState> baseConversions
    ) {{
        SourceRule rule = sourceRules.computeIfAbsent(state.getBlock(), LegacyDimensionMirrorHandler::sourceRule);
        // The original mirror applies its ore rolls after the material mapping,
        // so every solid material can receive ores except preserved special-metadata
        // blocks and bedrock (which returns from its own branch).
        boolean genericSolid = state.isSolid()
            && !spec.preserveSourceBlocks().contains(rule.fullId())
            && !rule.bedrock() && y >= 5;

        // Cache only the deterministic mapping. The height- and position-based
        // bedrock/ore rolls below still run for every block, preserving worldgen.
        BlockState base = baseConversions.computeIfAbsent(
            state, original -> convertBase(original, rule, spec, targetBlocks));

        // The overworld's bedrock now lies below this dimension's 0..255 range, so the floor is laid here the way the
        // 1.12 overworld did: solid at y=0, thinning out over the next four layers.
        boolean floor = y == 0 || (y < 5 && random.nextInt(5) >= y);
        if (state.isSolid() && (rule.bedrock() || floor)) {{
            if (y < 15 && random.nextInt(20) == 0) return target(targetBlocks, "multiversite_murk").defaultBlockState();
            return target(targetBlocks, "murkcore").defaultBlockState();
        }}
        if (genericSolid) {{
            if (y < 25 && random.nextInt(100) == 0) return target(targetBlocks, "darksteel_ore").defaultBlockState();
            if (y < 65 && random.nextInt(150) == 0) return target(targetBlocks, "atomite_ore").defaultBlockState();
        }}
        return base;
    }}

    private static BlockState convertBase(
            BlockState state, SourceRule rule, MirrorSpec spec, Map<String, Block> targetBlocks
    ) {{
        // The legacy handler treated non-full blocks separately: preserve fluids,
        // keep only its special stairs/slabs/glass/flower cases, and otherwise air them.
        if (!state.isSolid()) {{
            if (rule.stairs()) {{
                return mapped(state, target(targetBlocks, rule.woodenStairs() ? "murkplank_stairs" : "murkbrick_stairs"));
            }}
            if (rule.slabs()) {{
                return mapped(state, target(targetBlocks, rule.woodenSlabs() ? "murkplank_half" : "murkbrick_half"));
            }}
            if (rule.glass()) return mapped(state, target(targetBlocks, "murkglass"));
            if (!state.getFluidState().isEmpty()) return state;
            if (rule.moonFlower() && isMature(state)) {{
                return mapped(state, target(targetBlocks, "void_flower"));
            }}
            return Blocks.AIR.defaultBlockState();
        }}

        // ISpecialMurkMeta blocks retain their registered state until a
        // block-specific metadata adapter is available.
        if (spec.preserveSourceBlocks().contains(rule.fullId())) return state;
        if (rule.leaves()) return mapped(state, target(targetBlocks, "leaves_murk"));
        if (rule.logs()) return mapped(state, target(targetBlocks, "logs_murk"));
        if (rule.planks()) return mapped(state, target(targetBlocks, "murkplanks"));
        if (rule.ice()) return mapped(state, target(targetBlocks, "murkice"));
        if (rule.grass()) return mapped(state, target(targetBlocks, "murksoil"));
        if (rule.dirt()) return mapped(state, target(targetBlocks, "murkdirt"));
        if (rule.brick()) return mapped(state, target(targetBlocks, "murkbricks"));
        if (rule.obsidian()) return mapped(state, target(targetBlocks, "igneous_murkstone"));
        if (rule.bedrock()) return target(targetBlocks, "murkcore").defaultBlockState();
        return mapped(state, target(targetBlocks, "murkstone"));
    }}

    private static boolean isMature(BlockState state) {{
        for (Property<?> property : state.getProperties()) {{
            if (property instanceof IntegerProperty age && property.getName().equals("age")) {{
                return state.getValue(age) >= age.getPossibleValues().stream().mapToInt(Integer::intValue).max().orElse(0);
            }}
        }}
        return false;
    }}

    private static Block target(Map<String, Block> targetBlocks, String role) {{
        return targetBlocks.getOrDefault(role, Blocks.AIR);
    }}

    private static BlockState mapped(BlockState source, Block target) {{
        BlockState output = target.defaultBlockState();
        for (Property<?> property : source.getProperties()) {{
            if (output.hasProperty(property)) output = copyProperty(source, output, property);
        }}
        return output;
    }}

    private static <T extends Comparable<T>> BlockState copyProperty(
            BlockState source, BlockState target, Property<T> property
    ) {{
        return target.setValue(property, source.getValue(property));
    }}
}}
"#)
}

pub fn write_mirror_dimension_types(
    resources_root: &Path,
    mod_id: &str,
    dimensions: &[LegacyDimension],
    plans: &[LegacyDimensionMirrorPlan],
) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for plan in plans {
        if !dimensions.iter().any(|dim| dim.slug == plan.dimension_slug) { continue; }
        let relative = format!("data/{mod_id}/dimension_type/{}.json", plan.dimension_slug);
        let path = resources_root.join(&relative);
        if !path.is_file() { continue; }
        let bytes = fs::read(&path)?;
        let mut value: serde_json::Value = serde_json::from_slice(&bytes)
            .with_context(|| format!("parsing {}", path.display()))?;
        value["min_y"] = json!(0);
        value["height"] = json!(256);
        value["logical_height"] = json!(256);
        fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
        written.push(relative);
        // Generate the overworld's terrain natively (same seed, noise settings and biome layout) instead of starting
        // from void: the chunk handler then only converts blocks of each new chunk.
        let dimension_relative = format!("data/{mod_id}/dimension/{}.json", plan.dimension_slug);
        let dimension_path = resources_root.join(&dimension_relative);
        if let Ok(bytes) = fs::read(&dimension_path) {
            let mut dimension_json: serde_json::Value = serde_json::from_slice(&bytes)
                .with_context(|| format!("parsing {}", dimension_path.display()))?;
            let dimension_plan = dimensions.iter()
                .find(|dimension| dimension.slug == plan.dimension_slug)
                .expect("mirror plans are built from the scanned dimension list");
            // Infinite Murk uses Overworld noise for terrain shape, but it must keep its own
            // registered biome (infinitemurk), not silently inherit minecraft:overworld.
            // Preserve an already-emitted custom biome source as a fallback for partial provider scans.
            let biome_id = dimension_plan.biome_slug.as_deref()
                .map(|slug| format!("{mod_id}:{slug}"))
                .or_else(|| dimension_json.pointer("/generator/biome_source/biome")
                    .and_then(serde_json::Value::as_str)
                    .filter(|biome| *biome != "minecraft:the_void")
                    .map(str::to_owned))
                .or_else(|| dimension_json.pointer("/generator/settings/biome")
                    .and_then(serde_json::Value::as_str)
                    .filter(|biome| *biome != "minecraft:the_void")
                    .map(str::to_owned))
                .unwrap_or_else(|| "minecraft:the_void".to_owned());
            dimension_json["generator"] = json!({
                "type": "minecraft:noise",
                "settings": "minecraft:overworld",
                "biome_source": { "type": "minecraft:fixed", "biome": biome_id }
            });
            fs::write(&dimension_path, serde_json::to_vec_pretty(&dimension_json)?)?;
            written.push(dimension_relative);
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn fixture_index() -> CompiledRegistryIndex {
        let mut index = CompiledRegistryIndex::default();
        let roles = [
            ("murksoil", "murksoil"), ("murkdirt", "murkdirt"), ("murkstone", "murkstone"),
            ("murkcore", "murkcore"), ("darksteelOre", "darksteel_ore"), ("atomiteOre", "atomite_ore"),
            ("logsMurk", "logs_murk"), ("leavesMurk", "leaves_murk"), ("murkglass", "murkglass"),
            ("murkplanks", "murkplanks"), ("murkbricks", "murkbricks"),
            ("murkplankStairs", "murkplank_stairs"), ("murkbrickStairs", "murkbrick_stairs"),
            ("murkplankHalf", "murkplank_half"), ("murkbrickHalf", "murkbrick_half"),
            ("murkice", "murkice"), ("igneousMurkstone", "igneous_murkstone"),
            ("multiversiteMurk", "multiversite_murk"), ("voidFlower", "void_flower"),
        ];
        for (field, registry) in roles {
            index.field_registry.insert(format!("xol/lostinfinity/init/BlockInit#{field}"), registry.to_owned());
        }
        index
    }

    #[test]
    fn source_chunk_mirror_pattern_is_detected_and_targets_registered_blocks() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("EventsMurk.java");
        fs::write(&source, r#"
            class EventsMurk {
                void ChunkLoad(ChunkEvent.Load event) {
                    World world = event.getWorld();
                    if (world.provider.getDimension() == DimensionInit.infiniteMurk) {
                        Chunk from = world.getMinecraftServer().getWorld(0).getChunkFromChunkCoords(0, 0);
                        chunk.setBlockState(pos, getBlockToPlace(state, y));
                    }
                }
                IBlockState getBlockToPlace(IBlockState state, int y) {
                    if (y < 25) return BlockInit.darksteelOre.getDefaultState();
                    return BlockInit.murkstone.getDefaultState();
                }
            }
        "#).unwrap();
        let dimensions = vec![LegacyDimension {
            slug: "infinite_murk".into(), provider_class: "WorldProviderInfiniteMurk".into(),
            display_name: "Infinite Murk".into(), has_skylight: false, has_ceiling: true,
            natural: true, fixed_time: None, chunk_generator: Some("ChunkGeneratorInfiniteMurk".into()),
            biome_provider: Some("BiomeProviderInfiniteMurk".into()), biome_slug: Some("infinite_murk".into()),
            void_terrain: true, fixed_placements: Vec::new(),
        }];
        let mut index = fixture_index();
        let plans = scan_legacy_dimension_mirror_plans(&[temp.path().to_path_buf()], &index, &dimensions);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].dimension_slug, "infinite_murk");
        assert_eq!(plans[0].target_blocks["murkstone"], "murkstone");
        assert_eq!(plans[0].target_blocks["darksteel_ore"], "darksteel_ore");
        assert_eq!(plans[0].handler_class, "EventsMurk");
    }

    #[test]
    fn unrelated_chunk_load_events_are_not_mistaken_for_mirroring() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("OtherEvents.java"), r#"
            class OtherEvents {
                void onLoad(ChunkEvent.Load event) { doSomething(); }
            }
        "#).unwrap();
        let plans = scan_legacy_dimension_mirror_plans(&[temp.path().to_path_buf()], &fixture_index(), &[]);
        assert!(plans.is_empty());
    }

    #[test]
    fn generated_handler_mirrors_fully_loaded_chunks_before_client_transmission() {
        let plan = LegacyDimensionMirrorPlan {
            dimension_slug: "infinite_murk".into(), handler_class: "EventsMurk".into(),
            target_blocks: BTreeMap::from([
                ("murkstone".into(), "murkstone".into()),
                ("murksoil".into(), "murksoil".into()),
                ("murkdirt".into(), "murkdirt".into()),
                ("murkcore".into(), "murkcore".into()),
                ("darksteel_ore".into(), "darksteel_ore".into()),
                ("atomite_ore".into(), "atomite_ore".into()),
            ]),
            preserve_source_blocks: BTreeSet::new(),
        };
        let source = generate_handler("com.example", "ported", &[plan]);
        // Terrain is generated natively; only freshly generated chunks are converted, in place, on their sections.
        assert!(source.contains("ChunkWatchEvent.Watch event"));
        assert!(source.contains("event.getChunk()"));
        assert!(source.contains("isEntirelyAir(chunk)"));
        assert!(source.contains("mirrorChunk(level, overworld, pos, chunk, spec)"));
        assert!(source.contains("NeoForge.EVENT_BUS.addListener(LegacyDimensionMirrorHandler::onChunkWatch)"));
        assert!(source.contains("getChunkSource().getChunkNow(pos.x, pos.z)"));
        assert!(!source.contains("ChunkEvent.Load event"));
        assert!(!source.contains("level.getServer().execute"));
        assert!(source.contains("targetSection.setBlockState(lx, ly, lz, converted, false)"));
        assert!(source.contains("LevelChunk source = isEntirelyAir(chunk)"));
        assert!(source.contains("level.getSeed()"));
        assert!(source.contains("resolveTargets(spec)"));
        assert!(source.contains("sourceRules.computeIfAbsent"));
        assert!(source.contains("baseConversions.computeIfAbsent"));
        assert!(source.contains("boolean genericSolid"));
        assert!(source.contains("&& !rule.bedrock()"));
        assert!(source.contains("if (original.isAir()) continue"));
        assert!(source.contains("section.hasOnlyAir()"));
        assert!(source.contains("Heightmap.primeHeightmaps"));
        assert!(source.contains("y < 25 && random.nextInt(100) == 0"));
        assert!(source.contains("y < 65 && random.nextInt(150) == 0"));
        assert!(source.trim_end().ends_with("}"), "generated Java handler must close its class");
    }

    #[test]
    fn mirrored_dimension_keeps_its_registered_biome_when_using_overworld_noise() {
        let temp = tempdir().unwrap();
        let dimension_dir = temp.path().join("data/ported/dimension");
        let type_dir = temp.path().join("data/ported/dimension_type");
        fs::create_dir_all(&dimension_dir).unwrap();
        fs::create_dir_all(&type_dir).unwrap();
        fs::write(type_dir.join("infinite_murk.json"),
            r#"{"min_y":-64,"height":384,"logical_height":384}"#).unwrap();
        fs::write(dimension_dir.join("infinite_murk.json"),
            r#"{"type":"minecraft:overworld","generator":{"type":"minecraft:flat","settings":{"biome":"minecraft:the_void"}}}"#).unwrap();

        let dim = LegacyDimension {
            slug: "infinite_murk".into(), provider_class: "WorldProviderInfiniteMurk".into(),
            display_name: "Infinite Murk".into(), has_skylight: false, has_ceiling: true,
            natural: true, fixed_time: None, chunk_generator: Some("ChunkGeneratorInfiniteMurk".into()),
            biome_provider: Some("BiomeProviderInfiniteMurk".into()),
            biome_slug: Some("infinitemurk".into()), void_terrain: true, fixed_placements: Vec::new(),
        };
        let plan = LegacyDimensionMirrorPlan {
            dimension_slug: "infinite_murk".into(), handler_class: "EventsMurk".into(),
            target_blocks: BTreeMap::new(), preserve_source_blocks: BTreeSet::new(),
        };
        write_mirror_dimension_types(temp.path(), "ported", &[dim], &[plan]).unwrap();

        let value: serde_json::Value = serde_json::from_slice(
            &fs::read(dimension_dir.join("infinite_murk.json")).unwrap()
        ).unwrap();
        assert_eq!(value["generator"]["type"], "minecraft:noise");
        assert_eq!(value["generator"]["settings"], "minecraft:overworld");
        assert_eq!(value["generator"]["biome_source"]["type"], "minecraft:fixed");
        assert_eq!(value["generator"]["biome_source"]["biome"], "ported:infinitemurk");
    }

    #[test]
    fn mirrored_dimensions_use_the_original_256_block_height() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("data/ported/dimension_type/infinite_murk.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"min_y":-64,"height":384,"logical_height":384}"#).unwrap();
        let dim = LegacyDimension {
            slug: "infinite_murk".into(), provider_class: "WorldProviderInfiniteMurk".into(),
            display_name: "Infinite Murk".into(), has_skylight: false, has_ceiling: true,
            natural: true, fixed_time: None, chunk_generator: None, biome_provider: None,
            biome_slug: Some("infinitemurk".into()), void_terrain: true, fixed_placements: Vec::new(),
        };
        let plan = LegacyDimensionMirrorPlan {
            dimension_slug: "infinite_murk".into(), handler_class: "EventsMurk".into(),
            target_blocks: BTreeMap::new(), preserve_source_blocks: BTreeSet::new(),
        };
        write_mirror_dimension_types(temp.path(), "ported", &[dim], &[plan]).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(value["min_y"], 0);
        assert_eq!(value["height"], 256);
        assert_eq!(value["logical_height"], 256);
    }
}
