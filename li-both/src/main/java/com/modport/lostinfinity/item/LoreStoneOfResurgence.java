package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreStoneOfResurgence extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When used, grants the Racing Heart buff."),
        Component.literal("Racing Heart Rapidly Restores Health"),
        Component.literal("If you are below 50% health when racing heart expires, your heart gives out.")
    );

    public LoreStoneOfResurgence(Item.Properties properties) {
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
