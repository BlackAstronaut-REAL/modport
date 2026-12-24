//! Trees for flat-generator dimensions. A flat generator's biome decoration is not a dependable way to run the provider's
//! own tree routine, so the pre-baked trees are placed once per freshly generated chunk instead, the way the 1.7.10
//! chunk provider did. Specs are data files under `data/<mod>/legacy_flat_trees/`.

use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<Vec<String>> {
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::create_dir_all(root.join("registry"))?;
    fs::write(root.join("registry/LegacyFlatTrees.java"), TEMPLATE.replace("__PACKAGE__", package).replace("__MOD__", mod_id))?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let call = format!("{package}.registry.LegacyFlatTrees.register();");
    if !entry.contains(&call) {
        if let Some(start) = entry.find("public NeoForgeMod(") {
            if let Some(brace) = entry[start..].find('{') {
                let at = start + brace + 1;
                entry.insert_str(at, &format!("\n        {call}"));
                fs::write(&entry_path, entry)?;
            }
        }
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/registry/LegacyFlatTrees.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}

const TEMPLATE: &str = r#"package __PACKAGE__.registry;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.io.Reader;
import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.structure.BoundingBox;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.ChunkEvent;

/** Places the pre-baked provider trees on the ground of every new chunk of a flat legacy dimension. */
public final class LegacyFlatTrees {
    private record Spec(String dimension, String template, int variants, int ox, int oy, int oz, int min, int max, int chance) {}

    private static volatile List<Spec> specs;

    private LegacyFlatTrees() {}

    public static void register() {
        NeoForge.EVENT_BUS.addListener(LegacyFlatTrees::onChunk);
        NeoForge.EVENT_BUS.addListener(LegacyFlatTrees::onTick);
    }

    private static List<Spec> specs(ServerLevel level) {
        List<Spec> loaded = specs;
        if (loaded != null) return loaded;
        loaded = new ArrayList<>();
        var resources = level.getServer().getResourceManager().listResources("legacy_flat_trees", id -> id.getPath().endsWith(".json"));
        for (var entry : resources.entrySet()) {
            if (!entry.getKey().getNamespace().equals("__MOD__")) continue;
            try (Reader reader = entry.getValue().openAsReader()) {
                JsonObject json = JsonParser.parseReader(reader).getAsJsonObject();
                loaded.add(new Spec(json.get("dimension").getAsString(), json.get("template").getAsString(), json.get("variants").getAsInt(),
                    json.get("offset_x").getAsInt(), json.get("offset_y").getAsInt(), json.get("offset_z").getAsInt(),
                    json.get("min").getAsInt(), json.get("max").getAsInt(), json.get("chance").getAsInt()));
            } catch (Exception ignored) {
            }
        }
        specs = loaded;
        return loaded;
    }

    private static void onChunk(ChunkEvent.Load event) {
        if (!event.isNewChunk() || !(event.getLevel() instanceof ServerLevel level)) return;
        String dimension = level.dimension().location().toString();
        List<Spec> matching = new ArrayList<>();
        for (Spec spec : specs(level)) if (spec.dimension().equals(dimension)) matching.add(spec);
        if (matching.isEmpty()) return;
        ChunkPos pos = event.getChunk().getPos();
        // Placing blocks while the chunk is still being finished waits on that very chunk (and MinecraftServer.execute
        // runs the task inline during such a wait), so the chunk is only queued here and built from the server tick.
        PENDING.add(new Pending(level, pos, matching));
    }

    private record Pending(ServerLevel level, ChunkPos pos, List<Spec> specs) {}

    private static final java.util.Queue<Pending> PENDING = new java.util.concurrent.ConcurrentLinkedQueue<>();

    private static void onTick(net.neoforged.neoforge.event.tick.ServerTickEvent.Post event) {
        // Keep up with exploration: always do a few, and keep going while the backlog is long (within a time slice).
        long deadline = System.nanoTime() + 12_000_000L;
        for (int budget = 0; budget < 24; budget++) {
            Pending next = PENDING.poll();
            if (next == null) return;
            place(next.level(), next.pos(), next.specs());
            if (budget >= 2 && (PENDING.size() < 8 || System.nanoTime() > deadline)) return;
        }
    }

    private static void place(ServerLevel level, ChunkPos pos, List<Spec> matching) {
        if (!level.hasChunk(pos.x, pos.z)) return;
        ChunkAccess chunk = level.getChunk(pos.x, pos.z);
        for (Spec spec : matching) {
            RandomSource random = RandomSource.create(level.getSeed() ^ ((long) pos.x * 341873128712L + (long) pos.z * 132897987541L) ^ spec.template().hashCode());
            if (spec.chance() > 1 && random.nextInt(spec.chance()) != 0) continue;
            int count = spec.min() + random.nextInt(spec.max() - spec.min() + 1);
            BoundingBox clip = new BoundingBox(pos.getMinBlockX(), level.getMinBuildHeight(), pos.getMinBlockZ(),
                pos.getMaxBlockX(), level.getMaxBuildHeight() - 1, pos.getMaxBlockZ());
            for (int i = 0; i < count; i++) {
                int x = pos.getMinBlockX() + 2 + random.nextInt(12);
                int z = pos.getMinBlockZ() + 2 + random.nextInt(12);
                int y = chunk.getHeight(Heightmap.Types.WORLD_SURFACE, x & 15, z & 15) + 1;
                BlockPos ground = new BlockPos(x, y - 1, z);
                var structures = level.structureManager();
                if (structures.hasAnyStructureAt(ground) || structures.hasAnyStructureAt(ground.offset(4, 0, 4)) || structures.hasAnyStructureAt(ground.offset(-4, 0, -4))
                    || structures.hasAnyStructureAt(ground.offset(4, 0, -4)) || structures.hasAnyStructureAt(ground.offset(-4, 0, 4))) continue;
                if (!chunk.getBlockState(ground.above()).isAir() || chunk.getBlockState(ground).isAir()) continue;
                String id = spec.variants() > 1 ? spec.template() + "_" + random.nextInt(spec.variants()) : spec.template();
                var template = level.getServer().getStructureManager().get(ResourceLocation.parse(id)).orElse(null);
                if (template == null) continue;
                BlockPos origin = ground.offset(spec.ox(), spec.oy(), spec.oz());
                template.placeInWorld(level, origin, origin,
                    new StructurePlaceSettings().setIgnoreEntities(true).setBoundingBox(clip), RandomSource.create(random.nextLong()), 2);
            }
        }
    }
}
"#;
