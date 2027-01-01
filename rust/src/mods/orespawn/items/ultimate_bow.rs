//! Ultimate Bow: the original fires on release with a fixed velocity, no ammo and a built-in
//! Power/Flame/Punch set. A plain `BowItem` needs ammo and a full draw, so the item is replaced
//! by a small item that fires its arrow instantly (holding use repeats it).

use anyhow::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn write(output_root: &Path, package: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let Some(path) = java_files.get("UltimateBow") else { return Ok(0) };
    let Ok(source) = fs::read_to_string(path) else { return Ok(0) };
    let package_path = package.replace('.', "/");
    let items_path = output_root.join("src/main/java").join(&package_path).join("registry/ModItems.java");
    let Ok(items) = fs::read_to_string(&items_path) else { return Ok(0) };
    let line_re = crate::parsing::regex_cache::cached_regex(r#"(?m)^(.*DeferredItem<)BowItem(> \w+ = ITEMS\.register\("[^"]*ultimatebow[^"]*", \(\) -> )new BowItem\("#)?;
    if !line_re.is_match(&items) { return Ok(0); }

    let velocity = crate::parsing::regex_cache::cached_regex(r"new UltimateArrow\(\w+, \w+, ([0-9.]+)F\)")?
        .captures(&source).and_then(|c| c[1].parse::<f32>().ok()).unwrap_or(3.0);
    let crit_in = crate::parsing::regex_cache::cached_regex(r"nextInt\((\d+)\) == 1")?.captures(&source).and_then(|c| c[1].parse::<i32>().ok()).unwrap_or(4);
    let level_of = |field: &str| crate::parsing::regex_cache::cached_regex(&format!(r"Enchantment\.{field}, (\d+)\)")).ok()
        .and_then(|re| re.captures(&source).and_then(|c| c[1].parse::<i32>().ok())).unwrap_or(0);
    let power = level_of("field_77345_t");
    let flame = level_of("field_77343_v") > 0;
    let punch = level_of("field_77344_u");
    let damage = if power > 0 { 2.0 + 0.5 * f64::from(power) + 0.5 } else { 2.0 };

    let java = format!(r#"package {package}.item;

import {package}.entity.ConvertedProjectileUltimateArrow;
import {package}.registry.ModEntities;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.AbstractArrow;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

/** Fires instantly at full velocity without ammo; holding use repeats the shot. */
public class UltimateBowItem extends Item {{
    static {{
        if ({punch} > 0) net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(UltimateBowItem::onDamaged);
    }}

    /** Punch: extra knockback along the arrow's flight direction. */
    private static void onDamaged(net.neoforged.neoforge.event.entity.living.LivingDamageEvent.Post event) {{
        if (!(event.getSource().getDirectEntity() instanceof ConvertedProjectileUltimateArrow arrow)) return;
        net.minecraft.world.phys.Vec3 push = arrow.getDeltaMovement().multiply(1.0D, 0.0D, 1.0D).normalize().scale({punch} * 0.6D);
        event.getEntity().push(push.x, 0.1D, push.z);
        event.getEntity().hurtMarked = true;
    }}

    public UltimateBowItem(Item.Properties properties) {{
        super(properties);
    }}

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
        if (!level.isClientSide) {{
            ConvertedProjectileUltimateArrow arrow = new ConvertedProjectileUltimateArrow(ModEntities.PROJECTILE_ULTIMATEARROW.get(), player, level);
            arrow.shootFromRotation(player, player.getXRot(), player.getYRot(), 0.0F, {velocity:?}F, 1.0F);
            arrow.setBaseDamage({damage:?});
            arrow.setCritArrow(level.random.nextInt({crit_in}) == 1);
            arrow.pickup = AbstractArrow.Pickup.CREATIVE_ONLY;
{flame_line}{punch_line}            level.addFreshEntity(arrow);
            stack.hurtAndBreak(1, player, net.minecraft.world.entity.LivingEntity.getSlotForHand(hand));
            level.playSound(null, player.getX(), player.getY(), player.getZ(), SoundEvents.ARROW_SHOOT, SoundSource.PLAYERS,
                1.0F, 1.0F / (level.getRandom().nextFloat() * 0.4F + 1.2F) + 0.5F);
        }}
        player.getCooldowns().addCooldown(this, 3);
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }}
}}
"#,
        flame_line = if flame { "            arrow.igniteForSeconds(100);\n" } else { "" },
        punch_line = "",
    );
    let item_dir = output_root.join("src/main/java").join(&package_path).join("item");
    fs::create_dir_all(&item_dir)?;
    fs::write(item_dir.join("UltimateBowItem.java"), java)?;

    let patched = line_re.replace(&items, format!("${{1}}Item${{2}}new UltimateBowItem(")).replace("DeferredItem<BowItem> ITEM_ORESPAWN_ULTIMATEBOW", "DeferredItem<Item> ITEM_ORESPAWN_ULTIMATEBOW");
    let patched = if patched.contains("import ".to_owned().as_str()) && !patched.contains(&format!("import {package}.item.UltimateBowItem;")) {
        patched.replacen("\nimport ", &format!("\nimport {package}.item.UltimateBowItem;\nimport "), 1)
    } else { patched };
    fs::write(&items_path, patched)?;
    Ok(1)
}
