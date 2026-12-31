//! NeoForge 1.21.1 runtime for the paired Dawn/Dusk swords.
use crate::conversion::combat::plan::{NativePairedDuskBehavior, NativePairedWeaponRule};
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

pub fn generate_paired_weapon_hooks_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePairedWeaponRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let dusk = rule.dusk_behavior.as_ref();
        let (hex_mode, sentinum_mode, hex_damage, sentinum_damage, sweep_damage,
            sweep_range, sweep_vertical, sweep_angle, sweep_knockback,
            copies_effects, projectile_ward_mode, swap_hands,
            sweep_particle, ward_particle, spread_x, spread_y, spread_z,
            sweep_particle_ignore_range, ward_particle_ignore_range) = match dusk {
            Some(value) => (
                value.hex_mode, value.sentinum_mode, value.hex_damage_multiplier,
                value.sentinum_damage_multiplier, value.sweep_damage_multiplier,
                value.sweep_range, value.sweep_vertical_range, value.sweep_half_angle_degrees,
                value.sweep_knockback, value.copies_negative_effects,
                value.destroys_projectiles_mode.unwrap_or(-1), value.swaps_hands_after_hit,
                value.sweep_particle_registry_name.as_ref().map(|particle| format!(
                    "ResourceLocation.fromNamespaceAndPath({}, {})",
                    java_string_literal(mod_id), java_string_literal(particle)
                )).unwrap_or_else(|| "null".to_owned()),
                value.ward_particle_registry_name.as_ref().map(|particle| format!(
                    "ResourceLocation.fromNamespaceAndPath({}, {})",
                    java_string_literal(mod_id), java_string_literal(particle)
                )).unwrap_or_else(|| "null".to_owned()),
                value.sweep_particle_spread[0], value.sweep_particle_spread[1], value.sweep_particle_spread[2],
                value.sweep_particle_ignore_range, value.ward_particle_ignore_range,
            ),
            None => (-1, -1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, false, -1, false,
                "null".to_owned(), "null".to_owned(), 0.0, 0.0, 0.0, false, false),
        };
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            java_string_literal(mod_id), java_string_literal(&rule.registry_name),
            java_string_literal(mod_id), java_string_literal(&rule.paired_item_registry_name),
            java_string_literal(&rule.mode_tag),
            rule.grounded_mode, rule.restoring_mode, rule.grounded_target_divisor,
            java_float_literal(rule.grounded_target_multiplier),
            java_float_literal(rule.airborne_target_multiplier),
            java_float_literal(rule.restoring_target_multiplier),
            hex_mode, sentinum_mode,
            java_float_literal(hex_damage), java_float_literal(sentinum_damage),
            java_float_literal(sweep_damage), sweep_range, sweep_vertical, sweep_angle,
            sweep_knockback, copies_effects, projectile_ward_mode, swap_hands,
            sweep_particle, ward_particle, spread_x, spread_y, spread_z,
            sweep_particle_ignore_range, ward_particle_ignore_range
        )
    }).collect::<Vec<_>>().join(",\n");
    let entries = if entries.is_empty() {
        "        // No paired-mode weapons were recovered.".to_owned()
    } else {
        entries
    };

    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.effect.MobEffectCategory;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.entity.projectile.AbstractArrow;
