package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LorePhoroxium extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Crafted by dropping 5 Auradine, 5 Space Pickle, and 5 Super-Mutated Pelt in a 2x2 pool of Concentrated Acid, then right-clicking the Concentrated Acid pool with a Phoroxium Catenation Pouch.")
    );

    public LorePhoroxium(Item.Properties properties) {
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
