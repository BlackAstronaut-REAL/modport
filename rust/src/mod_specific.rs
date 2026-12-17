//! Mod-specific additions that only apply to one known project. Kept apart from the generic port
//! engine on purpose. Currently: OreSpawn's Miner's Dream block list (`/minersdream` command).

use anyhow::Result;
use std::fs;
use std::path::Path;

/// Writes OreSpawn-only extras when the ported project is OreSpawn. Returns files written.
pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    let package_path = package.replace('.', "/");
    let items = output_root.join("src/main/java").join(&package_path).join("registry/ModItems.java");
    let Ok(items_text) = fs::read_to_string(&items) else { return Ok(0) };
    let is_orespawn = mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn");
    if !is_orespawn || !items_text.contains("\"orespawn_minersdream\"") {
        return Ok(0);
    }
    let dir = output_root.join("src/main/java").join(&package_path).join("modspecific");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("MinersDreamConfig.java"), MINERS_DREAM.replace("{package}", package).replace("{mod_id}", mod_id))?;
    let entities = output_root.join("src/main/java").join(&package_path).join("registry/ModEntities.java");
    let has_ants = fs::read_to_string(entities).is_ok_and(|text| text.contains("register(\"red_ant\"") && text.contains("register(\"unstable_ant\""));
    // Village Mania: original MapGenMoreVillages spacing (every ~9 chunks, min 7 apart) as a datapack structure set.
    let worldgen = output_root.join("src/main/resources/data").join(mod_id).join("worldgen");
    fs::create_dir_all(worldgen.join("structure"))?;
    fs::create_dir_all(worldgen.join("structure_set"))?;
    fs::write(worldgen.join("structure/more_villages.json"), format!(r#"{{
  "type": "minecraft:jigsaw",
  "biomes": "{mod_id}:dim_village_mania",
  "step": "surface_structures",
  "spawn_overrides": {{}},
  "terrain_adaptation": "beard_thin",
  "start_pool": "minecraft:village/plains/town_centers",
  "size": 6,
  "start_height": {{ "absolute": 0 }},
  "project_start_to_heightmap": "WORLD_SURFACE_WG",
  "max_distance_from_center": 80,
  "use_expansion_hack": true
}}
"#))?;
    fs::write(worldgen.join("structure_set/more_villages.json"), format!(r#"{{
  "structures": [ {{ "structure": "{mod_id}:more_villages", "weight": 1 }} ],
  "placement": {{ "type": "minecraft:random_spread", "spacing": 9, "separation": 7, "salt": 10387312 }}
}}
"#))?;
    let mut written = 3;
    if has_ants {
        fs::write(dir.join("AntPortals.java"), ANT_PORTALS.replace("{package}", package).replace("{mod_id}", mod_id))?;
        written += 1;
    }
    Ok(written)
}

const MINERS_DREAM: &str = r#"package {package}.modspecific;

import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.suggestion.SuggestionProvider;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.StringTag;
import net.minecraft.nbt.Tag;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.saveddata.SavedData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.RegisterCommandsEvent;

import java.util.Set;
import java.util.TreeSet;

/**
 * OreSpawn-only: which blocks Miner's Dream destroys. The built-in list (stone, dirt, sand, gravel,
 * liquids...) can be changed per world with {@code /minersdream destroy|keep|reset <block id>}.
 */
@EventBusSubscriber(modid = "{mod_id}")
public final class MinersDreamConfig extends SavedData {
    private static final String NAME = "{mod_id}_minersdream";
    private final Set<String> forceDestroy = new TreeSet<>();
    private final Set<String> forceKeep = new TreeSet<>();

    public static SavedData.Factory<MinersDreamConfig> factory() {
        return new SavedData.Factory<>(MinersDreamConfig::new, MinersDreamConfig::load, null);
    }

    private static MinersDreamConfig load(CompoundTag tag, HolderLookup.Provider registries) {
        MinersDreamConfig config = new MinersDreamConfig();
        for (Tag t : tag.getList("destroy", Tag.TAG_STRING)) config.forceDestroy.add(t.getAsString());
        for (Tag t : tag.getList("keep", Tag.TAG_STRING)) config.forceKeep.add(t.getAsString());
        return config;
    }

    @Override
    public CompoundTag save(CompoundTag tag, HolderLookup.Provider registries) {
        ListTag destroy = new ListTag();
        forceDestroy.forEach(id -> destroy.add(StringTag.valueOf(id)));
        ListTag keep = new ListTag();
        forceKeep.forEach(id -> keep.add(StringTag.valueOf(id)));
        tag.put("destroy", destroy);
        tag.put("keep", keep);
        return tag;
    }

    private static MinersDreamConfig get(ServerLevel level) {
        return level.getServer().overworld().getDataStorage().computeIfAbsent(factory(), NAME);
    }

    /** Whether Miner's Dream should remove this block; {@code builtInDefault} is the stock rule. */
    public static boolean shouldDestroy(net.minecraft.world.level.Level level, BlockState state, boolean builtInDefault) {
        if (!(level instanceof ServerLevel server)) return builtInDefault;
        String id = BuiltInRegistries.BLOCK.getKey(state.getBlock()).toString();
        MinersDreamConfig config = get(server);
        if (config.forceKeep.contains(id)) return false;
        if (config.forceDestroy.contains(id)) return true;
        return builtInDefault;
    }

