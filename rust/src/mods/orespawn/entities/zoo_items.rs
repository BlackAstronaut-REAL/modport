//! OreSpawn Zoo Keeper (hit a mob to make it permanent) and Zoo Cage items (build a glass-and-quartz pen),
//! ported from the decompiled `ItemZooKeeper` / `ZooCage`. The generated items were plain no-op items.

use anyhow::Result;
use std::fs;
use std::path::Path;

const KEEPER: &str = r#"package {package}.modspecific;

import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;

/** Hitting a mob with the Zoo Keeper makes it persistent (never despawns); the item breaks after one use. */
public class ZooKeeperItem extends Item {
    public ZooKeeperItem(Item.Properties properties) { super(properties); }

    @Override
    public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity) {
        if (!(entity instanceof Mob mob)) return false;
        if (player.level() instanceof ServerLevel level) {
            var r = level.random;
            for (int i = 0; i < 8; i++) {
                level.sendParticles(ParticleTypes.SMOKE, entity.getX() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, entity.getY() + 0.25D + r.nextFloat() * 2.0F, entity.getZ() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, 1, 0, 0, 0, 0);
                level.sendParticles(ParticleTypes.EXPLOSION, entity.getX() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, entity.getY() + 0.25D + r.nextFloat() * 2.0F, entity.getZ() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, 1, 0, 0, 0, 0);
                level.sendParticles(net.minecraft.core.particles.DustParticleOptions.REDSTONE, entity.getX() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, entity.getY() + 0.25D + r.nextFloat() * 2.0F, entity.getZ() + r.nextFloat() * 3.0F - r.nextFloat() * 3.0F, 1, 0, 0, 0, 0);
            }
            level.playSound(null, player.blockPosition(), SoundEvents.GENERIC_EXPLODE.value(), SoundSource.PLAYERS, 0.5F, 1.5F);
            mob.setPersistenceRequired();
            stack.hurtAndBreak(2, player, EquipmentSlot.MAINHAND);
        }
        return true;
    }
}
"#;

const CAGE: &str = r#"package {package}.modspecific;

import net.minecraft.core.BlockPos;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.context.UseOnContext;
import net.minecraft.world.level.block.Blocks;

/** Zoo Cage: builds a quartz-floored, glass-walled pen around the player; the number is the pen size. */
public class ZooCageItem extends Item {
    private final int cageSize;

    public ZooCageItem(Item.Properties properties, int cageSize) {
        super(properties);
        this.cageSize = cageSize;
    }

    @Override
    public InteractionResult useOn(UseOnContext context) {
        var level = context.getLevel();
        var player = context.getPlayer();
        if (player == null) return InteractionResult.PASS;
        level.playSound(null, player.blockPosition(), SoundEvents.GENERIC_EXPLODE.value(), SoundSource.PLAYERS, 1.0F, 1.5F);
        if (level.isClientSide) return InteractionResult.SUCCESS;
        int size = this.cageSize / 2 + 1;
        int x = (int) Math.floor(player.getX());
        int y = (int) Math.floor(player.getY()) - 1;
        int z = (int) Math.floor(player.getZ());
        for (int i = -size; i <= size; i++) {
            for (int j = -size; j <= size; j++) {
                for (int k = 0; k <= size + 1; k++) {
                    BlockPos pos = new BlockPos(x + i, y + k, z + j);
                    if (k == 0 || k == size + 1) level.setBlockAndUpdate(pos, Blocks.QUARTZ_BLOCK.defaultBlockState());
                    else if (i != size && j != size && i != -size && j != -size) level.setBlockAndUpdate(pos, Blocks.AIR.defaultBlockState());
                    else level.setBlockAndUpdate(pos, Blocks.GLASS.defaultBlockState());
                }
            }
        }
        if (!player.getAbilities().instabuild) context.getItemInHand().shrink(1);
        return InteractionResult.CONSUME;
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let path = java_root.join("registry/ModItems.java");
    let Ok(mut java) = fs::read_to_string(&path) else { return Ok(0) };
    let mut changed = 0;
    let keeper = "ITEMS.registerSimpleItem(\"orespawn_zookeeper\", new Item.Properties().durability(1))";
    if java.contains(keeper) {
        java = java.replace(keeper, &format!("ITEMS.register(\"orespawn_zookeeper\", () -> new {package}.modspecific.ZooKeeperItem(new Item.Properties().durability(1)))"));
        changed += 1;
    }
    for size in [2, 4, 6, 8, 10] {
        let old = format!("ITEMS.registerSimpleItem(\"orespawn_zoocage{size}\", new Item.Properties().stacksTo(64))");
        if java.contains(&old) {
            java = java.replace(&old, &format!("ITEMS.register(\"orespawn_zoocage{size}\", () -> new {package}.modspecific.ZooCageItem(new Item.Properties().stacksTo(16), {size}))"));
            changed += 1;
        }
    }
    if changed == 0 { return Ok(0); }
    fs::write(&path, java)?;
    let dir = java_root.join("modspecific");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("ZooKeeperItem.java"), KEEPER.replace("{package}", package))?;
    fs::write(dir.join("ZooCageItem.java"), CAGE.replace("{package}", package))?;
    Ok(changed)
}
