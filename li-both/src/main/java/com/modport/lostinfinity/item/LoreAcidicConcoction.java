package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreAcidicConcoction extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Throws flasks that release acidic gel."),
        Component.literal("Acidic Gel deals damage and releases poisonous bubbles."),
        Component.literal("Flask explosion gives nearby enemies Ultraheavy III.")
    );

    public LoreAcidicConcoction(Item.Properties properties) {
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
