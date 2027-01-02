//! NeoForge runtime for Lost Infinity maps, element stones, trials, and boss arenas.
//!
//! Source-specific item/block/entity IDs are injected from the recovered plan;
//! mechanics are shared across all supported LIS imports.

use std::fs;
use std::path::Path;

use crate::mods::lost_infinity::progression::NativeLostInfinityProgressionPlan;

fn java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn java_rows(rows: &[Vec<String>]) -> String {
    if rows.is_empty() {
        return "new String[0][]".to_owned();
    }
    let rendered = rows.iter().map(|row| {
        format!(
            "        {{ {} }}",
            row.iter().map(|value| java_string(value)).collect::<Vec<_>>().join(", ")
        )
    }).collect::<Vec<_>>().join(",\n");
    format!("new String[][] {{\n{rendered}\n    }}")
}

fn java_strings(values: &[String]) -> String {
    if values.is_empty() {
        return "new String[0]".to_owned();
    }
    format!(
        "new String[] {{ {} }}",
        values.iter().map(|value| java_string(value)).collect::<Vec<_>>().join(", ")
    )
}

pub fn generate_lost_infinity_progression_java(
    package: &str,
    mod_id: &str,
    plan: &NativeLostInfinityProgressionPlan,
) -> String {
    let ancient_maps = plan.ancient_maps.iter().map(|rule| vec![
        rule.map_item.clone(),
        rule.biome_type.clone(),
        rule.required_item.clone(),
        rule.boss_token.clone().unwrap_or_default(),
        rule.spawns_elara.to_string(),
    ]).collect::<Vec<_>>();
    let bosses = plan.boss_summons.iter().map(|rule| vec![
        rule.token_item.clone(), rule.boss_entity.clone(), rule.boss_name.clone(),
    ]).collect::<Vec<_>>();
    let trials = plan.trial_items.iter().map(|rule| vec![
        rule.trial_item.clone(),
        rule.event_type.to_string(),
        rule.mob_name.clone(),
        rule.basic_entity.clone(),
        rule.deviant_entity.clone().unwrap_or_default(),
        rule.titan_entity.clone().unwrap_or_default(),
    ]).collect::<Vec<_>>();
    let complex_creatures = plan.complex_creature_entities.iter()
        .map(|id| id.clone().unwrap_or_default())
        .collect::<Vec<_>>();
    let armor_sets = plan.armor_sets.iter().cloned().collect::<Vec<_>>();

    let template = r#"package @@PACKAGE@@.combat;

import @@PACKAGE@@.NeoForgeMod;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.tags.TagKey;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.Property;
import net.minecraft.world.phys.AABB;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.entity.player.ItemTooltipEvent;
import net.neoforged.neoforge.event.tick.EntityTickEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class LostInfinityProgressionEvents {
    private static final String MOD_ID = "@@MODID@@";
    private static final String CELESTIAL_VOID = MOD_ID + ":celestialvoid";
    private static final String[] BIOME_REQUIREMENTS = {
        "COLD", "HOT", "MUSHROOM", "MESA", "MAGICAL", "SPOOKY", "SWAMP", "SPOOKY",
        "DENSE", "SPARSE", "MOUNTAIN", "NETHER", "END", "FOREST", "CONIFEROUS", "SNOWY", "OCEAN"
    };
    private static final String[] COMPLEX_BIOMES = {
        "COLD", "HOT", "MUSHROOM", "MESA", "MAGICAL", "SPOOKY", "SWAMP", "SPOOKY",
        "DENSE", "SPARSE", "NETHER", "END", "SNOWY", "OCEAN", "MOUNTAIN", "FOREST", "CONIFEROUS"
    };
    private static final String[][] ANCIENT_MAPS = @@ANCIENT_MAPS@@;
    private static final String[] COMPLEX_MAPS = @@COMPLEX_MAPS@@;
    private static final String[][] BOSS_TOKENS = @@BOSS_TOKENS@@;
    private static final String[][] TRIALS = @@TRIALS@@;
    private static final String[] COMPLEX_CREATURES = @@COMPLEX_CREATURES@@;
    private static final String[][] ARMOR_SETS = @@ARMOR_SETS@@;
    private static final String UNPOWERED_STONE = "@@UNPOWERED_STONE@@";
    private static final String POWERED_STONE = "@@POWERED_STONE@@";
    private static final String ARENA_BLOCK = "@@ARENA_BLOCK@@";
    private static final String ARENA_CARD = "@@ARENA_CARD@@";
    private static final String TRIAL_GATE = "@@TRIAL_GATE@@";
    private static final String TRIAL_OBSERVER = "@@TRIAL_OBSERVER@@";
    private static final String ALIGNMENT_DIAL = "@@ALIGNMENT_DIAL@@";
    private static final String ALIGNMENT_TILE = "@@ALIGNMENT_TILE@@";
    private static final String MAZE_TOKEN = "@@MAZE_TOKEN@@";
    private static final String ELARA_ENTITY = "@@ELARA_ENTITY@@";
    private static final String CELESTIAL_HEADGUARD = "@@CELESTIAL_HEADGUARD@@";
    private static final AABB BOSS_ARENA = new AABB(-3.0D, 60.0D, -145.0D, 52.0D, 85.0D, -40.0D);
    private static final AABB TRIAL_ARENA = new AABB(-493.0D, 60.0D, 407.0D, 548.0D, 85.0D, 460.0D);
    private static final String OBSERVER_TYPE_KEY = "modport_lis_trial_type";
    private static final String OBSERVER_STAGE_KEY = "modport_lis_trial_stage";
    private static final String MAP_PROGRESS = "MapProgress";

    private LostInfinityProgressionEvents() {}

    private static ResourceLocation id(String value) {
        if (value == null || value.isBlank()) return null;
        int split = value.indexOf(':');
        if (split < 0) return ResourceLocation.fromNamespaceAndPath(MOD_ID, value);
        return ResourceLocation.fromNamespaceAndPath(value.substring(0, split), value.substring(split + 1));
    }

    private static boolean sameId(ResourceLocation actual, String expected) {
        ResourceLocation wanted = id(expected);
        return actual != null && wanted != null && actual.equals(wanted);
    }

    private static boolean isItem(ItemStack stack, String expected) {
        return !stack.isEmpty() && sameId(BuiltInRegistries.ITEM.getKey(stack.getItem()), expected);
    }

    private static boolean isBlock(Level level, BlockPos pos, String expected) {
        return expected != null && !expected.isBlank()
            && sameId(BuiltInRegistries.BLOCK.getKey(level.getBlockState(pos).getBlock()), expected);
    }

    private static CompoundTag stackData(ItemStack stack) {
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }

    private static void saveStackData(ItemStack stack, CompoundTag tag) {
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
    }

    private static Item item(String registryId) {
        ResourceLocation key = id(registryId);
        return key == null ? Items.AIR : BuiltInRegistries.ITEM.getOptional(key).orElse(Items.AIR);
    }

    private static EntityType<?> entityType(String registryId) {
        ResourceLocation key = id(registryId);
        return key == null ? null : BuiltInRegistries.ENTITY_TYPE.getOptional(key).orElse(null);
    }

    private static void message(Player player, String text, ChatFormatting color) {
        player.sendSystemMessage(Component.literal(text).withStyle(color));
    }

    private static void setElaraForm(Entity elara, byte form) {
        try {
            elara.getClass().getMethod("setForm", byte.class).invoke(elara, form);
        } catch (ReflectiveOperationException ignored) {
            // Preserve the serialized source field as a fallback for generated Elara variants.
        }
        elara.getPersistentData().putByte("BossType", form);
        elara.getPersistentData().putByte("BossForm", form);
    }

    private static boolean teleport(ServerPlayer player, ResourceLocation dimension, double x, double y, double z) {
        ResourceKey<Level> key = ResourceKey.create(Registries.DIMENSION, dimension);
        ServerLevel destination = player.serverLevel().getServer().getLevel(key);
        if (destination == null) {
            message(player, "The destination dimension is not available.", ChatFormatting.RED);
            return false;
        }
        player.teleportTo(destination, x, y, z, Set.of(), player.getYRot(), player.getXRot());
        return true;
    }

    private static boolean teleportToCelestialVoid(ServerPlayer player, double x, double y, double z) {
        return teleport(player, id(CELESTIAL_VOID), x, y, z);
    }

    @SubscribeEvent
    public static void addProgressionTooltip(ItemTooltipEvent event) {
        ItemStack stack = event.getItemStack();
        if (isItem(stack, UNPOWERED_STONE)) {
            CompoundTag tag = stackData(stack);
            event.getToolTip().add(Component.literal(
                "Needs to be taken to the following biome types:").withStyle(ChatFormatting.GOLD));
            if (tag.contains("BiomeName1")) {
                for (int index = 0; index < 5; index++) {
                    boolean complete = tag.getBoolean("BiomeComplete" + index);
                    String line = (index + 1) + ":" + tag.getString("BiomeName" + index);
                    event.getToolTip().add(Component.literal(line)
                        .withStyle(complete ? ChatFormatting.GREEN : ChatFormatting.RED));
                }
            } else {
                event.getToolTip().add(Component.literal(
                    "*Activate the stone to find out the locations*").withStyle(ChatFormatting.LIGHT_PURPLE));
            }
            return;
        }

        if (isComplexMap(stack)) {
            CompoundTag tag = stackData(stack);
            int stage = tag.getInt(MAP_PROGRESS);
            event.getToolTip().add(Component.literal("Complete the 3 stages of the map.")
                .withStyle(ChatFormatting.GOLD));
            event.getToolTip().add(Component.literal("Creature Test")
                .withStyle(stage > 0 ? ChatFormatting.GREEN : ChatFormatting.RED));
            event.getToolTip().add(Component.literal("Biome Test")
                .withStyle(stage > 1 ? ChatFormatting.GREEN : ChatFormatting.RED));
            event.getToolTip().add(Component.literal("Alignment Test")
                .withStyle(stage > 2 ? ChatFormatting.GREEN : ChatFormatting.RED));
            if (stage == 0 && tag.contains("MapEntityType")) {
                int index = Math.floorMod(tag.getInt("MapEntityType"), COMPLEX_CREATURES.length);
                event.getToolTip().add(Component.literal("Find " + tag.getInt("MapEntityNum")
                    + " nearby " + simpleEntityName(COMPLEX_CREATURES[index]) + "."));
            } else if (stage == 1 && tag.contains("MapBiome")) {
                event.getToolTip().add(Component.literal("Find a " + tag.getString("MapBiome") + " biome."));
            } else if (stage == 2) {
                event.getToolTip().add(Component.literal("Use an Alignment Dial to finish the map."));
            }
        }
    }

    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {
        Player player = event.getEntity();
        if (player.level().isClientSide || !(player instanceof ServerPlayer serverPlayer)) return;
        ItemStack stack = event.getItemStack();
        InteractionHand hand = event.getHand();

        if (activateAncientMap(serverPlayer, stack)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (activateComplexMap(serverPlayer, stack)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (activateElementStone(serverPlayer, stack, hand)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (activateTrialItem(serverPlayer, stack)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }
    }

    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onRightClickBlock(PlayerInteractEvent.RightClickBlock event) {
        Player player = event.getEntity();
        if (player.level().isClientSide || !(player instanceof ServerPlayer serverPlayer)) return;
        Level level = player.level();
        BlockPos pos = event.getPos();
        ItemStack held = event.getItemStack();

        if (isBlock(level, pos, ALIGNMENT_TILE)) {
            if (rotateAlignmentRing(level, pos)) event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (isBlock(level, pos, ALIGNMENT_DIAL)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            if (isAlignmentReadyMap(held)) {
                useAlignmentDial(serverPlayer, pos, held, event.getHand());
            } else {
                resetAlignmentDial(serverPlayer, pos);
            }
            return;
        }
        if (isBlock(level, pos, ARENA_BLOCK)) {
            if (useBossArena(serverPlayer, pos, held)) event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (isBlock(level, pos, TRIAL_GATE)) {
            if (useTrialGate(serverPlayer, held)) event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }
    }

    private static boolean activateAncientMap(ServerPlayer player, ItemStack mapStack) {
        String[] rule = null;
        for (String[] candidate : ANCIENT_MAPS) {
            if (isItem(mapStack, candidate[0])) {
                rule = candidate;
                break;
            }
        }
        if (rule == null) return false;

        if (!hasBiomeType(player.level(), player.blockPosition(), rule[1])) {
            message(player, "This biome does not match the clue.", ChatFormatting.DARK_RED);
            return true;
        }

        int slot = findInventoryItem(player, rule[2]);
        if (slot < 0) {
            message(player, "No encounter spawn item found.", ChatFormatting.DARK_RED);
            return true;
        }

        if (Boolean.parseBoolean(rule[4])) {
            EntityType<?> elaraType = entityType(ELARA_ENTITY);
            if (elaraType == null) {
                message(player, "The Elara encounter entity is not registered.", ChatFormatting.RED);
                return true;
            }
            Entity elara = elaraType.create(player.level());
            if (elara == null) return true;
            boolean ocean = hasBiomeType(player.level(), player.blockPosition(), "OCEAN");
            elara.moveTo(player.getX(), player.getY() + 5.0D, player.getZ(), player.getYRot(), player.getXRot());
            if (!ocean) setElaraForm(elara, (byte) 1);
            player.level().addFreshEntity(elara);
            player.getInventory().getItem(slot).shrink(1);
            message(player, "The ancient map has summoned Elara.", ChatFormatting.GOLD);
            return true;
        }

        if (!wearingCelestialHeadguard(player) && !wearingAnyCompleteArmorSet(player)) {
            message(player, "You must wear a Celestial Headguard or a complete armor set to enter the arena.", ChatFormatting.DARK_RED);
            return true;
        }
        Item token = item(rule[3]);
        if (token == Items.AIR) {
            message(player, "The map's boss token is not registered.", ChatFormatting.RED);
            return true;
        }
        if (!teleportToCelestialVoid(player, 25.5D, 31.5D, 31.5D)) return true;
        player.getInventory().setItem(slot, new ItemStack(token));
        message(player, "Welcome to the Grand Celestial Arena.", ChatFormatting.DARK_BLUE);
        return true;
    }

    private static int findInventoryItem(Player player, String registryId) {
        for (int slot = 0; slot < player.getInventory().items.size(); slot++) {
            if (isItem(player.getInventory().getItem(slot), registryId)) return slot;
        }
        return -1;
    }

    private static boolean wearingCelestialHeadguard(Player player) {
        return CELESTIAL_HEADGUARD != null && !CELESTIAL_HEADGUARD.isBlank()
            && isItem(player.getItemBySlot(net.minecraft.world.entity.EquipmentSlot.HEAD), CELESTIAL_HEADGUARD);
    }

    private static boolean wearingAnyCompleteArmorSet(Player player) {
        for (String[] set : ARMOR_SETS) {
            boolean complete = true;
            for (String piece : set) {
                boolean found = false;
                for (ItemStack worn : player.getArmorSlots()) {
                    if (isItem(worn, piece)) {
                        found = true;
                        break;
                    }
                }
                if (!found) {
                    complete = false;
                    break;
                }
            }
            if (complete) return true;
        }
        return false;
    }

    private static boolean activateComplexMap(ServerPlayer player, ItemStack stack) {
        if (!isComplexMap(stack)) return false;
        CompoundTag tag = stackData(stack);
        int stage = tag.getInt(MAP_PROGRESS);

        if (stage == 0) {
            if (!tag.contains("MapEntityType")) {
                List<Integer> available = new ArrayList<>();
                for (int index = 0; index < COMPLEX_CREATURES.length; index++) {
                    if (!COMPLEX_CREATURES[index].isBlank()
                        && entityType(COMPLEX_CREATURES[index]) != null) {
                        available.add(index);
                    }
                }
                if (available.isEmpty()) {
                    message(player, "The port has no registered creatures for this map test.", ChatFormatting.RED);
                    return true;
                }
                tag.putInt("MapEntityType", available.get(player.getRandom().nextInt(available.size())));
                tag.putInt("MapEntityNum", 1 + player.getRandom().nextInt(3));
            }
            int typeIndex = Math.floorMod(tag.getInt("MapEntityType"), COMPLEX_CREATURES.length);
            String entityId = COMPLEX_CREATURES[typeIndex];
            EntityType<?> expected = entityType(entityId);
            if (expected == null) {
                message(player, "The map's creature test cannot be resolved in this port.", ChatFormatting.RED);
                saveStackData(stack, tag);
                return true;
            }
            int detected = player.level().getEntitiesOfClass(Entity.class,
                player.getBoundingBox().inflate(6.0D), entity -> entity.getType() == expected).size();
            int needed = Math.max(1, tag.getInt("MapEntityNum"));
            if (detected >= needed) {
                tag.putInt(MAP_PROGRESS, 1);
                tag.putString("MapBiome", COMPLEX_BIOMES[player.getRandom().nextInt(COMPLEX_BIOMES.length)]);
                message(player, "Map progress has been made!", ChatFormatting.GOLD);
            } else {
                message(player, "Required creatures not detected. Use near " + needed + " " + simpleEntityName(entityId) + ".", ChatFormatting.RED);
            }
            saveStackData(stack, tag);
            return true;
        }

        if (stage == 1) {
            String biome = tag.getString("MapBiome");
            if (hasBiomeType(player.level(), player.blockPosition(), biome)) {
                tag.putInt(MAP_PROGRESS, 2);
                tag.putInt("MapNorth", 30 + player.getRandom().nextInt(40));
                tag.putInt("MapEast", 30 + player.getRandom().nextInt(40));
                tag.putInt("MapSouth", 30 + player.getRandom().nextInt(40));
                tag.putInt("MapWest", 30 + player.getRandom().nextInt(40));
                tag.putInt("MapDirection", player.getRandom().nextInt(4));
                message(player, "Map progress has been made! Take the map to an Alignment Dial.", ChatFormatting.GOLD);
            } else {
                message(player, "Biome does not match the map. Use in a " + biome + " biome.", ChatFormatting.RED);
            }
            saveStackData(stack, tag);
            return true;
        }

        message(player, "Complete the Alignment Dial test to finish this map.", ChatFormatting.LIGHT_PURPLE);
        return true;
    }

    private static boolean isComplexMap(ItemStack stack) {
        for (String map : COMPLEX_MAPS) if (isItem(stack, map)) return true;
        return false;
    }

    private static boolean isAlignmentReadyMap(ItemStack stack) {
        return isComplexMap(stack) && stackData(stack).getInt(MAP_PROGRESS) == 2;
    }

    private static String simpleEntityName(String registryId) {
        if (registryId == null || registryId.isBlank()) return "creature";
        String value = registryId.substring(registryId.indexOf(':') + 1);
        return value.replace('_', ' ');
    }

    private static boolean activateElementStone(ServerPlayer player, ItemStack stack, InteractionHand hand) {
        if (!isItem(stack, UNPOWERED_STONE)) return false;
        CompoundTag tag = stackData(stack);
        if (!tag.contains("BiomeName1")) {
            List<String> candidates = new ArrayList<>(List.of(BIOME_REQUIREMENTS));
            for (int index = candidates.size() - 1; index > 0; index--) {
                Collections.swap(candidates, index, player.getRandom().nextInt(index + 1));
            }
            for (int index = 0; index < 5; index++) {
                tag.putString("BiomeName" + index, candidates.get(index));
                tag.putBoolean("BiomeComplete" + index, false);
            }
            saveStackData(stack, tag);
            message(player, "The Element Stone has revealed five biome requirements.", ChatFormatting.GOLD);
            return true;
        }

        int completed = 0;
        for (int index = 0; index < 5; index++) {
            String biome = tag.getString("BiomeName" + index);
            if (!tag.getBoolean("BiomeComplete" + index)
                && hasBiomeType(player.level(), player.blockPosition(), biome)) {
                tag.putBoolean("BiomeComplete" + index, true);
                player.level().playSound(null, player.blockPosition(),
                    net.minecraft.sounds.SoundEvents.EXPERIENCE_ORB_PICKUP,
                    net.minecraft.sounds.SoundSource.PLAYERS, 1.0F, 1.0F);
            }
            if (tag.getBoolean("BiomeComplete" + index)) completed++;
        }

        saveStackData(stack, tag);
        if (completed == 5) {
            Item powered = item(POWERED_STONE);
            if (powered == Items.AIR) {
                message(player, "The powered Element Stone is not registered.", ChatFormatting.RED);
            } else {
                player.setItemInHand(hand, new ItemStack(powered));
                message(player, "The Element Stone is fully powered.", ChatFormatting.GREEN);
            }
        } else {
            message(player, "Element Stone progress: " + completed + "/5 biome types visited.", ChatFormatting.GOLD);
        }
        return true;
    }

    private static boolean activateTrialItem(ServerPlayer player, ItemStack stack) {
        if (!matchesTrialItem(stack)) return false;
        if (player.level().dimension() == Level.OVERWORLD) {
            teleportToCelestialVoid(player, 521.0D, 32.0D, 527.0D);
        }
        return true;
    }

    private static boolean matchesTrialItem(ItemStack stack) {
        for (String[] trial : TRIALS) if (isItem(stack, trial[0])) return true;
        return false;
    }

    private static boolean useBossArena(ServerPlayer player, BlockPos pos, ItemStack held) {
        if (player.isCrouching() || !player.level().dimension().location().equals(id(CELESTIAL_VOID))) return false;
        if (pos.getX() >= 350) {
            teleport(player, Level.OVERWORLD.location(), 0.0D, 0.0D, 0.0D);
            return true;
        }
        if (pos.getZ() > 0) {
            teleport(player, Level.OVERWORLD.location(), 0.0D, 0.0D, 0.0D);
            return true;
        }

        if (ARENA_CARD != null && isItem(held, ARENA_CARD)) {
            held.shrink(1);
            teleportToCelestialVoid(player, 25.5D, 61.2D, -33.0D);
            return true;
        }

        String[] selected = null;
        for (String[] rule : BOSS_TOKENS) {
            if (isItem(held, rule[0])) {
                selected = rule;
                break;
            }
        }
        if (selected == null) return false;

        EntityType<?> bossType = entityType(selected[1]);
        if (bossType == null) {
            message(player, selected[2] + " is not registered in this port.", ChatFormatting.RED);
            return true;
        }
        boolean occupied = !player.level().getEntitiesOfClass(Player.class, BOSS_ARENA,
            other -> other != player && !other.isSpectator()).isEmpty();
        if (occupied) {
            message(player, "The arena is currently in use.", ChatFormatting.RED);
            return true;
        }

        ServerLevel level = player.serverLevel();
        for (Mob mob : level.getEntitiesOfClass(Mob.class, BOSS_ARENA)) mob.discard();
        Entity boss = bossType.create(level);
        if (boss == null) return true;
        boss.moveTo(25.5D, 62.2D, -90.0D, player.getYRot(), player.getXRot());
        level.addFreshEntity(boss);
        held.shrink(1);
        player.teleportTo(level, 25.5D, 61.2D, -73.0D, Set.of(), player.getYRot(), player.getXRot());
        message(player, "You challenge " + selected[2] + "!", ChatFormatting.AQUA);
        return true;
    }

    private static boolean useTrialGate(ServerPlayer player, ItemStack held) {
        if (player.isCrouching()) return false;
        for (String[] trial : TRIALS) {
            if (!isItem(held, trial[0])) continue;
            EntityType<?> observerType = entityType(TRIAL_OBSERVER);
            if (observerType == null) {
                message(player, "The Trial Observer is not registered.", ChatFormatting.RED);
                return true;
            }
            ServerLevel level = player.serverLevel();
            for (LivingEntity living : level.getEntitiesOfClass(LivingEntity.class, TRIAL_ARENA,
                candidate -> !(candidate instanceof Player))) {
                living.discard();
            }
            Entity observer = observerType.create(level);
            if (observer == null) return true;
            observer.moveTo(522.0D, 75.0D, 438.0D, 0.0F, 0.0F);
            observer.getPersistentData().putInt(OBSERVER_TYPE_KEY, Integer.parseInt(trial[1]));
            observer.getPersistentData().putInt(OBSERVER_STAGE_KEY, 0);
            if (observer instanceof Mob mob) mob.setNoAi(true);
            level.addFreshEntity(observer);
            held.shrink(1);
            player.teleportTo(level, 521.5D, 62.0D, 450.0D, Set.of(), player.getYRot(), player.getXRot());
            message(player, "Trial of the " + trial[2] + " begins.", ChatFormatting.DARK_AQUA);
            return true;
        }
        if (ARENA_CARD != null && isItem(held, ARENA_CARD)) {
            held.shrink(1);
            player.teleportTo(player.serverLevel(), 521.5D, 62.0D, 464.0D, Set.of(), player.getYRot(), player.getXRot());
            return true;
        }
        return false;
    }

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {
        Entity entity = event.getEntity();
        if (entity.level().isClientSide || !sameId(BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType()), TRIAL_OBSERVER)) return;
        if (!(entity.level() instanceof ServerLevel level)) return;
        if (level.getDifficulty() == net.minecraft.world.Difficulty.PEACEFUL) {
            entity.discard();
            return;
        }

        entity.setPos(522.0D, 75.0D, 438.0D);
        entity.setDeltaMovement(0.0D, 0.0D, 0.0D);
        entity.fallDistance = -1.0F;
        if (entity instanceof Mob mob) mob.setNoAi(true);

        if (entity.tickCount % 15 == 0) {
            for (Player player : level.getEntitiesOfClass(Player.class, TRIAL_ARENA)) {
                if (player.getAbilities().flying && !level.getServer().getPlayerList().isOp(player.getGameProfile())) {
                    player.hurt(level.damageSources().magic(), player.getMaxHealth() * 0.75F);
                    message(player, "Flying is prohibited in the trial. Cheaters will be punished!", ChatFormatting.RED);
                }
            }
        }

        if (entity.tickCount % 40 != 0) return;
        // The legacy check used EntityLiving, which excluded players; modern Player
        // extends LivingEntity, so explicitly filter participants out of the wave check.
        boolean arenaEmpty = level.getEntitiesOfClass(LivingEntity.class, TRIAL_ARENA,
            living -> living != entity && !(living instanceof Player)).isEmpty();
        if (!arenaEmpty) return;

        CompoundTag data = entity.getPersistentData();
        int stage = data.getInt(OBSERVER_STAGE_KEY);
        if (stage >= 7) {
            for (Player player : level.getEntitiesOfClass(Player.class, TRIAL_ARENA)) {
                message(player, "The trial has been completed.", ChatFormatting.GOLD);
            }
            entity.discard();
            return;
        }
        stage++;
        data.putInt(OBSERVER_STAGE_KEY, stage);
        summonTrialWave(level, entity, data.getInt(OBSERVER_TYPE_KEY), stage);
    }

    private static void summonTrialWave(ServerLevel level, Entity observer, int eventType, int stage) {
        String[] trial = null;
        for (String[] candidate : TRIALS) {
            if (Integer.parseInt(candidate[1]) == eventType) {
                trial = candidate;
                break;
            }
        }
        if (trial == null) {
            for (Player player : level.getEntitiesOfClass(Player.class, TRIAL_ARENA)) {
                message(player, "This trial type is missing one or more creature registrations.", ChatFormatting.RED);
            }
            observer.getPersistentData().putInt(OBSERVER_STAGE_KEY, 7);
            return;
        }

        String announcement;
        int basic = 0, deviant = 0, titan = 0;
        switch (stage) {
            case 1 -> { announcement = "The first wave has arrived."; basic = 10; }
            case 2 -> { announcement = "The deviant wave has arrived."; deviant = 6; }
            case 3 -> { announcement = "The super mutated wave has arrived."; titan = 2; }
            case 4 -> { announcement = "The second deviant wave has arrived."; deviant = 10; }
            case 5 -> { announcement = "The second super mutated wave has arrived."; titan = 5; }
            case 6 -> { announcement = "The mixed wave has arrived."; deviant = 5; titan = 5; }
            case 7 -> { announcement = "The final wave has arrived."; basic = 2; deviant = 2; titan = 2; }
            default -> { return; }
        }
        for (Player player : level.getEntitiesOfClass(Player.class, TRIAL_ARENA)) {
            message(player, announcement, ChatFormatting.GOLD);
        }
        for (int count = 0; count < basic; count++) spawnTrialCreature(level, trial[3], false);
        for (int count = 0; count < deviant; count++) spawnTrialCreature(level, trial[4], false);
        for (int count = 0; count < titan; count++) spawnTrialCreature(level, trial[5], true);
        if (stage == 7) spawnTrialCreatureAt(level, trial[5], true, new BlockPos(522, 65, 438));
    }

    private static void spawnTrialCreature(ServerLevel level, String registryId, boolean superMutant) {
        spawnTrialCreatureAt(level, registryId, superMutant, safeTrialSpawn(level));
    }

    private static void spawnTrialCreatureAt(ServerLevel level, String registryId, boolean superMutant, BlockPos spawn) {
        EntityType<?> type = entityType(registryId);
        if (type == null) return;
        Entity entity = type.create(level);
        if (entity == null) return;
        entity.moveTo(spawn.getX() + 0.5D, spawn.getY(), spawn.getZ() + 0.5D,
            level.getRandom().nextFloat() * 360.0F, 0.0F);
        if (superMutant) {
            entity.getPersistentData().putInt("Mutation", 1);
            entity.getPersistentData().putInt("modport_legacy_mutation", 1);
        }
        level.addFreshEntity(entity);
    }

    private static BlockPos safeTrialSpawn(ServerLevel level) {
        for (int attempt = 0; attempt < 64; attempt++) {
            BlockPos candidate = new BlockPos(500 + level.getRandom().nextInt(44), 63,
                420 + level.getRandom().nextInt(34));
            if (level.isEmptyBlock(candidate) && !level.isEmptyBlock(candidate.below())) return candidate;
        }
        return new BlockPos(522, 63, 438);
    }

    private static void resetAlignmentDial(ServerPlayer player, BlockPos center) {
        int rings = initializeAlignmentRings(player.level(), center);
        if (rings == 0) {
            message(player, "No complete alignment rings were found around this dial.", ChatFormatting.RED);
        } else {
            message(player, "The alignment dials have been reset.", ChatFormatting.GOLD);
        }
    }

    private static int countAlignmentRings(Level level, BlockPos center) {
        int count = 0;
        for (int radius = 1; radius <= 15; radius++) {
            List<BlockPos> ring = ringPositions(center, radius);
            if (ring.stream().anyMatch(pos -> !isBlock(level, pos, ALIGNMENT_TILE))) break;
            count++;
        }
        return count;
    }

    private static boolean useAlignmentDial(ServerPlayer player, BlockPos center, ItemStack map, InteractionHand hand) {
        CompoundTag tag = stackData(map);
        if (tag.getInt(MAP_PROGRESS) != 2) return true;
        if (!tag.contains("MapDirection")) {
            tag.putInt("MapDirection", player.getRandom().nextInt(4));
            saveStackData(map, tag);
        }
        if (!tag.contains("MapRingCount")) {
            int rings = countAlignmentRings(player.level(), center);
            if (rings == 0) rings = initializeAlignmentRings(player.level(), center);
            if (rings == 0) {
                message(player, "No complete alignment rings were found around this dial.", ChatFormatting.RED);
                return true;
            }
            tag.putInt("MapRingCount", rings);
            saveStackData(map, tag);
            message(player, "Alignment started. Direction: " + directionName(tag.getInt("MapDirection")) + ".", ChatFormatting.GOLD);
            return true;
        }

        int rings = tag.getInt("MapRingCount");
        boolean aligned = true;
        for (int radius = 1; radius <= rings; radius++) {
            BlockPos target = directionPosition(center, radius, tag.getInt("MapDirection"));
            if (!isBlock(player.level(), target, ALIGNMENT_TILE) || !isActive(player.level().getBlockState(target))) {
                aligned = false;
                break;
            }
        }
        if (!aligned) {
            message(player, "The dials must point " + directionName(tag.getInt("MapDirection")) + ".", ChatFormatting.GOLD);
            return true;
        }

        Item token = item(MAZE_TOKEN);
        if (token == Items.AIR) {
            message(player, "The maze token is not registered.", ChatFormatting.RED);
            return true;
        }
        if (!teleportToCelestialVoid(player, 1465.0D, 65.0D, 431.0D)) return true;
        player.setItemInHand(hand, new ItemStack(token));
        message(player, "The alignment is complete. The maze token is yours.", ChatFormatting.GREEN);
        return true;
    }

    private static int initializeAlignmentRings(Level level, BlockPos center) {
        int count = 0;
        for (int radius = 1; radius <= 15; radius++) {
            List<BlockPos> ring = ringPositions(center, radius);
            if (ring.stream().anyMatch(pos -> !isBlock(level, pos, ALIGNMENT_TILE))) break;
            for (BlockPos pos : ring) setActive(level, pos, false);
            BlockPos selected = ring.get(level.getRandom().nextInt(ring.size()));
            setActive(level, selected, true);
            count++;
        }
        return count;
    }

    private static boolean rotateAlignmentRing(Level level, BlockPos clicked) {
        if (ALIGNMENT_DIAL == null || ALIGNMENT_DIAL.isBlank()) return false;
        for (int dx = -15; dx <= 15; dx++) {
            for (int dz = -15; dz <= 15; dz++) {
                BlockPos center = clicked.offset(dx, 0, dz);
                if (!isBlock(level, center, ALIGNMENT_DIAL)) continue;
                int radius = Math.max(Math.abs(dx), Math.abs(dz));
                if (radius < 1) return false;
                List<BlockPos> ring = ringPositions(center, radius);
                if (ring.stream().anyMatch(pos -> !isBlock(level, pos, ALIGNMENT_TILE))) return false;
                int active = -1;
                for (int index = 0; index < ring.size(); index++) {
                    if (isActive(level.getBlockState(ring.get(index)))) {
                        active = index;
                        break;
                    }
                }
                int next = active < 0 ? ring.indexOf(clicked) : Math.floorMod(active - 1, ring.size());
                if (next < 0) return false;
                if (active >= 0) setActive(level, ring.get(active), false);
                setActive(level, ring.get(next), true);
                return true;
            }
        }
        return false;
    }

    private static List<BlockPos> ringPositions(BlockPos center, int radius) {
        List<BlockPos> positions = new ArrayList<>();
        for (int x = -radius; x <= radius; x++) positions.add(center.offset(x, 0, -radius));
        for (int z = -radius + 1; z <= radius; z++) positions.add(center.offset(radius, 0, z));
        for (int x = radius - 1; x >= -radius; x--) positions.add(center.offset(x, 0, radius));
        for (int z = radius - 1; z > -radius; z--) positions.add(center.offset(-radius, 0, z));
        return positions;
    }

    private static BlockPos directionPosition(BlockPos center, int radius, int direction) {
        return switch (Math.floorMod(direction, 4)) {
            case 0 -> center.offset(0, 0, -radius);
            case 1 -> center.offset(radius, 0, 0);
            case 2 -> center.offset(-radius, 0, 0);
            default -> center.offset(0, 0, radius);
        };
    }

    private static String directionName(int direction) {
        return switch (Math.floorMod(direction, 4)) {
            case 0 -> "North";
            case 1 -> "East";
            case 2 -> "West";
            default -> "South";
        };
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    private static void setActive(Level level, BlockPos pos, boolean active) {
        BlockState state = level.getBlockState(pos);
        Property property = state.getBlock().getStateDefinition().getProperty("active");
        if (property == null) return;
        level.setBlock(pos, state.setValue(property, Boolean.valueOf(active)), 3);
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    private static boolean isActive(BlockState state) {
        Property property = state.getBlock().getStateDefinition().getProperty("active");
        return property != null && Boolean.TRUE.equals(state.getValue(property));
    }

    private static boolean hasBiomeType(Level level, BlockPos pos, String type) {
        Holder<Biome> biome = level.getBiome(pos);
        String normalized = type.toLowerCase(java.util.Locale.ROOT);
        String[] aliases = switch (normalized) {
            case "mesa" -> new String[] {"mesa", "badlands"};
            case "void" -> new String[] {"void", "end"};
            case "hot" -> new String[] {"hot", "desert", "badlands", "savanna", "nether"};
            case "cold" -> new String[] {"cold", "snowy", "frozen", "ice", "taiga", "grove"};
            case "snowy" -> new String[] {"snowy", "frozen", "ice", "grove", "snow"};
            case "ocean" -> new String[] {"ocean"};
            case "mountain" -> new String[] {"mountain", "peaks", "windswept"};
            case "mushroom" -> new String[] {"mushroom"};
            case "end" -> new String[] {"end"};
            case "swamp" -> new String[] {"swamp", "mangrove"};
            case "savanna" -> new String[] {"savanna"};
            case "forest" -> new String[] {"forest", "wooded"};
            case "coniferous" -> new String[] {"coniferous", "taiga", "grove", "pine"};
            case "spooky" -> new String[] {"spooky", "dark_forest", "soul_sand_valley", "deep_dark"};
            case "dense" -> new String[] {"dense", "dark_forest", "jungle", "old_growth"};
            case "sparse" -> new String[] {"sparse", "plains", "savanna"};
            case "magical" -> new String[] {"magical", "crystal", "mystic", "enchanted"};
            case "nether" -> new String[] {"nether", "crimson", "warped", "basalt", "soul_sand"};
            default -> new String[] {normalized};
        };
        for (String alias : aliases) {
            for (String namespace : new String[] {"c", "forge", "neoforge"}) {
                TagKey<Biome> tag = TagKey.create(Registries.BIOME,
                    ResourceLocation.fromNamespaceAndPath(namespace, "is_" + alias));
                if (biome.is(tag)) return true;
            }
        }

        ResourceLocation biomeId = biome.unwrapKey().map(ResourceKey::location).orElse(null);
        String path = biomeId == null ? "" : biomeId.getPath();
        if (normalized.equals("void") && level.dimension().location().getPath().contains("void")) return true;
        if (normalized.equals("end") && level.dimension() == Level.END) return true;
        for (String alias : aliases) if (path.contains(alias)) return true;
        return false;
    }
}
"#;

    let replacements = [
        ("@@PACKAGE@@", package.to_owned()),
        ("@@MODID@@", mod_id.to_owned()),
        ("@@ANCIENT_MAPS@@", java_rows(&ancient_maps)),
        ("@@COMPLEX_MAPS@@", java_strings(&plan.complex_maps)),
        ("@@BOSS_TOKENS@@", java_rows(&bosses)),
        ("@@TRIALS@@", java_rows(&trials)),
        ("@@COMPLEX_CREATURES@@", java_strings(&complex_creatures)),
        ("@@ARMOR_SETS@@", java_rows(&armor_sets)),
        ("@@UNPOWERED_STONE@@", plan.element_stone_unpowered.clone().unwrap_or_default()),
        ("@@POWERED_STONE@@", plan.element_stone_powered.clone().unwrap_or_default()),
        ("@@ARENA_BLOCK@@", plan.arena_block.clone().unwrap_or_default()),
        ("@@ARENA_CARD@@", plan.arena_card.clone().unwrap_or_default()),
        ("@@TRIAL_GATE@@", plan.trial_gate.clone().unwrap_or_default()),
        ("@@TRIAL_OBSERVER@@", plan.trial_observer.clone().unwrap_or_default()),
        ("@@ALIGNMENT_DIAL@@", plan.alignment_dial.clone().unwrap_or_default()),
        ("@@ALIGNMENT_TILE@@", plan.alignment_tile.clone().unwrap_or_default()),
        ("@@MAZE_TOKEN@@", plan.maze_token.clone().unwrap_or_default()),
        ("@@ELARA_ENTITY@@", plan.elara_entity.clone().unwrap_or_default()),
        ("@@CELESTIAL_HEADGUARD@@", plan.celest_headguard.clone().unwrap_or_default()),
    ];
    replacements.into_iter().fold(template.to_owned(), |java, (key, value)| java.replace(key, &value))
}

pub fn write_lost_infinity_progression_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeLostInfinityProgressionPlan,
) -> anyhow::Result<Vec<String>> {
    let relative = format!(
        "src/main/java/{}/combat/LostInfinityProgressionEvents.java",
        package.replace('.', "/")
    );
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, generate_lost_infinity_progression_java(package, mod_id, plan))?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods::lost_infinity::progression::{
        discover_lost_infinity_progression_plan, NativeLostInfinityProgressionPlan,
    };

    fn fixture_plan() -> NativeLostInfinityProgressionPlan {
        let items = [
            "lostinfinity:map_corruption", "lostinfinity:jeweledskulltrophy",
            "lostinfinity:token_urogo", "lostinfinity:element_stone_unpowered",
            "lostinfinity:element_stone", "lostinfinity:trialblaze", "lostinfinity:arenacard",
            "lostinfinity:map_ambition", "lostinfinity:maze_token",
        ].iter().map(|value| (*value).to_owned()).collect::<Vec<_>>();
        let blocks = [
            "lostinfinity:arena_summoner", "lostinfinity:trialgate",
            "lostinfinity:alignment_dial_game", "lostinfinity:alignment_tile",
        ].iter().map(|value| (*value).to_owned()).collect::<Vec<_>>();
        let entities = vec![
            ("EntityTrialObserver".to_owned(), "lostinfinity:trial_observer".to_owned()),
            ("EntityDeviantBlaze".to_owned(), "lostinfinity:deviant_blaze".to_owned()),
            ("EntityTitanBlaze".to_owned(), "lostinfinity:titan_blaze".to_owned()),
            ("EntityUrogo".to_owned(), "lostinfinity:urogo".to_owned()),
            ("EntityElara".to_owned(), "lostinfinity:elara".to_owned()),
        ];
        discover_lost_infinity_progression_plan(&items, &blocks, &[], &entities, "lis")
            .expect("feature fixture should resolve")
    }

    #[test]
    fn emits_all_four_progression_families_and_the_seven_trial_waves() {
        let java = generate_lost_infinity_progression_java("com.example", "lis", &fixture_plan());
        for expected in [
            "package com.example.combat;",
            "new String[][]",
            "lis:map_corruption",
            "lis:element_stone_unpowered",
            "lis:trial_observer",
            "lis:arena_summoner",
            "stage >= 7",
            "The final wave has arrived.",
            "MapProgress",
            "MapDirection",
            "BiomeComplete",
            "alignment_dial_game",
            "resetAlignmentDial",
            "countAlignmentRings",
            "isAlignmentReadyMap",
            "Math.floorMod(active - 1, ring.size())",
            "case 2 -> \"West\"",
            "default -> \"South\"",
            "celestialvoid",
            "ItemTooltipEvent",
            "addProgressionTooltip",
            "living != entity && !(living instanceof Player)",
            "getPlayerList().isOp(player.getGameProfile())",
            "setElaraForm",
            "DataComponents.CUSTOM_DATA",
        ] {
            assert!(java.contains(expected), "generated progression runtime lacks {expected}");
        }
        assert!(!java.contains("@@"), "all runtime template placeholders must be resolved");
        assert!(!java.contains("getOrCreateTag"), "generated runtime must use 1.21.1 custom-data components");
        assert!(!java.contains("hasPermissions(2)"), "generated runtime must use the current permission API");
    }

    #[test]
    fn alignment_and_trial_logic_is_server_event_driven_and_bounded() {
        let java = generate_lost_infinity_progression_java("com.example", "lis", &fixture_plan());
        assert!(java.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(java.contains("EntityTickEvent.Post"));
        assert!(java.contains("attempt < 64"), "spawn selection must not retain the legacy unbounded loop");
        assert!(java.contains("MapRingCount"));
        assert!(java.contains("setActive(level"));
        assert!(java.contains("data.putInt(OBSERVER_STAGE_KEY, stage)"));
    }
}
