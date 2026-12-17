//! NeoForge 1.21.1 item hit-reaction callbacks.

use crate::conversion::combat::plan::{
    NativeCooldownAccelerationHitReactionRule, NativeProjectileWardHitReactionRule,
};
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

/// Generate a normal damage side-effect adapter for effects applied by legacy
/// item hit hooks, without requiring IMaxAttack or a special weapon identifier.
pub fn generate_max_attack_item_hit_reactions_java(
    package: &str,
    mod_id: &str,
    projectile_rules: &[NativeProjectileWardHitReactionRule],
    cooldown_rules: &[NativeCooldownAccelerationHitReactionRule],
) -> String {
    let item_location = |id: &str| format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string_literal(mod_id), java_string_literal(id)
    );
    let projectile_entries = projectile_rules.iter().map(|rule| format!(
        "        new ProjectileWardRule({}, {}, {}, {}, {}D, {}D, {}D)",
        item_location(&rule.registry_name),
        item_location(&rule.paired_item_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.required_mode,
        rule.radius_x, rule.radius_y, rule.radius_z
    )).collect::<Vec<_>>().join(",\n");
    let cooldown_entries = cooldown_rules.iter().map(|rule| {
        let cooldown_items = rule.cooldown_items.iter().map(|item| format!(
            "            new CooldownItemRule({}, {}L, {})",
            item_location(&item.registry_name), item.cooldown_millis, item.complex_cooldown
        )).collect::<Vec<_>>().join(",\n");
        format!(
            "        new CooldownAccelerationRule({}, {}, List.of(\n{}\n        ))",
            item_location(&rule.registry_name), java_float_literal(rule.acceleration_fraction),
            if cooldown_items.is_empty() { "            // No ICooldown items were recovered.".to_owned() } else { cooldown_items }
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import {package}.NeoForgeMod;

/** Source-backed IHitReactive behavior recovered from legacy held items. */
public final class LegacyMaxAttackCallbacks {{
    private static final List<ProjectileWardRule> PROJECTILE_WARDS = List.of(
{projectile_entries}
    );
    private static final List<CooldownAccelerationRule> COOLDOWN_ACCELERATIONS = List.of(
{cooldown_entries}
    );

    private record ProjectileWardRule(ResourceLocation item, ResourceLocation pairedItem,
        String modeTag, int requiredMode, double radiusX, double radiusY, double radiusZ) {{}}
    private record CooldownItemRule(ResourceLocation item, long cooldownMillis, boolean complexCooldown) {{}}
    private record CooldownAccelerationRule(ResourceLocation item, float fraction,
        List<CooldownItemRule> cooldownItems) {{}}

    private LegacyMaxAttackCallbacks() {{}}

    public static void onMaxHealthHit(Player player, Entity attacker, float damage) {{
        if (player == null || player.level().isClientSide || damage <= 0.0F) return;
        ItemStack main = player.getMainHandItem();
        ItemStack off = player.getOffhandItem();
        ResourceLocation mainId = main.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(main.getItem());
        ResourceLocation offId = off.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(off.getItem());

        for (ProjectileWardRule rule : PROJECTILE_WARDS) {{
            if (!rule.item().equals(offId) || !rule.pairedItem().equals(mainId)) continue;
            CompoundTag data = off.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (data.getInt(rule.modeTag()) != rule.requiredMode()) continue;
            for (Projectile projectile : player.level().getEntitiesOfClass(
                Projectile.class, player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())
            )) {{
                if (projectile != attacker) projectile.discard();
            }}
        }}

        if (COOLDOWN_ACCELERATIONS.isEmpty()) return;
        List<ItemStack> hotbar = player.getInventory().items;
        long now = System.currentTimeMillis();
        for (CooldownAccelerationRule rule : COOLDOWN_ACCELERATIONS) {{
            if (!rule.item().equals(mainId) && !rule.item().equals(offId)) continue;
            for (int slot = 0; slot < Math.min(9, hotbar.size()); slot++) {{
                ItemStack cooldownStack = hotbar.get(slot);
                if (cooldownStack.isEmpty()) continue;
                ResourceLocation id = BuiltInRegistries.ITEM.getKey(cooldownStack.getItem());
                for (CooldownItemRule cooldown : rule.cooldownItems()) {{
                    if (!cooldown.item().equals(id)) continue;
                    CompoundTag data = cooldownStack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    if (!data.contains("lastUse")) break;
                    long maxDelay = cooldown.complexCooldown()
                        ? data.getInt("ComplexCooldown") : cooldown.cooldownMillis();
                    long storedTime = data.getLong("lastUse");
                    long passedTime = now - storedTime;
                    if (maxDelay <= 0L || passedTime <= 0L || passedTime > maxDelay) break;
                    long cooldownReduction = (long)Math.floor(maxDelay * (double)rule.fraction());
                    if (cooldownReduction <= 0L) break;
                    data.putLong("lastUse", storedTime - cooldownReduction);
                    cooldownStack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                    break;
                }}
            }}
        }}
    }}
}}
"#,
        projectile_entries=if projectile_entries.is_empty() {
            "        // No source-backed projectile ward callback was identified.".to_owned()
        } else { projectile_entries },
        cooldown_entries=if cooldown_entries.is_empty() {
            "        // No source-backed hotbar cooldown acceleration callback was identified.".to_owned()
        } else { cooldown_entries },
    )
}
