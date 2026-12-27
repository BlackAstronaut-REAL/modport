//! NeoForge 1.21.1 runtime emitter for source-recovered hotbar damage charge systems.

use crate::conversion::combat::plan::NativeHotbarDamageChargeRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal;

pub fn generate_hotbar_damage_charge_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHotbarDamageChargeRule],
) -> String {
    let handlers = rules.iter().map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let per_health = java_float_literal(rule.charge_per_max_health_percent);
        let binding = rule.bound_target_tag.as_ref().map(|tag| {
            let tag = tag.replace('"', "").replace('\\', "");
            format!(r#"            if (tag.hasUUID("{tag}")) {{
                if (player.level() instanceof ServerLevel serverLevel) {{
                    ServerPlayer bound = serverLevel.getServer().getPlayerList().getPlayer(tag.getUUID("{tag}"));
                    if (bound != null && !bound.isRemoved()) {{
                        if (bound.getHealth() - effectiveDamage <= 0.0F) tag.remove("{tag}");
                        saveCustomData(stack, tag);
                        CombatDamage.dealTrueDamage(player, bound, effectiveDamage);
                        return true;
                    }}
                }}
                tag.remove("{tag}");
                saveCustomData(stack, tag);
                return false;
            }}
"#)
        }).unwrap_or_default();
        format!(r#"            if (itemId.equals(ResourceLocation.fromNamespaceAndPath("{mod_id}", "{id}"))) {{
                CompoundTag tag = copyCustomData(stack);
                float charge = tag.getFloat("{charge_tag}");
                if (charge >= {maximum}) return false;
{binding}                float increment = effectiveDamage / player.getMaxHealth() * {per_health};
                tag.putFloat("{charge_tag}", Math.min({maximum}, charge + increment));
                saveCustomData(stack, tag);
                return false;
            }}
"#)
    }).collect::<Vec<_>>().join("\n");


    let use_handlers = rules.iter().filter(|rule| {
        rule.heal_to_full_on_use || (
            rule.area_attack_divisor.is_some()
                && rule.area_attack_multiplier.is_some()
                && rule.area_radius.is_some()
        )
    }).map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let area = match (
            rule.area_attack_divisor,
            rule.area_attack_multiplier,
            rule.area_radius,
        ) {
            (Some(divisor), Some(multiplier), Some([x, y, z])) => format!(
                "        if (player.isShiftKeyDown()) {{\n            if (!player.level().isClientSide) {{\n                for (LivingEntity victim : player.level().getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate({}, {}, {}), victim -> victim != player)) {{\n                    CombatDamage.dealMaxHealthDamage(player, victim, {}, {});\n                }}\n                tag.putFloat(\"{}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            cancel.run();\n            return;\n        }}\n",
                java_float_literal(x), java_float_literal(y), java_float_literal(z),
                divisor, java_float_literal(multiplier), charge_tag
            ),
            _ => String::new(),
        };
        let heal = if rule.heal_to_full_on_use {
            format!(
                "        if (!player.isShiftKeyDown() && player.getHealth() < player.getMaxHealth()) {{\n            if (!player.level().isClientSide) {{\n                player.setHealth(player.getMaxHealth());\n                tag.putFloat(\"{}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            cancel.run();\n            return;\n        }}\n",
                charge_tag
            )
        } else {
            String::new()
        };
        format!(
            "    if (itemId.equals(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\")) && tag.getFloat(\"{charge_tag}\") >= {maximum}) {{\n{area}{heal}    }}\n"
        )
    }).collect::<Vec<_>>().join("\n");

    let bind_handlers = rules.iter().filter(|rule| rule.bind_target_on_attack).map(|rule| {
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let charge_tag = rule.charge_tag.replace('"', "").replace('\\', "");
        let maximum = java_float_literal(rule.maximum_charge);
        let bound_tag = rule.bound_target_tag.as_deref().unwrap_or("bound_target")
            .replace('"', "").replace('\\', "");
        let name_tag = rule.bound_target_name_tag.as_ref().map(|tag| {
            format!("            tag.putString(\"{}\", bound.getName().getString());\n", tag.replace('"', "").replace('\\', ""))
        }).unwrap_or_default();
        format!(
            "    if (itemId.equals(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\")) && target instanceof Player bound) {{\n        if (!tag.hasUUID(\"{bound_tag}\") && tag.getFloat(\"{charge_tag}\") >= {maximum}) {{\n            if (!player.level().isClientSide) {{\n                tag.putUUID(\"{bound_tag}\", bound.getUUID());\n{name_tag}                tag.putFloat(\"{charge_tag}\", 0.0F);\n                saveCustomData(stack, tag);\n            }}\n            event.setCanceled(true);\n            return;\n        }}\n    }}\n"
        )
    }).collect::<Vec<_>>().join("\n");

    format!(r#"package {package}.combat;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered hotbar charge hooks for max-health-scaled damage. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class HotbarDamageCharge {{
    private HotbarDamageCharge() {{}}

    /** Copy custom stack data without relying on the removed legacy ItemStack NBT API. */
    private static CompoundTag copyCustomData(ItemStack stack) {{
        return stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
    }}

    /** Persist the changed custom payload into the stack's data component. */
    private static void saveCustomData(ItemStack stack, CompoundTag tag) {{
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
    }}

    /**
     * @return true when this hit was redirected to a bound player and should not
     *         also damage the player holding the charged item.
     */
    private static void processChargedItemUse(Player player, InteractionHand hand, Runnable cancel) {{
        ItemStack stack = player.getItemInHand(hand);
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        CompoundTag tag = copyCustomData(stack);
{use_handlers}    }}

    @SubscribeEvent
    public static void onChargedItemUse(PlayerInteractEvent.RightClickItem event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseBlock(PlayerInteractEvent.RightClickBlock event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseEntity(PlayerInteractEvent.EntityInteract event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemUseEntitySpecific(PlayerInteractEvent.EntityInteractSpecific event) {{
        processChargedItemUse(event.getEntity(), event.getHand(), () -> {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.SUCCESS);
        }});
    }}

    @SubscribeEvent
    public static void onChargedItemAttack(AttackEntityEvent event) {{
        Player player = event.getEntity();
        ItemStack stack = player.getMainHandItem();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        Entity target = event.getTarget();
        CompoundTag tag = copyCustomData(stack);
{bind_handlers}    }}

    public static boolean apply(LivingEntity target, float effectiveDamage) {{
        if (!(target instanceof Player player) || player.level().isClientSide
                || effectiveDamage <= 0.0F || player.getMaxHealth() <= 0.0F) return false;
        for (int slot = 0; slot < Math.min(9, player.getInventory().getContainerSize()); slot++) {{
            ItemStack stack = player.getInventory().getItem(slot);
            if (stack.isEmpty()) continue;
            ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (itemId == null) continue;
{handlers}        }}
        return false;
    }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_hotbar_charge_event_runtime() {
        let java = generate_hotbar_damage_charge_java("com.example.ported", "ported", &[]);
        assert!(java.contains("public final class HotbarDamageCharge"));
        assert!(java.contains("processChargedItemUse"));
        assert!(java.contains("onChargedItemAttack"));
    }
}
