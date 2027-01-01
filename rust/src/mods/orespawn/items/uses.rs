//! Hand-ported use behaviours of OreSpawn utility items that are plain items after conversion:
//! Thunder Staff, Squid Zooka, Step Up/Down/Across (stair/bridge), Instant Shelter and Miner's Dream.

use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn shelter_chest(source: &str) -> String {
    let line = crate::parsing::regex_cache::cached_regex(r"chest\.func_70299_a\((\d+), new ItemStack\(((?:Items|Blocks)\.field_\w+|OreSpawnMain\.\w+)(?:, (\d+))?\)\);").unwrap();
    let mut out = String::new();
    for c in line.captures_iter(source) {
        let id = if let Some(rest) = c[2].strip_prefix("OreSpawnMain.") {
            match rest { "MyOreSaltBlock" => Some("orespawn:orespawn_oresaltblock".to_owned()), _ => None }
        } else {
            crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(&c[2])
        };
        let Some(id) = id else { continue };
        let count = c.get(3).map_or(1, |m| m.as_str().parse::<i32>().unwrap_or(1));
        out.push_str(&format!("                chest.setItem({}, stack(\"{id}\", {count}));\n", &c[1]));
    }
    out
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let package_path = package.replace('.', "/");
    let items = output_root.join("src/main/java").join(&package_path).join("registry/ModItems.java");
    let Ok(items_text) = fs::read_to_string(&items) else { return Ok(0) };
    if !["orespawn_thunderstaff", "orespawn_squidzooka", "orespawn_instantshelter", "orespawn_minersdream"].iter().any(|n| items_text.contains(&format!("\"{n}\""))) {
        return Ok(0);
    }
    let chest = java_files.get("InstantShelter").and_then(|p| fs::read_to_string(p).ok()).map(|s| shelter_chest(&s)).unwrap_or_default();
    let java = TEMPLATE.replace("{package}", package).replace("{mod_id}", mod_id).replace("{shelter_chest}", &chest);
    let dir = output_root.join("src/main/java").join(&package_path).join("combat");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("LegacyItemUses.java"), java)?;
    Ok(1)
}

const TEMPLATE: &str = r#"package {package}.combat;

import {package}.entity.ConvertedProjectileLaserBall;
import {package}.entity.ConvertedProjectileThunderBolt;
import {package}.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.ChestBlock;
import net.minecraft.world.level.block.FurnaceBlock;
import net.minecraft.world.level.block.entity.ChestBlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Use behaviours of OreSpawn's utility items, ported by hand from their original item classes. */
@EventBusSubscriber(modid = "{mod_id}")
public final class LegacyItemUses {
    private LegacyItemUses() {}

    private static String path(ItemStack stack) {
        return BuiltInRegistries.ITEM.getKey(stack.getItem()).getPath();
    }

    private static ItemStack stack(String id, int count) {
        return new ItemStack(BuiltInRegistries.ITEM.get(ResourceLocation.parse(id)), count);
    }

    private static BlockState block(String id, BlockState fallback) {
        Block block = BuiltInRegistries.BLOCK.get(ResourceLocation.parse(id));
        return block == Blocks.AIR ? fallback : block.defaultBlockState();
    }

    private static boolean isAir(Level level, BlockPos pos) {
        return level.getBlockState(pos).isAir();
    }

