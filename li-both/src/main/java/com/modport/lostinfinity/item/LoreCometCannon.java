package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreCometCannon extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Can switch between firing comet showers and comets forwards."),
        Component.literal("Shift Fire for fast detonation."),
        Component.literal("Comets deal:"),
        Component.literal("50% Max Health to creatures"),
        Component.literal("75% Max Health to players")
    );

    public LoreCometCannon(Item.Properties properties) {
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
