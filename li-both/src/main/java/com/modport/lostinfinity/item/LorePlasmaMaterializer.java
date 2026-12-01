package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LorePlasmaMaterializer extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Places a plasma charge."),
        Component.literal("If looking at an existing plasma charge, power it up."),
        Component.literal("Plasma Charges can be charged to increase in size in damage before exploding."),
        Component.literal("Shift Click: Detonate Early")
    );

    public LorePlasmaMaterializer(Item.Properties properties) {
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
