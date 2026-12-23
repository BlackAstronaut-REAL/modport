//! OreSpawn's Crystal dimension underground: the per-chunk `CrystalMaze` (a 4x4 cell maze of bedrock walls at y=25) and the
//! `addCrystalChestsAndSpawners` placements that sit inside it. In 1.7.10 both ran from the dimension's own chunk
//! provider / populator; here they run once for every newly generated chunk of the Crystal dimension.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;

pub fn write(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    java_files: &BTreeMap<String, PathBuf>,
) -> Result<Option<Vec<String>>> {
    if !java_files.contains_key("CrystalMaze") { return Ok(None); }
    // The dimension JSON and the shared Crystal loot table (`CrystalChestContentsList`, written for the battle tower) are
    // emitted by later steps, so they are referenced by their conventional ids rather than checked for here.
    let _ = resources_root;
    let loot = format!("{mod_id}:chests/crystal_battle_tower");
    let java = TEMPLATE
        .replace("__PACKAGE__", package)
        .replace("__MOD__", mod_id)
        .replace("__LOOT__", &loot);
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::create_dir_all(root.join("registry"))?;
    fs::write(root.join("registry/LegacyCrystalDungeon.java"), java)?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("LegacyCrystalDungeon.register();") && entry.contains(constructor) {
        entry = entry.replacen(constructor, &format!("{constructor}\n        {package}.registry.LegacyCrystalDungeon.register();"), 1);
        fs::write(&entry_path, entry)?;
    }
    let rel = package.replace('.', "/");
    Ok(Some(vec![format!("src/main/java/{rel}/registry/LegacyCrystalDungeon.java"), format!("src/main/java/{rel}/NeoForgeMod.java")]))
}

const TEMPLATE: &str = r#"package __PACKAGE__.registry;

import java.util.ArrayList;
import java.util.List;
import java.util.Random;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.level.LevelAccessor;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.ChestBlock;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.RandomizableContainerBlockEntity;
import net.minecraft.world.level.block.entity.SpawnerBlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.storage.loot.LootTable;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.ChunkEvent;

/** Crystal dimension underground maze (y=25) plus its scattered chests and spawners. */
public final class LegacyCrystalDungeon {
    private static final String DIMENSION = "__MOD__:crystal";
    private static final String LOOT = "__LOOT__";
    private static final int Y = 25;
    private record Pt(int x, int y) {}

    private LegacyCrystalDungeon() {}

    public static void register() {
        NeoForge.EVENT_BUS.addListener(LegacyCrystalDungeon::onChunk);
        NeoForge.EVENT_BUS.addListener(LegacyCrystalDungeon::onTick);
    }

    private static final java.util.Map<String, Block> BLOCK_CACHE = new java.util.concurrent.ConcurrentHashMap<>();
    private static final java.util.Map<String, EntityType<?>> ENTITY_CACHE = new java.util.concurrent.ConcurrentHashMap<>();

    private static Block modBlock(String compactName) {
        return BLOCK_CACHE.computeIfAbsent(compactName, LegacyCrystalDungeon::scanBlock);
    }

    private static Block scanBlock(String compactName) {
        for (var entry : BuiltInRegistries.BLOCK.entrySet()) {
            ResourceLocation id = entry.getKey().location();
            if (!id.getNamespace().equals("__MOD__")) continue;
            StringBuilder out = new StringBuilder();
            for (char c : id.getPath().toCharArray()) if (Character.isLetterOrDigit(c)) out.append(Character.toLowerCase(c));
            String path = out.toString();
            if (path.equals(compactName) || path.equals("__MOD__" + compactName)) return entry.getValue();
        }
        return null;
    }

    private static EntityType<?> modEntity(String compactName) {
        return ENTITY_CACHE.computeIfAbsent(compactName, LegacyCrystalDungeon::scanEntity);
    }

    private static EntityType<?> scanEntity(String compactName) {
        for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {
            ResourceLocation id = entry.getKey().location();
            if (!id.getNamespace().equals("__MOD__")) continue;
            StringBuilder out = new StringBuilder();
            for (char c : id.getPath().toCharArray()) if (Character.isLetterOrDigit(c)) out.append(Character.toLowerCase(c));
            if (out.toString().equals(compactName)) return entry.getValue();
        }
        return null;
    }

    private record Pending(ServerLevel level, int x, int z) {}

    private static final java.util.Queue<Pending> PENDING = new java.util.concurrent.ConcurrentLinkedQueue<>();

    /**
     * Only queues the chunk. Writing blocks while the chunk is still being finished (and running tasks inline from a
     * chunk-load event) can wait on the very chunk being loaded, which froze the dimension.
     */
    private static void onChunk(ChunkEvent.Load event) {
        if (!event.isNewChunk()) return;
        LevelAccessor level = event.getLevel();
        if (!(level instanceof ServerLevel server)) return;
        if (!server.dimension().location().toString().equals(DIMENSION)) return;
        ChunkPos pos = event.getChunk().getPos();
        PENDING.add(new Pending(server, pos.x, pos.z));
    }

