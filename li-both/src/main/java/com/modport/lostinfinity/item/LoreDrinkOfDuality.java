package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDrinkOfDuality extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants one the following buffs depending on the potion drunk:"),
        Component.literal("Adrenaline III"),
        Component.literal("Last Breath III"),
        Component.literal("Ultraheavy III"),
        Component.literal("Gravitational III")
    );

    public LoreDrinkOfDuality(Item.Properties properties) {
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
