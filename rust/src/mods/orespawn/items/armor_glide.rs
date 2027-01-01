//! OreSpawn Royal / Peacock Feather / Queen boots slow the fall into a glide and cancel fall damage
//! (the original `ItemOreSpawnArmor.onArmorTick`). Royal and Queen glide follow the `RoyalGlideEnable` config.

use anyhow::Result;
use std::fs;
use std::path::Path;

const TEMPLATE: &str = r#"package __PACKAGE__.registry;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

/** Glide boots: capped fall speed and no fall damage while wearing them. */
public final class LegacyArmorGlide {
    private LegacyArmorGlide() {}

    public static void register() {
        NeoForge.EVENT_BUS.addListener(LegacyArmorGlide::onPlayerTick);
    }

    private static void onPlayerTick(PlayerTickEvent.Post event) {
        Player player = event.getEntity();
        var boots = player.getItemBySlot(EquipmentSlot.FEET);
        if (boots.isEmpty()) return;
        var key = BuiltInRegistries.ITEM.getKey(boots.getItem());
        if (!key.getNamespace().equals("__MODID__")) return;
        double cap;
        switch (key.getPath()) {
            case "orespawn_royalboots" -> { if (__PACKAGE__.config.LegacyConfig.getInt("RoyalGlideEnable", 1) == 0) return; cap = -0.1D; }
            case "orespawn_peacockfeatherboots" -> cap = -0.1D;
            case "orespawn_queenboots" -> { if (__PACKAGE__.config.LegacyConfig.getInt("RoyalGlideEnable", 1) == 0) return; cap = -0.25D; }
            default -> { return; }
        }
        var motion = player.getDeltaMovement();
        if (motion.y < cap) player.setDeltaMovement(motion.x, cap, motion.z);
        player.fallDistance = 0.0F;
    }
}
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entry_path = root.join("NeoForgeMod.java");
    let Ok(mut entry) = fs::read_to_string(&entry_path) else { return Ok(0) };
    if !fs::read_to_string(root.join("registry/ModItems.java")).is_ok_and(|t| t.contains("orespawn_royalboots")) { return Ok(0); }
    fs::create_dir_all(root.join("registry"))?;
    fs::write(root.join("registry/LegacyArmorGlide.java"), TEMPLATE.replace("__PACKAGE__", package).replace("__MODID__", mod_id))?;
    let call = format!("{package}.registry.LegacyArmorGlide.register();");
    if !entry.contains(&call) {
        if let Some(found) = crate::parsing::regex_cache::cached_regex(r"public NeoForgeMod\([^)]*\) \{")?.find(&entry) {
            entry.insert_str(found.end(), &format!("\n        {call}"));
            fs::write(&entry_path, entry)?;
        }
    }
    Ok(1)
}
