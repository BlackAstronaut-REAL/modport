//! NeoForge 1.21.1 source-recovered mining bonus drop runtime.

use crate::conversion::combat::plan::NativeMiningBonusDropRule;

fn native_combat_item_field_name(value: &str) -> String {
    let registry_path = value.rsplit(':').next().unwrap_or(value);
    let mut name = String::new();
    let mut word_start = true;
    for ch in registry_path.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && !name.is_empty() {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        name.insert_str(0, "N_");
    }
    format!("ITEM_{name}")
}

pub fn generate_mining_bonus_drop_events_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMiningBonusDropRule],
) -> String {
    let mut java = format!(r#"package {package}.combat;

import {package}.NeoForgeMod;
import {package}.registry.ModItems;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.item.ItemStack;
import net.minecraft.core.registries.BuiltInRegistries;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.level.BlockDropsEvent;

/** Adds source-recovered bonus drops for the matching tool and block. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MiningBonusDrops {{
    private MiningBonusDrops() {{}}

    @SubscribeEvent
    public static void onBlockDrops(BlockDropsEvent event) {{
        if (event.getBreaker() == null || event.getTool().isEmpty()) return;
        String toolId = BuiltInRegistries.ITEM.getKey(event.getTool().getItem()).toString();
        String blockId = BuiltInRegistries.BLOCK.getKey(event.getState().getBlock()).toString();
"#);
    for rule in rules {
        let block_condition = rule.block_registry_names.iter()
            .map(|name| format!("\"{}\".equals(blockId)", name.replace('\\', "\\\\").replace('"', "\\\"")))
            .collect::<Vec<_>>().join(" || ");
        let item_field = native_combat_item_field_name(&rule.drop_registry_name);
        java.push_str(&format!(
            r#"        if ("{mod_id}:{tool}".equals(toolId) && ({block_condition})
                && event.getLevel().getRandom().nextInt({denominator}) == {numerator}) {{
            event.getDrops().add(new ItemEntity(event.getLevel(),
                event.getPos().getX() + 0.5D, event.getPos().getY() + 0.5D, event.getPos().getZ() + 0.5D,
                new ItemStack(ModItems.{item_field}.get(), {quantity})));
        }}
"#,
            mod_id = mod_id,
            tool = rule.tool_registry_name.replace('\\', "\\\\").replace('"', "\\\""),
            block_condition = block_condition,
            denominator = rule.chance_denominator,
            numerator = rule.chance_numerator,
            quantity = rule.quantity,
        ));
    }
    java.push_str("    }\n}\n");
    java
}