    private static final SuggestionProvider<CommandSourceStack> BLOCKS = (ctx, builder) ->
        net.minecraft.commands.SharedSuggestionProvider.suggestResource(BuiltInRegistries.BLOCK.keySet(), builder);

    private static int change(CommandSourceStack source, String raw, int mode) {
        ResourceLocation id = ResourceLocation.tryParse(raw);
        if (id == null || !BuiltInRegistries.BLOCK.containsKey(id)) {
            source.sendFailure(Component.literal("Unknown block id: " + raw));
            return 0;
        }
        MinersDreamConfig config = get(source.getLevel());
        String key = id.toString();
        config.forceDestroy.remove(key);
        config.forceKeep.remove(key);
        if (mode == 1) config.forceDestroy.add(key);
        if (mode == 2) config.forceKeep.add(key);
        config.setDirty();
        String verb = mode == 1 ? "will now be destroyed by" : mode == 2 ? "will now be kept by" : "is back to its default for";
        source.sendSuccess(() -> Component.literal(key + " " + verb + " Miner's Dream"), true);
        return 1;
    }

    @SubscribeEvent
    public static void onCommands(RegisterCommandsEvent event) {
        event.getDispatcher().register(Commands.literal("minersdream").requires(s -> s.hasPermission(2))
            .then(Commands.literal("destroy").then(Commands.argument("block", StringArgumentType.greedyString()).suggests(BLOCKS)
                .executes(c -> change(c.getSource(), StringArgumentType.getString(c, "block"), 1))))
            .then(Commands.literal("keep").then(Commands.argument("block", StringArgumentType.greedyString()).suggests(BLOCKS)
                .executes(c -> change(c.getSource(), StringArgumentType.getString(c, "block"), 2))))
            .then(Commands.literal("reset").then(Commands.argument("block", StringArgumentType.greedyString()).suggests(BLOCKS)
                .executes(c -> change(c.getSource(), StringArgumentType.getString(c, "block"), 0))))
            .then(Commands.literal("list").executes(c -> {
                MinersDreamConfig config = get(c.getSource().getLevel());
                c.getSource().sendSuccess(() -> Component.literal("Extra destroyed: " + config.forceDestroy + " | Kept: " + config.forceKeep), false);
                return 1;
            })));
    }
}
"#;

const ANT_PORTALS: &str = r#"package {package}.modspecific;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/**
 * OreSpawn-only: right-clicking an ant with an empty hand sends you to its dimension, and back to the
 * overworld when you are already there (Ant: Utopia, Red Ant: Mining, Rainbow Ant: Village Mania, Unstable Ant: Islands).
 */
@EventBusSubscriber(modid = "{mod_id}")
public final class AntPortals {
    private AntPortals() {}

    private static String dimensionFor(Entity entity) {
        ResourceLocation key = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        if (!key.getNamespace().equals("{mod_id}")) return null;
        return switch (key.getPath()) {
            case "ant" -> "utopia";
            case "red_ant" -> "extreme";
            case "rainbow_ant" -> "village_mania";
            case "unstable_ant" -> "islands";
            default -> null;
        };
    }

    private static boolean ground(BlockState state) {
        return !state.isAir() && state.getFluidState().isEmpty() && state.blocksMotion();
    }

    @SubscribeEvent
    public static void onInteract(PlayerInteractEvent.EntityInteract event) {
        if (event.getHand() != InteractionHand.MAIN_HAND || !event.getItemStack().isEmpty()) return;
        String dim = dimensionFor(event.getTarget());
        if (dim == null) return;
        event.setCancellationResult(InteractionResult.SUCCESS);
        event.setCanceled(true);
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ResourceKey<Level> wanted = ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath("{mod_id}", dim));
        ResourceKey<Level> target = player.level().dimension().equals(wanted) ? Level.OVERWORLD : wanted;
        ServerLevel level = player.server.getLevel(target);
        if (level == null) return;
        BlockPos spot = findSpot(level, player.getBlockX(), player.getBlockZ());
        player.teleportTo(level, spot.getX() + 0.5D, spot.getY(), spot.getZ() + 0.5D, player.getYRot(), player.getXRot());
    }

    /** Same column first; if there is no standing room, wander outwards like the original teleporter. */
    private static BlockPos findSpot(ServerLevel level, int x0, int z0) {
        var random = level.random;
        int x = x0, z = z0;
        int top = Math.min(level.getMaxBuildHeight() - 2, 180);
        for (int attempt = 0; attempt < 400; attempt++) {
            for (int y = top; y > level.getMinBuildHeight() + 1; y--) {
                BlockPos below = new BlockPos(x, y - 1, z);
                if (ground(level.getBlockState(below)) && level.getBlockState(below.above()).isAir() && level.getBlockState(below.above(2)).isAir()) {
                    return below.above();
                }
            }
            x = x0 + random.nextInt(65) - 32;
            z = z0 + random.nextInt(65) - 32;
        }
        BlockPos pad = new BlockPos(x0, 100, z0);
        for (int dx = -1; dx <= 1; dx++) for (int dz = -1; dz <= 1; dz++) level.setBlockAndUpdate(pad.offset(dx, -1, dz), net.minecraft.world.level.block.Blocks.COBBLESTONE.defaultBlockState());
        return pad;
    }
}
"#;