    @SubscribeEvent
    public static void onUse(PlayerInteractEvent.RightClickItem event) {
        Player player = event.getEntity();
        Level level = event.getLevel();
        ItemStack stack = event.getItemStack();
        String id = path(stack);
        if (!id.equals("orespawn_thunderstaff") && !id.equals("orespawn_squidzooka") && !id.equals("orespawn_raygun")) return;
        if (stack.getDamageValue() >= stack.getMaxDamage() - 1) return;
        if (!(level instanceof ServerLevel server)) {
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }
        if (id.equals("orespawn_thunderstaff")) {
            ConvertedProjectileThunderBolt bolt = new ConvertedProjectileThunderBolt(ModEntities.PROJECTILE_THUNDER_BOLT.get(), player, level);
            bolt.shootFromRotation(player, player.getXRot(), player.getYRot(), 0.0F, 4.5F, 0.5F);
            level.addFreshEntity(bolt);
        } else if (id.equals("orespawn_raygun")) {
            level.playSound(null, player.getX(), player.getY(), player.getZ(), SoundEvents.FIREWORK_ROCKET_LAUNCH, SoundSource.PLAYERS, 3.5F, 0.5F);
            ConvertedProjectileLaserBall ball = new ConvertedProjectileLaserBall(ModEntities.PROJECTILE_LASERBALL.get(), player, level);
            ball.setUpgraded();
            ball.shootFromRotation(player, player.getXRot(), player.getYRot(), 0.0F, 3.0F, 0.0F);
            level.addFreshEntity(ball);
            double yaw = Math.toRadians(player.getYRot() + 90.0F);
            player.push(Math.cos(yaw) * 0.6D, 0.3D, Math.sin(yaw) * 0.6D);
            player.hurtMarked = true;
        } else {
            level.playSound(null, player.getX(), player.getY(), player.getZ(), SoundEvents.GENERIC_EXPLODE.value(), SoundSource.PLAYERS, 0.5F, 0.5F);
            for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {
                var key = entry.getKey().location();
                if (!key.getNamespace().equals("{mod_id}") || !key.getPath().replace("_", "").endsWith("attacksquid")) continue;
                Entity squid = ((EntityType<?>) entry.getValue()).create(server);
                if (squid == null) break;
                Vec3 look = player.getLookAngle();
                squid.moveTo(player.getX() + look.x * 2.5D, player.getEyeY() - 0.2D + look.y * 2.5D, player.getZ() + look.z * 2.5D, player.getYRot(), 0.0F);
                squid.setDeltaMovement(look.scale(3.6D).add((level.random.nextFloat() - level.random.nextFloat()) * 0.05D,
                    (level.random.nextFloat() - level.random.nextFloat()) * 0.05D, (level.random.nextFloat() - level.random.nextFloat()) * 0.05D));
                level.addFreshEntity(squid);
                break;
            }
        }
        player.swing(event.getHand());
        stack.hurtAndBreak(1, player, EquipmentSlot.MAINHAND);
        event.setCancellationResult(InteractionResult.SUCCESS);
        event.setCanceled(true);
    }

    @SubscribeEvent
    public static void onBlockUse(PlayerInteractEvent.RightClickBlock event) {
        Player player = event.getEntity();
        Level level = event.getLevel();
        ItemStack stack = event.getItemStack();
        String id = path(stack);
        switch (id) {
            case "orespawn_stepup", "orespawn_stepdown", "orespawn_stepaccross", "orespawn_instantshelter", "orespawn_minersdream", "orespawn_instantgarden", "orespawn_elevator" -> {}
            default -> { return; }
        }
        event.setCancellationResult(InteractionResult.SUCCESS);
        event.setCanceled(true);
        if (level.isClientSide || event.getHand() != net.minecraft.world.InteractionHand.MAIN_HAND) return;
        BlockPos clicked = event.getPos();
        if (id.equals("orespawn_elevator")) {
            Entity elevator = ModEntities.ENTITY_HOVERBOARD.get().create(level);
            if (elevator == null) return;
            elevator.moveTo(clicked.getX() + 0.5D, clicked.getY() + 1.2D, clicked.getZ() + 0.5D, level.random.nextFloat() * 360.0F, 0.0F);
            level.addFreshEntity(elevator);
            if (!player.getAbilities().instabuild) stack.shrink(1);
            return;
        }
        boolean done = switch (id) {
            case "orespawn_instantgarden" -> garden(level, player, clicked);
            case "orespawn_stepup" -> steps(level, player, clicked, 1);
            case "orespawn_stepdown" -> steps(level, player, clicked, -1);
            case "orespawn_stepaccross" -> steps(level, player, clicked, 0);
            case "orespawn_instantshelter" -> shelter(level, player, clicked);
            default -> mine(level, player, clicked);
        };
        if (done) {
            level.playSound(null, player.getX(), player.getY(), player.getZ(), SoundEvents.GENERIC_EXPLODE.value(), SoundSource.PLAYERS, 1.0F, 1.5F);
            if (!player.getAbilities().instabuild) stack.shrink(1);
        }
    }

    /** Stair (slope 1), bridge (0) or descending stair (-1) of cobblestone with a torch every eighth step. */
    private static boolean steps(Level level, Player player, BlockPos clicked, int slope) {
        float f = (((player.getYRot() + 22.5F) % 360.0F) + 360.0F) % 360.0F / 45.0F;
        int[][] dirs = {{0, 1}, {-1, 1}, {-1, 0}, {-1, -1}, {0, -1}, {1, -1}, {1, 0}, {1, 1}};
        int[] d = dirs[Math.min(7, (int) f)];
        int x = clicked.getX(), y = clicked.getY() + 1, z = clicked.getZ();
        BlockState torch = block("{mod_id}:orespawn_extremetorch", Blocks.TORCH.defaultBlockState());
        for (int k = 1; k < 33; k++) {
            int yy = slope == 1 ? y + k - 1 : slope == 0 ? y - 1 : y - k - 1;
            BlockPos pos = new BlockPos(x + k * d[0], yy, z + k * d[1]);
            if (!isAir(level, pos)) break;
            level.setBlock(pos, Blocks.COBBLESTONE.defaultBlockState(), 2);
            if ((k - 1) % 8 == 0 && isAir(level, pos.above())) level.setBlock(pos.above(), torch, 2);
        }
        return true;
    }

