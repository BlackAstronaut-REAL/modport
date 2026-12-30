//! NeoForge 1.21.1 equipment damage mitigation and armor aura runtime.

use crate::conversion::combat::plan::NativeEquipmentReductionPlan;
use crate::targets::neoforge::v1_21_1::runtime::java::{
    java_float_literal, java_string_literal,
};

pub fn generate_equipment_damage_reduction_java(
    package: &str,
    mod_id: &str,
    plan: Option<&NativeEquipmentReductionPlan>,
) -> String {
    let plan = plan.cloned().unwrap_or_default();
    let item_location = |id: &str| {
        format!(
            "ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\")",
            id.replace('\\', "").replace('"', "")
        )
    };
    let pieces = plan.armor_piece_ids.iter()
        .map(|id| format!("        {}", item_location(id)))
        .collect::<Vec<_>>().join(",\n");
    let enhanced_pieces = plan.enhanced_piece_ids.iter()
        .map(|id| format!("        {}", item_location(id)))
        .collect::<Vec<_>>().join(",\n");
    let reaction_rules = plan.held_item_reactions.iter().map(|rule| {
        let true_radius = rule.true_damage_reflected_damage_radius
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        format!(
            "        new ReactionRule({}, {}, {})",
            item_location(&rule.registry_name),
            java_float_literal(rule.reflected_damage_radius),
            true_radius
        )
    }).collect::<Vec<_>>().join(",\n");
    let nullable_projectile_rules = plan.nullable_projectile_reactions.iter().map(|rule| format!(
        "        new NullableProjectileRule({}, {}, {}D, {}D, {}D, {}D, {}D, {}D, {}, {}L)",
        item_location(&rule.registry_name),
        item_location(&rule.projectile_registry_name),
        rule.radius,
        rule.velocity_scale,
        rule.vertical_velocity,
        rule.angle_step,
        rule.maximum_angle,
        rule.spawn_y_offset,
        java_string_literal(&rule.cooldown_tag),
        rule.cooldown_millis
    )).collect::<Vec<_>>().join(",\n");
    let paired_weapon_rules = plan.paired_weapon_reactions.iter().map(|rule| format!(
        "        new PairedRule({}, {}, {}, {}, {}F, {}, {}, {}F, {})",
        item_location(&rule.registry_name),
        item_location(&rule.paired_item_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.normal_guard_mode,
        java_float_literal(rule.normal_guard_chance),
        rule.normal_guard_heals_full,
        rule.true_guard_mode,
        java_float_literal(rule.true_guard_chance),
        rule.true_guard_requires_airborne_attacker
    )).collect::<Vec<_>>().join(",\n");
    let bound_target_rules = plan.bound_target_restrictions.iter().map(|rule| {
        let id_tags = rule.entity_id_tags.iter().map(|tag| java_string_literal(tag))
            .collect::<Vec<_>>().join(", ");
        let timestamp_tags = rule.timestamp_tags.iter().map(|tag| java_string_literal(tag))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new BoundTargetRule({}, List.of({}), List.of({}), {}L)",
            item_location(&rule.registry_name), id_tags, timestamp_tags, rule.expiry_millis
        )
    }).collect::<Vec<_>>().join(",\n");
    let held_rules = plan.held_item_reductions.iter().map(|rule| {
        let threshold = rule.health_threshold_fraction
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        let charge_tag = rule.charge_tag.as_deref()
            .map(java_string_literal).unwrap_or_else(|| "null".to_owned());
        let true_damage_reduction = rule.true_damage_reduction
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        let cooldown_visible_reduction = rule.cooldown_visible_reduction
            .map(java_float_literal).unwrap_or_else(|| "-1.0F".to_owned());
        let immunities = rule.damage_type_immunities.iter()
            .map(|value| java_string_literal(value)).collect::<Vec<_>>().join(", ");
        format!(
            "        new HeldRule({}, {}, {}, {}, {}, {}, {}, {}F, {}, {}, {}, {}, {}, List.of({}))",
            item_location(&rule.registry_name),
            threshold,
            java_float_literal(rule.above_threshold_reduction),
            java_float_literal(rule.at_or_below_threshold_reduction),
            cooldown_visible_reduction,
            charge_tag,
            rule.charge_maximum,
            rule.charge_per_max_health_percent,
            rule.charge_attack_threshold,
            rule.charge_player_target_divisor,
            rule.charge_other_target_divisor,
            rule.charge_multiplier_divisor,
            true_damage_reduction,
            immunities
        )
    }).collect::<Vec<_>>().join(",\n");
    let aura_rules = plan.armor_set_auras.iter().filter_map(|rule| {
        if rule.registry_names.len() != 4 { return None; }
        let ids = rule.registry_names.iter().map(|id| item_location(id))
            .collect::<Vec<_>>().join(", ");
        let below_divisor = rule.damage_divisor_below_threshold.unwrap_or(0);
        let threshold = rule.health_threshold_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        let heal_below = rule.heal_per_target_below_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        let cap_below = rule.heal_cap_below_fraction.map(java_float_literal)
            .unwrap_or_else(|| "-1.0F".to_owned());
        let excluded = rule.excluded_entity_classes.iter().map(|name| java_string_literal(name))
            .collect::<Vec<_>>().join(", ");
        let blocked = rule.blocked_effect_registry_names.iter().map(|id| {
            let (namespace, path) = id.split_once(':').unwrap_or((mod_id, id.as_str()));
            format!(
                "ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path)
            )
        }).collect::<Vec<_>>().join(", ");
        let helmet_boolean_tag = rule.required_helmet_boolean_tag.as_deref()
            .map(java_string_literal).unwrap_or_else(|| "null".to_owned());
        let particles = rule.particles.iter().map(|particle| {
            let (namespace, path) = particle.registry_name.split_once(':')
                .unwrap_or((mod_id, particle.registry_name.as_str()));
            format!(
                "        new AuraParticle(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}D, {}D, {}D, {}D, {})",
                java_string_literal(namespace), java_string_literal(path),
                particle.count, particle.spread_x, particle.spread_y, particle.spread_z,
                particle.target_height_offset_fraction, particle.ignore_range
            )
        }).collect::<Vec<_>>().join(",\n");
        Some(format!(
            "        new AuraRule(Set.of({ids}), {}, {}D, {}D, {}D, {}, {}, {}, {}, {}, {}, {}, {}, List.of({}), List.of({}), {}, {}, List.of({}))",
            rule.interval_ticks, rule.radius_x, rule.radius_y, rule.radius_z,
            rule.target_players_only, rule.damage_divisor_above_threshold, below_divisor,
            threshold, java_float_literal(rule.heal_per_target_above_fraction), heal_below,
            java_float_literal(rule.heal_cap_above_fraction), cap_below,
            excluded, blocked, helmet_boolean_tag, rule.particle_chance_denominator, particles
        ))
    }).collect::<Vec<_>>().join(",\n");
    let sets = plan.armor_sets.iter().filter_map(|set| {
        let ids = set.registry_names.iter().map(|id| item_location(id))
            .collect::<Vec<_>>().join(", ");
        (set.registry_names.len() == 4).then(|| format!(
            "        new SetRule(Set.of({ids}))"
        ))
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.HashSet;
import java.util.List;
import java.util.Set;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.tags.DamageTypeTags;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.projectile.Projectile;
import {package}.NeoForgeMod;
import {package}.entity.*;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.bus.api.EventPriority;
import net.neoforged.neoforge.event.entity.living.LivingIncomingDamageEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

/** Equipment mitigation and armor auras recovered from legacy source behavior. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class EquipmentDamageReduction {{
    private static final float PER_PIECE = {per_piece};
    private static final float NORMAL_SET_BONUS = {normal_bonus};
    private static final float ENHANCED_SET_BONUS = {enhanced_bonus};
    private static final float MINIMUM_MULTIPLIER = {minimum};
    private static final Set<ResourceLocation> ARMOR_PIECES = Set.of(
{pieces}
    );
    private static final Set<ResourceLocation> ENHANCED_PIECES = Set.of(
{enhanced_pieces}
    );
    private static final List<SetRule> ARMOR_SETS = List.of(
{sets}
    );
    private static final List<HeldRule> HELD_ITEM_RULES = List.of(
{held_rules}
    );
    private static final List<HeldRule> TRUE_HELD_ITEM_RULES = HELD_ITEM_RULES.stream()
        .filter(rule -> rule.trueDamageReduction() >= 0.0F).toList();
    private static final List<ReactionRule> HELD_ITEM_REACTIONS = List.of(
{reaction_rules}
    );
    private static final List<NullableProjectileRule> NULLABLE_PROJECTILE_REACTIONS = List.of(
{nullable_projectile_rules}
    );
    private static final List<BoundTargetRule> BOUND_TARGET_RESTRICTIONS = List.of(
{bound_target_rules}
    );
    private static final List<PairedRule> PAIRED_WEAPON_REACTIONS = List.of(
{paired_weapon_rules}
    );
    private static final List<AuraRule> ARMOR_AURAS = List.of(
{aura_rules}
    );

    private record SetRule(Set<ResourceLocation> pieces) {{}}
    private record HeldRule(ResourceLocation item, float healthThreshold, float aboveReduction, float belowReduction,
        float cooldownVisibleReduction, String chargeTag, int chargeMaximum, float chargePerMaxHealthPercent, int chargeAttackThreshold,
        int chargePlayerTargetDivisor, int chargeOtherTargetDivisor, int chargeMultiplierDivisor,
        float trueDamageReduction, List<String> damageTypeImmunities) {{}}
    private record ReactionRule(ResourceLocation item, float radius, float trueDamageRadius) {{}}
    private record PairedRule(ResourceLocation item, ResourceLocation pairedItem, String modeTag,
        int normalGuardMode, float normalGuardChance, boolean normalGuardHealsFull,
        int trueGuardMode, float trueGuardChance, boolean trueGuardRequiresAirborneAttacker) {{}}
    private record NullableProjectileRule(ResourceLocation item, ResourceLocation projectile,
        double radius, double velocityScale, double verticalVelocity, double angleStep,
        double maximumAngle, double spawnYOffset, String cooldownTag, long cooldownMillis) {{}}
    private record BoundTargetRule(ResourceLocation item, List<String> idTags,
        List<String> timestampTags, long windowMillis) {{}}
    private record AuraParticle(ResourceLocation particle, int count, double spreadX, double spreadY,
        double spreadZ, double targetHeightOffsetFraction, boolean ignoreRange) {{}}
    private record AuraRule(Set<ResourceLocation> pieces, int interval, double radiusX, double radiusY,
        double radiusZ, boolean playersOnly, int damageAbove, int damageBelow, float healthThreshold,
        float healPerTargetAbove, float healPerTargetBelow, float healCapAbove, float healCapBelow,
        List<String> excludedEntityClasses, List<ResourceLocation> blockedEffects,
        String helmetBooleanTag, int particleChanceDenominator, List<AuraParticle> particles) {{}}

    private EquipmentDamageReduction() {{}}

    /** Reject source-defined damage types before they enter the ordinary mitigation pipeline. */
    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void onIncomingDamage(LivingIncomingDamageEvent event) {{
        if (!(event.getEntity() instanceof Player player) || player.level().isClientSide) return;
        ResourceLocation damageType = event.getSource().typeHolder().unwrapKey()
            .map(key -> key.location()).orElse(null);
        if (damageType != null) {{
            for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
                if (held.isEmpty()) continue;
                ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
                for (HeldRule rule : HELD_ITEM_RULES) {{
                    if (heldId.equals(rule.item()) && rule.damageTypeImmunities().contains(damageType.toString())) {{
                        event.setCanceled(true);
                        return;
                    }}
                }}
            }}
        }}

        // External damage adapters may already have run the same source-backed
        // reducer before invoking hurt(); avoid applying the armor component twice.
        if (!player.getPersistentData().getBoolean("modport_armor_reduction_preapplied")
            && !ARMOR_PIECES.isEmpty() && !event.getSource().is(DamageTypeTags.BYPASSES_ARMOR)) {{
            float armorMultiplier = Math.max(armorPieceReductionMultiplier(player), MINIMUM_MULTIPLIER);
            if (armorMultiplier < 1.0F) {{
                event.setAmount(event.getAmount() * armorMultiplier);
            }}
        }}
    }}

    @SubscribeEvent
    public static void onPlayerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide() || ARMOR_AURAS.isEmpty()) return;
        for (AuraRule rule : ARMOR_AURAS) {{
            if (player.tickCount % rule.interval() != 0) continue;
            Set<ResourceLocation> worn = new HashSet<>();
            for (ItemStack stack : player.getArmorSlots()) {{
                if (!stack.isEmpty()) worn.add(BuiltInRegistries.ITEM.getKey(stack.getItem()));
            }}
            if (!worn.containsAll(rule.pieces()) || hasBlockedAuraEffect(player, rule)
                || !helmetSetBonusEnabled(player, rule)) continue;
            boolean below = rule.healthThreshold() >= 0.0F
                && player.getHealth() <= player.getMaxHealth() * rule.healthThreshold();
            int divisor = below && rule.damageBelow() > 0 ? rule.damageBelow() : rule.damageAbove();
            AABB bounds = player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ());
            List<? extends LivingEntity> targets = rule.playersOnly()
                ? player.level().getEntitiesOfClass(Player.class, bounds, target -> target != player)
                : player.level().getEntitiesOfClass(LivingEntity.class, bounds, target -> target != player);
            int drained = 0;
            for (LivingEntity target : targets) {{
                if (isExcludedAuraTarget(target, rule.excludedEntityClasses())) continue;
                drained++;
                CombatDamage.dealMaxHealthDamage(player, target, divisor, 1.0F);
                if (!rule.particles().isEmpty() && rule.particleChanceDenominator() > 0
                    && player.level() instanceof ServerLevel level
                    && level.random.nextInt(rule.particleChanceDenominator()) == 0) {{
                    emitAuraParticles(level, target, rule.particles());
                }}
            }}
            if (drained > 0) {{
                float perTarget = below && rule.healPerTargetBelow() >= 0.0F
                    ? rule.healPerTargetBelow() : rule.healPerTargetAbove();
                float cap = below && rule.healCapBelow() >= 0.0F
                    ? rule.healCapBelow() : rule.healCapAbove();
                player.heal(Math.min(drained * player.getMaxHealth() * perTarget,
                    player.getMaxHealth() * cap));
            }}
        }}
    }}

    private static boolean hasBlockedAuraEffect(Player player, AuraRule rule) {{
        if (rule.blockedEffects().isEmpty()) return false;
        for (var effect : player.getActiveEffects()) {{
            var id = effect.getEffect().unwrapKey().map(key -> key.location()).orElse(null);
            if (id != null && rule.blockedEffects().contains(id)) return true;
        }}
        return false;
    }}

    private static boolean helmetSetBonusEnabled(Player player, AuraRule rule) {{
        if (rule.helmetBooleanTag() == null) return true;
        ItemStack helmet = player.getItemBySlot(EquipmentSlot.HEAD);
        if (helmet.isEmpty()) return false;
        CompoundTag tag = helmet.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        return !tag.contains(rule.helmetBooleanTag()) || tag.getBoolean(rule.helmetBooleanTag());
    }}

    private static boolean isExcludedAuraTarget(LivingEntity target, List<String> excluded) {{
        if (excluded.isEmpty()) return false;
        for (Class<?> type = target.getClass(); type != null && type != Object.class; type = type.getSuperclass()) {{
            if (excluded.contains(type.getSimpleName())) return true;
        }}
        return false;
    }}

    private static void emitAuraParticles(ServerLevel level, LivingEntity target, List<AuraParticle> particles) {{
        for (AuraParticle particle : particles) {{
            var type = BuiltInRegistries.PARTICLE_TYPE.get(particle.particle());
            if (!(type instanceof SimpleParticleType simple)) continue;
            double y = target.getY() + target.getBbHeight() * particle.targetHeightOffsetFraction();
            double x = target.getX();
            double z = target.getZ();
            for (ServerPlayer recipient : level.players()) {{
                if (recipient.distanceToSqr(x, y, z) > 8100.0D) continue;
                level.sendParticles(recipient, simple, particle.ignoreRange(),
                    x, y, z, particle.count(),
                    particle.spreadX(), particle.spreadY(), particle.spreadZ(), 0.0D);
            }}
        }}
    }}

    @SubscribeEvent
    public static void onHeldChargeAttack(AttackEntityEvent event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        if (!(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack held = player.getMainHandItem();
        if (held.isEmpty()) return;
        ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
        if (heldId == null) return;
        for (HeldRule rule : HELD_ITEM_RULES) {{
            if (rule.chargeTag() == null || !heldId.equals(rule.item())) continue;
            CompoundTag customData = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            int charge = customData.getInt(rule.chargeTag());
            if (charge < rule.chargeAttackThreshold()) return;
            int divisor = target instanceof Player
                ? rule.chargePlayerTargetDivisor() : rule.chargeOtherTargetDivisor();
            if (divisor <= 0 || rule.chargeMultiplierDivisor() <= 0) return;
            float multiplier = (float)Math.floorDiv(charge, rule.chargeMultiplierDivisor());
            customData.putInt(rule.chargeTag(), 0);
            held.set(DataComponents.CUSTOM_DATA, CustomData.of(customData));
            CombatDamage.dealMaxHealthDamage(player, target, divisor, multiplier);
            return;
        }}
    }}

    /** Return the source-defined multiplier contributed by custom armor pieces and full sets. */
    private static float armorPieceReductionMultiplier(Player player) {{
        float multiplier = 1.0F;
        Set<ResourceLocation> worn = new HashSet<>();
        for (ItemStack stack : player.getArmorSlots()) {{
            if (stack.isEmpty()) continue;
            ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (ARMOR_PIECES.contains(id)) {{
                multiplier -= PER_PIECE;
                worn.add(id);
            }}
        }}

        boolean completeSet = ARMOR_SETS.stream().anyMatch(rule -> worn.containsAll(rule.pieces()));
        if (completeSet) {{
            boolean enhanced = worn.stream().anyMatch(ENHANCED_PIECES::contains);
            multiplier -= enhanced ? ENHANCED_SET_BONUS : NORMAL_SET_BONUS;
        }}
        return multiplier;
    }}

    public static float apply(LivingEntity target, float damage, DamageResult result) {{
        return apply(target, result == null ? null : result.getAttacker(), damage, result);
    }}

    public static float apply(LivingEntity target, Entity attacker, float damage, DamageResult result) {{
        if (!(target instanceof Player player) || damage <= 0.0F ||
            (ARMOR_PIECES.isEmpty() && HELD_ITEM_RULES.isEmpty()
                && HELD_ITEM_REACTIONS.isEmpty() && NULLABLE_PROJECTILE_REACTIONS.isEmpty()
                && BOUND_TARGET_RESTRICTIONS.isEmpty() && PAIRED_WEAPON_REACTIONS.isEmpty())) {{
            return damage;
        }}
        if (applyPairedNormalGuard(player, result)) return 0.0F;
        if (attacker != null && !BOUND_TARGET_RESTRICTIONS.isEmpty()) {{
            long now = System.currentTimeMillis();
            for (BoundTargetRule rule : BOUND_TARGET_RESTRICTIONS) {{
                for (ItemStack stack : player.getInventory().items) {{
                    if (stack.isEmpty()) continue;
                    ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
                    if (!rule.item().equals(id)) continue;
                    CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    int pairCount = Math.min(rule.idTags().size(), rule.timestampTags().size());
                    for (int pair = 0; pair < pairCount; pair++) {{
                        if (data.getInt(rule.idTags().get(pair)) == attacker.getId()
                            && now < data.getLong(rule.timestampTags().get(pair)) + rule.windowMillis()) {{
                            result.markInvalid();
                            return 0.0F;
                        }}
                    }}
                }}
            }}
        }}
        float multiplier = armorPieceReductionMultiplier(player);

        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (HeldRule rule : HELD_ITEM_RULES) {{
                if (!heldId.equals(rule.item())) continue;
                float reduction = rule.healthThreshold() < 0.0F
                    ? rule.aboveReduction()
                    : player.getHealth() > player.getMaxHealth() * rule.healthThreshold()
                        ? rule.aboveReduction() : rule.belowReduction();
                if (rule.cooldownVisibleReduction() >= 0.0F) {{
                    reduction = held.getItem().isBarVisible(held)
                        ? rule.cooldownVisibleReduction() : 0.0F;
                }}
                multiplier -= reduction;
                if (rule.chargeTag() != null && player.getMaxHealth() > 0.0F) {{
                    CompoundTag customData = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                    int gained = Math.max(0, Math.round(damage / player.getMaxHealth()
                        * rule.chargePerMaxHealthPercent()));
                    int updated = Math.min(rule.chargeMaximum(), customData.getInt(rule.chargeTag()) + gained);
                    customData.putInt(rule.chargeTag(), updated);
                    held.set(DataComponents.CUSTOM_DATA, CustomData.of(customData));
                }}
            }}
        }}

        multiplier = Math.max(multiplier, MINIMUM_MULTIPLIER);
        float adjusted = damage * multiplier;
        float reduced = damage - adjusted;
        if (reduced > 0.0F) result.addReduction(reduced);
        applyHeldItemReactions(player, damage, adjusted, false);
        return applyNullableProjectileReactions(player, adjusted, result);
    }}

    public static float applyTrueDamage(LivingEntity target, float damage, DamageResult result) {{
        if (!(target instanceof Player player) || damage <= 0.0F ||
            (TRUE_HELD_ITEM_RULES.isEmpty() && HELD_ITEM_REACTIONS.isEmpty()
                && NULLABLE_PROJECTILE_REACTIONS.isEmpty() && PAIRED_WEAPON_REACTIONS.isEmpty())) return damage;
        if (applyPairedNormalGuard(player, result) || applyPairedTrueGuard(player, result)) return 0.0F;
        float multiplier = 1.0F;
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (HeldRule rule : TRUE_HELD_ITEM_RULES) {{
                if (heldId.equals(rule.item())) multiplier -= rule.trueDamageReduction();
            }}
        }}
        multiplier = Math.max(Math.max(0.2F, MINIMUM_MULTIPLIER), multiplier);
        float adjusted = damage * multiplier;
        if (damage > adjusted) result.addReduction(damage - adjusted);
        applyHeldItemReactions(player, damage, adjusted, true);
        return applyNullableProjectileReactions(player, adjusted, result);
    }}

    private static int pairedOffhandMode(Player player, PairedRule rule) {{
        ItemStack offhand = player.getOffhandItem();
        ItemStack mainhand = player.getMainHandItem();
        if (offhand.isEmpty() || mainhand.isEmpty()) return Integer.MIN_VALUE;
        if (!rule.item().equals(BuiltInRegistries.ITEM.getKey(offhand.getItem()))
            || !rule.pairedItem().equals(BuiltInRegistries.ITEM.getKey(mainhand.getItem()))) return Integer.MIN_VALUE;
        CompoundTag tag = offhand.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        return tag.getInt(rule.modeTag());
    }}

    private static boolean applyPairedNormalGuard(Player player, DamageResult result) {{
        if (PAIRED_WEAPON_REACTIONS.isEmpty() || player.level().isClientSide) return false;
        for (PairedRule rule : PAIRED_WEAPON_REACTIONS) {{
            if (pairedOffhandMode(player, rule) != rule.normalGuardMode()) continue;
            if (player.getRandom().nextFloat() >= rule.normalGuardChance()) continue;
            if (rule.normalGuardHealsFull()) player.setHealth(player.getMaxHealth());
            result.markMissed();
            return true;
        }}
        return false;
    }}

    private static boolean applyPairedTrueGuard(Player player, DamageResult result) {{
        if (PAIRED_WEAPON_REACTIONS.isEmpty() || player.level().isClientSide) return false;
        Entity attacker = result.getAttacker();
        for (PairedRule rule : PAIRED_WEAPON_REACTIONS) {{
            if (pairedOffhandMode(player, rule) != rule.trueGuardMode()) continue;
            if (rule.trueGuardRequiresAirborneAttacker() && (attacker == null || attacker.onGround())) continue;
            if (player.getRandom().nextFloat() >= rule.trueGuardChance()) continue;
            result.markMissed();
            return true;
        }}
        return false;
    }}

    private static void applyHeldItemReactions(
        Player player, float originalDamage, float adjustedDamage, boolean trueDamage
    ) {{
        if (HELD_ITEM_REACTIONS.isEmpty() || player.level().isClientSide) return;
        float mitigatedDamage = originalDamage - adjustedDamage;
        if (mitigatedDamage <= 0.0F) return;
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (ReactionRule rule : HELD_ITEM_REACTIONS) {{
                if (!heldId.equals(rule.item())) continue;
                if (trueDamage && rule.trueDamageRadius() > 0.0F) {{
                    reflectMitigatedDamage(player, mitigatedDamage, rule.trueDamageRadius());
                }}
                // IMaxAttack.performTrueReduction invokes both trueNullableReaction
                // and nullableReaction for true damage; normal max-health damage
                // invokes nullableReaction only.
                if (rule.radius() > 0.0F) {{
                    reflectMitigatedDamage(player, mitigatedDamage, rule.radius());
                }}
            }}
        }}
    }}

    private static float applyNullableProjectileReactions(Player player, float damage, DamageResult result) {{
        if (NULLABLE_PROJECTILE_REACTIONS.isEmpty() || player.level().isClientSide()) return damage;
        long now = System.currentTimeMillis();
        for (ItemStack held : List.of(player.getMainHandItem(), player.getOffhandItem())) {{
            if (held.isEmpty()) continue;
            ResourceLocation heldId = BuiltInRegistries.ITEM.getKey(held.getItem());
            for (NullableProjectileRule rule : NULLABLE_PROJECTILE_REACTIONS) {{
                if (!rule.item().equals(heldId)) continue;
                CompoundTag data = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                long lastUse = data.getLong(rule.cooldownTag());
                if (lastUse > 0L && now - lastUse < rule.cooldownMillis()) continue;
                Entity created = BuiltInRegistries.ENTITY_TYPE.get(rule.projectile()).create(player.level());
                if (!(created instanceof Projectile projectile)) continue;
                projectile.setOwner(player);
                int spawned = 0;
                for (double angle = 0.0D; angle <= rule.maximumAngle() + 1.0E-8D; angle += rule.angleStep()) {{
                    Entity shotEntity = angle == 0.0D ? projectile
                        : BuiltInRegistries.ENTITY_TYPE.get(rule.projectile()).create(player.level());
                    if (!(shotEntity instanceof Projectile shot)) continue;
                    shot.setOwner(player);
                    shot.setPos(player.getX(), player.getY() + rule.spawnYOffset(), player.getZ());
                    shot.setDeltaMovement(
                        Math.cos(angle) * rule.radius() * rule.velocityScale(),
                        rule.verticalVelocity(),
                        Math.sin(angle) * rule.radius() * rule.velocityScale()
                    );
                    player.level().addFreshEntity(shot);
                    spawned++;
                }}
                if (spawned > 0) {{
                    data.putLong(rule.cooldownTag(), now);
                    held.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                    result.markMissed();
                    return 0.0F;
                }}
            }}
        }}
        return damage;
    }}

    private static void reflectMitigatedDamage(Player player, float mitigatedDamage, float radius) {{
        for (LivingEntity nearby : player.level().getEntitiesOfClass(
            LivingEntity.class, player.getBoundingBox().inflate(radius)
        )) {{
            if (nearby != player) {{
                CombatDamage.dealTrueDamage(player, nearby, mitigatedDamage);
            }}
        }}
    }}
}}
"#,
        per_piece=java_float_literal(plan.per_piece_reduction),
        normal_bonus=java_float_literal(plan.normal_set_bonus),
        enhanced_bonus=java_float_literal(plan.enhanced_set_bonus),
        minimum=java_float_literal(plan.minimum_multiplier),
        pieces=if pieces.is_empty() { "        // No source-backed custom armor pieces were identified.".to_owned() } else { pieces },
        enhanced_pieces=if enhanced_pieces.is_empty() { "        // No enhanced armor pieces were identified.".to_owned() } else { enhanced_pieces },
        sets=if sets.is_empty() { "        // No complete four-piece armor sets were identified.".to_owned() } else { sets },
        held_rules=if held_rules.is_empty() { "        // No source-backed held-item damage modifiers were identified.".to_owned() } else { held_rules },
        reaction_rules=if reaction_rules.is_empty() { "        // No source-backed held-item reactions were identified.".to_owned() } else { reaction_rules },
        nullable_projectile_rules=if nullable_projectile_rules.is_empty() {
            "        // No source-backed radial IMaxNullable projectile callbacks were identified.".to_owned()
        } else { nullable_projectile_rules },
        paired_weapon_rules=if paired_weapon_rules.is_empty() {
            "        // No source-backed paired offhand damage guards were identified.".to_owned()
        } else { paired_weapon_rules },
        bound_target_rules=if bound_target_rules.is_empty() { "        // No expiring held-item entity bindings were identified.".to_owned() } else { bound_target_rules },
        aura_rules=if aura_rules.is_empty() { "        // No generic armor-set aura hooks were recovered.".to_owned() } else { aura_rules },
    )
}
