//! NeoForge 1.21.1 runtime for melee weapon potion effects.

use crate::conversion::combat::plan::NativeMeleePotionEffectRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

pub fn generate_melee_potion_effects_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMeleePotionEffectRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let (namespace, path) = rule.effect_registry_name.split_once(':')
            .unwrap_or((mod_id, rule.effect_registry_name.as_str()));
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_string_literal(namespace),
            java_string_literal(path),
            rule.duration_ticks,
            rule.amplifier,
            rule.consumes_effect,
            rule.true_damage_per_effect_level.map(java_float_literal).unwrap_or_else(|| "null".to_owned())
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;

/** Potion side effects recovered from registered legacy melee hit hooks. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MeleePotionEffects {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, ResourceLocation effect,
        int durationTicks, int amplifier, boolean consumesEffect,
        Float trueDamagePerEffectLevel) {{}}

    private MeleePotionEffects() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onLivingDamage(LivingDamageEvent.Post event) {{
        if (event.getNewDamage() <= 0.0F) return;
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player attacker) || event.getSource().getDirectEntity() != attacker) return;
        Rule rule = matchingRule(attacker.getMainHandItem());
        if (rule == null) return;
        Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(rule.effect()).orElse(null);
        if (effect != null) {{
            if (rule.consumesEffect()) {{
                MobEffectInstance active = target.getEffect(effect);
                if (active == null || rule.trueDamagePerEffectLevel() == null) return;
                target.removeEffect(effect);
                CombatDamage.dealTrueDamage(attacker, target,
                    target.getMaxHealth() * rule.trueDamagePerEffectLevel() * (active.getAmplifier() + 1));
            }} else {{
                target.addEffect(new MobEffectInstance(effect, rule.durationTicks(), rule.amplifier()));
            }}
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No directly-applied melee potion effects were identified.".to_owned()
        } else { entries }
    )
}



fn native_combat_item_field_name(value: &str) -> String {
    let registry_path = value.rsplit(':').next().unwrap_or(value);
    let mut name = String::new();
    let mut word_start = true;
    for ch in registry_path.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && !name.is_empty() {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        name.insert_str(0, "N_");
    }
    format!("ITEM_{name}")
}
