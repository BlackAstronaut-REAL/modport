package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreHypercron extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held, reduces max health damage taken by 20%."),
        Component.literal("Immune to max health damage while below 33% life."),
        Component.literal("Acts as a Hyper Knuckle."),
        Component.literal("Provides immunity to sonic attacks.")
    );

    public LoreHypercron(Item.Properties properties) {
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
