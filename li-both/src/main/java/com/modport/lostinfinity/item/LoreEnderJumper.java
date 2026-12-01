package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreEnderJumper extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Can be used to quickly warp to locations."),
        Component.literal("Warping deals 75% max health damage to nearby enemies upon arrival."),
        Component.literal("Warping also curses enemies with vulnerability II.")
    );

    public LoreEnderJumper(Item.Properties properties) {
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
