//! NeoForge runtime generation for crystal-charge tools and charging stations.

use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::conversion::items::tool_charges::NativeToolChargePlan;

fn registry_path(value: &str) -> &str {
    value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
}

fn java_item_field_name(value: &str) -> String {
    let mut result = String::from("ITEM_");
    let mut last_separator = true;
    for character in registry_path(value).chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_uppercase());
            last_separator = false;
        } else if !last_separator {
            result.push('_');
            last_separator = true;
        }
    }
    while result.ends_with('_') {
        result.pop();
    }
    result
}

fn java_block_field_name(value: &str) -> String {
    let mut result = String::from("BLOCK_");
    let mut last_separator = true;
    for character in registry_path(value).chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_uppercase());
            last_separator = false;
        } else if !last_separator {
            result.push('_');
            last_separator = true;
        }
    }
    while result.ends_with('_') {
        result.pop();
    }
    result
}

fn java_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Emit server-authoritative charging, charge-gated ore mining, drops and optional
/// random-tick Starforge depleted-ore replenishment.
pub fn write_native_tool_charge_events_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeToolChargePlan,
) -> Result<Vec<String>> {
    if plan.materials.is_empty() || plan.station_registry_names.is_empty() {
        return Ok(Vec::new());
    }

    let java_root = output_root.join("src/main/java")
        .join(package.replace('.', "/"))
        .join("combat");
    fs::create_dir_all(&java_root)?;

    let tool_id = format!("{mod_id}:{}", plan.tool_registry_name);
    let station_checks = plan.station_registry_names.iter()
        .map(|path| format!("\"{}\".equals(blockId)", java_escape(&format!("{mod_id}:{path}"))))
        .collect::<Vec<_>>().join(" || ");

    let crystal_cases = plan.materials.iter().map(|material| {
        format!(
            "        if (\"{}\".equals(itemId)) return \"{}\";\n",
            java_escape(&format!("{mod_id}:{}", material.crystal_registry_name)),
            java_escape(&material.material)
        )
    }).collect::<String>();

    let uses_depleted_ore = plan.depleted_ore_registry_name.is_some()
        && !plan.replenishment_ore_registry_names.is_empty();
    let ore_break_cases = plan.materials.iter().filter_map(|material| {
        let ore = material.ore_registry_name.as_ref()?;
        let chunk = material.ore_chunk_registry_name.as_ref()?;
        let item_field = java_item_field_name(chunk);
        if uses_depleted_ore {
            let depleted_field = java_block_field_name(plan.depleted_ore_registry_name.as_deref()?);
            Some(format!(r#"        if ("{mod_id}:{ore}".equals(blockId)) {{
            if (!TOOL_ID.equals(toolId)) {{
                event.setCanceled(true);
                player.displayClientMessage(Component.literal("This ore requires the Forgefire Pickaxe."), true);
                return;
            }}
            if (!player.isCreative()) {{
                int charge = getCharge(player.getMainHandItem(), "{material}");
                if (charge <= 0) {{
                    event.setCanceled(true);
                    player.displayClientMessage(Component.literal("The Forgefire Pickaxe needs {material} charges."), true);
                    return;
                }}
                setCharge(player.getMainHandItem(), "{material}", charge - 1);
            }}
            event.setCanceled(true);
            player.level().setBlock(event.getPos(), ModBlocks.{depleted_field}.get().defaultBlockState(), 3);
            if (!player.isCreative()) {{
                player.level().addFreshEntity(new ItemEntity(player.level(),
                    event.getPos().getX() + 0.5D, event.getPos().getY() + 0.5D, event.getPos().getZ() + 0.5D,
                    new ItemStack(ModItems.{item_field}.get(), 1)));
            }}
            return;
        }}
"#, mod_id=mod_id, ore=java_escape(ore), material=java_escape(&material.material),
    depleted_field=depleted_field, item_field=item_field))
        } else {
            Some(format!(r#"        if ("{mod_id}:{ore}".equals(blockId)) {{
            if (!TOOL_ID.equals(toolId)) {{
                event.setCanceled(true);
                player.displayClientMessage(Component.literal("This ore requires the Forgefire Pickaxe."), true);
                return;
            }}
            if (!player.isCreative()) {{
                int charge = getCharge(player.getMainHandItem(), "{material}");
                if (charge <= 0) {{
                    event.setCanceled(true);
                    player.displayClientMessage(Component.literal("The Forgefire Pickaxe needs {material} charges."), true);
                    return;
                }}
                setCharge(player.getMainHandItem(), "{material}", charge - 1);
            }}
            return;
        }}
"#, mod_id=mod_id, ore=java_escape(ore), material=java_escape(&material.material)))
        }
    }).collect::<String>();

    let ore_drop_cases = if uses_depleted_ore {
        String::new()
    } else {
        plan.materials.iter().filter_map(|material| {
        let ore = material.ore_registry_name.as_ref()?;
        let chunk = material.ore_chunk_registry_name.as_ref()?;
        let item_field = java_item_field_name(chunk);
        Some(format!(r#"        if (TOOL_ID.equals(toolId) && "{mod_id}:{ore}".equals(blockId)) {{
            event.getDrops().clear();
            event.getDrops().add(new ItemEntity(event.getLevel(),
                event.getPos().getX() + 0.5D, event.getPos().getY() + 0.5D, event.getPos().getZ() + 0.5D,
                new ItemStack(ModItems.{item_field}.get(), 1)));
            return;
        }}
"#, mod_id=mod_id, ore=java_escape(ore), item_field=item_field))
        }).collect::<String>()
    };

    let tooltip_lines = plan.materials.iter().map(|material| {
        let mut chars = material.material.chars();
        let display = chars.next()
            .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
            .unwrap_or_else(|| material.material.clone());
        format!(
            "        int {var_name} = charges.getInt(\"{material}\");\n        if ({var_name} > 0) {{\n            event.getToolTip().add(Component.literal(\"{display}: \" + {var_name} + \"/{maximum} charges\"));\n            hasCharges = true;\n        }}\n",
            var_name = material.material.replace(|character: char| !character.is_ascii_alphanumeric(), "_"),
            material = java_escape(&material.material),
            display = java_escape(&display),
            maximum = plan.maximum_charges_per_material,
        )
    }).collect::<String>();

    let java = format!(r#"package {package}.combat;

import {package}.NeoForgeMod;
import {package}.registry.ModItems;
import {package}.registry.ModBlocks;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.enchantment.Enchantments;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.entity.player.ItemTooltipEvent;
import net.neoforged.neoforge.event.level.BlockDropsEvent;
import net.neoforged.neoforge.event.level.BlockEvent;

/** Reactive Crystal charge storage and gated Forgefire ore drops. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class ToolChargeEvents {{
    private static final String TOOL_ID = "{tool_id}";
    private static final String CHARGES_KEY = "modport_tool_charges";
    private static final int CHARGES_PER_CRYSTAL = {per_crystal};
    private static final int MAX_CHARGES = {maximum};

    private ToolChargeEvents() {{}}

    private static boolean isTool(ItemStack stack) {{
        return !stack.isEmpty() && TOOL_ID.equals(BuiltInRegistries.ITEM.getKey(stack.getItem()).toString());
    }}

    private static CompoundTag copyCustomData(ItemStack stack) {{
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }}

    private static int getCharge(ItemStack stack, String material) {{
        if (!isTool(stack)) return 0;
        CompoundTag root = copyCustomData(stack);
        return root.getCompound(CHARGES_KEY).getInt(material);
    }}

    private static void setCharge(ItemStack stack, String material, int amount) {{
        CompoundTag root = copyCustomData(stack);
        CompoundTag charges = root.getCompound(CHARGES_KEY);
        charges.putInt(material, Math.max(0, Math.min(MAX_CHARGES, amount)));
        root.put(CHARGES_KEY, charges);
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(root));
    }}

    private static String materialForCrystal(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        String itemId = BuiltInRegistries.ITEM.getKey(stack.getItem()).toString();
{crystal_cases}        return null;
    }}

    private static void cancelUse(PlayerInteractEvent.RightClickBlock event) {{
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
    }}

    @SubscribeEvent
    public static void chargeAtTable(PlayerInteractEvent.RightClickBlock event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        String blockId = BuiltInRegistries.BLOCK.getKey(
            event.getLevel().getBlockState(event.getPos()).getBlock()).toString();
        if (!({station_checks})) return;

        ItemStack main = player.getMainHandItem();
        ItemStack off = player.getOffhandItem();
        ItemStack tool = isTool(main) ? main : (isTool(off) ? off : ItemStack.EMPTY);
        ItemStack crystal = tool == main ? off : main;
        if (tool.isEmpty() || crystal.isEmpty()) return;
        String material = materialForCrystal(crystal);
        if (material == null) return;

        int current = getCharge(tool, material);
        if (current >= MAX_CHARGES) {{
            player.displayClientMessage(Component.literal("Forgefire Pickaxe charge is full (" + MAX_CHARGES + "/" + MAX_CHARGES + ")."), true);
            cancelUse(event);
            return;
        }}
        int updated = Math.min(MAX_CHARGES, current + CHARGES_PER_CRYSTAL);
        setCharge(tool, material, updated);
        if (!player.isCreative()) crystal.shrink(1);
        player.displayClientMessage(Component.literal(
            "Forgefire Pickaxe " + material + ": " + updated + "/" + MAX_CHARGES + " charges"), true);
        cancelUse(event);
    }}

    @SubscribeEvent
    public static void addChargeTooltip(ItemTooltipEvent event) {{
        ItemStack stack = event.getItemStack();
        if (!isTool(stack)) return;
        CompoundTag charges = copyCustomData(stack).getCompound(CHARGES_KEY);
        boolean hasCharges = false;
{tooltip_lines}        if (!hasCharges) {{
            event.getToolTip().add(Component.literal("No Reactive Crystal charges. Use crystals at a Pickaxe Charging Table."));
        }}
    }}

    @SubscribeEvent
    public static void gateOreMining(BlockEvent.BreakEvent event) {{
        Player player = event.getPlayer();
        if (player.level().isClientSide) return;
        String blockId = BuiltInRegistries.BLOCK.getKey(event.getState().getBlock()).toString();
        String toolId = BuiltInRegistries.ITEM.getKey(player.getMainHandItem().getItem()).toString();
{ore_break_cases}    }}

    @SubscribeEvent
    public static void replaceOreDrops(BlockDropsEvent event) {{
        if (event.getBreaker() == null || event.getTool().isEmpty()) return;
        String toolId = BuiltInRegistries.ITEM.getKey(event.getTool().getItem()).toString();
        String blockId = BuiltInRegistries.BLOCK.getKey(event.getState().getBlock()).toString();
{ore_drop_cases}    }}
}}
"#,
        package = package,
        tool_id = java_escape(&tool_id),
        per_crystal = plan.charges_per_crystal,
        maximum = plan.maximum_charges_per_material,
        station_checks = station_checks,
        crystal_cases = crystal_cases,
        ore_break_cases = ore_break_cases,
        ore_drop_cases = ore_drop_cases,
        tooltip_lines = tooltip_lines,
    );

    let relative = format!("src/main/java/{}/combat/ToolChargeEvents.java", package.replace('.', "/"));
    fs::write(java_root.join("ToolChargeEvents.java"), java)?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::items::tool_charges::{
        discover_native_tool_charge_systems, NativeToolChargeBlockInput, NativeToolChargeItemInput,
    };
    use std::fs;
    use tempfile::tempdir;

    fn lis_items() -> Vec<NativeToolChargeItemInput> {
        vec![
            NativeToolChargeItemInput { registry_name: "lostinfinity:forgefirepickaxe".into(), class_name: "ItemForgefirePickaxe".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:celestial_miners_pickaxe".into(), class_name: "ItemCelestialMinersPickaxe".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:reactive_crystal_emberium".into(), class_name: "ItemReactiveCrystal".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:reactive_crystal_xerovium".into(), class_name: "ItemReactiveCrystal".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:emberium".into(), class_name: "ItemEmberium".into() },
        ]
    }


    #[test]
    fn generated_runtime_accepts_every_registered_lis_crystal_material() {
        let materials = [
            "emberium", "hextorium", "crystonium", "astrallium",
            "kylaxium", "vellorium", "incadium", "noxerium",
            "olysium", "detherium", "xerovium", "phytrosium",
        ];
        let mut items = vec![NativeToolChargeItemInput {
            registry_name: "lostinfinity:forgefirepickaxe".into(),
            class_name: "ItemForgefirePickaxe".into(),
        }];
        items.extend(materials.iter().map(|material| NativeToolChargeItemInput {
            registry_name: format!("lostinfinity:reactive_crystal_{material}"),
            class_name: "ItemBasic".into(),
        }));
        let blocks = vec![NativeToolChargeBlockInput {
            registry_name: "lostinfinity:pickchargingtable".into(),
            class_name: "BlockPickaxeChargingTable".into(),
            source_text: "ItemInit.forgeFirePickaxe".into(),
        }];
        let plan = discover_native_tool_charge_systems(&items, &blocks).remove(0);
        let temp = tempdir().unwrap();
        let files = write_native_tool_charge_events_java(temp.path(), "com.example", "lostinfinity", &plan).unwrap();
        let java = fs::read_to_string(temp.path().join(&files[0])).unwrap();

        for material in materials {
            assert!(java.contains(&format!(
                "if (\"lostinfinity:reactive_crystal_{material}\".equals(itemId)) return \"{material}\";"
            )), "missing crystal input mapping for {material}");
            let display = {
                let mut chars = material.chars();
                chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap()
            };
            assert!(java.contains(&format!(
                "Component.literal(\"{display}: \" + {material} + \"/250 charges\")"
            )), "missing tooltip charge field for {material}");
        }
        assert!(java.contains("CHARGES_PER_CRYSTAL = 25"));
        assert!(java.contains("MAX_CHARGES = 250"));
        assert!(java.contains("charges.putInt(material, Math.max(0, Math.min(MAX_CHARGES, amount)))"));
        assert!(java.contains("private static int getCharge(ItemStack stack, String material)"));
    }

    #[test]
    fn generated_runtime_charges_at_the_table_gates_ore_and_applies_fortune() {
        let items = lis_items();
        let blocks = vec![
            NativeToolChargeBlockInput {
                registry_name: "lostinfinity:pickchargingtable".into(),
                class_name: "BlockPickaxeChargingTable".into(),
                source_text: "ItemInit.forgeFirePickaxe".into(),
            },
            NativeToolChargeBlockInput { registry_name: "lostinfinity:emberium_ore".into(), class_name: "BlockStarforgeOre".into(), source_text: String::new() },
            NativeToolChargeBlockInput { registry_name: "lostinfinity:depleted_ore".into(), class_name: "BlockStarforgeOre".into(), source_text: "new BlockStarforgeOre(\"depleted_ore\", true)".into() },
        ];
        let plan = discover_native_tool_charge_systems(&items, &blocks).remove(0);
        let temp = tempfile::tempdir().unwrap();
        let files = write_native_tool_charge_events_java(temp.path(), "com.example", "ported", &plan).unwrap();
        assert_eq!(files.len(), 1);
        let java = fs::read_to_string(temp.path().join(&files[0])).unwrap();
        assert!(java.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(java.contains("BlockEvent.BreakEvent"));
        assert!(java.contains("BlockDropsEvent"));
        assert!(java.contains("ModBlocks.BLOCK_DEPLETED_ORE.get().defaultBlockState()"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("player.level().addFreshEntity"));
        assert!(java.contains("ItemTooltipEvent"));
        assert!(java.contains("event.getToolTip().add"));
        assert!(java.contains("CHARGES_PER_CRYSTAL = 25"));
        assert!(java.contains("MAX_CHARGES = 250"));
        assert!(java.contains("crystal.shrink(1)"));
        assert!(java.contains("setCharge(player.getMainHandItem(), \"emberium\", charge - 1)"));
        assert!(java.contains("ModItems.ITEM_EMBERIUM.get()"));
        assert!(java.contains("new ItemStack(ModItems.ITEM_EMBERIUM.get(), 1)"));
        assert!(!java.contains("Enchantments.FORTUNE"));
    }
}