    private static int[] horizontalDirection(Player player, BlockPos clicked) {
        int dirx = clicked.getX() < 0 ? -1 : 0, dirz = clicked.getZ() < 0 ? -1 : 0;
        int px = (int) (player.getX() + 0.99D * dirx), pz = (int) (player.getZ() + 0.99D * dirz);
        int dx = Integer.compare(clicked.getX() - px, 0), dz = Integer.compare(clicked.getZ() - pz, 0);
        if ((clicked.getX() - px != 0 && clicked.getZ() - pz != 0) || (dx == 0 && dz == 0)) return null;
        return new int[]{dx, dz, px, pz};
    }

    private static boolean shelter(Level level, Player player, BlockPos clicked) {
        int[] dir = horizontalDirection(player, clicked);
        if (dir == null) return false;
        int dx = dir[0], dz = dir[1], x = dir[2], z = dir[3], y = (int) player.getY() - 1;
        int width = 3, length = 3, height = 3;
        BlockState planks = Blocks.OAK_PLANKS.defaultBlockState();
        for (int i = -width; i <= width; i++) for (int j = -length; j <= length; j++) for (int k = 0; k <= height + 1; k++) {
            BlockPos pos = new BlockPos(x + i, y + k, z + j);
            BlockState state;
            if (k == height + 1) state = planks;
            else if (k == 0) state = Blocks.COBBLESTONE.defaultBlockState();
            else if (i != width && j != length && i != -width && j != -length) state = Blocks.AIR.defaultBlockState();
            else if (k == height) state = Blocks.GLASS.defaultBlockState();
            else if ((k == 1 || k == 2) && i == dx * width && j == dz * length) state = Blocks.AIR.defaultBlockState();
            else state = planks;
            level.setBlock(pos, state, 2);
        }
        Direction facing = Direction.getNearest(dx, 0, dz).getOpposite();
        int j = length - 1;
        BlockPos furnace = new BlockPos(x + 2 * dx + j * dz, y + 1, z + 2 * dz + j * dx);
        level.setBlock(furnace, Blocks.FURNACE.defaultBlockState().setValue(FurnaceBlock.FACING, facing), 3);
        level.setBlock(new BlockPos(x + dx + j * dz, y + 1, z + dz + j * dx), Blocks.CRAFTING_TABLE.defaultBlockState(), 3);
        BlockPos chestPos = new BlockPos(x + j * dz, y + 1, z + j * dx);
        level.setBlock(chestPos, Blocks.CHEST.defaultBlockState().setValue(ChestBlock.FACING, facing), 3);
        if (level.getBlockEntity(chestPos) instanceof ChestBlockEntity chest) {
{shelter_chest}        }
        return true;
    }

    private static void plant(Level level, int x, int y, int z, String crop, Block fallback) {
        BlockState farmland = Blocks.FARMLAND.defaultBlockState();
        level.setBlock(new BlockPos(x, y - 1, z), farmland, 2);
        level.setBlock(new BlockPos(x, y, z), block("{mod_id}:" + crop, fallback.defaultBlockState()), 2);
    }

    private static void pond(Level level, int x, int y, int z) {
        level.setBlock(new BlockPos(x, y - 1, z), Blocks.WATER.defaultBlockState(), 2);
        level.setBlock(new BlockPos(x, y - 2, z), Blocks.COBBLESTONE.defaultBlockState(), 2);
    }

