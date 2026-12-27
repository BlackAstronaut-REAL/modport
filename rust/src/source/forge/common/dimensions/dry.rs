//! Dimensions that must never hold water (the 1.7.10 Extreme dimension had no sea, lakes or rivers). The vanilla
//! overworld noise settings flood every basin below sea level, so freshly generated chunks of such a dimension are
//! drained once they finish generating. Dimensions are listed in `data/<mod>/legacy_dry_dimensions/*.json`.

use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn write(output_root: &Path, package: &str) -> Result<Vec<String>> {
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::create_dir_all(root.join("registry"))?;
    fs::write(root.join("registry/LegacyDryDimensions.java"), TEMPLATE.replace("__PACKAGE__", package))?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let call = format!("{package}.registry.LegacyDryDimensions.register();");
    if !entry.contains(&call) {
        if let Some(found) = regex::Regex::new(r"public NeoForgeMod\([^)]*\) \{")?.find(&entry) {
            let at = found.end();
            entry.insert_str(at, &format!("\n        {call}"));
            fs::write(&entry_path, entry)?;
        }
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/registry/LegacyDryDimensions.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}

const TEMPLATE: &str = r#"package __PACKAGE__.registry;

import com.google.gson.JsonParser;
import java.io.Reader;
import java.util.HashSet;
import java.util.Set;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.ChunkEvent;

/** Removes water from new chunks of dimensions that had none in the original mod. */
public final class LegacyDryDimensions {
    private static volatile Set<String> dry;

    private LegacyDryDimensions() {}

    public static void register() {
        NeoForge.EVENT_BUS.addListener(LegacyDryDimensions::onChunk);
    }

    private static Set<String> dimensions(ServerLevel level) {
        Set<String> result = dry;
        if (result != null) return result;
        result = new HashSet<>();
        var resources = level.getServer().getResourceManager().listResources("legacy_dry_dimensions", id -> id.getPath().endsWith(".json"));
        for (var entry : resources.entrySet()) {
            try (Reader reader = entry.getValue().openAsReader()) {
                result.add(JsonParser.parseReader(reader).getAsJsonObject().get("dimension").getAsString());
            } catch (Exception ignored) {
            }
        }
        dry = result;
        return result;
    }

    private static LevelChunkSection section(ChunkAccess chunk, int y) {
        return chunk.getSection(chunk.getSectionIndex(y));
    }

    private static boolean isWet(net.minecraft.world.level.block.state.BlockState state) {
        return state.getFluidState().is(net.minecraft.tags.FluidTags.WATER) || state.is(Blocks.KELP) || state.is(Blocks.KELP_PLANT) || state.is(Blocks.SEAGRASS) || state.is(Blocks.TALL_SEAGRASS);
    }

    private static void onChunk(ChunkEvent.Load event) {
        if (!event.isNewChunk() || !(event.getLevel() instanceof ServerLevel level)) return;
        if (!dimensions(level).contains(level.dimension().location().toString())) return;
        ChunkAccess chunk = event.getChunk();
        int minX = chunk.getPos().getMinBlockX(), minZ = chunk.getPos().getMinBlockZ();
        var air = Blocks.AIR.defaultBlockState();
        var pos = new BlockPos.MutableBlockPos();
        // Surface water becomes land at the old water surface, so oceans and lakes do not leave empty basins behind.
        int bottomY = chunk.getMinBuildHeight(), topY = chunk.getMaxBuildHeight() - 1;
        var dirt = Blocks.DIRT.defaultBlockState();
        var grass = Blocks.GRASS_BLOCK.defaultBlockState();
        for (int z = 0; z < 16; z++) for (int x = 0; x < 16; x++) {
            int y = topY;
            while (y > bottomY && section(chunk, y).getBlockState(x, y & 15, z).isAir()) y--;
            if (y <= bottomY || !isWet(section(chunk, y).getBlockState(x, y & 15, z))) continue;
            int top = y;
            while (y > bottomY && isWet(section(chunk, y).getBlockState(x, y & 15, z))) y--;
            for (int fill = y + 1; fill <= top; fill++) section(chunk, fill).setBlockState(x, fill & 15, z, fill == top ? grass : dirt, false);
        }
        for (int s = 0; s < chunk.getSectionsCount(); s++) {
            LevelChunkSection section = chunk.getSection(s);
            if (section.hasOnlyAir() || !section.maybeHas(state -> state.is(Blocks.WATER) || state.is(Blocks.KELP) || state.is(Blocks.KELP_PLANT) || state.is(Blocks.SEAGRASS) || state.is(Blocks.TALL_SEAGRASS) || state.getFluidState().is(net.minecraft.tags.FluidTags.WATER))) continue;
            int minY = chunk.getSectionYFromSectionIndex(s) << 4;
            for (int y = 0; y < 16; y++) for (int z = 0; z < 16; z++) for (int x = 0; x < 16; x++) {
                var state = section.getBlockState(x, y, z);
                if (state.getFluidState().is(net.minecraft.tags.FluidTags.WATER) || state.is(Blocks.KELP) || state.is(Blocks.KELP_PLANT) || state.is(Blocks.SEAGRASS) || state.is(Blocks.TALL_SEAGRASS)) section.setBlockState(x, y, z, air, false);
            }
        }
        chunk.setUnsaved(true);
    }
}
"#;
