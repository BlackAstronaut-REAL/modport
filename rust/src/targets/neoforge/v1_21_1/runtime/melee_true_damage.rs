//! NeoForge 1.21.1 runtime for source-recovered melee true-damage abilities.

use crate::conversion::combat::plan::NativeMeleeTrueDamageRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{java_float_literal, java_string_literal};

pub fn generate_melee_true_damage_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMeleeTrueDamageRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let classes = rule.damage_classes.iter().map(|value| java_string_literal(value))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}F, List.of({}), {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_float_literal(rule.max_health_multiplier).trim_end_matches('F'),
            classes,
            rule.lifesteal_on_hit,
            rule.cleanse_negative_effects_on_kill,
            rule.reduce_negative_effect_amplifiers,
            rule.heal_to_full_on_kill
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;

/** Source-recovered true-damage, lifesteal, and kill-reward melee effects. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MeleeTrueDamageAbility {{
    private static final String ACTIVE_KEY = "modport_melee_true_damage_active";
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, float maxHealthMultiplier,
        List<String> damageClasses, boolean lifesteal, boolean cleanseNegativeEffects,
        boolean reduceNegativeAmplifiers, boolean healToFullOnKill) {{}}

    private MeleeTrueDamageAbility() {{}}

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
        if (target.level().isClientSide || target.getPersistentData().getBoolean(ACTIVE_KEY)) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player attacker) || event.getSource().getDirectEntity() != attacker) return;
        Rule rule = matchingRule(attacker.getMainHandItem());
        if (rule == null) return;

        target.getPersistentData().putBoolean(ACTIVE_KEY, true);
        try {{
            DamageResult result = CombatDamage.dealTrueDamage(
                attacker, target, target.getMaxHealth() * rule.maxHealthMultiplier(),
                rule.damageClasses()
            );
            if (result.wasTargetKilled()) {{
                grantKillReward(attacker, rule);
            }} else if (result.didSuccessfulHit() && rule.lifesteal()) {{
                attacker.heal(result.getDamageDealt());
            }}
        }} finally {{
            target.getPersistentData().remove(ACTIVE_KEY);
        }}
    }}

    private static void grantKillReward(Player player, Rule rule) {{
        if (rule.cleanseNegativeEffects() || rule.reduceNegativeAmplifiers()) {{
            List<MobEffectInstance> retained = new ArrayList<>();
            for (MobEffectInstance effect : player.getActiveEffects()) {{
                boolean harmful = !effect.getEffect().value().isBeneficial();
                if (!harmful || !rule.cleanseNegativeEffects()) {{
                    retained.add(new MobEffectInstance(effect));
                    continue;
                }}
                if (rule.reduceNegativeAmplifiers()) {{
                    int amplifier = effect.getAmplifier() - 1;
                    if (amplifier >= 0) {{
                        retained.add(new MobEffectInstance(
                            effect.getEffect(), effect.getDuration(), amplifier,
                            effect.isAmbient(), effect.isVisible(), effect.showIcon()
                        ));
                    }}
                }}
            }}
            player.removeAllEffects();
            for (MobEffectInstance effect : retained) player.addEffect(effect);
        }}
        if (rule.healToFullOnKill()) player.setHealth(player.getMaxHealth());
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed true-damage melee rewards were identified.".to_owned()
        } else {
            entries
        }
    )
}