    private static void onTick(net.neoforged.neoforge.event.tick.ServerTickEvent.Post event) {
        for (int budget = 0; budget < 3; budget++) buildNext();
    }

    private static void buildNext() {
        Pending next = PENDING.poll();
        if (next == null) return;
        ServerLevel server = next.level();
        if (!server.hasChunk(next.x(), next.z())) return;
        LevelChunk chunk = server.getChunk(next.x(), next.z());
        int baseX = chunk.getPos().getMinBlockX();
        int baseZ = chunk.getPos().getMinBlockZ();
        Random random = new Random(server.getSeed() ^ ((long) chunk.getPos().x * 341873128712L + (long) chunk.getPos().z * 132897987541L));
        buildMaze(chunk, baseX, baseZ, random);
        addChestsAndSpawners(server, chunk, baseX, baseZ, random);
        chunk.setUnsaved(true);
        var packet = new net.minecraft.network.protocol.game.ClientboundLevelChunkWithLightPacket(chunk, server.getLightEngine(), null, null);
        for (var player : server.getChunkSource().chunkMap.getPlayers(chunk.getPos(), false)) player.connection.send(packet);
    }

    private static void set(ChunkAccess chunk, int x, int y, int z, BlockState state) {
        chunk.setBlockState(new BlockPos(x, y, z), state, false);
    }

    private static void buildMaze(ChunkAccess chunk, int x, int z, Random random) {
        BlockState air = Blocks.AIR.defaultBlockState();
        BlockState bedrock = Blocks.BEDROCK.defaultBlockState();
        for (int i = 0; i < 16; i++) for (int j = 0; j < 16; j++) for (int k = 0; k < 3; k++) set(chunk, x + j, Y + k, z + i, air);
        int grid = 4, cell = 4;
        int[][] cells = new int[grid][grid];
        for (int a = 0; a < grid; a++) for (int b = 0; b < grid; b++) cells[a][b] = 15;
        for (int b = 0; b < grid; b++) { cells[0][b] |= 128; cells[grid - 1][b] |= 32; }
        for (int a = 0; a < grid; a++) { cells[a][0] |= 16; cells[a][grid - 1] |= 64; }
        List<Pt> out = new ArrayList<>(), in = new ArrayList<>(), front = new ArrayList<>();
        for (int a = 0; a < grid; a++) for (int b = 0; b < grid; b++) out.add(new Pt(a, b));
        Pt current = out.remove(random.nextInt(out.size()));
        in.add(current);
        moveNeighbours(current, cells, out, front);
        while (!front.isEmpty()) {
            current = front.remove(random.nextInt(front.size()));
            in.add(current);
            moveNeighbours(current, cells, out, front);
            removeWall(current, findInNeighbour(current, cells, in, random), cells);
        }
        for (int a = 0; a < grid; a++) {
            for (int b = 0; b < grid; b++) {
                int val = cells[a][b];
                if ((val & 1) != 0) drawSide(chunk, a * cell, b * cell, (a + 1) * cell, b * cell, x, z, cell, grid, bedrock);
                if ((val & 2) != 0) drawSide(chunk, (a + 1) * cell - 1, b * cell, (a + 1) * cell - 1, (b + 1) * cell, x, z, cell, grid, bedrock);
                if ((val & 4) != 0) drawSide(chunk, a * cell, (b + 1) * cell - 1, (a + 1) * cell, (b + 1) * cell - 1, x, z, cell, grid, bedrock);
                if ((val & 8) != 0) drawSide(chunk, a * cell, b * cell, a * cell, (b + 1) * cell, x, z, cell, grid, bedrock);
            }
        }
        int size = grid * cell;
        for (int i = 0; i < size; i++) {
            for (int k = 0; k < 3; k++) {
                set(chunk, x, Y + k, z + i, air);
                set(chunk, x + i, Y + k, z, air);
                set(chunk, x + size - 1, Y + k, z + i, air);
                set(chunk, x + i, Y + k, z + size - 1, air);
            }
        }
        for (int i = 0; i < size; i++) for (int j = 0; j < size; j++) {
            set(chunk, x + j, Y - 1, z + i, bedrock);
            set(chunk, x + j, Y + 3, z + i, bedrock);
        }
        Block crystal = modBlock("crystalstone");
        if (crystal != null) {
            for (int k = 0; k < 4; k++) set(chunk, x + random.nextInt(size), Y + 3, z + random.nextInt(size), crystal.defaultBlockState());
            set(chunk, x + random.nextInt(size), Y - 1, z + random.nextInt(size), crystal.defaultBlockState());
        }
    }

