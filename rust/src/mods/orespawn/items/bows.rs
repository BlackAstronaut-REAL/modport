//! OreSpawn Ultimate Bow and Skate Bow: real draw-and-release bows. The generated launchers threw the bow item
//! itself on right click. Ultimate Bow fires a full-power arrow with no ammo; Skate Bow charges and uses
//! Irukandji arrows unless it has Infinity. Ported from `UltimateBow` / `SkateBow.onPlayerStoppedUsing`.

use anyhow::Result;
use std::fs;
use std::path::Path;

const BOW: &str = r#"package {package}.modspecific;

import net.minecraft.core.registries.Registries;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.AbstractArrow;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.enchantment.Enchantment;
import net.minecraft.world.item.enchantment.EnchantmentHelper;
import net.minecraft.world.item.enchantment.Enchantments;
import net.minecraft.world.level.Level;

public class LegacyBowItem extends BowItem {
    private final boolean ultimate;

    public LegacyBowItem(Properties properties, boolean ultimate) {
        super(properties);
        this.ultimate = ultimate;
    }

    private static int level(Level level, ItemStack stack, net.minecraft.resources.ResourceKey<Enchantment> key) {
        return level.registryAccess().lookupOrThrow(Registries.ENCHANTMENT).get(key).map(h -> EnchantmentHelper.getItemEnchantmentLevel(h, stack)).orElse(0);
    }

    private boolean hasAmmo(Player player, ItemStack stack) {
        if (this.ultimate || player.getAbilities().instabuild || level(player.level(), stack, Enchantments.INFINITY) > 0) return true;
        return player.getInventory().contains(new ItemStack({package}.registry.ModItems.ITEM_ORESPAWN_IRUKANDJIARROW.get()));
    }

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {
        ItemStack stack = player.getItemInHand(hand);
        if (!hasAmmo(player, stack)) return InteractionResultHolder.fail(stack);
        player.startUsingItem(hand);
        return InteractionResultHolder.consume(stack);
    }

    @Override
    public boolean releaseUsing(ItemStack stack, Level level, LivingEntity user, int timeLeft) {
        if (!(user instanceof Player player) || !hasAmmo(player, stack)) return false;
        float velocity;
        if (this.ultimate) {
            velocity = 4.5F;
        } else {
            float f = (this.getUseDuration(stack, user) - timeLeft) / 20.0F;
            f = (f * f + f * 2.0F) / 3.0F;
            if (f < 0.1F) return false;
            velocity = Math.min(f, 1.75F) * 1.5F;
        }
        if (!level.isClientSide) {
            AbstractArrow arrow = this.ultimate
                ? new {package}.entity.ConvertedProjectileUltimateArrow({package}.registry.ModEntities.PROJECTILE_ULTIMATEARROW.get(), player, level)
                : new {package}.entity.ConvertedProjectileIrukandjiArrow({package}.registry.ModEntities.PROJECTILE_IRUKANDJIARROW.get(), player, level);
            arrow.shootFromRotation(player, player.getXRot(), player.getYRot(), 0.0F, velocity, 1.0F);
            if (level.random.nextInt(this.ultimate ? 4 : 20) == 1) arrow.setCritArrow(true);
            int power = level(level, stack, Enchantments.POWER);
            if (power > 0) arrow.setBaseDamage(arrow.getBaseDamage() + power * 0.5D + 0.5D);
            if (level(level, stack, Enchantments.FLAME) > 0) arrow.igniteForSeconds(100.0F);
            arrow.pickup = AbstractArrow.Pickup.CREATIVE_ONLY;
            level.addFreshEntity(arrow);
            stack.hurtAndBreak(1, player, LivingEntity.getSlotForHand(player.getUsedItemHand()));
            if (!this.ultimate && !player.getAbilities().instabuild && level(level, stack, Enchantments.INFINITY) <= 0) {
                var inv = player.getInventory();
                for (int i = 0; i < inv.getContainerSize(); i++) {
                    if (inv.getItem(i).is({package}.registry.ModItems.ITEM_ORESPAWN_IRUKANDJIARROW.get())) { inv.getItem(i).shrink(1); break; }
                }
            }
        }
        level.playSound(null, player.getX(), player.getY(), player.getZ(), SoundEvents.ARROW_SHOOT, SoundSource.PLAYERS, 1.0F, 1.0F / (level.random.nextFloat() * 0.4F + 1.2F) + 0.5F);
        return true;
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let mut written = 0;
    for (class, ultimate) in [("ProjectileLauncherOrespawnUltimatebow", true), ("ProjectileLauncherOrespawnSkatebow", false)] {
        let path = java_root.join(format!("item/{class}.java"));
        if !path.exists() { continue; }
        fs::write(&path, format!(
            "package {package}.item;\n\nimport net.minecraft.world.item.Item;\n\npublic class {class} extends {package}.modspecific.LegacyBowItem {{\n    public {class}(Item.Properties properties) {{\n        super(properties, {ultimate});\n    }}\n}}\n"
        ))?;
        written += 1;
    }
    if written > 0 {
        let dir = java_root.join("modspecific");
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("LegacyBowItem.java"), BOW.replace("{package}", package))?;
    }
    Ok(written)
}
