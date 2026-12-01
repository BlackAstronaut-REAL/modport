package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreRiftWalker extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Enter a spectral form, separated from your body, becoming immune and invisible."),
        Component.literal("After 15 seconds, your body snaps to your spectral form."),
        Component.literal("Exiting spectral form creates dangerous rifts and deals damage."),
        Component.literal("Darkborn")
    );

    public LoreRiftWalker(Item.Properties properties) {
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
