package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreOrbOfPlagues extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Plagues EVERY other player on the server."),
        Component.literal("Plague replaces all positive potion effects."),
        Component.literal("Plague severity is increased by number of effects replaced.")
    );

    public LoreOrbOfPlagues(Item.Properties properties) {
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
