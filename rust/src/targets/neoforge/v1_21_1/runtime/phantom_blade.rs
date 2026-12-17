//! NeoForge 1.21.1 runtime for source-recovered Phantom Blade ability.

use crate::conversion::combat::plan::NativePhantomBladeRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal;

pub fn generate_phantom_blade_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePhantomBladeRule],
) -> String {
    let entries = rules.iter().map(|rule| format!(
        r#"        new Rule(ResourceLocation.fromNamespaceAndPath("{mod_id}", "{}"), {}D, {}, {}, {})"#,
        rule.registry_name.replace('\\', "").replace('"', ""),
        rule.range, java_float_literal(rule.ray_tolerance), rule.cooldown_ticks, rule.damage_divisor
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectCategory;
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

/** Source-recovered teleport, harmful-effect transfer and max-health damage ability. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class PhantomBladeAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, double range, float tolerance,
        int cooldownTicks, int damageDivisor) {{}}

    private PhantomBladeAbility() {{}}

    private static boolean isNegativeEffect(MobEffectInstance effect) {{
        MobEffect type = effect.getEffect().value();
        if (type.getCategory() == MobEffectCategory.HARMFUL) return true;
        // PotionBasic subclasses retained their source-specific negative flag
        // because their vanilla Potion category was always beneficial.
        try {{
            return Boolean.TRUE.equals(type.getClass().getMethod("negativeLostEffect").invoke(type));
        }} catch (ReflectiveOperationException | SecurityException ignored) {{
            return false;
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (player.getCooldowns().isOnCooldown(stack.getItem())) return;

            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) {{
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}

            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB search = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(rule.tolerance());
            LivingEntity traced = null;
            double nearest = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, search, target -> target != player
            )) {{
                if (candidate.getBoundingBox().inflate(rule.tolerance()).clip(start, end).isEmpty()) continue;
                double distance = candidate.distanceToSqr(player);
                if (distance < nearest) {{
                    nearest = distance;
                    traced = candidate;
                }}
            }}
            if (traced == null) return;

            player.teleportTo(traced.getX(), traced.getY(), traced.getZ());
            List<MobEffectInstance> transfer = new ArrayList<>();
            for (MobEffectInstance effect : player.getActiveEffects()) {{
                if (isNegativeEffect(effect)) {{
                    transfer.add(effect);
                }}
            }}
            if (!transfer.isEmpty()) {{
                DamageResult result = CombatDamage.dealMaxHealthDamage(
                    player, traced, rule.damageDivisor(), (float)transfer.size()
                );
                if (result.didSuccessfulHit()) {{
                    for (MobEffectInstance effect : transfer) {{
                        traced.addEffect(new MobEffectInstance(effect));
                    }}
                }}
            }}
            // The original item clears the user's full potion list after a valid
            // teleport, even when there were no harmful effects to transfer.
            player.removeAllEffects();
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed teleport-and-effect-transfer abilities were identified.".to_owned()
        } else { entries }
    )
}
