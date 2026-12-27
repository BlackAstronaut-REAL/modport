//! NeoForge 1.21.1 Java runtime for source-recovered hotbar death-save behavior.

use crate::conversion::combat::plan::NativeHotbarDeathSaveRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{
    java_float_literal, java_string_literal,
};

pub fn generate_hotbar_death_save_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeHotbarDeathSaveRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let effect = rule.potion_effect_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':').unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}L, {}, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.last_use_tag.replace('"', "").replace('\\', "")),
            rule.cooldown_millis,
            rule.heal_to_full,
            rule.damage_stack_tag.as_deref().map(|tag| java_string_literal(tag)).unwrap_or_else(|| "null".to_owned()),
            rule.damage_stack_divisor.unwrap_or(0),
            rule.damage_stack_maximum.unwrap_or(0),
            rule.potion_duration_ticks.unwrap_or(0),
            effect,
            sound,
            rule.sound_category.as_deref().unwrap_or("MASTER"),
            java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch)
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.Holder;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;

/** Recreates legacy IHotbarDeath saves before max-health damage is committed. */
public final class HotbarDeathSave {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String lastUseTag, long cooldownMillis,
        boolean healToFull, String damageStackTag, int damageStackDivisor,
        int damageStackMaximum, int potionDurationTicks, ResourceLocation potionEffect,
        ResourceLocation sound, SoundSource soundCategory, float soundVolume,
        float soundPitch) {{}}

    private HotbarDeathSave() {{}}

    public static boolean trySave(Player player, Entity attacker, float damageDealt) {{
        if (player == null || player.level().isClientSide()) return false;
        List<ItemStack> hotbar = player.getInventory().items;
        long now = System.currentTimeMillis();
        for (int slot = 0; slot < Math.min(9, hotbar.size()); slot++) {{
            ItemStack stack = hotbar.get(slot);
            if (stack.isEmpty()) continue;
            ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (id == null) continue;
            for (Rule rule : RULES) {{
                if (!id.equals(rule.item())) continue;
                CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (now - data.getLong(rule.lastUseTag()) <= rule.cooldownMillis()) break;

                data.putLong(rule.lastUseTag(), now);
                if (rule.damageStackTag() != null && rule.damageStackDivisor() > 0
                    && rule.damageStackMaximum() > 0 && player.getMaxHealth() > 0.0F) {{
                    float cappedDamage = Math.min(Math.max(0.0F, damageDealt), player.getMaxHealth());
                    float oneStackDamage = player.getMaxHealth() / (float)rule.damageStackDivisor();
                    int stacksToAdd = oneStackDamage <= 0.0F ? 0
                        : (int)Math.floor(cappedDamage / oneStackDamage);
                    data.putInt(rule.damageStackTag(), Math.min(rule.damageStackMaximum(),
                        data.getInt(rule.damageStackTag()) + stacksToAdd));
                }}
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                if (rule.healToFull()) player.setHealth(player.getMaxHealth());
                if (rule.potionEffect() != null) {{
                    Holder<MobEffect> effect = BuiltInRegistries.MOB_EFFECT.getHolder(rule.potionEffect()).orElse(null);
                    if (effect != null) player.addEffect(new MobEffectInstance(effect, rule.potionDurationTicks()));
                }}
                if (rule.sound() != null) {{
                    BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                        player.level().playSound(null, player.blockPosition(), sound,
                            rule.soundCategory(), rule.soundVolume(), rule.soundPitch())
                    );
                }}
                return true;
            }}
        }}
        return false;
    }}

}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed hotbar death saves were identified.".to_owned()
        } else { entries }
    )
}
