//! NeoForge 1.21.1 runtime for relay and mount damage routing.

use crate::conversion::combat::plan::NativeDamageRedirectRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

pub fn generate_legacy_damage_routing_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeDamageRedirectRule],
) -> String {
    let entries = rules.iter().map(|rule| format!(
        "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, {})",
        java_string_literal(mod_id),
        java_string_literal(&rule.registry_name),
        java_string_literal(&rule.entity_class),
        rule.is_mount,
        rule.is_relay,
        rule.relay_target_registry_name.as_deref().map(|id| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id), java_string_literal(id)
        )).unwrap_or_else(|| "null".to_owned()),
        rule.driver_cancels_hit,
        rule.driver_consumes_life,
        rule.driver_maximum_lives
    )).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import {package}.NeoForgeMod;

/** Relay and mount damage routing recovered from legacy IMaxAttack. */
public final class LegacyDamageRouting {{
    private static final String RELAY_TARGET_TAG = "modport_legacy_relay_target";
    private static final String LIVES_USED_TAG = "modport_lives_used";
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation entity, String entityClass, boolean mount, boolean relay,
        ResourceLocation relayTarget, boolean driverCancels, boolean driverConsumesLife, int driverMaximumLives) {{}}

    private LegacyDamageRouting() {{}}

    /** Generated multipart/controller adapters can bind a relay part to its true damage target. */
    public static void bindRelay(Entity part, Entity controller) {{
        if (part == null || controller == null || part.level() != controller.level()) return;
        part.getPersistentData().putUUID(RELAY_TARGET_TAG, controller.getUUID());
    }}

    public static LivingEntity redirectTarget(LivingEntity target, DamageResult result) {{
        if (target == null) return null;
        Entity vehicle = target.getVehicle();
        if (vehicle instanceof LivingEntity mount && isMount(mount)) {{
            result.redirectTarget(mount);
            invokeDriverDamage(mount, target, result);
            return mount;
        }}
        if (isRelay(target)) {{
            CompoundTag data = target.getPersistentData();
            if (data.hasUUID(RELAY_TARGET_TAG)) {{
                java.util.UUID relayId = data.getUUID(RELAY_TARGET_TAG);
                Entity linked = target.level().getEntitiesOfClass(
                    Entity.class, target.getBoundingBox().inflate(256.0D),
                    candidate -> candidate.getUUID().equals(relayId)
                ).stream().findFirst().orElse(null);
                if (linked instanceof LivingEntity living) {{
                    result.redirectTarget(living);
                    return living;
                }}
            }}
            Rule relayRule = RULES.stream().filter(rule -> rule.relay()
                && rule.entity().equals(BuiltInRegistries.ENTITY_TYPE.getKey(target.getType())))
                .findFirst().orElse(null);
            if (relayRule != null && relayRule.relayTarget() != null) {{
                EntityType<?> targetType = BuiltInRegistries.ENTITY_TYPE.get(relayRule.relayTarget());
                if (targetType != null) {{
                    LivingEntity controller = target.level().getEntitiesOfClass(
                        LivingEntity.class, target.getBoundingBox().inflate(256.0D),
                        candidate -> candidate != target && candidate.getType() == targetType
                    ).stream().min(java.util.Comparator.comparingDouble(candidate ->
                        candidate.distanceToSqr(target)
                    )).orElse(null);
                    if (controller != null) {{
                        result.redirectTarget(controller);
                        return controller;
                    }}
                }}
            }}
        }}
        return target;
    }}

    private static boolean isMount(Entity entity) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        return RULES.stream().anyMatch(rule -> rule.mount() && rule.entity().equals(id));
    }}

    private static boolean isRelay(Entity entity) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        return RULES.stream().anyMatch(rule -> rule.relay() && rule.entity().equals(id));
    }}

    private static void invokeDriverDamage(LivingEntity mount, Entity driver, DamageResult result) {{
        ResourceLocation id = BuiltInRegistries.ENTITY_TYPE.getKey(mount.getType());
        for (Rule rule : RULES) {{
            if (!rule.mount() || !rule.entity().equals(id)) continue;
            if (rule.driverConsumesLife()) {{
                CompoundTag data = mount.getPersistentData();
                int livesUsed = data.getInt(LIVES_USED_TAG) + 1;
                data.putInt(LIVES_USED_TAG, livesUsed);
                if (livesUsed >= rule.driverMaximumLives()) mount.discard();
                result.markMissed();
            }} else if (rule.driverCancels()) {{
                result.markMissed();
            }}
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed IRelay or EntityMultipleLivesMount registrations were identified.".to_owned()
        } else { entries }
    )
}
