package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreBeaconOfDarkness extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Attracts certain dark creatures."),
        Component.literal("Can be used to send dark creatures to a target.")
    );

    public LoreBeaconOfDarkness(Item.Properties properties) {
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
