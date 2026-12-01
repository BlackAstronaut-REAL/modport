package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreElementStoneUnpowered extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Needs to be taken to the following biome types:"),
        Component.literal("1:"),
        Component.literal("2:"),
        Component.literal("3:"),
        Component.literal("4:"),
        Component.literal("5:"),
        Component.literal("*Activate the stone to find out the locations*")
    );

    public LoreElementStoneUnpowered(Item.Properties properties) {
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
