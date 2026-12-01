package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreHoloPoint extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 75% Max Health Damage"),
        Component.literal("Applies Shattered if not already on the target."),
        Component.literal("Has a greatly reduced cooldown when your offhand is Arc of the Forbidden.")
    );

    public LoreHoloPoint(Item.Properties properties) {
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
