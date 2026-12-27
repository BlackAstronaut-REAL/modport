//! NeoForge 1.21.1 registration of source-recovered biome damage policies.

use crate::conversion::combat::plan::{NativeBiomeDamageClassPlan, NativePotionDamageRule};
use crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal;

pub fn generate_damage_policy_bootstrap_java(
    package: &str,
    mod_id: &str,
    plans: &[NativeBiomeDamageClassPlan],
) -> String {
    let mut java = format!(r#"package {package}.combat;

import java.util.Set;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.level.biome.Biome;

/** Registers source-recovered damage-class restrictions for target biomes. */
public final class DamagePolicyBootstrap {{
    private DamagePolicyBootstrap() {{}}

    public static void register() {{
"#);
    for plan in plans {
        let values = plan.allowed_classes.iter()
            .map(|value| format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")))
            .collect::<Vec<_>>().join(", ");
        java.push_str(&format!(r#"        DamagePolicyRegistry.registerBiomeDamageClasses(
            ResourceKey.create(Registries.BIOME, ResourceLocation.fromNamespaceAndPath("{mod_id}", "{biome}")),
            Set.of({values})
        );
"#, biome=plan.biome_slug, values=values));
    }
    java.push_str("    }\n}\n");
    java
}


pub fn generate_damage_policy_registry_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePotionDamageRule],
) -> String {
    let effect_registrations = rules.iter().map(|rule| {
        let method = if rule.applies_to_attacker {
            "registerAttackerEffectPolicy"
        } else {
            "registerTargetEffectPolicy"
        };
        let path = rule.effect_registry_name.replace('"', "").replace('\\', "");
        let key = format!(
            "ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"
        );
        let channel = match rule.damage_channel.as_str() {
            "potion_damage" => "potion_damage",
            "true_damage" => "true_damage",
            _ => "max_health_damage",
        };
        let channel_guard = format!(
            "            if (!\"{channel}\".equals(context.damageType())) return DamageDecision.allow(context.amount());\n"
        );
        if let Some(base_chance) = rule.random_block_chance {
            let per_level = rule.random_block_per_level.unwrap_or(0.0);
            let chance = format!(
                "Math.min(100.0F, {} + {} * effect.getAmplifier())",
                java_float_literal(base_chance),
                java_float_literal(per_level)
            );
            let required_effect = rule.required_attacker_effect.as_ref().map(|required| {
                let required = required.replace('"', "").replace('\\', "");
                format!(
                    "            var prerequisite = BuiltInRegistries.MOB_EFFECT.getHolder(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{required}\"));\n            if (!(context.attacker() instanceof LivingEntity livingAttacker) || prerequisite.isEmpty() || !livingAttacker.hasEffect(prerequisite.get())) return DamageDecision.allow(context.amount());\n"
                )
            }).unwrap_or_default();
            let required_class = rule.required_damage_class.as_ref().map(|required| {
                format!(
                    "            if (context.classifications().contains(\"{}\")) return DamageDecision.allow(context.amount());\n",
                    required.replace('"', "").replace('\\', "")
                )
            }).unwrap_or_default();
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}{required_class}{required_effect}            float chance = {chance};\n            if (context.target().getRandom().nextFloat() * 100.0F < chance) return DamageDecision.deny(\"randomly blocked by recovered effect policy\");\n            return DamageDecision.allow(context.amount());\n        }});"
            )
        } else if rule.lethal_guard {
            let multiplier = java_float_literal(rule.base_multiplier);
            let duration = rule.lethal_guard_duration_ticks.unwrap_or(72_000);
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}            LivingEntity target = context.target();\n            if (context.amount() * {multiplier} > target.getHealth() && effect.getAmplifier() > 0) {{\n                target.setHealth(target.getMaxHealth());\n                target.removeEffect(effect.getEffect());\n                target.addEffect(new MobEffectInstance(effect.getEffect(), {duration}, effect.getAmplifier() - 1));\n                return DamageDecision.deny(\"lethal hit absorbed by recovered effect charge\");\n            }}\n            return DamageDecision.scale(context, {multiplier});\n        }});"
            )
        } else if rule.deny_damage {
            let consume = if rule.consume_effect {
                if rule.applies_to_attacker {
                    "            if (context.attacker() instanceof LivingEntity living) living.removeEffect(effect.getEffect());\n"
                } else {
                    "            context.target().removeEffect(effect.getEffect());\n"
                }
            } else { "" };
            let required_class = rule.required_damage_class.as_ref().map(|required| {
                format!(
                    "            if (context.classifications().contains(\"{}\")) return DamageDecision.allow(context.amount());\n",
                    required.replace('"', "").replace('\\', "")
                )
            }).unwrap_or_default();
            let secondary = match (rule.secondary_true_damage_base, rule.secondary_true_damage_per_level) {
                (Some(base), Some(per_level)) => format!(
                    "            float secondaryMultiplier = {} + {} * effect.getAmplifier();\n            CombatDamage.dealTrueDamage(context.attacker(), context.target(), context.amount() * secondaryMultiplier);",
                    java_float_literal(base),
                    java_float_literal(per_level)
                ),
                _ => String::new(),
            };
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}{required_class}{consume}{secondary}\n            return DamageDecision.deny(\"blocked by recovered effect policy\");\n        }});"
            )
        } else {
            let level_operator = if rule.per_level_multiplier < 0.0 { "-" } else { "+" };
            let expression = format!(
                "{} {} {} * (effect.getAmplifier() + {})",
                java_float_literal(rule.base_multiplier),
                level_operator,
                java_float_literal(rule.per_level_multiplier.abs()),
                java_float_literal(rule.effect_level_offset)
            );
            let expression = rule.minimum_multiplier
                .map(|minimum| format!("Math.max({}, {})", java_float_literal(minimum), expression))
                .unwrap_or(expression);
            let decision = if rule.absolute_amount {
                format!("DamageDecision.replace(context, {expression})")
            } else {
                format!("DamageDecision.scale(context, {expression})")
            };
            format!(
                "        {method}({key}, (context, effect) -> {{\n{channel_guard}            return {decision};\n        }});"
            )
        }
    }).collect::<Vec<_>>().join("\n");

    format!(r#"package {package}.combat;

import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.LinkedHashSet;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;

/** Runtime policies for conditional targets and biome damage-class allowlists. */
public final class DamagePolicyRegistry {{
    public record DamageContext(
        LivingEntity target, Entity attacker, String damageType, Set<String> classifications, float amount
    ) {{}}

    public record DamageDecision(
        boolean allowed, float amount, String reason, float reductionAmount, float amplificationAmount
    ) {{
        public static DamageDecision allow(float amount) {{
            return new DamageDecision(amount > 0.0F, Math.max(0.0F, amount), "", 0.0F, 0.0F);
        }}
        public static DamageDecision deny(String reason) {{
            return new DamageDecision(false, 0.0F, reason == null ? "blocked by policy" : reason, 0.0F, 0.0F);
        }}
        /** Scale the amount while recording how much was reduced or amplified. */
        public static DamageDecision scale(DamageContext context, float multiplier) {{
            if (context == null || !Float.isFinite(multiplier) || multiplier < 0.0F) {{
                return deny("invalid damage multiplier");
            }}
            float before = Math.max(0.0F, context.amount());
            float after = Math.max(0.0F, before * multiplier);
            return new DamageDecision(after > 0.0F, after, after > 0.0F ? "" : "damage reduced to zero",
                Math.max(0.0F, before - after), Math.max(0.0F, after - before));
        }}
        /** Replace the input with an absolute amount computed from the active effect. */
        public static DamageDecision replace(DamageContext context, float amount) {{
            if (context == null || !Float.isFinite(amount)) return deny("invalid replacement damage");
            float before = Math.max(0.0F, context.amount());
            float after = Math.max(0.0F, amount);
            return new DamageDecision(after > 0.0F, after, after > 0.0F ? "" : "damage replaced with zero",
                Math.max(0.0F, before - after), Math.max(0.0F, after - before));
        }}
    }}

    @FunctionalInterface
    public interface DamagePolicy {{
        DamageDecision evaluate(DamageContext context);
    }}

    @FunctionalInterface
    public interface EffectDamagePolicy {{
        DamageDecision evaluate(DamageContext context, MobEffectInstance effect);
    }}

    private static final List<DamagePolicy> GLOBAL_POLICIES = new CopyOnWriteArrayList<>();
    private static final Map<String, List<DamagePolicy>> DAMAGE_TYPE_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<DamagePolicy>> ATTACKER_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<EffectDamagePolicy>> ATTACKER_EFFECT_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<DamagePolicy>> ENTITY_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceLocation, List<EffectDamagePolicy>> TARGET_EFFECT_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, Set<String>> BIOME_ALLOWLISTS = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, List<DamagePolicy>> ATTACKER_BIOME_POLICIES = new ConcurrentHashMap<>();
    private static final Map<ResourceKey<Biome>, List<DamagePolicy>> BIOME_POLICIES = new ConcurrentHashMap<>();

    private DamagePolicyRegistry() {{}}

    static {{
        registerRecoveredEffectPolicies();
    }}

    private static void registerRecoveredEffectPolicies() {{
{effect_registrations}
    }}

    /** Apply a modifier or validation rule to every custom damage application. */
    public static void registerGlobalPolicy(DamagePolicy policy) {{
        GLOBAL_POLICIES.add(policy);
    }}

    /** Apply a modifier or validation rule only to the named damage type. */
    public static void registerDamageTypePolicy(String damageType, DamagePolicy policy) {{
        DAMAGE_TYPE_POLICIES.computeIfAbsent(damageType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Apply rules based on the attacking entity (equipment, effects or source state). */
    public static void registerAttackerPolicy(ResourceLocation entityType, DamagePolicy policy) {{
        ATTACKER_POLICIES.computeIfAbsent(entityType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Register a modifier that runs for each active effect on a living attacker. */
    public static void registerAttackerEffectPolicy(ResourceLocation effectId, EffectDamagePolicy policy) {{
        ATTACKER_EFFECT_POLICIES.computeIfAbsent(effectId, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Apply rules based on the entity receiving damage. */
    public static void registerEntityPolicy(ResourceLocation entityType, DamagePolicy policy) {{
        ENTITY_POLICIES.computeIfAbsent(entityType, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    /** Register a modifier that runs for each active effect on the target. */
    public static void registerTargetEffectPolicy(ResourceLocation effectId, EffectDamagePolicy policy) {{
        TARGET_EFFECT_POLICIES.computeIfAbsent(effectId, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerAttackerBiomePolicy(ResourceKey<Biome> biome, DamagePolicy policy) {{
        ATTACKER_BIOME_POLICIES.computeIfAbsent(biome, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerBiomePolicy(ResourceKey<Biome> biome, DamagePolicy policy) {{
        BIOME_POLICIES.computeIfAbsent(biome, ignored -> new CopyOnWriteArrayList<>()).add(policy);
    }}

    public static void registerBiomeDamageClasses(ResourceKey<Biome> biome, Collection<String> allowedClasses) {{
        BIOME_ALLOWLISTS.put(biome, Set.copyOf(allowedClasses));
    }}

    public static boolean isBiomeDamageAllowed(Level level, BlockPos position, Collection<String> classifications) {{
        if (level == null || position == null) return true;
        ResourceKey<Biome> biomeKey = level.getBiome(position).unwrapKey().orElse(null);
        if (biomeKey == null) return true;
        Set<String> allowed = BIOME_ALLOWLISTS.get(biomeKey);
        if (allowed == null) return true;
        Set<String> classificationSet = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        return !Collections.disjoint(allowed, classificationSet);
    }}

    public static DamageDecision evaluate(
        LivingEntity target, Entity attacker, String damageType,
        Collection<String> classifications, float intendedDamage
    ) {{
        if (target == null) return DamageDecision.deny("missing damage target");
        Set<String> classificationSet = classifications == null
            ? Set.of() : new LinkedHashSet<>(classifications);
        Set<String> kinds = new LinkedHashSet<>(classificationSet);
        if (damageType != null && !damageType.isBlank()) kinds.add(damageType);

        ResourceKey<Biome> biomeKey = target.level().getBiome(target.blockPosition()).unwrapKey().orElse(null);
        if (biomeKey != null) {{
            Set<String> allowed = BIOME_ALLOWLISTS.get(biomeKey);
            if (allowed != null && Collections.disjoint(allowed, classificationSet)) {{
                return DamageDecision.deny("damage class is not allowed in this biome");
            }}
        }}

        DamageContext context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), intendedDamage);
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        DamageDecision decision = apply(GLOBAL_POLICIES, context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        totalReduction += decision.reductionAmount();
        totalAmplification += decision.amplificationAmount();
        context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

        if (damageType != null) {{
            decision = apply(DAMAGE_TYPE_POLICIES.get(damageType), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
        }}

        if (attacker != null) {{
            ResourceKey<Biome> originBiome = attacker.level()
                .getBiome(attacker.blockPosition()).unwrapKey().orElse(null);
            if (originBiome != null) {{
                decision = apply(ATTACKER_BIOME_POLICIES.get(originBiome), context);
                if (!decision.allowed()) return decision;
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
            }}
            ResourceLocation attackerId = BuiltInRegistries.ENTITY_TYPE.getKey(attacker.getType());
            decision = apply(ATTACKER_POLICIES.get(attackerId), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

            if (attacker instanceof LivingEntity livingAttacker && !"true_damage".equals(damageType)) {{
                decision = applyEffectPolicies(ATTACKER_EFFECT_POLICIES, livingAttacker, context);
                if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
            }}
        }}

        if (biomeKey != null) {{
            decision = apply(BIOME_POLICIES.get(biomeKey), context);
            if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());
        }}

        ResourceLocation entityId = BuiltInRegistries.ENTITY_TYPE.getKey(target.getType());
        decision = apply(ENTITY_POLICIES.get(entityId), context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        totalReduction += decision.reductionAmount();
        totalAmplification += decision.amplificationAmount();
        context = new DamageContext(target, attacker, damageType, Set.copyOf(kinds), decision.amount());

        decision = applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
        if (!decision.allowed()) return withTotals(decision, totalReduction, totalAmplification);
        return new DamageDecision(true, decision.amount(), "",
            totalReduction + decision.reductionAmount(), totalAmplification + decision.amplificationAmount());
    }}

    private static DamageDecision applyEffectPolicies(
        Map<ResourceLocation, List<EffectDamagePolicy>> effectPolicies,
        LivingEntity entity, DamageContext context
    ) {{
        float amount = context.amount();
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        boolean allowed = true;
        String reason = "";
        // Snapshot because a recovered policy can consume its own active effect.
        for (MobEffectInstance instance : List.copyOf(entity.getActiveEffects())) {{
            ResourceLocation effectId = instance.getEffect().unwrapKey()
                .map(ResourceKey::location).orElse(null);
            if (effectId == null) continue;
            List<EffectDamagePolicy> policies = effectPolicies.get(effectId);
            if (policies == null) continue;
            for (EffectDamagePolicy policy : policies) {{
                DamageDecision decision = policy.evaluate(new DamageContext(
                    context.target(), context.attacker(), context.damageType(), context.classifications(), amount
                ), instance);
                if (decision == null) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = "effect damage policy returned no decision";
                    continue;
                }}
                totalReduction += decision.reductionAmount();
                totalAmplification += decision.amplificationAmount();
                if (!decision.allowed()) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = decision.reason();
                    amount = Math.max(0.0F, decision.amount());
                    break;
                }}
                amount = Math.max(0.0F, decision.amount());
                if (amount <= 0.0F) {{
                    allowed = false;
                    if (reason.isEmpty()) reason = "damage reduced to zero by effect policy";
                    break;
                }}
            }}
        }}
        return new DamageDecision(allowed, amount, reason, totalReduction, totalAmplification);
    }}

    /** Potion-specific effect policies are evaluated before the true-damage pipeline. */
    public static DamageDecision evaluatePotionEffects(
        LivingEntity target, Entity attacker, Collection<String> classifications, float amount
    ) {{
        if (target == null) return DamageDecision.deny("missing target");
        Set<String> kinds = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        DamageContext context = new DamageContext(target, attacker, "potion_damage", Set.copyOf(kinds), amount);
        return applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
    }}

    /** Target effects run before attacker effects for max-health damage. */
    public static DamageDecision evaluateMaxHealthEffects(
        LivingEntity target, Entity attacker, Collection<String> classifications, float amount
    ) {{
        if (target == null) return DamageDecision.deny("missing target");
        Set<String> kinds = classifications == null ? Set.of() : new LinkedHashSet<>(classifications);
        DamageContext context = new DamageContext(target, attacker, "max_health_damage", Set.copyOf(kinds), amount);
        float reductions = 0.0F;
        float amplifications = 0.0F;

        DamageDecision targetDecision = applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context);
        reductions += targetDecision.reductionAmount();
        amplifications += targetDecision.amplificationAmount();
        float currentAmount = targetDecision.amount();
        boolean allowed = targetDecision.allowed();
        String reason = targetDecision.reason();
        context = new DamageContext(target, attacker, "max_health_damage", Set.copyOf(kinds), currentAmount);

        if (attacker instanceof LivingEntity livingAttacker) {{
            DamageDecision attackerDecision = applyEffectPolicies(ATTACKER_EFFECT_POLICIES, livingAttacker, context);
            reductions += attackerDecision.reductionAmount();
            amplifications += attackerDecision.amplificationAmount();
            if (!attackerDecision.allowed()) {{
                allowed = false;
                if (reason == null || reason.isEmpty()) reason = attackerDecision.reason();
            }}
            currentAmount = attackerDecision.amount();
        }}
        return new DamageDecision(allowed, currentAmount, reason == null ? "" : reason, reductions, amplifications);
    }}

    private static DamageDecision withTotals(
        DamageDecision decision, float reduction, float amplification
    ) {{
        return new DamageDecision(
            false, decision.amount(), decision.reason(),
            reduction + decision.reductionAmount(), amplification + decision.amplificationAmount()
        );
    }}

    private static DamageDecision apply(List<DamagePolicy> policies, DamageContext context) {{
        float amount = context.amount();
        float totalReduction = 0.0F;
        float totalAmplification = 0.0F;
        if (policies == null) return DamageDecision.allow(amount);
        for (DamagePolicy policy : policies) {{
            DamageDecision decision = policy.evaluate(new DamageContext(
                context.target(), context.attacker(), context.damageType(), context.classifications(), amount
            ));
            if (decision == null) {{
                return new DamageDecision(false, 0.0F, "damage policy returned no decision", totalReduction, totalAmplification);
            }}
            totalReduction += decision.reductionAmount();
            totalAmplification += decision.amplificationAmount();
            if (!decision.allowed()) {{
                return new DamageDecision(false, decision.amount(), decision.reason(), totalReduction, totalAmplification);
            }}
            amount = decision.amount();
            if (amount <= 0.0F) {{
                return new DamageDecision(false, 0.0F, "damage reduced to zero by policy", totalReduction, totalAmplification);
            }}
        }}
        return new DamageDecision(true, amount, "", totalReduction, totalAmplification);
    }}
}}
"#, effect_registrations=effect_registrations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_empty_damage_policy_registry_runtime() {
        let java = generate_damage_policy_registry_java("com.example.ported", "ported", &[]);
        assert!(java.contains("public final class DamagePolicyRegistry"));
        assert!(java.contains("registerGlobalPolicy"));
        assert!(java.contains("registerAttackerEffectPolicy"));
        assert!(java.contains("registerBiomeDamageClasses"));
        assert!(java.contains("DamageDecision scale(DamageContext context, float multiplier)"));
    }

    #[test]
    fn generates_biome_damage_policy_bootstrap_from_recovered_allowlists() {
        let plans = vec![NativeBiomeDamageClassPlan {
            biome_slug: "coastal_wastes".to_owned(),
            source_class: "AquaticBiome".to_owned(),
            allowed_classes: vec!["Aquatic".to_owned(), "Water".to_owned()],
        }];
        let java = generate_damage_policy_bootstrap_java("com.example.ported", "ported", &plans);
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"coastal_wastes\")"));
        assert!(java.contains("Set.of(\"Aquatic\", \"Water\")"));
    }
}

