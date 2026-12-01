package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreGeocorrelator extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Activate to call an interdimensional traveller to your location."),
        Component.literal("Activate to track the Unstable Merchant's location."),
        Component.literal("Traveller, I apologize for what happened back there.")
    );

    public LoreGeocorrelator(Item.Properties properties) {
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
