//! NeoForge 1.21.1 runtime for source-recovered legacy potion-reactive item callbacks.

use crate::conversion::combat::plan::NativePotionAddReactionRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

/// Generate paired-hand potion-add reactions recovered from legacy IPotionReactive items.
pub fn generate_potion_reactive_callbacks_java(
    package: &str,
    mod_id: &str,
    rules: &[NativePotionAddReactionRule],
) -> String {
    let entries = rules.iter().map(|rule| format!(
        "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}, {})",
        java_string_literal(mod_id),
        java_string_literal(&rule.registry_name),
        java_string_literal(mod_id),
        java_string_literal(&rule.paired_item_registry_name),
        java_string_literal(&rule.mode_tag),
        rule.required_mode
    )).collect::<Vec<_>>().join(",\n");
    let entries = if entries.is_empty() {
        "        // No source-backed potion-reactive item callbacks were identified.".to_owned()
    } else {
        entries
    };
    format!(r#"package {package}.combat;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectCategory;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.MobEffectEvent;
import {package}.NeoForgeMod;

/** Source-backed IPotionReactive item behaviors. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class LegacyPotionItemReactions {{
    private record Rule(ResourceLocation item, ResourceLocation pairedItem, String modeTag, int requiredMode) {{}}

    private static final List<Rule> RULES = List.of(
{entries}
    );

    private LegacyPotionItemReactions() {{}}

    private static boolean isNegative(MobEffectInstance instance) {{
        MobEffect type = instance.getEffect().value();
        if (type.getCategory() == MobEffectCategory.HARMFUL) return true;
        // Legacy PotionBasic subclasses may carry their own negative-effect flag.
        try {{
            return Boolean.TRUE.equals(type.getClass().getMethod("negativeLostEffect").invoke(type));
        }} catch (ReflectiveOperationException | SecurityException ignored) {{
            return false;
        }}
    }}

    @SubscribeEvent
    public static void onPotionAdded(MobEffectEvent.Added event) {{
        if (!(event.getEntity() instanceof Player player) || player.level().isClientSide()) return;
        MobEffectInstance incoming = event.getEffectInstance();
        if (incoming == null || !isNegative(incoming)) return;

        ItemStack offhand = player.getOffhandItem();
        ItemStack mainhand = player.getMainHandItem();
        if (offhand.isEmpty() || mainhand.isEmpty()) return;
        ResourceLocation offhandId = BuiltInRegistries.ITEM.getKey(offhand.getItem());
        ResourceLocation mainhandId = BuiltInRegistries.ITEM.getKey(mainhand.getItem());

        for (Rule rule : RULES) {{
            if (!rule.item().equals(offhandId)
                || !rule.pairedItem().equals(mainhandId)) continue;
            CompoundTag data = offhand.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (data.getInt(rule.modeTag()) != rule.requiredMode()) continue;

            List<MobEffectInstance> negativeEffects = new ArrayList<>();
            for (MobEffectInstance active : player.getActiveEffects()) {{
                if (isNegative(active)) negativeEffects.add(active);
            }}
            if (!negativeEffects.isEmpty()) {{
                MobEffectInstance selected = negativeEffects.get(
                    player.getRandom().nextInt(negativeEffects.size())
                );
                player.removeEffect(selected.getEffect());
            }}
        }}
    }}
}}
"#, entries=entries)
}
