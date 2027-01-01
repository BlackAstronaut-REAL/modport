//! Source-backed translation of legacy biome.decorate() behavior.
//!
//! The first implementation targets paired biome bands discovered beside a
//! recovered custom octave-noise generator. Block ids are recovered from
//! BlockInit source initializers or compiled field/registry metadata; none of
//! the source mod's registry identifiers are assumed to match the target id.

use anyhow::{Context, Result};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile};
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::worldgen::biomes::LegacyBiome;
use crate::source::forge::common::worldgen::noise::LegacyNoisePlan;

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyBiomeDecorationPlan {
    pub generator_class: String,
    pub threshold_block_x: i32,
    pub west_biome: String,
    pub east_biome: String,
    pub west_blocks: BTreeMap<String, String>,
    pub east_blocks: BTreeMap<String, String>,
}

fn simple(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

fn class_for_biome<'a>(
    index: &'a CompiledRegistryIndex,
    biome: &LegacyBiome,
) -> Option<&'a ClassFile> {
    index.parsed_classes.values().find(|class| {
        class.this_name().is_some_and(|name| simple(name) == biome.class_name)
    }).map(|class| class.as_ref())
}

/// Collect BlockInit fields reachable from the biome's legacy decorate method.
///
/// Decoration logic is commonly split across small helpers (coral generators,
/// spires, plant generators, and template placement helpers). Restricting the
/// scan to the biome class or to a helper with a particular class name silently
/// drops those blocks from the generated feature registry map.
fn block_fields_from_decoration_calls(
    index: &CompiledRegistryIndex,
    biome_class: &ClassFile,
) -> BTreeSet<String> {
    let mut fields = BTreeSet::new();
    let Some(entry_owner) = biome_class.this_name() else { return fields };

    let mut pending = VecDeque::<(String, String, String)>::new();
    for method in biome_class.methods.iter().filter(|method| {
        method.name == "func_180624_a" || method.name == "decorate"
    }) {
        pending.push_back((
            entry_owner.to_owned(),
            method.name.clone(),
            method.descriptor.clone(),
        ));
    }

    // The parsed-class index contains only classes supplied by the import, but
    // a hard cap still protects unusually large mods and recursive call graphs.
    let mut visited = HashSet::<(String, String, String)>::new();
    const MAX_VISITED_METHODS: usize = 8192;

    while let Some((class_name, method_name, descriptor)) = pending.pop_front() {
        if visited.len() >= MAX_VISITED_METHODS {
            break;
        }
        if !visited.insert((class_name.clone(), method_name.clone(), descriptor.clone())) {
            continue;
        }

        let Some(class) = index.parsed_classes.get(&class_name) else { continue };
        let Some(method) = class.methods.iter().find(|candidate| {
            candidate.name == method_name && candidate.descriptor == descriptor
        }) else { continue };
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };

        for instruction in instructions {
            if instruction.operands.len() < 2 {
                continue;
            }
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((owner, name, target_descriptor)) = class.member_reference(cp_index) else {
                continue;
            };

            if matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb4 | 0xb5) {
                if simple(&owner) == "BlockInit" {
                    fields.insert(name);
                }
                continue;
            }

            // Follow calls only into classes actually included in the imported
            // mod. External Minecraft/Forge calls therefore terminate naturally.
            if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                && index.parsed_classes.contains_key(&owner)
            {
                pending.push_back((owner, name, target_descriptor));
            }
        }
    }

    fields
}

fn source_block_id(roots: &[PathBuf], owner: &str, field: &str) -> Option<String> {
    let owner_simple = simple(owner);
    let pattern = format!(
        r#"(?m)\b{}\s*=\s*\(?\s*new\s+[A-Za-z0-9_.$]+\s*\(\s*"([^"]+)""#,
        regex::escape(field)
    );
    let re = crate::parsing::regex_cache::cached_regex(&pattern).ok()?;
    let mut paths = Vec::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("java"))
                && entry.path().file_stem().and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(owner_simple))
            {
                paths.push(entry.into_path());
            }
        }
    }
    paths.sort();
    for path in paths {
        let source = fs::read_to_string(path).ok()?;
        if let Some(id) = re.captures(&source).and_then(|c| c.get(1)) {
            let value = id.as_str().trim();
            if !value.is_empty() {
                return Some(value.to_ascii_lowercase());
            }
        }
    }
    None
}

fn compiled_block_id(index: &CompiledRegistryIndex, owner: &str, field: &str) -> Option<String> {
    let exact = format!("{owner}#{field}");
    let class_name = index.field_classes.get(&exact).or_else(|| {
        index.field_classes.iter()
            .find(|(key, _)| key.ends_with(&format!("#{field}"))
                && key.split('#').next().is_some_and(|o| simple(o) == "BlockInit"))
            .map(|(_, value)| value)
    })?;
    let names = index.registries.get(class_name)?;
    if names.len() == 1 {
        names.iter().next().cloned()
    } else {
        names.iter().find(|name| name.eq_ignore_ascii_case(field)).cloned()
    }
}

fn find_block_init_owner(index: &CompiledRegistryIndex) -> Option<String> {
    if let Some(owner) = index.field_classes.keys().find_map(|key| {
        let (owner, field) = key.rsplit_once('#')?;
        (simple(owner) == "BlockInit" && !field.is_empty()).then(|| owner.to_owned())
    }) {
        return Some(owner);
    }

    // A compiled input may contain callers of BlockInit without including the
    // holder class itself in the selected fixture/source root. Recover its
    // owner from actual constant-pool member references in those callers.
    let mut owners = BTreeSet::new();
    for class in index.parsed_classes.values() {
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            for instruction in instructions {
                if !matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb4 | 0xb5)
                    || instruction.operands.len() < 2
                {
                    continue;
                }
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((owner, _, _)) = class.member_reference(index) {
                    if simple(&owner) == "BlockInit" {
                        owners.insert(owner);
                    }
                }
            }
        }
    }
    owners.into_iter().next()
}

