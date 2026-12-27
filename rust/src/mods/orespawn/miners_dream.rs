//! Mod-specific additions that only apply to one known project. Kept apart from the generic port
//! engine on purpose. Currently: OreSpawn's Miner's Dream block list (`/minersdream` command).

use anyhow::Result;
use std::fs;
use std::path::Path;

/// Writes OreSpawn-only extras when the ported project is OreSpawn. Returns files written.
pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    let package_path = package.replace('.', "/");
    let java_root = output_root.join("src/main/java").join(&package_path);
    let is_orespawn = mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn");
    if !is_orespawn {
        return Ok(0);
    }
    let dir = java_root.join("modspecific");
    let mut written = 0;
    let items_text = fs::read_to_string(java_root.join("registry/ModItems.java")).unwrap_or_default();
    if items_text.contains("\"orespawn_minersdream\"") {
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("MinersDreamConfig.java"), MINERS_DREAM.replace("{package}", package).replace("{mod_id}", mod_id))?;
        written += 1;
    }
    Ok(written)
}

/// Adds the King/Queen drop blacklist. Runs after mob drops are written, because it only applies when some
/// mob scatters random registry items (`LegacyDrops.randomItems`).
pub fn write_royal_drop_blacklist(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let Ok(helper) = fs::read_to_string(java_root.join("registry/LegacyDrops.java")) else { return Ok(0) };
    if !helper.contains("randomItemFilter") { return Ok(0); }
    let uses_random = fs::read_dir(java_root.join("entity")).into_iter().flatten().flatten()
        .any(|entry| fs::read_to_string(entry.path()).is_ok_and(|text| text.contains("LegacyDrops.randomItems(")));
    if !uses_random { return Ok(0); }
    let dir = java_root.join("modspecific");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("RoyalDropBlacklist.java"), ROYAL_DROPS.replace("{package}", package).replace("{mod_id}", mod_id))?;
    Ok(1)
}

const ROYAL_DROPS: &str = r#"package {package}.modspecific;

import com.mojang.brigadier.arguments.StringArgumentType;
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
import net.minecraft.world.item.Item;
import net.minecraft.world.level.saveddata.SavedData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.RegisterCommandsEvent;
import net.neoforged.neoforge.event.server.ServerStartingEvent;

import java.util.Set;
import java.util.TreeSet;

/**
 * OreSpawn-only: items the King and Queen may never scatter. Starts with admin-only items that can
 * break structures or worlds; edit per world with {@code /royaldrops blacklist add|remove|list <item id>}.
 */
@EventBusSubscriber(modid = "{mod_id}")
public final class RoyalDropBlacklist extends SavedData {
    private static final String NAME = "{mod_id}_royal_drop_blacklist";
    private static final String[] DEFAULTS = {
        "minecraft:command_block", "minecraft:chain_command_block", "minecraft:repeating_command_block",
        "minecraft:command_block_minecart", "minecraft:structure_block", "minecraft:structure_void",
        "minecraft:jigsaw", "minecraft:barrier", "minecraft:light", "minecraft:debug_stick",
        "minecraft:bedrock", "minecraft:spawner", "minecraft:knowledge_book", "minecraft:reinforced_deepslate"
    };
    private final Set<String> blocked = new TreeSet<>();

    private RoyalDropBlacklist() {
        for (String id : DEFAULTS) blocked.add(id);
    }

    private static RoyalDropBlacklist load(CompoundTag tag, HolderLookup.Provider registries) {
        RoyalDropBlacklist list = new RoyalDropBlacklist();
        list.blocked.clear();
        for (Tag t : tag.getList("blocked", Tag.TAG_STRING)) list.blocked.add(t.getAsString());
        return list;
    }

    @Override
    public CompoundTag save(CompoundTag tag, HolderLookup.Provider registries) {
        ListTag out = new ListTag();
        blocked.forEach(id -> out.add(StringTag.valueOf(id)));
        tag.put("blocked", out);
        return tag;
    }

    private static RoyalDropBlacklist get(ServerLevel level) {
        return level.getServer().overworld().getDataStorage()
            .computeIfAbsent(new SavedData.Factory<>(RoyalDropBlacklist::new, RoyalDropBlacklist::load, null), NAME);
    }

    @SubscribeEvent
    public static void onServerStarting(ServerStartingEvent event) {
        {package}.registry.LegacyDrops.randomItemFilter = (mob, item) ->
            !(mob.level() instanceof ServerLevel level)
                || !get(level).blocked.contains(BuiltInRegistries.ITEM.getKey(item).toString());
    }

    private static int change(CommandSourceStack source, String raw, boolean add) {
        ResourceLocation id = ResourceLocation.tryParse(raw);
        if (id == null || !BuiltInRegistries.ITEM.containsKey(id)) {
            source.sendFailure(Component.literal("Unknown item id: " + raw));
            return 0;
        }
        RoyalDropBlacklist list = get(source.getLevel());
        boolean changed = add ? list.blocked.add(id.toString()) : list.blocked.remove(id.toString());
        list.setDirty();
        source.sendSuccess(() -> Component.literal(id + (add ? " is now blacklisted from" : " may now be dropped by") + " the King and Queen" + (changed ? "" : " (no change)")), true);
        return 1;
    }

    @SubscribeEvent
    public static void onCommands(RegisterCommandsEvent event) {
        event.getDispatcher().register(Commands.literal("royaldrops").requires(s -> s.hasPermission(2))
            .then(Commands.literal("blacklist")
                .then(Commands.literal("add").then(Commands.argument("item", StringArgumentType.greedyString())
                    .suggests((ctx, b) -> net.minecraft.commands.SharedSuggestionProvider.suggestResource(BuiltInRegistries.ITEM.keySet(), b))
                    .executes(c -> change(c.getSource(), StringArgumentType.getString(c, "item"), true))))
                .then(Commands.literal("remove").then(Commands.argument("item", StringArgumentType.greedyString())
                    .suggests((ctx, b) -> {
                        RoyalDropBlacklist list = get(ctx.getSource().getLevel());
                        return net.minecraft.commands.SharedSuggestionProvider.suggest(list.blocked, b);
                    })
                    .executes(c -> change(c.getSource(), StringArgumentType.getString(c, "item"), false))))
                .then(Commands.literal("list").executes(c -> {
                    RoyalDropBlacklist list = get(c.getSource().getLevel());
                    c.getSource().sendSuccess(() -> Component.literal("King/Queen drop blacklist: " + list.blocked), false);
                    return 1;
                }))));
    }
}
"#;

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
