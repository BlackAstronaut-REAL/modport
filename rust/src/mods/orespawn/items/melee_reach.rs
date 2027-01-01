//! OreSpawn's Royal Sword, Bertha, Slice and Hammy fired a hit projectile from `onEntitySwing` to reach further.
//! 1.21 has an attack-range attribute instead, so the generated right-click projectile launcher is dropped and the
//! swords get extra reach.

use anyhow::Result;
use std::fs;
use std::path::Path;

const TEMPLATE: &str = r#"package __PACKAGE__.registry;

import net.minecraft.world.entity.EquipmentSlotGroup;
import net.minecraft.world.entity.ai.attributes.AttributeModifier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.ItemAttributeModifierEvent;

/** Extra melee reach for the swords that threw a swing projectile in 1.7.10. */
public final class LegacyMeleeReach {
    private LegacyMeleeReach() {}

    public static void register() {
        NeoForge.EVENT_BUS.addListener(LegacyMeleeReach::onModifiers);
    }

    private static void onModifiers(ItemAttributeModifierEvent event) {
        String path = net.minecraft.core.registries.BuiltInRegistries.ITEM.getKey(event.getItemStack().getItem()).getPath();
        if (!__IDS__.contains(path) || !"__MODID__".equals(net.minecraft.core.registries.BuiltInRegistries.ITEM.getKey(event.getItemStack().getItem()).getNamespace())) return;
        event.addModifier(Attributes.ENTITY_INTERACTION_RANGE,
            new AttributeModifier(ResourceLocation.fromNamespaceAndPath("__MODID__", "legacy_swing_reach"), 2.5D, AttributeModifier.Operation.ADD_VALUE),
            EquipmentSlotGroup.MAINHAND);
    }
}
"#;

const ITEMS: [&str; 4] = ["Bertha", "Hammy", "Royal", "Slice"];

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let entry_path = root.join("NeoForgeMod.java");
    let Ok(mut entry) = fs::read_to_string(&entry_path) else { return Ok(0) };
    let mut ids = Vec::new();
    for name in ITEMS {
        let path = root.join(format!("item/ProjectileLauncherOrespawn{name}.java"));
        let Ok(mut java) = fs::read_to_string(&path) else { continue };
        if !java.contains("extends SwordItem") { continue; }
        let Some(start) = java.find("    @Override\n    public InteractionResultHolder<ItemStack> use(") else { continue };
        let Some(end) = java[start..].find("\n    }\n") else { continue };
        java.replace_range(start..start + end + "\n    }\n".len(), "");
        fs::write(&path, java)?;
        ids.push(format!("\"orespawn_{}\"", name.to_ascii_lowercase()));
    }
    if ids.is_empty() { return Ok(0); }
    fs::create_dir_all(root.join("registry"))?;
    let set = format!("java.util.Set.of({})", ids.join(", "));
    fs::write(root.join("registry/LegacyMeleeReach.java"), TEMPLATE.replace("__PACKAGE__", package).replace("__MODID__", mod_id).replace("__IDS__", &set))?;
    let call = format!("{package}.registry.LegacyMeleeReach.register();");
    if !entry.contains(&call) {
        if let Some(found) = crate::parsing::regex_cache::cached_regex(r"public NeoForgeMod\([^)]*\) \{")?.find(&entry) {
            entry.insert_str(found.end(), &format!("\n        {call}"));
            fs::write(&entry_path, entry)?;
        }
    }
    Ok(ids.len())
}