    /** Instant Garden: 15-wide, 18-long clearing with grass, then crop/pond rows. */
    private static boolean garden(Level level, Player player, BlockPos clicked) {
        int[] dir = horizontalDirection(player, clicked);
        if (dir == null) return false;
        int dx = dir[0], dz = dir[1], x = clicked.getX(), y = (int) player.getY(), z = clicked.getZ();
        int height = 10, width = 7, length = 18;
        for (int i = 0; i < height; i++) for (int k = 0; k < length; k++) for (int j = -width; j <= width; j++) {
            level.setBlock(new BlockPos(x + k * dx + j * dz, y + i, z + k * dz + j * dx), Blocks.AIR.defaultBlockState(), 2);
            if (i == 0) level.setBlock(new BlockPos(x + k * dx + j * dz, y - 1, z + k * dz + j * dx), Blocks.GRASS_BLOCK.defaultBlockState(), 2);
        }
        for (int k = 1; k < length - 1; k++) {
            int col = 0;
            for (int j = -width; j <= width; j++, col++) {
                int px = x + k * dx + j * dz, pz = z + k * dz + j * dx;
                switch (col) {
                    case 1 -> plant(level, px, y, pz, "orespawn_radishplant", Blocks.WHEAT);
                    case 2 -> plant(level, px, y, pz, "orespawn_lettuceplant1", Blocks.WHEAT);
                    case 3 -> plant(level, px, y, pz, "minecraft:carrots".replace("minecraft:", ""), Blocks.CARROTS);
                    case 5 -> plant(level, px, y, pz, "minecraft:potatoes".replace("minecraft:", ""), Blocks.POTATOES);
                    case 6 -> plant(level, px, y, pz, "minecraft:wheat".replace("minecraft:", ""), Blocks.WHEAT);
                    case 7 -> plant(level, px, y, pz, "orespawn_tomatoplant1", Blocks.WHEAT);
                    case 9 -> plant(level, px, y, pz, "orespawn_cornplant1", Blocks.WHEAT);
                    case 10 -> plant(level, px, y, pz, "orespawn_strawberryplant", Blocks.WHEAT);
                    case 13 -> plant(level, px, y, pz, "minecraft:pumpkin_stem".replace("minecraft:", ""), Blocks.PUMPKIN_STEM);
                    case 4, 8, 12 -> pond(level, px, y, pz);
                    case 11 -> {
                        level.setBlock(new BlockPos(px, y - 2, pz), Blocks.COBBLESTONE.defaultBlockState(), 2);
                        level.setBlock(new BlockPos(px, y - 1, pz), Blocks.SAND.defaultBlockState(), 2);
                        level.setBlock(new BlockPos(px, y, pz), Blocks.SUGAR_CANE.defaultBlockState(), 2);
                    }
                    default -> {}
                }
            }
        }
        return true;
    }

    private static boolean diggable(BlockState state) {
        return state.is(BlockTags.BASE_STONE_OVERWORLD) || state.is(BlockTags.BASE_STONE_NETHER) || state.is(BlockTags.DIRT)
            || state.is(BlockTags.SAND) || state.is(Blocks.GRAVEL) || state.is(Blocks.WATER) || state.is(Blocks.LAVA)
            || state.is(Blocks.SANDSTONE) || state.is(Blocks.CLAY);
    }

    /** Miner's Dream: a lit 11-wide, 5-high tunnel, 64 long, with a patched ceiling. */
    private static boolean mine(Level level, Player player, BlockPos clicked) {
        int[] dir = horizontalDirection(player, clicked);
        if (dir == null) return false;
        int dx = dir[0], dz = dir[1], x = clicked.getX(), y = (int) player.getY(), z = clicked.getZ();
        int height = 5, width = 5, length = 64;
        BlockState air = Blocks.AIR.defaultBlockState();
        BlockState roof = Blocks.COBBLESTONE.defaultBlockState();
        for (int i = 0; i < height; i++) for (int k = 0; k < length; k++) {
            int solid = 0;
            for (int j = -width; j <= width; j++) {
                BlockPos pos = new BlockPos(x + k * dx + j * dz, y + i, z + k * dz + j * dx);
                BlockState here = level.getBlockState(pos);
                if (!here.isAir() && {package}.modspecific.MinersDreamConfig.shouldDestroy(level, here, diggable(here))) level.setBlock(pos, air, 2);
                if (i == height - 1) {
                    BlockPos above = pos.above();
                    BlockState up = level.getBlockState(above);
                    if (!up.isAir()) solid++;
                    if (up.isAir() || up.is(Blocks.GRAVEL) || up.is(BlockTags.SAND) || up.is(Blocks.WATER) || up.is(Blocks.LAVA)) level.setBlock(above, roof, 2);
                }
            }
            if (i == height - 1 && solid == 0) for (int j = -width; j <= width; j++) level.setBlock(new BlockPos(x + k * dx + j * dz, y + i + 1, z + k * dz + j * dx), air, 2);
        }
        BlockState torch = block("{mod_id}:orespawn_extremetorch", Blocks.TORCH.defaultBlockState());
        for (int k = 0; k < length; k += 5) {
            BlockPos floor = new BlockPos(x + k * dx, y - 1, z + k * dz);
            if (!level.getBlockState(floor).isAir() && isAir(level, floor.above())) level.setBlock(floor.above(), torch, 2);
        }
        return true;
    }
}
"#;
