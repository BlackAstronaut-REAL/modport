package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheskyverge extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When activated, creates 2 gusts of wind:"),
        Component.literal("A gust that forces creatures away."),
        Component.literal("A gust that damages and carries nearby players towards you.")
    );

    public LoreTheskyverge(Item.Properties properties) {
        super(properties);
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
