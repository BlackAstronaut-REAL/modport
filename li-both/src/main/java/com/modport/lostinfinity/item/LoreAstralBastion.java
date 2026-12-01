package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreAstralBastion extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Heals you receive are doubled."),
        Component.literal("Whenever you heal, store that amount (adding to any amount stored)."),
        Component.literal("When you take max health damage, you block damage equal to your stored damage.")
    );

    public LoreAstralBastion(Item.Properties properties) {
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
