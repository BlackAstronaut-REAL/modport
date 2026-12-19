//! NeoForge 1.21.1 runtime for source-recovered Hyper Knuckle execute abilities.

use crate::conversion::combat::plan::NativeHyperKnuckleExecuteRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

/// Generate the offhand-gated low-health execute recovered from the legacy
/// Hyper Knuckle right-click hook. The generated handler performs the teleport,
/// true-damage execution, and full heal as one server-side action.
pub fn generate_hyper_knuckle_execute_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHyperKnuckleExecuteRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let offhand = rule.offhand_item_registry_names.iter().map(|id| {
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(id))
        }).collect::<Vec<_>>().join(", ");
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let particle = rule.particle_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), List.of({}), {}D, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}D, {}D, {}D, {}, {})",
            java_string_literal(mod_id), java_string_literal(&rule.registry_name), offhand,
            rule.range, rule.cooldown_ticks, java_float_literal(rule.target_health_fraction),
            java_float_literal(rule.current_health_damage_multiplier),
            rule.teleport_to_target, rule.heal_to_full, sound, rule.sound_category,
            java_float_literal(rule.sound_volume), java_float_literal(rule.sound_pitch_base),
            java_float_literal(rule.sound_pitch_random_range), particle,
            rule.particle_spread[0], rule.particle_spread[1], rule.particle_spread[2],
            rule.particle_count, rule.particle_ignore_range
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered secondary execute ability. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class HyperKnuckleExecuteAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, List<ResourceLocation> offhandItems,
        double range, int cooldownTicks, float targetHealthFraction,
        float currentHealthMultiplier, boolean teleport, boolean healToFull,
        ResourceLocation sound, SoundSource soundCategory, float soundVolume,
        float soundPitchBase, float soundPitchRandomRange, ResourceLocation particle,
        double particleSpreadX, double particleSpreadY, double particleSpreadZ,
        int particleCount, boolean particleIgnoreRange) {{}}

    private HyperKnuckleExecuteAbility() {{}}

    @SubscribeEvent
    public static void onRightClick(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide() || event.getHand() != net.minecraft.world.InteractionHand.MAIN_HAND) return;
        ItemStack mainHand = player.getMainHandItem();
        if (mainHand.isEmpty()) return;
        ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(mainHand.getItem());
        if (heldId == null) return;
        for (Rule rule : RULES) {{
            if (!heldId.equals(rule.item())) continue;
            if (player.getCooldowns().isOnCooldown(mainHand.getItem())) return;
            ItemStack offhand = player.getOffhandItem();
            ResourceLocation offhandId = offhand.isEmpty() ? null : BuiltInRegistries.ITEM.getKey(offhand.getItem());
            if (offhandId == null || !rule.offhandItems().contains(offhandId)) return;

            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB bounds = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(0.3D);
            LivingEntity selected = null;
            double closest = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, bounds, target -> target != player
            )) {{
                var hit = candidate.getBoundingBox().inflate(0.3D).clip(start, end);
                if (hit.isEmpty()) continue;
                double distance = start.distanceToSqr(hit.get());
                if (distance < closest) {{
                    closest = distance;
                    selected = candidate;
                }}
            }}
            if (selected == null || selected.getMaxHealth() <= 0.0F
                || selected.getHealth() >= selected.getMaxHealth() * rule.targetHealthFraction()) return;

            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) player.getCooldowns().addCooldown(mainHand.getItem(), rule.cooldownTicks());
            if (rule.teleport()) player.teleportTo(selected.getX(), selected.getY(), selected.getZ());
            if (rule.healToFull()) player.setHealth(player.getMaxHealth());
            CombatDamage.dealTrueDamage(player, selected, selected.getHealth() * rule.currentHealthMultiplier());
            net.minecraft.core.BlockPos selectedPosition = selected.blockPosition();

            if (rule.sound() != null) {{
                BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                    player.level().playSound(null, selectedPosition, sound,
                        rule.soundCategory(), rule.soundVolume(),
                        rule.soundPitchBase() + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
                );
            }}
            if (rule.particle() != null
                && rule.particle().equals(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "claw_marks"))
                && player.level() instanceof ServerLevel level) {{
                double particleY = selected.getY() + selected.getBbHeight() / 2.0D;
                for (ServerPlayer recipient : level.players()) {{
                    level.sendParticles(recipient, LegacyParticleRegistry.CLAW_MARKS.get(),
                        rule.particleIgnoreRange(), selected.getX(), particleY, selected.getZ(),
                        rule.particleCount(), rule.particleSpreadX(), rule.particleSpreadY(),
                        rule.particleSpreadZ(), 0.0D);
                }}
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No complete source-backed execute abilities were identified.".to_owned()
        } else { entries }
    )
}
