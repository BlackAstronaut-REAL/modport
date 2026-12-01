package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreFractureOfTheCosmos extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Creates several Cosmic Quakes along the ground."),
        Component.literal("One quake's direction is the direction you are facing."),
        Component.literal("Deals 200% Health As True Damage")
    );

    public LoreFractureOfTheCosmos(Item.Properties properties) {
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
