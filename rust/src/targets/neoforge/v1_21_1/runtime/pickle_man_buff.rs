//! NeoForge 1.21.1 runtime writer for recovered pickle-man stack buffs.

use std::fs;
use std::path::Path;

use crate::conversion::entities::pickle_man_buff::NativePickleManBuffRule;

fn java_string_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r"))
}

fn java_float_literal(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

pub fn generate_pickle_man_buff_java(
    package: &str, mod_id: &str, rules: &[NativePickleManBuffRule]
) -> String {
    let entries = rules.iter().map(|rule| {
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':')
                .unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let attack_sound = rule.attack_sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':')
                .unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let sweep_particles = rule.attack_particle_registry_name.as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case("sweep_attack"));
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}D, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {})",
            java_string_literal(mod_id), java_string_literal(&rule.registry_name),
            java_string_literal(mod_id), java_string_literal(&rule.target_entity_registry_name),
            rule.range, rule.cooldown_ticks, java_string_literal(&rule.stacks_tag),
            java_float_literal(rule.true_damage_per_stack), java_float_literal(rule.scale_per_stack),
            rule.lives_per_stack, sound, rule.sound_category, java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch_base), java_float_literal(rule.sound_pitch_random_range),
            rule.attack_max_health_divisor, attack_sound, rule.attack_sound_category,
            java_float_literal(rule.attack_sound_volume),
            java_float_literal(rule.attack_sound_pitch_base),
            java_float_literal(rule.attack_sound_pitch_random_range),
            sweep_particles
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.Optional;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeInstance;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Recreates a compiled item-use buff for a traced living entity. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class PickleManBuffAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, ResourceLocation target, double range,
        int cooldownTicks, String stacksTag, float trueDamagePerStack,
        float scalePerStack, int livesPerStack, ResourceLocation sound,
        SoundSource soundCategory, float soundVolume, float soundPitchBase,
        float soundPitchRandomRange, int attackMaxHealthDivisor,
        ResourceLocation attackSound, SoundSource attackSoundCategory,
        float attackSoundVolume, float attackSoundPitchBase,
        float attackSoundPitchRandomRange, boolean sweepAttackParticles) {{}}

    private PickleManBuffAbility() {{}}

    @SubscribeEvent
    public static void onEntityInteractSpecific(PlayerInteractEvent.EntityInteractSpecific event) {{
        if (handle(event.getEntity(), event.getItemStack(), event.getTarget())) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onEntityInteract(PlayerInteractEvent.EntityInteract event) {{
        if (handle(event.getEntity(), event.getItemStack(), event.getTarget())) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        if (handle(event.getEntity(), event.getItemStack(), null)) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        for (Rule rule : RULES) if (rule.item().equals(id)) return rule;
        return null;
    }}

    private static boolean isTarget(Entity entity, Rule rule) {{
        return rule.target().equals(BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType()));
    }}

    private static LivingEntity traceTarget(Player player, Rule rule) {{
        Vec3 start = player.getEyePosition();
        Vec3 look = player.getLookAngle();
        Vec3 end = start.add(look.scale(rule.range()));
        AABB search = player.getBoundingBox().expandTowards(look.scale(rule.range())).inflate(1.0D);
        BlockHitResult obstruction = player.level().clip(new ClipContext(
            start, end, ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, player
        ));
        double nearestDistance = obstruction.getType() == HitResult.Type.MISS
            ? rule.range() * rule.range() : start.distanceToSqr(obstruction.getLocation());
        LivingEntity nearest = null;
        for (LivingEntity candidate : player.level().getEntitiesOfClass(
            LivingEntity.class, search, entity -> !entity.isRemoved() && isTarget(entity, rule)
        )) {{
            Optional<Vec3> intersection = candidate.getBoundingBox().inflate(0.25D).clip(start, end);
            if (intersection.isEmpty()) continue;
            double distance = start.distanceToSqr(intersection.get());
            if (distance < nearestDistance) {{
                nearestDistance = distance;
                nearest = candidate;
            }}
        }}
        return nearest;
    }}

    private static boolean handle(Player player, ItemStack stack, Entity clicked) {{
        Rule rule = matchingRule(stack);
        if (rule == null) return false;
        if (player.level().isClientSide) return true;
        if (player.getCooldowns().isOnCooldown(stack.getItem())) return true;
        player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());

        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int stacks = Math.max(0, stackData.getInt(rule.stacksTag()));
        if (stacks <= 0) return true;

        LivingEntity target = clicked instanceof LivingEntity living && isTarget(living, rule)
            ? living : traceTarget(player, rule);
        if (target == null) return true;

        CompoundTag targetData = target.getPersistentData();
        targetData.putFloat("modport_pickle_true_damage_bonus",
            targetData.getFloat("modport_pickle_true_damage_bonus")
                + rule.trueDamagePerStack() * stacks);
        targetData.putInt("modport_extra_lives",
            targetData.getInt("modport_extra_lives") + rule.livesPerStack() * stacks);
        AttributeInstance scale = target.getAttribute(Attributes.SCALE);
        if (scale != null) scale.setBaseValue(Math.max(
            scale.getBaseValue(), 1.0D + rule.scalePerStack() * stacks
        ));
        if (rule.sound() != null) {{
            BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                player.level().playSound(null, player.blockPosition(), sound, rule.soundCategory(),
                    rule.soundVolume(), rule.soundPitchBase()
                        + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
            );
        }}
        return true;
    }}

    @SubscribeEvent
    public static void onDirectAttack(LivingDamageEvent.Post event) {{
        if (event.getEntity().level().isClientSide) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof LivingEntity attacker) || event.getSource().getDirectEntity() != attacker) return;
        ResourceLocation attackerType = BuiltInRegistries.ENTITY_TYPE.getKey(attacker.getType());
        for (Rule rule : RULES) {{
            if (!rule.target().equals(attackerType)) continue;
            LivingEntity target = event.getEntity();
            if (target == attacker || target.getMaxHealth() <= 0.0F) return;

            float bonus = attacker.getPersistentData().getFloat("modport_pickle_true_damage_bonus");
            if (bonus > 0.0F) {{
                CombatDamage.dealTrueDamage(null, target, target.getMaxHealth() * bonus);
            }}
            if (target.getHealth() > 0.0F) {{
                CombatDamage.dealMaxHealthDamage(null, target, rule.attackMaxHealthDivisor());
            }}

            if (rule.attackSound() != null) {{
                BuiltInRegistries.SOUND_EVENT.getOptional(rule.attackSound()).ifPresent(sound ->
                    attacker.level().playSound(null, attacker.blockPosition(), sound,
                        rule.attackSoundCategory(), rule.attackSoundVolume(),
                        rule.attackSoundPitchBase()
                            + attacker.getRandom().nextFloat() * rule.attackSoundPitchRandomRange())
                );
            }}
            if (rule.sweepAttackParticles() && attacker.level() instanceof ServerLevel level) {{
                level.sendParticles(ParticleTypes.SWEEP_ATTACK,
                    attacker.getX(), attacker.getY() + 1.5D, attacker.getZ(),
                    2, 0.5D, 0.15D, 0.5D, 0.15D);
            }}
            return;
        }}
    }}
}}
"#)
}

