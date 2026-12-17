//! NeoForge 1.21.1 item-mode toggle event runtime.

use crate::conversion::combat::plan::NativeMaxHealthAttackItemRule;

pub fn generate_item_mode_toggle_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeMaxHealthAttackItemRule],
) -> String {
    let entries = rules.iter().filter_map(|rule| {
        let tag = rule.mode_toggle_tag.as_ref()?;
        let id = rule.registry_name.replace('"', "").replace('\\', "");
        let tag = tag.replace('"', "").replace('\\', "");
        Some(format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{id}\"), \"{tag}\")"
        ))
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Registry-driven NBT mode toggles recovered from legacy item source. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ItemModeToggle {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, String tag) {{}}

    private ItemModeToggle() {{}}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (!player.isShiftKeyDown()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (!player.level().isClientSide()) {{
                CompoundTag tag = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                boolean nextMode = !tag.getBoolean(rule.tag());
                tag.putBoolean(rule.tag(), nextMode);
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
                stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode ? 1 : 0));
            }}
            event.setCanceled(true);
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed item mode toggles were identified.".to_owned()
        } else {
            entries
        }
    )
}



/// Emit item hit-hook behavior that is discovered from source/bytecode rather than
/// special-casing a weapon name. This covers percentage-health exchange, potion-scaled
/// melee damage, conditional hit effects, and source-derived post-hit effects.
