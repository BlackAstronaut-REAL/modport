package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreGigacron extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held, reduces max health damage taken by 10%."),
        Component.literal("Reduce max health damage taken by up to 50% total, depending on missing health."),
        Component.literal("Provides immunity to sonic attacks.")
    );

    public LoreGigacron(Item.Properties properties) {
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
