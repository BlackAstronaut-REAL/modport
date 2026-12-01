package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreLaraxium extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Crafted by dropping 5 Incandescite, 5 Glow Bulb, and 5 Organic Fuse in a 2x2 pool of Concentrated Acid, then right-clicking the Concentrated Acid pool with a Laraxium Catenation Pouch.")
    );

    public LoreLaraxium(Item.Properties properties) {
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