import net.minecraft.world.entity.projectile.ThrowableItemProjectile;
import net.minecraft.world.entity.projectile.Fireball;
import net.minecraft.world.entity.projectile.ShulkerBullet;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class PairedWeaponHooks {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private static boolean processing;

    private record Rule(
        ResourceLocation dawnItem, ResourceLocation duskItem, String modeTag,
        int dawnGroundedMode, int dawnRestoringMode, int dawnDivisor,
        float dawnGroundedMultiplier, float dawnAirborneMultiplier, float dawnRestoreMultiplier,
        int duskHexMode, int duskSentinumMode, float duskHexMultiplier,
        float duskSentinumMultiplier, float duskSweepMultiplier,
        double sweepRange, double sweepVerticalRange, double sweepHalfAngle,
        double sweepKnockback, boolean copiesNegativeEffects,
        int destroysProjectilesMode, boolean swapsHandsAfterHit,
        ResourceLocation sweepParticle, ResourceLocation wardParticle,
        double sweepParticleSpreadX, double sweepParticleSpreadY, double sweepParticleSpreadZ,
        boolean sweepParticleIgnoreRange, boolean wardParticleIgnoreRange
    ) {{}}

    private PairedWeaponHooks() {{}}

    @SubscribeEvent
    public static void onPairedHit(LivingDamageEvent.Post event) {{
        if (processing || event.getNewDamage() <= 0.0F) return;
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide()) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player player) || event.getSource().getDirectEntity() != player) return;

        ItemStack main = player.getMainHandItem();
        ItemStack off = player.getOffhandItem();
        if (main.isEmpty() || off.isEmpty()) return;
        ResourceLocation mainId = BuiltInRegistries.ITEM.getKey(main.getItem());
        ResourceLocation offId = BuiltInRegistries.ITEM.getKey(off.getItem());
        if (mainId == null || offId == null) return;

        for (Rule rule : RULES) {{
            boolean dawnMain = rule.dawnItem().equals(mainId) && rule.duskItem().equals(offId);
            boolean duskMain = rule.duskItem().equals(mainId) && rule.dawnItem().equals(offId);
            if (!dawnMain && !duskMain) continue;

            CompoundTag modeData = main.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            int mode = modeData.getInt(rule.modeTag());
            processing = true;
            try {{
                if (dawnMain) {{
                    if (mode == rule.dawnGroundedMode()) {{
                        if (target.onGround()) {{
                            CombatDamage.dealMaxHealthDamage(player, target, rule.dawnDivisor(), rule.dawnGroundedMultiplier());
                        }} else {{
                            CombatDamage.dealTrueDamage(player, target, target.getMaxHealth() * rule.dawnAirborneMultiplier());
                        }}
                    }} else if (mode == rule.dawnRestoringMode()) {{
                        CombatDamage.dealTrueDamage(player, target, target.getMaxHealth() * rule.dawnRestoreMultiplier());
                        player.setHealth(player.getMaxHealth());
                    }}
                }} else if (mode == rule.duskHexMode()) {{
                    CombatDamage.dealTrueDamage(player, target, target.getMaxHealth() * rule.duskHexMultiplier());
                    if (rule.copiesNegativeEffects()) copyNegativeEffects(player, target);
                }} else if (mode == rule.duskSentinumMode()) {{
                    CombatDamage.dealTrueDamage(player, target, target.getMaxHealth() * rule.duskSentinumMultiplier());
                    applySentinumSweep(player, target, rule);
                }}
            }} finally {{
                processing = false;
            }}

            // Both source hit hooks exchange the active and inactive blade stacks.
            if (rule.swapsHandsAfterHit()) {{
                ItemStack currentMain = player.getMainHandItem();
                ItemStack currentOff = player.getOffhandItem();
                player.setItemInHand(InteractionHand.MAIN_HAND, currentOff);
                player.setItemInHand(InteractionHand.OFF_HAND, currentMain);
            }}
            return;
        }}
    }}

    private static boolean isNegativeEffect(MobEffectInstance effect) {{
        if (effect.getEffect().value().getCategory() == MobEffectCategory.HARMFUL) return true;
        try {{
            return Boolean.TRUE.equals(effect.getEffect().value().getClass()
                .getMethod("negativeLostEffect").invoke(effect.getEffect().value()));
        }} catch (ReflectiveOperationException | SecurityException ignored) {{
            return false;
        }}
    }}

    private static void copyNegativeEffects(Player attacker, LivingEntity target) {{
        for (MobEffectInstance effect : attacker.getActiveEffects()) {{
            if (isNegativeEffect(effect)) target.addEffect(new MobEffectInstance(effect));
        }}
    }}

    private static boolean isImmaterial(Entity entity) {{
        for (Class<?> type = entity.getClass(); type != null && type != Object.class; type = type.getSuperclass()) {{
            String name = type.getSimpleName();
            if (name.equals("EntityImmaterial") || name.equals("ConvertedEntityImmaterial")) return true;
        }}
        return false;
    }}

    private static void emitDuskParticle(
        Entity entity, ResourceLocation particleId,
        double spreadX, double spreadY, double spreadZ, boolean ignoreRange
    ) {{
        if (particleId == null || !(entity.level() instanceof ServerLevel level)) return;
        var particleType = BuiltInRegistries.PARTICLE_TYPE.get(particleId);
        if (!(particleType instanceof SimpleParticleType particle)) return;
        double x = entity.getX(), y = entity.getY() + entity.getBbHeight() * 0.5D, z = entity.getZ();
        for (ServerPlayer recipient : level.players()) {{
            if (recipient.distanceToSqr(x, y, z) > 8100.0D) continue;
            level.sendParticles(recipient, particle, ignoreRange, x, y, z, 1,
                spreadX, spreadY, spreadZ, 0.0D);
        }}
    }}

    private static void applySentinumSweep(Player attacker, LivingEntity primaryTarget, Rule rule) {{
        if (rule.sweepRange() <= 0.0D || rule.sweepHalfAngle() < 0.0D) return;
        AABB bounds = attacker.getBoundingBox().inflate(
            rule.sweepRange(), rule.sweepVerticalRange(), rule.sweepRange());
        for (LivingEntity entity : attacker.level().getEntitiesOfClass(
            LivingEntity.class, bounds,
            candidate -> candidate != attacker && candidate != primaryTarget && !isImmaterial(candidate))) {{
            Vec3 direction = entity.position().subtract(attacker.position());
            double distanceSquared = direction.lengthSqr();
            if (distanceSquared > rule.sweepRange() * rule.sweepRange() || distanceSquared <= 1.0E-8D) continue;
            float targetYaw = (float)Math.toDegrees(Math.atan2(-direction.x, direction.z));
            if (Math.abs(Mth.wrapDegrees(attacker.getYRot() - targetYaw)) > rule.sweepHalfAngle()) continue;

            emitDuskParticle(entity, rule.sweepParticle(),
                rule.sweepParticleSpreadX(), rule.sweepParticleSpreadY(), rule.sweepParticleSpreadZ(),
                rule.sweepParticleIgnoreRange());
            CombatDamage.dealTrueDamage(attacker, entity, entity.getMaxHealth() * rule.duskSweepMultiplier());
            Vec3 knockback = direction.normalize().scale(rule.sweepKnockback());
            entity.push(knockback.x, knockback.y, knockback.z);
            entity.hasImpulse = true;
        }}
    }}

    private static boolean isLegacyWardProjectile(Projectile projectile) {{
        return projectile instanceof ThrowableItemProjectile
            || projectile instanceof AbstractArrow
            || projectile instanceof Fireball
            || projectile instanceof ShulkerBullet;
    }}

    /** Dusk in the offhand destroys the legacy throwable/arrow/fireball/shulker-bullet families. */
    @SubscribeEvent
    public static void onDuskOffhandProjectileWard(LivingIncomingDamageEvent event) {{
        if (processing || !(event.getEntity() instanceof Player player) || player.level().isClientSide()) return;
        ItemStack main = player.getMainHandItem();
        ItemStack off = player.getOffhandItem();
        if (main.isEmpty() || off.isEmpty()) return;
        ResourceLocation mainId = BuiltInRegistries.ITEM.getKey(main.getItem());
        ResourceLocation offId = BuiltInRegistries.ITEM.getKey(off.getItem());
        if (mainId == null || offId == null) return;

        for (Rule rule : RULES) {{
            if (!rule.dawnItem().equals(mainId) || !rule.duskItem().equals(offId)
                || rule.destroysProjectilesMode() < 0) continue;
            CompoundTag modeData = off.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (modeData.getInt(rule.modeTag()) != rule.destroysProjectilesMode()) continue;

            Entity incoming = event.getSource().getDirectEntity();
            AABB bounds = player.getBoundingBox().inflate(10.0D, 5.0D, 10.0D);
            for (Projectile projectile : player.level().getEntitiesOfClass(
                Projectile.class, bounds, candidate -> candidate != incoming && isLegacyWardProjectile(candidate))) {{
                projectile.discard();
                emitDuskParticle(projectile, rule.wardParticle(), 0.0D, 0.0D, 0.0D,
                    rule.wardParticleIgnoreRange());
            }}
            return;
        }}
    }}
}}
"#, entries = entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_dawn_and_dusk_modes_sweep_hand_swap_and_projectile_ward() {
        let dusk = NativePairedDuskBehavior {
            hex_mode: 0,
            sentinum_mode: 1,
            hex_damage_multiplier: 0.5,
            sentinum_damage_multiplier: 0.75,
            sweep_damage_multiplier: 0.33,
            sweep_range: 10.0,
            sweep_vertical_range: 5.0,
            sweep_half_angle_degrees: 60.0,
            sweep_knockback: 5.0,
            copies_negative_effects: true,
            destroys_projectiles_mode: Some(1),
            swaps_hands_after_hit: true,
            sweep_particle_registry_name: Some("gravity_ring".into()),
            sweep_particle_spread: [1.5, 1.5, 1.5],
            sweep_particle_ignore_range: true,
            ward_particle_registry_name: Some("gravity_ring".into()),
            ward_particle_ignore_range: true,
        };
        let rule = NativePairedWeaponRule {
            registry_name: "dawn_of_eternity".into(),
            paired_item_registry_name: "dusk_of_eternity".into(),
            mode_tag: "mode_data".into(),
            grounded_mode: 0,
            restoring_mode: 1,
            grounded_target_divisor: 2,
            grounded_target_multiplier: 3.0,
            airborne_target_multiplier: 1.5,
            restoring_target_multiplier: 0.5,
            normal_guard_mode: 1,
            normal_guard_chance: 0.5,
            normal_guard_heals_full: true,
            true_guard_mode: 0,
            true_guard_chance: 0.5,
            true_guard_requires_airborne_attacker: true,
            dusk_behavior: Some(dusk),
        };
        let java = generate_paired_weapon_hooks_java("example", "lostinfinity", &[rule]);
        assert!(java.contains("LivingDamageEvent.Post"));
        assert!(java.contains("duskHexMode"));
        assert!(java.contains("duskSentinumMode"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
        assert!(java.contains("CombatDamage.dealTrueDamage"));
        assert!(java.contains("new MobEffectInstance(effect)"));
        assert!(java.contains("effect.getEffect().value().getCategory() == MobEffectCategory.HARMFUL"));
        assert!(java.contains("applySentinumSweep"));
        assert!(java.contains("Mth.wrapDegrees"));
        assert!(java.contains("entity.push(knockback.x, knockback.y, knockback.z)"));
        assert!(java.contains("setItemInHand(InteractionHand.MAIN_HAND, currentOff)"));
        assert!(java.contains("LivingIncomingDamageEvent"));
        assert!(java.contains("projectile.discard()"));
        assert!(java.contains("projectile instanceof ThrowableItemProjectile"));
        assert!(java.contains("projectile instanceof AbstractArrow"));
        assert!(java.contains("projectile instanceof Fireball"));
        assert!(java.contains("projectile instanceof ShulkerBullet"));
        assert!(java.contains("emitDuskParticle(entity, rule.sweepParticle()"));
        assert!(java.contains("emitDuskParticle(projectile, rule.wardParticle()"));
        assert!(java.contains("BuiltInRegistries.PARTICLE_TYPE.get(particleId)"));
        assert!(java.contains("rule.destroysProjectilesMode()"));
    }
}