    private static void drawSide(ChunkAccess chunk, int fromX, int fromZ, int toX, int toZ, int x, int z, int cell, int grid, BlockState state) {
        if (fromX > toX) { int t = fromX; fromX = toX; toX = t; }
        if (fromZ > toZ) { int t = fromZ; fromZ = toZ; toZ = t; }
        if (fromX == toX) {
            for (int j = fromZ; j <= toZ; j++) if (j < cell * grid) for (int k = 0; k < 3; k++) set(chunk, fromX + x, Y + k, j + z, state);
        } else {
            for (int i = fromX; i <= toX; i++) if (i < cell * grid) for (int k = 0; k < 3; k++) set(chunk, i + x, Y + k, fromZ + z, state);
        }
    }

    private static int findInNeighbour(Pt p, int[][] cells, List<Pt> in, Random random) {
        int d = random.nextInt(4);
        for (int k = 0; k < 4; k++) {
            switch (d) {
                case 0: if ((cells[p.x()][p.y()] & 16) == 0 && in.contains(new Pt(p.x(), p.y() - 1))) return 1; break;
                case 1: if ((cells[p.x()][p.y()] & 32) == 0 && in.contains(new Pt(p.x() + 1, p.y()))) return 2; break;
                case 2: if ((cells[p.x()][p.y()] & 64) == 0 && in.contains(new Pt(p.x(), p.y() + 1))) return 4; break;
                default: if ((cells[p.x()][p.y()] & 128) == 0 && in.contains(new Pt(p.x() - 1, p.y()))) return 8; break;
            }
            d = (d + 1) % 4;
        }
        return 0;
    }

    private static void moveNeighbours(Pt p, int[][] cells, List<Pt> out, List<Pt> front) {
        if ((cells[p.x()][p.y()] & 16) == 0) move(new Pt(p.x(), p.y() - 1), out, front);
        if ((cells[p.x()][p.y()] & 32) == 0) move(new Pt(p.x() + 1, p.y()), out, front);
        if ((cells[p.x()][p.y()] & 64) == 0) move(new Pt(p.x(), p.y() + 1), out, front);
        if ((cells[p.x()][p.y()] & 128) == 0) move(new Pt(p.x() - 1, p.y()), out, front);
    }

    private static void move(Pt p, List<Pt> from, List<Pt> to) {
        int i = from.indexOf(p);
        if (i >= 0) { from.remove(i); to.add(p); }
    }

    private static void removeWall(Pt p, int d, int[][] cells) {
        cells[p.x()][p.y()] ^= d;
        switch (d) {
            case 1: cells[p.x()][p.y() - 1] ^= 4; break;
            case 2: cells[p.x() + 1][p.y()] ^= 8; break;
            case 4: cells[p.x()][p.y() + 1] ^= 1; break;
            case 8: cells[p.x() - 1][p.y()] ^= 2; break;
            default: break;
        }
    }

    private static void addChestsAndSpawners(ServerLevel level, ChunkAccess chunk, int baseX, int baseZ, Random random) {
        for (int i = 0; i < 3; i++) {
            int x = 1 + baseX + random.nextInt(14);
            int z = 1 + baseZ + random.nextInt(14);
            if (!chunk.getBlockState(new BlockPos(x, Y, z)).isAir()) continue;
            Direction facing = null;
            if (chunk.getBlockState(new BlockPos(x + 1, Y, z)).isAir()) facing = Direction.EAST;
            else if (chunk.getBlockState(new BlockPos(x - 1, Y, z)).isAir()) facing = Direction.WEST;
            else if (chunk.getBlockState(new BlockPos(x, Y, z + 1)).isAir()) facing = Direction.NORTH;
            else if (chunk.getBlockState(new BlockPos(x, Y, z - 1)).isAir()) facing = Direction.SOUTH;
            if (facing != null) placeChestOrSpawner(level, chunk, new BlockPos(x, Y, z), facing, random);
            break;
        }
    }

    private static void placeChestOrSpawner(ServerLevel level, ChunkAccess chunk, BlockPos pos, Direction facing, Random random) {
        if (random.nextInt(3) == 0) {
            chunk.setBlockState(pos, Blocks.CHEST.defaultBlockState().setValue(ChestBlock.FACING, facing), false);
            BlockEntity entity = chunk.getBlockEntity(pos);
            if (entity instanceof RandomizableContainerBlockEntity chest && !LOOT.isEmpty()) {
                chest.setLootTable(ResourceKey.create(Registries.LOOT_TABLE, ResourceLocation.parse(LOOT)), random.nextLong());
            }
        } else {
            chunk.setBlockState(pos, Blocks.SPAWNER.defaultBlockState(), false);
            BlockEntity entity = chunk.getBlockEntity(pos);
            EntityType<?> type = modEntity(random.nextInt(2) == 0 ? "dungeonbeast" : "rat");
            if (entity instanceof SpawnerBlockEntity spawner && type != null) spawner.setEntityId(type, level.getRandom());
        }
    }
}
"#;