pub fn write_pickle_man_buff_java(
    output_root: &Path, package: &str, mod_id: &str, rules: &[NativePickleManBuffRule]
) -> anyhow::Result<Vec<String>> {
    if rules.is_empty() { return Ok(Vec::new()); }
    let relative = format!("src/main/java/{}/combat/PickleManBuffAbility.java", package.replace('.', "/"));
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, generate_pickle_man_buff_java(package, mod_id, rules))?;
    Ok(vec![relative])
}


#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_rule() -> NativePickleManBuffRule {
        NativePickleManBuffRule {
            registry_name: "sabre_of_the_pickle_lord".into(),
            target_entity_registry_name: "pickle_man".into(),
            target_class_name: "EntityPickleMan".into(),
            range: 45.0,
            cooldown_ticks: 400,
            stacks_tag: "PickleStacks".into(),
            true_damage_per_stack: 0.025,
            scale_per_stack: 0.2,
            lives_per_stack: 1,
            sound_registry_name: Some("generic_weapon_1".into()),
            sound_category: "PLAYERS".into(),
            sound_volume: 0.7,
            sound_pitch_base: 0.7,
            sound_pitch_random_range: 0.6,
            attack_max_health_divisor: 2,
            attack_sound_registry_name: Some("generic_whack".into()),
            attack_sound_category: "HOSTILE".into(),
            attack_sound_volume: 1.0,
            attack_sound_pitch_base: 0.7,
            attack_sound_pitch_random_range: 0.6,
            attack_particle_registry_name: Some("sweep_attack".into()),
        }
    }

    #[test]
    fn generated_runtime_covers_pickle_buff_stacks_lives_sounds_and_particles() {
        let rule = sample_rule();
        let java = generate_pickle_man_buff_java("com.example", "lostinfinity", &[rule.clone()]);
        assert!(java.contains("PlayerInteractEvent.EntityInteractSpecific"));
        assert!(java.contains("rule.trueDamagePerStack() * stacks"));
        assert!(java.contains("Math.max(\n            scale.getBaseValue(), 1.0D + rule.scalePerStack() * stacks"));
        assert!(java.contains("modport_extra_lives"));
        assert!(java.contains("CombatDamage.dealTrueDamage(null"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_1\")"));
        assert!(java.contains("SoundSource.PLAYERS"));
        assert!(java.contains("rule.soundVolume()"));
        assert!(java.contains("player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(null, target, rule.attackMaxHealthDivisor())"));
        assert!(java.contains("LivingDamageEvent.Post event"));
        assert!(java.contains("rule.attackSoundPitchBase()"));
        assert!(java.contains("ParticleTypes.SWEEP_ATTACK"));
        assert!(java.contains("attacker.getY() + 1.5D"));
        assert!(java.contains("SoundSource.PLAYERS, 0.7F, 0.7F, 0.6F"));
        assert!(java.contains("SoundSource.HOSTILE, 1.0F, 0.7F, 0.6F, true"));
        assert!(!java.contains("1.0FF"));
        assert!(!java.contains("0.7FF"));
        assert!(!java.contains("0.6FF"));

        let mut second = rule;
        second.registry_name = "sabre_of_the_pickle_lord_variant".into();
        let multiple_java = generate_pickle_man_buff_java(
            "com.example", "lostinfinity", &[sample_rule(), second],
        );
        assert!(multiple_java.contains("),\n        new Rule("));
        assert!(!multiple_java.contains("),\\n        new Rule("));
    }

    #[test]
    fn writes_pickle_buff_runtime_only_when_rules_exist() {
        let root = tempdir().unwrap();
        let generated = write_pickle_man_buff_java(root.path(), "com.example", "lostinfinity", &[])
            .unwrap();
        assert!(generated.is_empty());

        let generated = write_pickle_man_buff_java(
            root.path(), "com.example", "lostinfinity", &[sample_rule()],
        ).unwrap();
        assert_eq!(generated, vec!["src/main/java/com/example/combat/PickleManBuffAbility.java"]);
        let contents = fs::read_to_string(root.path().join(&generated[0])).unwrap();
        assert!(contents.contains("public final class PickleManBuffAbility"));
    }

}
