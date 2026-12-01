package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreGhosthunter extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 10% Max Health Damage"),
        Component.literal("Right click to teleport up to 30 blocks."),
        Component.literal("On Arrival:"),
        Component.literal("Deal up to 50% Max Health Damage to Very Close Enemies"),
        Component.literal("Damage based on distance travelled.")
    );

    public LoreGhosthunter(Tier tier, Item.Properties properties) {
        super(tier, properties);
    }

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }
}
