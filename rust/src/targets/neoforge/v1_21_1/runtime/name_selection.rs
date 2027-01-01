//! NeoForge 1.21.1 name-selection item ability runtime.

use crate::conversion::combat::plan::NativeNameSelectionRule;
use crate::targets::neoforge::v1_21_1::runtime::java::{
    java_float_literal, java_string_literal,
};

pub fn generate_name_selection_ability_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeNameSelectionRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let patterns = rule.group_patterns.iter().map(|pattern| java_string_literal(pattern))
            .collect::<Vec<_>>().join(", ");
        let cycle_sound = rule.cycle_sound.as_ref().map(|cue| format!(
            "new SoundCue(ResourceLocation.fromNamespaceAndPath({}, {}), SoundSource.{}, {}, {}, {})",
            java_string_literal(mod_id), java_string_literal(&cue.registry_name),
            cue.category, java_float_literal(cue.volume),
            java_float_literal(cue.pitch_base), java_float_literal(cue.pitch_random_range)
        )).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {}, {}, List.of({}), {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.group_tag.replace('"', "").replace('\\', "")),
            java_string_literal(&rule.cycling_tag.replace('"', "").replace('\\', "")),
            rule.cycle_interval_ticks.max(1),
            rule.toggle_on_right_click,
            rule.damage_divisor,
            java_float_literal(rule.damage_multiplier),
            patterns, cycle_sound
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Entity;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

/** Source-driven, click-stepped selection groups for name-filter weapons. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class NameSelectionAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record SoundCue(ResourceLocation id, SoundSource category, float volume,
        float pitchBase, float pitchRandomRange) {{}}
    private record Rule(ResourceLocation item, String groupTag, String cyclingTag,
        int cycleIntervalTicks, boolean toggleOnRightClick,
        int damageDivisor, float damageMultiplier, List<String> patterns, SoundCue cycleSound) {{}}

    private static boolean processingMeleeHit;

    private NameSelectionAbility() {{}}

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
        if (player.level().isClientSide() || player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        Rule rule = matchingRule(stack);
        if (rule == null || !rule.toggleOnRightClick() || rule.patterns().isEmpty()) return;

        // Toggle ownership is discovered from the source callback. IModeSelect
        // weapons continue to receive their key-driven toggle through the shared payload.
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        boolean cycling = !data.contains(rule.cyclingTag()) || !data.getBoolean(rule.cyclingTag());
        data.putBoolean(rule.cyclingTag(), cycling);
        int selected = Math.floorMod(data.getInt(rule.groupTag()), rule.patterns().size());
        data.putInt(rule.groupTag(), selected);
        data.putInt("modport_name_selection_model", selected);
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(selected));
        event.setCanceled(true);
    }}

    // Sword-style selection weapons perform their source hitEntity damage after
    // the ordinary melee hit. Sniper-style weapons use the independent ray-shot
    // runtime and set toggleOnRightClick=false, so they cannot double-hit here.
    @SubscribeEvent
    public static void onMeleeHit(LivingDamageEvent.Post event) {{
        if (processingMeleeHit || event.getNewDamage() <= 0.0F) return;
        LivingEntity target = event.getEntity();
        if (target.level().isClientSide()) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof Player player) || event.getSource().getDirectEntity() != player) return;

        for (InteractionHand hand : InteractionHand.values()) {{
            ItemStack stack = player.getItemInHand(hand);
            Rule rule = matchingRule(stack);
            if (rule == null || !rule.toggleOnRightClick() || rule.damageDivisor() <= 0
                || rule.patterns().isEmpty()) continue;

            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            int selected = Math.floorMod(data.getInt(rule.groupTag()), rule.patterns().size());
            String targetName = target.getName().getString().toLowerCase(java.util.Locale.ROOT);
            if (targetName.isEmpty() || !targetName.substring(0, 1).matches(rule.patterns().get(selected))) continue;

            processingMeleeHit = true;
            try {{
                CombatDamage.dealMaxHealthDamage(player, target, rule.damageDivisor(), rule.damageMultiplier());
            }} finally {{
                processingMeleeHit = false;
            }}
            return;
        }}
    }}

    @SubscribeEvent
    public static void onPlayerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide() || player.isSpectator()) return;
        for (InteractionHand hand : InteractionHand.values()) {{
            ItemStack stack = player.getItemInHand(hand);
            Rule rule = matchingRule(stack);
            if (rule == null || rule.patterns().isEmpty()) continue;
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            boolean dataChanged = false;
            if (!data.contains(rule.groupTag())) {{
                data.putInt(rule.groupTag(), 0);
                dataChanged = true;
            }}
            int selected = Math.floorMod(data.getInt(rule.groupTag()), rule.patterns().size());
            if (data.getInt(rule.groupTag()) != selected) {{
                data.putInt(rule.groupTag(), selected);
                dataChanged = true;
            }}

            boolean advanced = data.getBoolean(rule.cyclingTag())
                && player.tickCount % rule.cycleIntervalTicks() == 0;
            if (advanced) {{
                selected = Math.floorMod(selected + 1, rule.patterns().size());
                data.putInt(rule.groupTag(), selected);
                dataChanged = true;
            }}

            int model = selected;
            if (!stack.has(DataComponents.CUSTOM_MODEL_DATA)
                    || !data.contains("modport_name_selection_model")
                    || data.getInt("modport_name_selection_model") != model) {{
                stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(model));
                data.putInt("modport_name_selection_model", model);
                dataChanged = true;
            }}
            if (dataChanged) stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));

            if (advanced && rule.cycleSound() != null) {{
                SoundCue cue = rule.cycleSound();
                BuiltInRegistries.SOUND_EVENT.getOptional(cue.id()).ifPresent(sound ->
                    player.level().playSound(null, player.blockPosition(), sound, cue.category(),
                        cue.volume(), cue.pitchBase() + player.getRandom().nextFloat() * cue.pitchRandomRange())
                );
            }}
        }}
    }}
}}
"#,
        entries = if entries.is_empty() {
            "        // No source-backed dynamic name-selection weapons were identified.".to_owned()
        } else { entries }
    )
}
