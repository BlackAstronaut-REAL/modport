//! NeoForge 1.21.1 runtime for recovered right-click max-health ray abilities.

use crate::conversion::combat::plan::NativeRightClickMaxHealthRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

/// Generate the equipment multiplier used by custom max-health damage. Vanilla
/// damage remains governed by vanilla armor attributes and ordinary damage tags.
pub fn generate_right_click_max_health_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickMaxHealthRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let tag = rule.required_stack_boolean_tag.as_deref().unwrap_or("")
            .replace('"', "").replace('\\', "");
        let mode_value = rule.required_stack_boolean_value
            .map(|value| value.to_string()).unwrap_or_else(|| "null".to_owned());
        let condition = &rule.health_conditions;
        let nullable_float = |value: Option<f32>| value.map(java_float_literal)
            .unwrap_or_else(|| "null".to_owned());
        let name_prefix_group_tag = rule.name_prefix_group_tag.as_deref()
            .map(java_string_literal).unwrap_or_else(|| "\"\"".to_owned());
        let name_prefix_patterns = rule.name_prefix_patterns.iter()
            .map(|value| java_string_literal(value)).collect::<Vec<_>>().join(", ");
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), {}, {}, {}, {}, {}, {}, {}D, {}, \"{}\", {}, {}, {}D, {}, {}, {}, {}D, {}, {}, {}, {}, {}, {}, {}, List.of({}), {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.divisor, java_float_literal(rule.damage_multiplier),
            nullable_float(condition.attacker_health_min_fraction),
            nullable_float(condition.attacker_health_max_fraction),
            nullable_float(condition.target_health_min_fraction),
            nullable_float(condition.target_health_max_fraction),
            rule.range, rule.cooldown_ticks, tag, mode_value,
            rule.target_effect_count_multiplier, rule.chain_radius, rule.chain_extra_targets,
            rule.require_not_sneaking, rule.require_block_target, rule.area_radius,
            rule.target_effect.as_ref().map(|value| java_string_literal(value)).unwrap_or_else(|| "null".to_owned()),
            rule.effect_level_offset.unwrap_or(0),
            rule.effect_base_level.unwrap_or(1),
            rule.apply_target_effect_duration.unwrap_or(0),
            rule.apply_effect_level_from_multiplier,
            rule.require_bar_hidden,
            name_prefix_group_tag,
            name_prefix_patterns,
            rule.target_lives_to_remove.unwrap_or(0)
        )
    }).collect::<Vec<_>>().join(",\n");
    let multi_life_support = if rules.iter().any(|rule| {
        rule.target_lives_to_remove.is_some_and(|count| count > 0)
    }) {
        "if (selectionHit.didSuccessfulHit() && rule.targetLivesToRemove() > 0) { MultiLifeEvents.removeLives(target, rule.targetLivesToRemove()); }".to_owned()
    } else {
        String::new()
    };
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import {package}.combat.CombatDamage;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Registry-driven potion-scaled direct and chained ray attacks. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class RightClickMaxHealth {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, int divisor, float multiplier,
        Float attackerMin, Float attackerMax, Float targetMin, Float targetMax,
        double range, int cooldownTicks, String modeTag, Boolean modeValue,
        boolean effectCountMultiplier, double chainRadius, int chainExtraTargets,
        boolean requireNotSneaking, boolean requireBlockTarget, double areaRadius,
        String targetEffect, int effectLevelOffset, int effectBaseLevel,
        int applyTargetEffectDuration, boolean applyEffectLevelFromMultiplier,
        boolean requireBarHidden, String namePrefixGroupTag, List<String> namePrefixPatterns,
        int targetLivesToRemove) {{}}

    private RightClickMaxHealth() {{}}

    private static void renderTrace(Player player, Vec3 from, Vec3 to,
            net.minecraft.core.particles.ParticleOptions particle) {{
        if (!(player.level() instanceof net.minecraft.server.level.ServerLevel serverLevel)) return;
        Vec3 delta = to.subtract(from);
        int steps = Math.max(2, Math.min(160, (int)Math.ceil(delta.length() * 3.0D)));
        for (int step = 0; step <= steps; step++) {{
            Vec3 point = from.add(delta.scale(step / (double)steps));
            serverLevel.sendParticles(particle, point.x, point.y, point.z,
                1, 0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    private static boolean healthCondition(Rule rule, Player attacker, LivingEntity target) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F ? 0.0F : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F ? 0.0F : target.getHealth() / target.getMaxHealth();
        return (rule.attackerMin() == null || attackerRatio >= rule.attackerMin())
            && (rule.attackerMax() == null || attackerRatio <= rule.attackerMax())
            && (rule.targetMin() == null || targetRatio >= rule.targetMin())
            && (rule.targetMax() == null || targetRatio <= rule.targetMax());
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (event.isCanceled() || player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (player.isShiftKeyDown() && (rule.requireNotSneaking() || !rule.modeTag().isEmpty()
                || !rule.namePrefixGroupTag().isEmpty())) return;
            if (rule.modeValue() != null) {{
                CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (data.getBoolean(rule.modeTag()) != rule.modeValue()) return;
            }}
            if (rule.requireBarHidden() && (player.getCooldowns().isOnCooldown(stack.getItem())
                || stack.getItem().isBarVisible(stack))) return;
            if (rule.requireBlockTarget()) {{
                Vec3 blockStart = player.getEyePosition();
                Vec3 blockEnd = blockStart.add(player.getLookAngle().scale(rule.range()));
                BlockHitResult blockHit = player.level().clip(new ClipContext(
                    blockStart, blockEnd, ClipContext.Block.OUTLINE, ClipContext.Fluid.ANY, player
                ));
                if (blockHit.getType() != HitResult.Type.BLOCK) return;
                event.setCanceled(true);
                if (rule.cooldownTicks() > 0) {{
                    player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
                }}
                AABB area = new AABB(blockHit.getBlockPos()).inflate(rule.areaRadius());
                for (LivingEntity target : player.level().getEntitiesOfClass(
                    LivingEntity.class, area, candidate -> candidate != player
                )) {{
                    if (healthCondition(rule, player, target)) {{
                        CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier());
                    }}
                }}
                return;
            }}
            event.setCanceled(true);
            if (rule.cooldownTicks() > 0) {{
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}
            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB search = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(1.0D);
            LivingEntity first = null;
            double firstDistance = Double.MAX_VALUE;
            for (LivingEntity candidate : player.level().getEntitiesOfClass(
                LivingEntity.class, search, target -> target != player
            )) {{
                if (candidate.getBoundingBox().inflate(0.3D).clip(start, end).isEmpty()) continue;
                double distance = candidate.distanceToSqr(player);
                if (distance < firstDistance) {{
                    firstDistance = distance;
                    first = candidate;
                }}
            }}
            if (first == null) return;

            List<LivingEntity> targets = new ArrayList<>();
            targets.add(first);
            for (int step = 0; step < rule.chainExtraTargets(); step++) {{
                LivingEntity from = targets.get(targets.size() - 1);
                AABB chainBounds = from.getBoundingBox().inflate(rule.chainRadius());
                LivingEntity closest = null;
                double closestDistance = Double.MAX_VALUE;
                for (LivingEntity candidate : player.level().getEntitiesOfClass(
                    LivingEntity.class, chainBounds,
                    target -> target != player && !targets.contains(target)
                )) {{
                    double distance = candidate.distanceToSqr(from);
                    if (distance < closestDistance) {{
                        closestDistance = distance;
                        closest = candidate;
                    }}
                }}
                if (closest == null) break;
                targets.add(closest);
            }}

            renderTrace(player, start, first.getEyePosition(), net.minecraft.core.particles.ParticleTypes.SMOKE);
            for (int link = 1; link < targets.size(); link++) {{
                renderTrace(player, targets.get(link - 1).getEyePosition(),
                    targets.get(link).getEyePosition(), net.minecraft.core.particles.ParticleTypes.CRIT);
            }}
            for (LivingEntity target : targets) {{
                if (!healthCondition(rule, player, target)) continue;
                if (!rule.namePrefixGroupTag().isEmpty()) {{
                    CompoundTag selectionData = stack.getOrDefault(
                        DataComponents.CUSTOM_DATA, CustomData.EMPTY
                    ).copyTag();
                    int selectedGroup = selectionData.contains(rule.namePrefixGroupTag())
                        ? selectionData.getInt(rule.namePrefixGroupTag()) : 0;
                    String targetName = target.getName().getString().toLowerCase(Locale.ROOT);
                    if (selectedGroup < 0 || selectedGroup >= rule.namePrefixPatterns().size()
                        || targetName.isEmpty()
                        || !targetName.substring(0, 1).matches(rule.namePrefixPatterns().get(selectedGroup))) continue;
                    DamageResult selectionHit = CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier());
                    {multi_life_support}
                    continue;
                }}
                if (rule.targetEffect() != null) {{
                    var effectHolder = net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.getHolder(
                        net.minecraft.resources.ResourceLocation.parse(rule.targetEffect())
                    );
                    if (effectHolder.isEmpty()) continue;
                    var activeEffect = target.getEffect(effectHolder.get());
                    float multiplier = activeEffect == null
                        ? rule.effectBaseLevel()
                        : activeEffect.getAmplifier() + rule.effectLevelOffset();
                    var damageResult = CombatDamage.dealMaxHealthDamage(
                        player, target, rule.divisor(), multiplier
                    );
                    if (damageResult.didSuccessfulHit()
                        && rule.applyTargetEffectDuration() > 0
                        && rule.applyEffectLevelFromMultiplier()) {{
                        target.addEffect(new net.minecraft.world.effect.MobEffectInstance(
                            effectHolder.get(), rule.applyTargetEffectDuration(),
                            Math.max(0, Math.round(multiplier))
                        ));
                    }}
                    continue;
                }}
                int effectCount = target.getActiveEffects().size();
                if (effectCount <= 0) continue;
                float multiplier = rule.effectCountMultiplier()
                    ? effectCount * rule.multiplier() : rule.multiplier();
                CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), multiplier);
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed potion-scaled ray attacks were identified.".to_owned()
        } else {
            entries
        },
        multi_life_support=multi_life_support
    )
}
