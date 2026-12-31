//! NeoForge 1.21.1 forbidden-blade area attack ability runtime.

use crate::conversion::combat::plan::NativeForbiddenBladeAreaRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{
    java_float_literal, java_string_literal,
};

pub fn generate_forbidden_blade_area_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeForbiddenBladeAreaRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let sound_id = |value: &Option<String>| value.as_deref().map(|name| {
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(name))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name),
            java_string_literal(&rule.mode_tag),
            java_float_literal(rule.radius_x),
            java_float_literal(rule.radius_y),
            java_float_literal(rule.radius_z),
            rule.max_health_divisor,
            java_float_literal(rule.missing_health_base),
            java_float_literal(rule.missing_health_coefficient),
            java_float_literal(rule.missing_health_divisor),
            sound_id(&rule.purple_sound_registry_name),
            sound_id(&rule.red_sound_registry_name),
            rule.sound_category,
            java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch_base),
            java_float_literal(rule.sound_pitch_random_range),
            rule.particle_registry_name.as_deref().map(|name| format!(
                "ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(mod_id), java_string_literal(name)
            )).unwrap_or_else(|| "null".to_owned()),
            rule.particle_spread[0], rule.particle_spread[1], rule.particle_spread[2],
            rule.particle_count, rule.particle_ignore_range
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.minecraft.world.phys.AABB;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-derived two-mode area health equalization and missing-health damage. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ForbiddenBladeAreaAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String modeTag, float radiusX, float radiusY,
        float radiusZ, int damageDivisor, float missingHealthBase,
        float missingHealthCoefficient, float missingHealthDivisor,
        ResourceLocation purpleSound, ResourceLocation redSound,
        SoundSource soundCategory, float soundVolume, float soundPitchBase,
        float soundPitchRandomRange, ResourceLocation particle,
        double particleSpreadX, double particleSpreadY, double particleSpreadZ,
        int particleCount, boolean particleIgnoreRange) {{}}

    private ForbiddenBladeAreaAbility() {{}}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return null;
        for (Rule rule : RULES) if (id.equals(rule.item())) return rule;
        return null;
    }}

    @SubscribeEvent
    public static void onModeToggle(PlayerInteractEvent.RightClickItem event) {{
        if (event.isCanceled()) return;
        Player player = event.getEntity();
        if (player.level().isClientSide() || !player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        Rule rule = matchingRule(stack);
        if (rule == null) return;
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int nextMode = Math.floorMod(data.getInt(rule.modeTag()) + 1, 2);
        data.putInt(rule.modeTag(), nextMode);
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode + 1));
        event.setCanceled(true);
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        Player attacker = event.getEntity();
        if (attacker.level().isClientSide()) return;
        ItemStack stack = attacker.getMainHandItem();
        Rule rule = matchingRule(stack);
        if (rule == null) return;
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int mode = Math.floorMod(data.getInt(rule.modeTag()), 2);
        AABB bounds = attacker.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ());
        List<LivingEntity> nearby = attacker.level().getEntitiesOfClass(
            LivingEntity.class, bounds, candidate -> candidate != attacker
        );
        if (mode == 0) {{
            float lowestHealth = attacker.getHealth();
            for (LivingEntity candidate : nearby) lowestHealth = Math.min(lowestHealth, candidate.getHealth());
            for (LivingEntity candidate : nearby) {{
                candidate.setHealth(lowestHealth);
                if (rule.particle() != null && rule.particle().equals(
                    ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "quantum_mark"))
                    && attacker.level() instanceof ServerLevel level) {{
                    double particleY = candidate.getY() + candidate.getBbHeight() / 2.0D;
                    for (ServerPlayer recipient : level.players()) {{
                        level.sendParticles(recipient, LegacyParticleRegistry.QUANTUM_MARK.get(),
                            rule.particleIgnoreRange(), candidate.getX(), particleY, candidate.getZ(),
                            rule.particleCount(), rule.particleSpreadX(), rule.particleSpreadY(),
                            rule.particleSpreadZ(), 0.0D);
                    }}
                }}
            }}
            playModeSound(attacker, rule.purpleSound(), rule);
            return;
        }}
        for (LivingEntity candidate : nearby) {{
            if (candidate.getMaxHealth() <= 0.0F) continue;
            float healthRatio = candidate.getHealth() / candidate.getMaxHealth();
            float multiplier = (float)Math.floor(rule.missingHealthBase()
                - rule.missingHealthCoefficient() * healthRatio / rule.missingHealthDivisor());
            if (multiplier <= 0.0F) continue;
            CombatDamage.dealMaxHealthDamage(attacker, candidate, rule.damageDivisor(), multiplier);
        }}
        playModeSound(attacker, rule.redSound(), rule);
    }}

    private static void playModeSound(Player player, ResourceLocation id, Rule rule) {{
        if (id == null) return;
        BuiltInRegistries.SOUND_EVENT.getOptional(id).ifPresent(sound ->
            player.level().playSound(null, player.blockPosition(), sound, rule.soundCategory(),
                rule.soundVolume(), rule.soundPitchBase()
                    + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
        );
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed Forbidden Blade area modes were identified.".to_owned()
        } else { entries }
    )
}