fn blocks_for_biome(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    owner: &str,
    fields: BTreeSet<String>,
    target_mod_id: &str,
) -> BTreeMap<String, String> {
    fields.into_iter().filter_map(|field| {
        let id = source_block_id(roots, owner, &field)
            .or_else(|| compiled_block_id(index, owner, &field))
            .unwrap_or_else(|| field_to_registry_name(&field));
        (!id.is_empty()).then(|| (field, format!("{target_mod_id}:{id}")))
    }).collect()
}

fn field_to_registry_name(field: &str) -> String {
    let mut out = String::new();
    for (i, ch) in field.chars().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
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

pub fn scan_legacy_biome_decorations(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    noise_plans: &[LegacyNoisePlan],
    biomes: &[LegacyBiome],
    target_mod_id: &str,
) -> Vec<LegacyBiomeDecorationPlan> {
    let Some(block_owner) = find_block_init_owner(index) else { return Vec::new() };
    let mut output = Vec::new();
    for noise in noise_plans {
        let Some(west) = biomes.iter().find(|b| b.slug == noise.west.biome_slug) else { continue };
        let Some(east) = biomes.iter().find(|b| b.slug == noise.east.biome_slug) else { continue };
        let (Some(west_class), Some(east_class)) =
            (class_for_biome(index, west), class_for_biome(index, east)) else { continue };
        let west_fields = block_fields_from_decoration_calls(index, west_class);
        let east_fields = block_fields_from_decoration_calls(index, east_class);
        let west_blocks = blocks_for_biome(roots, index, &block_owner, west_fields, target_mod_id);
        let east_blocks = blocks_for_biome(roots, index, &block_owner, east_fields, target_mod_id);
        let has_worldgen_calls = west_class.methods.iter().any(|m| m.name == "func_180624_a" || m.name == "decorate")
            && east_class.methods.iter().any(|m| m.name == "func_180624_a" || m.name == "decorate");
        if !has_worldgen_calls {
            continue;
        }
        output.push(LegacyBiomeDecorationPlan {
            generator_class: noise.generator_class.clone(),
            threshold_block_x: noise.threshold_block_x,
            west_biome: format!("{target_mod_id}:{}", west.slug),
            east_biome: format!("{target_mod_id}:{}", east.slug),
            west_blocks,
            east_blocks,
        });
    }
    output
}

fn java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn block_map_java(plan: &LegacyBiomeDecorationPlan) -> String {
    let mut entries = Vec::new();
    for (side, values) in [("shadow", &plan.west_blocks), ("molten", &plan.east_blocks)] {
        for (field, id) in values {
            entries.push(format!(
                "        BLOCKS.put({}, {});",
                java_string(&format!("{side}_{}", field_to_registry_name(field))),
                java_string(id)
            ));
        }
    }
    if entries.is_empty() {
        return "        BLOCKS.put(\"missing\", \"minecraft:air\");".to_owned();
    }
    entries.join("\n")
}

fn feature_java(package: &str, mod_id: &str, plan: &LegacyBiomeDecorationPlan) -> String {
    let template = r#"package @PACKAGE@.worldgen;

import com.mojang.serialization.Codec;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.LevelAccessor;
import net.minecraft.world.level.ServerLevelAccessor;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.Mirror;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.feature.Feature;
import net.minecraft.world.level.levelgen.feature.FeaturePlaceContext;
import net.minecraft.world.level.levelgen.feature.configurations.NoneFeatureConfiguration;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplate;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.RegisterEvent;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.HashMap;
import java.util.Random;

public final class LegacyBiomeDecorationFeature extends Feature<NoneFeatureConfiguration> {
    private static final String MOD_ID = "@MOD_ID@";
    private static final int BIOME_SPLIT_X = @SPLIT_X@;
    private static final String SHADOW_BIOME = @SHADOW_BIOME@;
    private static final String MOLTEN_BIOME = @MOLTEN_BIOME@;
    private static final Map<String, String> BLOCKS = new HashMap<>();
    static {
@BLOCK_MAP@
    }

    public LegacyBiomeDecorationFeature() {
        super(NoneFeatureConfiguration.CODEC);
    }

    public static void register(IEventBus bus) {
        bus.addListener(LegacyBiomeDecorationFeature::onRegister);
    }

    private static void onRegister(RegisterEvent event) {
        event.register(Registries.FEATURE, helper -> helper.register(
            ResourceLocation.fromNamespaceAndPath(MOD_ID, "legacy_biome_decoration"),
            new LegacyBiomeDecorationFeature()));
    }

    private static BlockState state(String key) {
        String id = BLOCKS.getOrDefault(key, "minecraft:air");
        ResourceLocation location = ResourceLocation.tryParse(id);
        if (location == null) return Blocks.AIR.defaultBlockState();
        return BuiltInRegistries.BLOCK.getOptional(location)
            .map(Block::defaultBlockState)
            .orElse(Blocks.AIR.defaultBlockState());
    }

    private static BlockState metadataState(String key, int metadata) {
        String id = BLOCKS.get(key);
        ResourceLocation location = id == null ? null : ResourceLocation.tryParse(id);
        if (location == null) return Blocks.AIR.defaultBlockState();
        Block block = BuiltInRegistries.BLOCK.getOptional(location).orElse(Blocks.AIR);
        List<BlockState> states = block.getStateDefinition().getPossibleStates();
        if (states.isEmpty()) return block.defaultBlockState();
        return states.get(Math.floorMod(metadata, states.size()));
    }

    private static void set(WorldGenLevel level, BlockPos pos, BlockState state) {
        if (!state.isAir()) level.setBlock(pos, state, 3);
    }

    private static boolean sameBlock(BlockState a, BlockState b) {
        return !b.isAir() && a.is(b.getBlock());
    }

    private static int surfaceY(WorldGenLevel level, int x, int z) {
        return level.getHeight(Heightmap.Types.WORLD_SURFACE_WG, x, z);
    }

    // CoralGenerator checks the biome's topBlock (seasand/heatsand), not
    // the deeper terrainBlock. Keep that predicate distinct from the spire
    // generators, whose source explicitly accepts either block.
    private static boolean validSeaFloor(WorldGenLevel level, BlockPos pos, boolean molten) {
        String side = molten ? "molten_" : "shadow_";
        BlockState below = level.getBlockState(pos.below());
        return below.equals(state(side + (molten ? "heatsand" : "seasand")));
    }

    private static boolean validSpireFloor(WorldGenLevel level, BlockPos pos, boolean molten) {
        String side = molten ? "molten_" : "shadow_";
        BlockState below = level.getBlockState(pos.below());
        return validSeaFloor(level, pos, molten)
            || below.equals(state(side + (molten ? "igneous_seastone" : "seastone")));
    }

    @Override
    public boolean place(FeaturePlaceContext<NoneFeatureConfiguration> context) {
        WorldGenLevel level = context.level();
        BlockPos placedAt = context.origin();
        int chunkX = Math.floorDiv(placedAt.getX(), 16) * 16;
        int chunkZ = Math.floorDiv(placedAt.getZ(), 16) * 16;
        boolean molten = placedAt.getX() >= BIOME_SPLIT_X;
        RandomSource random = context.random();
        // CoralGenerator reads World.rand rather than Biome.decorate's Random.
        // Keep its compatibility stream separate so coral geometry cannot shift
        // the source decorate stream used by the later spire/tower attempts.
        RandomSource coralRandom = RandomSource.create();

        // Biome.decorate(World, Random, BlockPos) starts from the chunk origin.
        generatePlants(level, random, chunkX, chunkZ, molten);
        if (molten) {
            generateMoltenCoral(level, random, coralRandom, chunkX, chunkZ);
            if (random.nextInt(120) == 75) {
                int x = chunkX + random.nextInt(8) + 8;
                int z = chunkZ + random.nextInt(8) + 8;
                generatePearlHouse(level, random, new BlockPos(x, surfaceY(level, x, z), z));
            }
            for (int i = 0; i < 25; i++) {
                int x = chunkX + random.nextInt(8) + 8;
                int z = chunkZ + random.nextInt(8) + 8;
                int y = 30 + random.nextInt(60);
                BlockPos pos = new BlockPos(x, y, z);
                if (sameBlock(level.getBlockState(pos), state("molten_igneous_seastone"))) {
                    set(level, pos, state("molten_igneous_pearl_ore"));
                }
            }
        } else {
            generateShadowCoral(level, random, coralRandom, chunkX, chunkZ);
            if (random.nextInt(25) == 5) {
                int x = chunkX + random.nextInt(8) + 8;
                int z = chunkZ + random.nextInt(8) + 8;
                generateClaySpire(level, random, new BlockPos(x, surfaceY(level, x, z), z));
            }
            if (random.nextInt(280) == 45) {
                int x = chunkX + random.nextInt(8) + 8;
                int z = chunkZ + random.nextInt(8) + 8;
                generateRadionTower(level, coralRandom, new BlockPos(x, surfaceY(level, x, z), z));
            }
        }
        return true;
    }

    private static void generatePlants(WorldGenLevel level, RandomSource random,
            int chunkX, int chunkZ, boolean molten) {
        int runs = 10 + random.nextInt(15);
        String side = molten ? "molten_" : "shadow_";
        for (int k = 0; k < runs; k++) {
            int x = chunkX + random.nextInt(8) + 8;
            int z = chunkZ + random.nextInt(8) + 8;
            BlockPos pos = new BlockPos(x, surfaceY(level, x, z), z);
            if (level.isEmptyBlock(pos.below())) continue;
            int pick = random.nextInt(50);
            if (!molten) {
                if (pick < 5) generateKelp(level, random, pos, false);
                else if (pick < 10) generateWeed(level, random, pos, "wiggleweed", side);
                else if (pick < 25) set(level, pos, state(side + "seabush"));
                else set(level, pos, state(side + "searock"));
            } else {
                if (pick < 5) generateKelp(level, random, pos, true);
                else if (pick < 10) generateWeed(level, random, pos, "smokeweed", side);
                else if (pick < 15) generateWeed(level, random, pos, "heatweed", side);
                else set(level, pos, state(side + "moltrock"));
            }
        }
    }

    private static void generateKelp(WorldGenLevel level, RandomSource random, BlockPos pos, boolean molten) {
        int height = 15 + random.nextInt(20);
        String base = molten ? "molten_emberkelp" : "shadow_kelp";
        String top = molten ? "molten_emberkelp" : "shadow_dense_kelp";
        for (int i = 0; i <= height; i++) {
            BlockState plant = (float)i < (float)height * 0.75F
                ? state(base) : (molten ? metadataState(top, 1) : state(top));
            set(level, pos.offset(0, i, 0), plant);
        }
    }

    private static void generateWeed(WorldGenLevel level, RandomSource random,
            BlockPos pos, String block, String side) {
        int height = block.equals("heatweed") ? 3 + random.nextInt(5) : 7 + random.nextInt(12);
        for (int i = 0; i <= height; i++) {
            set(level, pos.offset(0, i, 0),
                metadataState(side + block, i == height ? 1 : 0));
        }
    }

    private static void generateClaySpire(WorldGenLevel level, RandomSource random, BlockPos pos) {
        if (!validSpireFloor(level, pos, false)) return;
        BlockPos current = pos;
        boolean shiftLast = true;
        int height = 15 + random.nextInt(34);
        for (int y = 0; y < height; y++) {
            for (int x = -1; x <= 1; x++) {
                for (int z = -1; z <= 1; z++) {
                    if (y != height - 1 || x != 0 || z != 0) {
                        set(level, current.offset(x, 0, z),
                            random.nextBoolean() ? state("shadow_seastone") : state("shadow_sea_clay"));
                    }
                }
            }
            if (!shiftLast) {
                current = current.offset(-1 + random.nextInt(3), 1, -1 + random.nextInt(3));
                shiftLast = true;
            } else {
                current = current.above();
                shiftLast = false;
            }
        }
    }

    private static void generatePearlHouse(WorldGenLevel level, RandomSource random, BlockPos pos) {
        if (!validSpireFloor(level, pos, true)) return;
        BlockPos current = pos;
        boolean shiftLast = true;
        int height = 35 + random.nextInt(30);
        for (int y = 0; y <= height; y++) {
            if (y == height) {
                BlockPos templatePos = current.offset(-(2 + random.nextInt(3)), 0,
                    -(2 + random.nextInt(3)));
                placePearlHouse(level, random, templatePos);
            } else {
                for (int x = -1; x <= 1; x++) {
                    for (int z = -1; z <= 1; z++) {
                        set(level, current.offset(x, 0, z), state("molten_igneous_seastone"));
                    }
                }
                if (!shiftLast) {
                    current = current.offset(-1 + random.nextInt(3), 1, -1 + random.nextInt(3));
                    shiftLast = true;
                } else {
                    current = current.above();
                    shiftLast = false;
                }
            }
        }
    }

    private static void placePearlHouse(WorldGenLevel level, RandomSource random, BlockPos pos) {
        if (!(level instanceof ServerLevelAccessor serverLevel)) return;
        ResourceLocation id = ResourceLocation.fromNamespaceAndPath(MOD_ID, "sea/pearl_house");
        // The legacy IStructure helper deliberately resolves templates through
        // the overworld's server-wide TemplateManager, even when decoration is
        // running in another dimension. MinecraftServer exposes the matching
        // shared manager in the target runtime.
        if (serverLevel.getServer() == null) return;
        StructureTemplate template = serverLevel.getServer().getStructureManager().get(id).orElse(null);
        if (template == null) return;
        template.placeInWorld(serverLevel, pos, pos, new StructurePlaceSettings()
            .setMirror(Mirror.NONE)
            .setRotation(Rotation.NONE)
            .setIgnoreEntities(false), random, 3);
    }

    private static void generateShadowCoral(WorldGenLevel level, RandomSource random, RandomSource coralRandom, int chunkX, int chunkZ) {
        int runs = 1 + random.nextInt(4);
        for (int i = 0; i < runs; i++) {
            int x = chunkX + random.nextInt(8) + 8;
            int z = chunkZ + random.nextInt(8) + 8;
            BlockPos pos = new BlockPos(x, surfaceY(level, x, z), z);
            // Legacy genRandomCoral selects from eight values; case 7 is
            // intentionally empty, so keep the one-in-eight no-op.
            int kind = coralRandom.nextInt(8);
            if (kind < 7 && validSeaFloor(level, pos, false)) {
                generateCoralShape(level, coralRandom, pos, false, kind);
            }
        }
    }

    private static void generateMoltenCoral(WorldGenLevel level, RandomSource random, RandomSource coralRandom, int chunkX, int chunkZ) {
        int runs = 1 + random.nextInt(3);
        for (int i = 0; i < runs; i++) {
            int x = chunkX + random.nextInt(8) + 8;
            int z = chunkZ + random.nextInt(8) + 8;
            BlockPos pos = new BlockPos(x, surfaceY(level, x, z), z);
            if (!validSeaFloor(level, pos, true)) continue;
            if (coralRandom.nextInt(4) == 0) generateCoralShape(level, coralRandom, pos, true, coralRandom.nextInt(3));
            else generateCoralShape(level, coralRandom, pos, true, 3 + coralRandom.nextInt(3));
        }
    }

    // CoralGenerator's deterministic funnel and brain variants are ported
    // directly. The graph-based tree/branch/sprout families use unseeded
    // java.util.Random internally in the source mod and remain bounded fallbacks.
    private static void generateCoralShape(WorldGenLevel level, RandomSource random,
            BlockPos origin, boolean molten, int kind) {
        if (!molten && kind == 2) {
            generateFunnelCoral(level, random, origin);
            return;
        }
        if (!molten && kind == 6) {
            generateBrainCoral(level, random, origin);
            return;
        }
        if (kind == 4) {
            generatePlateCoral(level, random, origin, molten ? 6 : 0, molten ? 9 : 15);
            return;
        }
        if (kind == 5) {
            generatePoleCoral(level, random, origin, molten);
            return;
        }
        if (molten && kind == 2) {
            generateBulbCoral(level, random, origin);
            return;
        }
        if ((!molten && kind == 1) || (molten && kind == 3)) {
            generateTubeCoral(level, random, origin, molten);
            return;
        }
        if (molten && kind == 1) {
            generateFlatTopCoral(level, random, origin);
            return;
        }
        String side = molten ? "molten_" : "shadow_";
        String outerKey = side + (molten ? "rough_coral" : "dark_rough_coral");
        String innerKey = side + (molten ? "super_rough_coral" : "rough_coral");
        int color = molten ? 6 + random.nextInt(4) : random.nextInt(16);
        BlockState outer = metadataState(outerKey, color);
        BlockState inner = metadataState(innerKey, color);
        boolean sourceUsesUnseededShapeRandom = (!molten && (kind == 0 || kind == 3))
            || (molten && (kind == 0 || kind == 2));
        RandomSource shapeRandom = sourceUsesUnseededShapeRandom ? RandomSource.create() : random;
        int height = 5 + shapeRandom.nextInt(13);
        if (kind == 0 || kind == 5) {
            for (int y = 0; y < height; y++) {
                set(level, origin.above(y), inner);
                if (y > height / 2 && shapeRandom.nextInt(3) == 0) {
                    int dx = shapeRandom.nextBoolean() ? 1 : -1;
                    int dz = dx == 0 ? 1 : 0;
                    for (int n = 1; n <= 3; n++) set(level, origin.offset(dx * n, y, dz * n), outer);
                }
            }
        } else if (kind == 1 || kind == 2) {
            int radius = 2;
            for (int y = 0; y < height; y++) {
                if (y % 4 == 0) radius++;
                for (int dx = -radius; dx <= radius; dx++) {
                    for (int dz = -radius; dz <= radius; dz++) {
                        if (dx * dx + dz * dz <= radius * radius) {
                            set(level, origin.offset(dx, y, dz), y == height - 1 ? outer : inner);
                        }
                    }
                }
            }
        } else if (kind == 3) {
            BlockPos cursor = origin;
            for (int y = 0; y < height; y++) {
                set(level, cursor, inner);
                if (y % 2 == 1) cursor = cursor.offset(shapeRandom.nextInt(3) - 1, 1, random.nextInt(3) - 1);
                else cursor = cursor.above();
            }
        } else if (kind == 4) {
            for (int y = 0; y < height; y += 3) {
                int radius = 2 + y / 5;
                for (int dx = -radius; dx <= radius; dx++) for (int dz = -radius; dz <= radius; dz++) {
                    if (dx * dx + dz * dz <= radius * radius) set(level, origin.offset(dx, y, dz), outer);
                }
            }
        } else {
            for (int dx = -2; dx <= 2; dx++) for (int dy = -2; dy <= 2; dy++) for (int dz = -2; dz <= 2; dz++) {
                if (dx * dx + dy * dy + dz * dz <= 6) set(level, origin.offset(dx, dy + 3, dz), outer);
            }
        }
    }

    private static void generateFunnelCoral(WorldGenLevel level, RandomSource random, BlockPos origin) {
        if (!validSeaFloor(level, origin, false)) return;
        BlockState coral = metadataState("shadow_rough_coral", 9 + random.nextInt(4));
        int height = 10 + random.nextInt(16);
        int radius = 0;
        for (int y = 0; y < height; y++) {
            if (y > height - 2) radius += 3;
            else if (y % 5 == 4) radius++;
            for (int x = -radius; x <= radius; x++) {
                for (int z = -radius; z <= radius; z++) {
                    int distance = x * x + z * z;
                    if (distance > radius * radius) continue;
                    if (y == height - 1 && distance < radius * radius - radius) {
                        if (random.nextInt(2) == 1) set(level, origin.offset(x, y + 1, z), coral);
                    }
                    set(level, origin.offset(x, y, z), coral);
                }
            }
        }
    }

    private static void generateBrainCoral(WorldGenLevel level, RandomSource random, BlockPos origin) {
        if (!validSeaFloor(level, origin, false)) return;
        int first = random.nextInt(16);
        int second = Math.floorMod(first - 1 + random.nextInt(3), 16);
        BlockState brainA = metadataState("shadow_patterned_smooth_coral", first);
        BlockState brainB = metadataState("shadow_patterned_smooth_coral", second);
        int radius = 4 + random.nextInt(5);
        int verticalRadius = Math.round((float)radius / 1.5F);
        for (int x = -radius; x <= radius; x++) {
            for (int z = -radius; z <= radius; z++) {
                for (int y = -verticalRadius; y <= verticalRadius; y++) {
                    int distance = x * x + Math.round((float)(y * y) * 2.25F) + z * z - radius * radius;
                    if (distance <= 0) {
                        set(level, origin.offset(x, y, z), random.nextBoolean() ? brainA : brainB);
                    }
                }
            }
        }
    }

    private static void generatePlateCoral(WorldGenLevel level, RandomSource random,
            BlockPos origin, int minVariant, int maxVariant) {
        int variant = minVariant + random.nextInt(maxVariant - minVariant + 1);
        String side = maxVariant == 9 ? "molten_" : "shadow_";
        BlockState plate = metadataState(side + "smooth_coral", variant);
        BlockState inner = metadataState(side + "light_smooth_coral", variant);
        generatePlateCoralWithStates(level, random, origin, plate, inner, 0);
    }

    private static void generatePlateCoralWithStates(WorldGenLevel level, RandomSource random,
            BlockPos origin, BlockState plate, BlockState inner, int depth) {
        int radius = 3 + random.nextInt(8);
        for (int x = -radius; x <= radius; x++) {
            for (int z = -radius; z <= radius; z++) {
                double distance = Math.sqrt((double)(x * x + z * z));
                if (distance > (double)(radius + 1)) continue;
                int y = (int)((double)origin.getY()
                    + (double)radius / 5.2D * Math.cos(distance * Math.PI / (double)radius + Math.PI));
                set(level, new BlockPos(origin.getX() + x, y, origin.getZ() + z),
                    distance <= (double)radius * 0.85D ? inner : plate);
            }
        }
        if (depth < 16 && random.nextBoolean()) {
            BlockPos child = origin.offset(random.nextInt(5) - 2, 2, random.nextInt(5) - 2);
            generatePlateCoralWithStates(level, random, child, plate, inner, depth + 1);
        }
    }

    private static void generateTubeCoral(WorldGenLevel level, RandomSource random,
            BlockPos origin, boolean molten) {
        String side = molten ? "molten_" : "shadow_";
        int variant = molten ? 6 + random.nextInt(4) : random.nextInt(16);
        BlockState outer = metadataState(side + "dark_rough_coral", variant);
        BlockState inner = metadataState(side + "smooth_coral", variant);
        int radius = 4 + random.nextInt(5);
        List<int[]> outerRing = new ArrayList<>();
        List<int[]> innerRing = new ArrayList<>();
        for (int x = -2; x <= 2; x++) {
            for (int z = -2; z <= 2; z++) {
                int distance = x * x + z * z;
                if (distance >= 2 && distance <= 5) outerRing.add(new int[] {x, z});
                else if (distance > 0 && distance < 2) innerRing.add(new int[] {x, z});
            }
        }
        List<BlockPos> starts = new ArrayList<>();
        starts.add(origin);
        placeTubeCoral(level, random, origin, 6 + random.nextInt(19), outer, inner,
            outerRing, innerRing, false);
        for (int x = -radius; x <= radius; x++) {
            for (int z = -radius; z <= radius; z++) {
                BlockPos candidate = origin.offset(x, 0, z);
                if (!level.getBlockState(candidate.below()).equals(state(side + (molten ? "heatsand" : "seasand")))) continue;
                boolean tooClose = false;
                for (BlockPos start : starts) {
                    double dx = (double)candidate.getX() - (double)start.getX();
                    double dz = (double)candidate.getZ() - (double)start.getZ();
                    if (dx * dx + dz * dz < 25.0D) { tooClose = true; break; }
                }
                if (tooClose || random.nextInt(4) != 0) continue;
                starts.add(candidate);
                placeTubeCoral(level, random, candidate, 6 + random.nextInt(19),
                    outer, inner, outerRing, innerRing, true);
            }
        }
    }

    private static void placeTubeCoral(WorldGenLevel level, RandomSource random,
            BlockPos origin, int height, BlockState outer, BlockState inner,
            List<int[]> outerRing, List<int[]> innerRing, boolean avoidSameOffset) {
        int[][] base = {
            {0,-1,1},{1,-1,1},{-1,-1,1},{0,-1,-1},{1,-1,0},
            {1,-1,-1},{-1,-1,0},{-1,-1,-1},{0,-1,0},
            {0,-2,1},{1,-2,0},{0,-2,-1},{-1,-2,0},{0,-2,0}
        };
        for (int[] p : base) set(level, origin.offset(p[0], p[1], p[2]), outer);
        int offsetX = 0, offsetZ = 0, previousX = 0, previousZ = 0;
        for (int y = 0; y < height; y++) {
            if (y % 5 == 2) {
                while (isCoralZigZag(previousX, previousZ, offsetX, offsetZ)
                        || (avoidSameOffset && previousX == offsetX && previousZ == offsetZ)) {
                    offsetX = random.nextInt(3) - 1;
                    offsetZ = random.nextInt(3) - 1;
                }
                previousX = offsetX;
                previousZ = offsetZ;
            }
            if (y < height - 1) {
                for (int[] p : innerRing) set(level, origin.offset(offsetX + p[0], y, offsetZ + p[1]), inner);
            }
            for (int[] p : outerRing) set(level, origin.offset(offsetX + p[0], y, offsetZ + p[1]), outer);
        }
    }

    private static boolean isCoralZigZag(int firstX, int firstZ, int secondX, int secondZ) {
        return Math.abs(firstX - secondX) + Math.abs(firstZ - secondZ) != 1
            || (firstX != secondX && secondZ != firstZ);
    }

    private static void generatePoleCoral(WorldGenLevel level, RandomSource random,
            BlockPos origin, boolean molten) {
        int variant = molten ? 6 + random.nextInt(4) : random.nextInt(16);
        int topVariant = molten ? variant : Math.floorMod(variant - 1 + random.nextInt(3), 16);
        BlockState pole = metadataState(molten ? "molten_super_rough_coral" : "shadow_super_rough_coral", variant);
        BlockState top = metadataState(molten ? "molten_rough_coral" : "shadow_rough_coral", topVariant);
        RandomSource shapeRandom = RandomSource.create();
        int height = 3 + shapeRandom.nextInt(13);
        int radius = 4 + shapeRandom.nextInt(5);
        List<BlockPos> starts = new ArrayList<>();
        starts.add(origin);
        for (int y = 0; y < height; y++) set(level, origin.above(y), y == height - 1 ? top : pole);
        for (int x = -radius; x <= radius; x++) {
            for (int z = -radius; z <= radius; z++) {
                BlockPos candidate = origin.offset(x, 0, z);
                if (!level.getBlockState(candidate.below()).equals(state(molten ? "molten_heatsand" : "shadow_seasand"))) continue;
                boolean tooClose = false;
                for (BlockPos start : starts) {
                    double dx = (double)candidate.getX() - (double)start.getX();
                    double dy = (double)candidate.getY() - (double)start.getY();
                    double dz = (double)candidate.getZ() - (double)start.getZ();
                    if (dx * dx + dy * dy + dz * dz < 4.0D) { tooClose = true; break; }
                }
                if (tooClose || shapeRandom.nextInt(4) != 0) continue;
                starts.add(candidate);
                int branchHeight = 3 + shapeRandom.nextInt(13);
                for (int y = 0; y < branchHeight; y++) {
                    set(level, candidate.above(y), y == branchHeight - 1 ? top : pole);
                }
            }
        }
    }

    private static void generateFlatTopCoral(WorldGenLevel level, RandomSource random, BlockPos origin) {
        if (!validSeaFloor(level, origin, true)) return;
        int variant = 6 + random.nextInt(4);
        BlockState stem = metadataState("molten_dark_rough_coral", variant);
        BlockState cap = metadataState("molten_rough_coral", variant);
        RandomSource shapeRandom = RandomSource.create();
        int stemRadius = 2;
        int stemHeight = 4;
        for (int x = -stemRadius - 1; x <= stemRadius + 1; x++) {
            for (int y = 0; y < stemHeight; y++) {
                for (int z = -stemRadius - 1; z <= stemRadius + 1; z++) {
                    int distance = x * x + z * z;
                    if ((y != 0 && y != stemHeight - 1 && distance <= stemRadius * stemRadius)
                            || ((y == 0 || y == stemHeight - 1)
                                && distance <= (stemRadius + 1) * (stemRadius + 1))) {
                        set(level, origin.offset(x, y, z), stem);
                    }
                }
            }
        }
        int radius = 8 + shapeRandom.nextInt(8);
        for (int x = -15; x <= 15; x++) {
            for (int z = -15; z <= 15; z++) {
                int distance = x * x + z * z;
                int yOffset = distance > radius * radius / 3 ? 2
                    : distance > radius * radius / 8 ? 1 : 0;
                int edge = radius * radius - radius - 2;
                if (distance < edge) {
                    set(level, origin.offset(x, stemHeight + yOffset, z), stem);
                } else if (distance <= radius * radius && distance >= edge
                        && shapeRandom.nextBoolean()) {
                    set(level, origin.offset(x, stemHeight + yOffset, z), cap);
                }
            }
        }
    }

    private static void generateBulbCoral(WorldGenLevel level, RandomSource random, BlockPos origin) {
        if (!validSeaFloor(level, origin, true)) return;
        int variant = 6 + random.nextInt(4);
        BlockState stem = metadataState("molten_smooth_coral", variant);
        BlockState bulb = metadataState("molten_patterned_smooth_coral", variant);
        Random candidateRandom = new Random();

        for (int x = -10; x <= 10; x++) {
            for (int z = -10; z <= 10; z++) {
                if (x * x + z * z > 100 || candidateRandom.nextInt(25) != 0) continue;
                BlockPos candidate = origin.offset(x, 0, z);
                if (!validSeaFloor(level, candidate, true)) continue;

                // GenBulb uses a fresh java.util.Random for each individual
                // stalk, matching the source helper's unseeded shape stream.
                Random bulbRandom = new Random();
                int height = 6 + bulbRandom.nextInt(5);
                int offsetX = 0;
                int offsetZ = 0;
                for (int y = 0; y < height; y++) {
                    switch (bulbRandom.nextInt(6)) {
                        case 0 -> offsetX++;
                        case 1 -> offsetX--;
                        case 2 -> offsetZ++;
                        case 3 -> { offsetX++; offsetZ--; }
                        default -> { }
                    }
                    for (int dx = -1; dx <= 1; dx++) {
                        for (int dz = -1; dz <= 1; dz++) {
                            set(level, candidate.offset(offsetX + dx, y, offsetZ + dz), stem);
                        }
                    }
                }

                for (int dx = -3; dx <= 3; dx++) {
                    for (int dy = -1; dy <= 3; dy++) {
                        for (int dz = -3; dz <= 3; dz++) {
                            if (dx * dx + dy * dy + dz * dz < 6) {
                                set(level, candidate.offset(offsetX + dx, height + dy + 1, offsetZ + dz), bulb);
                            }
                        }
                    }
                }
            }
        }
    }

    private static void generateRadionTower(WorldGenLevel level, RandomSource random, BlockPos pos) {
        int towerHeight = 30;
        int radius = 7;
        int wallHeight = 7;
        int pillarHeight = 7;
        for (int j = 0; j < towerHeight; j++) {
            for (int i = -2; i <= 2; i++) {
                for (int k = -2; k <= 2; k++) {
                    if (Math.abs(i) != 2 || Math.abs(k) != 2) {
                        if (Math.abs(i) != 2 && Math.abs(k) != 2) {
                            set(level, pos.offset(i, j, k), state("shadow_seastone"));
                        } else if (random.nextInt(6) == 0) {
                            set(level, pos.offset(i, j, k), state("shadow_seastone"));
                        }
                    }
                }
            }
        }
        for (int i = -radius; i <= radius; i++) {
            for (int k = -radius; k <= radius; k++) {
                int distance = i * i + k * k;
                if (distance > radius * radius) continue;
                if (distance >= (radius - 1) * (radius - 1)) {
                    for (int j = 1; j <= wallHeight; j++) {
                        set(level, pos.offset(i, towerHeight + j, k), state("shadow_seastone"));
                    }
                } else if (distance >= (radius - 2) * (radius - 2)) {
                    for (int j = 1; j <= wallHeight; j++) {
                        set(level, pos.offset(i, towerHeight + j, k),
                            random.nextInt(4) == 0 ? state("shadow_radion_ore") : state("shadow_seastone"));
                    }
                } else if (i == 0 && k == 0) {
                    for (int j = 1; j <= pillarHeight; j++) {
                        set(level, pos.offset(i, towerHeight + j, k), state("shadow_radion_pillar"));
                    }
                }
                set(level, pos.offset(i, towerHeight, k), state("shadow_seastone"));
            }
        }
    }}
"#;
    template
        .replace("@PACKAGE@", package)
        .replace("@MOD_ID@", mod_id)
        .replace("@SPLIT_X@", &plan.threshold_block_x.to_string())
        .replace("@SHADOW_BIOME@", &java_string(&plan.west_biome))
        .replace("@MOLTEN_BIOME@", &java_string(&plan.east_biome))
        .replace("@BLOCK_MAP@", &block_map_java(plan))
}

pub fn write_legacy_biome_decoration(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    plans: &[LegacyBiomeDecorationPlan],
) -> Result<Vec<String>> {
    let Some(plan) = plans.first() else { return Ok(Vec::new()) };
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let worldgen_dir = java_root.join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    let java_path = worldgen_dir.join("LegacyBiomeDecorationFeature.java");
    fs::write(&java_path, feature_java(package, mod_id, plan))
        .with_context(|| format!("writing {}", java_path.display()))?;

    let entrypoint = java_root.join("NeoForgeMod.java");
    let mut entry_source = fs::read_to_string(&entrypoint)
        .with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.LegacyBiomeDecorationFeature;\n");
    if !entry_source.contains(&import) {
        let marker = format!("package {package};\n");
        entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry_source.contains("LegacyBiomeDecorationFeature.register(modEventBus);") {
        if !entry_source.contains(constructor) {
            anyhow::bail!("NeoForgeMod constructor marker was not found; cannot register legacy biome decoration feature safely");
        }
        entry_source = entry_source.replacen(
            constructor,
            &format!("{constructor}\n        LegacyBiomeDecorationFeature.register(modEventBus);"),
            1,
        );
    }
    fs::write(&entrypoint, entry_source)?;

    let mut written = vec![
        format!("src/main/java/{}/worldgen/LegacyBiomeDecorationFeature.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ];
    let feature_id = format!("{mod_id}:legacy_biome_decoration");
    let configured = json!({
        "type": feature_id,
        "config": {}
    });
    let placed = json!({
        "feature": feature_id,
        "placement": [
            { "type": "minecraft:count", "count": 1 },
            { "type": "minecraft:biome" }
        ]
    });
    let modifier = json!({
        "type": "neoforge:add_features",
        "biomes": [plan.west_biome, plan.east_biome],
        "features": feature_id,
        "step": "vegetal_decoration"
    });
    for (relative, value) in [
        (format!("data/{mod_id}/worldgen/configured_feature/legacy_biome_decoration.json"), configured),
        (format!("data/{mod_id}/worldgen/placed_feature/legacy_biome_decoration.json"), placed),
        (format!("data/{mod_id}/neoforge/biome_modifier/legacy_biome_decoration.json"), modifier),
    ] {
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        written.push(relative);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_shadow_sea_and_molten_sea_decoration_from_compiled_biomes() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost_infinity_shadow_sea");
        let compiled = fixture.join("compiled");
        let roots = vec![compiled.clone(), fixture.join("decompiled")];
        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&[compiled]).unwrap();
        let biomes = crate::source::forge::common::worldgen::biomes::scan_legacy_biomes(&index);
        let west = biomes.iter().find(|biome| biome.class_name == "BiomeShadowSea").unwrap();
        let east = biomes.iter().find(|biome| biome.class_name == "BiomeMoltenSea").unwrap();
        let band = |biome: &LegacyBiome| crate::source::forge::common::worldgen::noise::LegacyNoiseBand {
            biome_slug: biome.slug.clone(),
            biome_id: format!("lostinfinity:{}", biome.slug),
            terrain_block: "lostinfinity:seastone".to_owned(),
            top_block: "lostinfinity:seasand".to_owned(),
            filler_block: "lostinfinity:sandy_seastone".to_owned(),
        };
        let noise = LegacyNoisePlan {
            generator_class: "ChunkGeneratorShadowSea".to_owned(),
            west: band(west),
            east: band(east),
            threshold_block_x: 1600,
            base_height: 68,
            height_amplitude: 30.0,
            noise_scale: 80,
            sea_level: 0,
            min_y: 0,
            world_height: 256,
            coordinate_scale: 684.412,
            main_noise_scale_y: 350.0,
            main_noise_scale_z: 30.0,
            depth_noise_scale_x: 200.0,
            depth_noise_scale_z: 200.0,
            base_size: 8.5,
            lower_limit_scale: 512.0,
            upper_limit_scale: 512.0,
            biome_base_height: 0.1,
            biome_height_variation: 0.2,
        };
        let plans = scan_legacy_biome_decorations(
            &roots, &index, &[noise], &biomes, "lostinfinity"
        );
        assert_eq!(plans.len(), 1);
        assert!(plans[0].west_blocks.contains_key("seastone"));
        // These coral/radion blocks are referenced only by CoralGenerator,
        // reached through biome.decorate() calls, not by the biome class.
        assert!(plans[0].west_blocks.contains_key("roughCoral"));
        assert!(plans[0].west_blocks.contains_key("darkRoughCoral"));
        assert!(plans[0].west_blocks.contains_key("superRoughCoral"));
        assert!(plans[0].west_blocks.contains_key("radionOre"));
        assert!(plans[0].west_blocks.contains_key("radionPillar"));
        assert!(plans[0].west_blocks.contains_key("seaClay"));
        assert!(plans[0].west_blocks.contains_key("denseKelp"));
        assert!(plans[0].east_blocks.contains_key("igneousSeastone"));
        assert!(plans[0].east_blocks.contains_key("igneousPearlOre"));
        assert!(plans[0].east_blocks.contains_key("emberkelp"));
    }

    #[test]
    fn coral_and_spire_floor_predicates_match_legacy_biome_contracts() {
        let source = feature_java("com.example.demo", "demo", &LegacyBiomeDecorationPlan {
            generator_class: "ChunkGeneratorShadowSea".to_owned(),
            threshold_block_x: 1600,
            west_biome: "demo:shadowsea".to_owned(),
            east_biome: "demo:moltensea".to_owned(),
            west_blocks: BTreeMap::new(),
            east_blocks: BTreeMap::new(),
        });
        assert!(source.contains(r#"return below.equals(state(side + (molten ? "heatsand" : "seasand"))); "#.trim_end()));
        assert!(source.contains("private static boolean validSpireFloor"));
        assert!(source.contains("if (!validSpireFloor(level, pos, false)) return;"));
        assert!(source.contains("if (!validSpireFloor(level, pos, true)) return;"));
        assert!(source.contains("RandomSource coralRandom = RandomSource.create();"));
        assert!(source.contains("int kind = coralRandom.nextInt(8);"));
        assert!(source.contains("generateCoralShape(level, coralRandom, pos, false, kind);"));
        assert!(source.contains("if (coralRandom.nextInt(4) == 0)"));
        assert!(source.contains("generateRadionTower(level, coralRandom, new BlockPos"));
        assert!(source.contains("serverLevel.getServer().getStructureManager().get(id).orElse(null)"));
        assert!(source.contains(".setMirror(Mirror.NONE)"));
        assert!(source.contains(".setIgnoreEntities(false)"));
        assert!(!source.contains("serverLevel.getLevel().getStructureManager()"));
        assert!(source.contains("private static void generateFunnelCoral"));
        assert!(source.contains("private static void generateBrainCoral"));
        assert!(source.contains("private static void generatePlateCoralWithStates"));
        assert!(source.contains("private static void generatePoleCoral"));
        assert!(source.contains("private static void generateTubeCoral"));
        assert!(source.contains("private static boolean isCoralZigZag"));
        assert!(source.contains("private static void generateFlatTopCoral"));
        assert!(source.contains("private static void generateBulbCoral"));
        assert!(source.contains("int height = 6 + bulbRandom.nextInt(5);"));
        assert!(source.contains("candidateRandom.nextInt(25) != 0"));
        assert!(source.contains("int radius = 8 + shapeRandom.nextInt(8);"));
        assert!(source.contains("distance <= (double)radius * 0.85D ? inner : plate"));
        assert!(source.contains("int height = 10 + random.nextInt(16);"));
        assert!(source.contains("int distance = x * x + Math.round((float)(y * y) * 2.25F) + z * z - radius * radius;"));
        assert!(source.contains("if (kind < 7 && validSeaFloor(level, pos, false))"));
        assert!(source.contains("if (!validSeaFloor(level, pos, true)) continue;"));
    }

    #[test]
    fn source_registry_name_fallback_is_normalized() {
        assert_eq!(field_to_registry_name("denseKelp"), "dense_kelp");
        assert_eq!(field_to_registry_name("igneousPearlOre"), "igneous_pearl_ore");
    }
}
