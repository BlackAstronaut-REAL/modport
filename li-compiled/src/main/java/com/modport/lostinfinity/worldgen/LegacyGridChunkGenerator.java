package com.modport.lostinfinity.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Vec3i;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.LevelHeightAccessor;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.NoiseColumn;
import net.minecraft.world.level.biome.BiomeGenerationSettings;
import net.minecraft.world.level.biome.BiomeSource;
import net.minecraft.world.level.biome.BiomeManager;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.levelgen.GenerationStep;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.RandomState;
import net.minecraft.world.level.levelgen.blending.Blender;
import net.minecraft.world.level.StructureManager;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplate;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplateManager;
import net.minecraft.server.level.WorldGenRegion;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.RegisterEvent;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;

public final class LegacyGridChunkGenerator extends ChunkGenerator {
    public record PlacementSpec(List<String> templates, int yOffset, int xOffsetMax, int zOffsetMax, int rotation) {
        static final Codec<PlacementSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.listOf().fieldOf("templates").forGetter(PlacementSpec::templates),
            Codec.INT.optionalFieldOf("y_offset", 0).forGetter(PlacementSpec::yOffset),
            Codec.INT.optionalFieldOf("x_offset_max", 0).forGetter(PlacementSpec::xOffsetMax),
            Codec.INT.optionalFieldOf("z_offset_max", 0).forGetter(PlacementSpec::zOffsetMax),
            Codec.INT.optionalFieldOf("rotation", -99).forGetter(PlacementSpec::rotation)
        ).apply(instance, PlacementSpec::new));
    }

    public record CellSpec(List<List<PlacementSpec>> alternatives) {
        static final Codec<CellSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            PlacementSpec.CODEC.listOf().listOf().fieldOf("alternatives").forGetter(CellSpec::alternatives)
        ).apply(instance, CellSpec::new));
    }

    public static final MapCodec<LegacyGridChunkGenerator> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
        BiomeSource.CODEC.fieldOf("biome_source").forGetter(LegacyGridChunkGenerator::getBiomeSource),
        Codec.STRING.fieldOf("grid").forGetter(generator -> generator.gridResource),
        Codec.INT.fieldOf("row_offset").forGetter(generator -> generator.rowOffset),
        Codec.INT.fieldOf("column_offset").forGetter(generator -> generator.columnOffset),
        Codec.INT.fieldOf("base_y").forGetter(generator -> generator.baseY),
        Codec.INT.fieldOf("chunk_center_offset").forGetter(generator -> generator.chunkCenterOffset),
        Codec.unboundedMap(Codec.STRING, CellSpec.CODEC).fieldOf("pieces").forGetter(generator -> generator.pieces)
    ).apply(instance, LegacyGridChunkGenerator::new));

    private final String gridResource;
    private final int rowOffset;
    private final int columnOffset;
    private final int baseY;
    private final int chunkCenterOffset;
    private final Map<String, CellSpec> pieces;
    private volatile List<String[]> cachedGrid;

    public LegacyGridChunkGenerator(BiomeSource biomeSource, String gridResource, int rowOffset,
            int columnOffset, int baseY, int chunkCenterOffset, Map<String, CellSpec> pieces) {
        super(biomeSource, biome -> BiomeGenerationSettings.EMPTY);
        this.gridResource = gridResource;
        this.rowOffset = rowOffset;
        this.columnOffset = columnOffset;
        this.baseY = baseY;
        this.chunkCenterOffset = chunkCenterOffset;
        this.pieces = Map.copyOf(pieces);
    }

    public static void register(IEventBus modEventBus) {
        modEventBus.addListener(LegacyGridChunkGenerator::onRegister);
    }

    private static void onRegister(RegisterEvent event) {
        event.register(Registries.CHUNK_GENERATOR, helper -> helper.register(
            ResourceLocation.fromNamespaceAndPath("lostinfinity", "legacy_grid"), CODEC));
    }

    @Override
    protected MapCodec<? extends ChunkGenerator> codec() {
        return CODEC;
    }

    @Override
    public CompletableFuture<ChunkAccess> fillFromNoise(Blender blender, RandomState randomState,
            StructureManager structureManager, ChunkAccess chunk) {
        return CompletableFuture.completedFuture(chunk);
    }

    @Override
    public void buildSurface(WorldGenRegion level, StructureManager structureManager,
            RandomState random, ChunkAccess chunk) {}

    @Override
    public void applyCarvers(WorldGenRegion level, long seed, RandomState random,
            BiomeManager biomeManager, StructureManager structureManager, ChunkAccess chunk,
            GenerationStep.Carving step) {}

    @Override
    public void spawnOriginalMobs(WorldGenRegion level) {}

    @Override
    public int getGenDepth() { return 384; }

    @Override
    public int getMinY() { return -64; }

    @Override
    public int getSeaLevel() { return 0; }

    @Override
    public int getBaseHeight(int x, int z, Heightmap.Types type, LevelHeightAccessor level, RandomState random) {
        return level.getMinBuildHeight();
    }

    @Override
    public NoiseColumn getBaseColumn(int x, int z, LevelHeightAccessor height, RandomState random) {
        BlockState[] states = new BlockState[height.getHeight()];
        java.util.Arrays.fill(states, Blocks.AIR.defaultBlockState());
        return new NoiseColumn(height.getMinBuildHeight(), states);
    }

    @Override
    public void addDebugScreenInfo(List<String> info, RandomState random, BlockPos pos) {
        info.add("Legacy grid resource: " + this.gridResource);
        info.add("Recovered grid piece mappings: " + this.pieces.size());
    }

    @Override
    public void applyBiomeDecoration(WorldGenLevel level, ChunkAccess chunk, StructureManager structureManager) {
        ChunkPos chunkPos = chunk.getPos();
        String cell = this.cellAt(chunkPos.x, chunkPos.z);
        if (cell == null || cell.isBlank()) return;
        String[] fields = cell.trim().split(":", -1);
        if (fields.length == 0) return;
        CellSpec cellSpec = this.pieces.get(fields[0].trim());
        if (cellSpec == null || cellSpec.alternatives().isEmpty()) return;

        long seed = level.getLevel().getSeed()
            ^ ((long)chunkPos.x * 341873128712L)
            ^ ((long)chunkPos.z * 132897987541L);
        RandomSource random = RandomSource.create(seed);
        int cellRotation = parseInt(fields, 1, 0);
        int cellYOffset = parseInt(fields, 2, 0);
        List<PlacementSpec> alternative = cellSpec.alternatives().get(random.nextInt(cellSpec.alternatives().size()));
        StructureTemplateManager manager = level.getLevel().getStructureManager();

        for (PlacementSpec placement : alternative) {
            if (placement.templates().isEmpty()) continue;
            String templateName = placement.templates().get(random.nextInt(placement.templates().size()));
            ResourceLocation templateId = ResourceLocation.tryParse(templateName);
            if (templateId == null) continue;
            Optional<StructureTemplate> templateOptional = manager.get(templateId);
            if (templateOptional.isEmpty()) continue;
            StructureTemplate template = templateOptional.get();

            int rotationCode = placement.rotation() == -99 ? cellRotation : placement.rotation();
            Rotation rotation = rotationFromCode(rotationCode, random);
            int xOffset = placement.xOffsetMax() > 0 ? random.nextInt(placement.xOffsetMax()) : 0;
            int zOffset = placement.zOffsetMax() > 0 ? random.nextInt(placement.zOffsetMax()) : 0;
            int x = chunkPos.getMinBlockX() + this.chunkCenterOffset + xOffset;
            int z = chunkPos.getMinBlockZ() + this.chunkCenterOffset + zOffset;
            int y = this.baseY + cellYOffset + placement.yOffset();
            BlockPos position = rotatedOrigin(new BlockPos(x, y, z), template.getSize(), rotation);
            StructurePlaceSettings settings = new StructurePlaceSettings().setRotation(rotation);
            template.placeInWorld(level, position, position, settings, random, 2);
        }
    }

    private static int parseInt(String[] fields, int index, int fallback) {
        if (index >= fields.length) return fallback;
        try { return Integer.parseInt(fields[index].trim()); }
        catch (NumberFormatException ignored) { return fallback; }
    }

    private static Rotation rotationFromCode(int code, RandomSource random) {
        return switch (code) {
            case -1 -> Rotation.COUNTERCLOCKWISE_90;
            case 1 -> Rotation.CLOCKWISE_90;
            case 2 -> Rotation.CLOCKWISE_180;
            case 7 -> random.nextBoolean() ? Rotation.CLOCKWISE_90 : Rotation.COUNTERCLOCKWISE_90;
            case 8 -> random.nextBoolean() ? Rotation.NONE : Rotation.CLOCKWISE_180;
            case 9 -> switch (random.nextInt(4)) {
                case 0 -> Rotation.COUNTERCLOCKWISE_90;
                case 1 -> Rotation.NONE;
                case 2 -> Rotation.CLOCKWISE_90;
                default -> Rotation.CLOCKWISE_180;
            };
            default -> Rotation.NONE;
        };
    }

    private static BlockPos rotatedOrigin(BlockPos position, Vec3i size, Rotation rotation) {
        return switch (rotation) {
            case CLOCKWISE_90 -> position.offset(size.getZ() - 1, 0, 0);
            case CLOCKWISE_180 -> position.offset(size.getX() - 1, 0, size.getZ() - 1);
            case COUNTERCLOCKWISE_90 -> position.offset(0, 0, size.getX() - 1);
            default -> position;
        };
    }

    private String cellAt(int chunkX, int chunkZ) {
        List<String[]> grid = this.loadGrid();
        int row = grid.size() - 1 - chunkX + this.rowOffset;
        int column = chunkZ + this.columnOffset;
        if (row < 0 || row >= grid.size()) return null;
        String[] cells = grid.get(row);
        if (column < 0 || column >= cells.length) return null;
        return cells[column];
    }

    private List<String[]> loadGrid() {
        List<String[]> current = this.cachedGrid;
        if (current != null) return current;
        synchronized (this) {
            if (this.cachedGrid != null) return this.cachedGrid;
            List<String[]> rows = new ArrayList<>();
            try (InputStream stream = LegacyGridChunkGenerator.class.getClassLoader().getResourceAsStream(this.gridResource)) {
                if (stream == null) {
                    System.err.println("[Modport] Missing legacy grid resource: " + this.gridResource);
                } else {
                    try (BufferedReader reader = new BufferedReader(new InputStreamReader(stream, StandardCharsets.UTF_8))) {
                        String line;
                        while ((line = reader.readLine()) != null) rows.add(line.split(",", -1));
                    }
                }
            } catch (IOException error) {
                System.err.println("[Modport] Could not read legacy grid " + this.gridResource + ": " + error.getMessage());
            }
            this.cachedGrid = List.copyOf(rows);
            return this.cachedGrid;
        }
    }
}
