//! NeoForge 1.21.1 melee max-health and health-exchange item ability runtime.

use crate::conversion::combat::plan::NativeMaxHealthAttackItemRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{
    java_float_literal, java_string_literal,
};

/// Emit item hit-hook behavior that is discovered from source/bytecode rather than
/// special-casing a weapon name. This covers percentage-health exchange, potion-scaled
/// melee damage, conditional hit effects, and source-derived post-hit effects.
pub fn generate_melee_max_health_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMaxHealthAttackItemRule],
) -> String {
    let entries = rules.iter().filter(|rule| rule.health_exchange || rule.divisor > 0).map(|rule| {
        let tag = rule.required_stack_boolean_tag.as_deref().unwrap_or("")
            .replace('"', "").replace('\\', "");
        let effects = rule.post_hit_effects.iter().map(|effect| {
            let (namespace, path) = effect.effect_registry_name.split_once(':')
                .unwrap_or(("minecraft", effect.effect_registry_name.as_str()));
            let maximum = effect.maximum_amplifier
                .map(|value| value.min(i32::MAX as u32).to_string())
                .unwrap_or_else(|| "2147483647".to_owned());
            format!(
                "new PostEffect(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {})",
                java_string_literal(namespace), java_string_literal(path),
                effect.duration_ticks, effect.increment_existing, maximum
            )
        }).collect::<Vec<_>>().join(", ");
        let condition = &rule.health_conditions;
        let nullable_float = |value: Option<f32>| value.map(java_float_literal)
            .unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}F, {}, {}, {}, {}, {}, {}, {}, {}, {}, List.of({}), {}, {}L, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            rule.divisor,
            java_float_literal(rule.multiplier).trim_end_matches('F'),
            rule.health_exchange,
            rule.health_exchange_target_players_only,
            java_string_literal(&tag),
            rule.target_effect_count_multiplier,
            nullable_float(condition.attacker_health_min_fraction),
            nullable_float(condition.attacker_health_max_fraction),
            nullable_float(condition.target_health_min_fraction),
            nullable_float(condition.target_health_max_fraction),
            rule.lifesteal_on_hit,
            effects,
            rule.cooldown_true_damage.as_ref()
                .map(|branch| java_string_literal(&branch.last_use_tag))
                .unwrap_or_else(|| java_string_literal("")),
            rule.cooldown_true_damage.as_ref().map(|branch| branch.window_millis).unwrap_or(0),
            rule.cooldown_true_damage.as_ref().map(|branch| java_float_literal(branch.multiplier))
                .unwrap_or_else(|| "0.0F".to_owned())
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;

/** Generic item hit abilities recovered from legacy item source. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class MeleeMaxHealthAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record PostEffect(ResourceLocation effect, int durationTicks,
        boolean incrementExisting, int maximumAmplifier) {{}}
    private record Rule(ResourceLocation item, int divisor, float multiplier,
        boolean healthExchange, boolean exchangePlayersOnly, String requiredStackBooleanTag,
        boolean targetEffectCountMultiplier, Float attackerMin, Float attackerMax,
        Float targetMin, Float targetMax, boolean lifestealOnHit,
        List<PostEffect> postHitEffects, String cooldownTrueDamageLastUseTag,
        long cooldownTrueDamageWindowMillis, float cooldownTrueDamageMultiplier) {{}}

    private MeleeMaxHealthAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    private static boolean passesHealthConditions(Rule rule, Player attacker, LivingEntity target) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F
            ? 0.0F : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F
            ? 0.0F : target.getHealth() / target.getMaxHealth();
        return (rule.attackerMin() == null || attackerRatio >= rule.attackerMin())
            && (rule.attackerMax() == null || attackerRatio <= rule.attackerMax())
            && (rule.targetMin() == null || targetRatio >= rule.targetMin())
            && (rule.targetMax() == null || targetRatio <= rule.targetMax());
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        Player attacker = event.getEntity();
        if (attacker.level().isClientSide() || !(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack stack = attacker.getMainHandItem();
        Rule rule = matchingRule(stack);
        if (rule == null) return;

        if (!rule.requiredStackBooleanTag().isEmpty()) {{
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!data.getBoolean(rule.requiredStackBooleanTag())) return;
        }}
        if (!passesHealthConditions(rule, attacker, target)) return;

        if (rule.cooldownTrueDamageWindowMillis() > 0L) {{
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            long lastUse = data.getLong(rule.cooldownTrueDamageLastUseTag());
            long elapsedSinceUse = System.currentTimeMillis() - lastUse;
            if (lastUse > 0L && elapsedSinceUse >= 0L
                && elapsedSinceUse <= rule.cooldownTrueDamageWindowMillis()) {{
                CombatDamage.dealTrueDamage(attacker, target,
                    target.getMaxHealth() * rule.cooldownTrueDamageMultiplier());
                return;
            }}
        }}

        if (rule.healthExchange()) {{
            if (rule.exchangePlayersOnly() && !(target instanceof Player)) return;
            if (attacker.getMaxHealth() <= 0.0F || target.getMaxHealth() <= 0.0F) return;
            int attackerPercent = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F);
            int targetPercent = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F);
            target.setHealth(target.getMaxHealth() * attackerPercent / 100.0F);
            attacker.setHealth(attacker.getMaxHealth() * targetPercent / 100.0F);
            return;
        }}

        if (rule.divisor() <= 0) return;
        float multiplier = rule.multiplier();
        if (rule.targetEffectCountMultiplier()) {{
            int effectCount = target.getActiveEffects().size();
            if (effectCount <= 0) return;
            multiplier *= effectCount;
        }}
        DamageResult result = CombatDamage.dealMaxHealthDamage(
            attacker, target, rule.divisor(), multiplier
        );
        if (!result.didSuccessfulHit()) return;
        if (rule.lifestealOnHit()) attacker.heal(result.getDamageDealt());
        for (PostEffect post : rule.postHitEffects()) {{
            Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(post.effect()).orElse(null);
            if (effect == null) continue;
            MobEffectInstance existing = target.getEffect(effect);
            int amplifier = 0;
            int duration = post.durationTicks();
            if (post.incrementExisting() && existing != null) {{
                amplifier = Math.min(post.maximumAmplifier(), existing.getAmplifier() + 1);
                duration = Math.max(duration, existing.getDuration());
            }}
            target.addEffect(new MobEffectInstance(effect, duration, amplifier));
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed melee max-health or health-exchange weapons were identified.".to_owned()
        } else { entries }
    )
}
