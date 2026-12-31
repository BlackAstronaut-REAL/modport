//! NeoForge 1.21.1 runtime for source-recovered right-click ray-target potion applications.

use crate::conversion::combat::plan::NativeRightClickTargetEffectRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

/// Emit target potion effects for legacy items whose use hook ray-traces a living entity.
pub fn generate_right_click_target_effects_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTargetEffectRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let effects = rule.effects.iter().map(|effect| format!(
            "new Effect(ResourceLocation.parse({}), {}, {})",
            java_string_literal(&effect.effect_registry_name),
            effect.duration_ticks,
            effect.amplifier
        )).collect::<Vec<_>>().join(", ");
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {:?}D, {}, {}, List.of({}))",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            rule.range,
            rule.cooldown_ticks,
            rule.require_bar_hidden,
            effects
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Preserves right-click effects whose source receiver is the ray-traced target, not the user. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class RightClickTargetEffects {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Effect(ResourceLocation effect, int durationTicks, int amplifier) {{}}
    private record Rule(ResourceLocation item, double range, int cooldownTicks,
        boolean requireBarHidden, List<Effect> effects) {{}}

    private RightClickTargetEffects() {{}}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        if (event.isCanceled()) return;
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;

        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (rule.requireBarHidden() && stack.getItem().isBarVisible(stack)) return;
            if (rule.cooldownTicks() > 0
                && player.getCooldowns().isOnCooldown(stack.getItem())) return;

            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB search = player.getBoundingBox()
                .expandTowards(end.subtract(start)).inflate(1.0D);
            LivingEntity target = null;
            double closestDistance = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, search, entity -> entity != player
            )) {{
                Vec3 intercept = candidate.getBoundingBox().inflate(0.3D)
                    .clip(start, end).orElse(null);
                if (intercept == null) continue;
                double distance = intercept.distanceToSqr(start);
                if (distance < closestDistance) {{
                    closestDistance = distance;
                    target = candidate;
                }}
            }}
            if (target == null) return;

            for (Effect effect : rule.effects()) {{
                var holder = BuiltInRegistries.MOB_EFFECT.getHolder(effect.effect());
                if (holder.isEmpty()) continue;
                target.addEffect(new MobEffectInstance(
                    holder.get(), effect.durationTicks(), effect.amplifier()
                ));
            }}
            return;
        }}
    }}
}}
"#,
        package = package,
        entries = if entries.is_empty() {
            "        // No ray-traced target potion applications were recovered.".to_owned()
        } else {
            entries
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_ray_traced_effects_only_on_the_resolved_target() {
        let java = generate_right_click_target_effects_java(
            "com.example",
            "lostinfinity",
            &[NativeRightClickTargetEffectRule {
                registry_name: "contagionater".into(),
                range: 45.0,
                cooldown_ticks: 2,
                require_bar_hidden: true,
                effects: vec![
                    crate::conversion::combat::plan::NativeRightClickTargetEffect {
                        effect_registry_name: "lostinfinity:plague".into(),
                        duration_ticks: 500,
                        amplifier: 5,
                    },
                    crate::conversion::combat::plan::NativeRightClickTargetEffect {
                        effect_registry_name: "lostinfinity:contagious".into(),
                        duration_ticks: 500,
                        amplifier: 0,
                    },
                ],
            }],
        );
        assert!(java.contains("RightClickTargetEffects"));
        assert!(java.contains("LivingEntity target = null"));
        assert!(java.contains("target.addEffect(new MobEffectInstance"));
        assert!(java.contains("ResourceLocation.parse(\"lostinfinity:plague\")"));
        assert!(java.contains("ResourceLocation.parse(\"lostinfinity:contagious\")"));
        assert!(java.contains("45.0D, 2, true"));
        assert!(!java.contains("player.addEffect"));
    }
}
