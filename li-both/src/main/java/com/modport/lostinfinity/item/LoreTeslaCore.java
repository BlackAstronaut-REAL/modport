package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTeslaCore extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Sends out branching lightning from your position."),
        Component.literal("Lightning can branch from nearby entities to further entities."),
        Component.literal("This effect can occur several times, to a very far distance."),
        Component.literal("Deals 50% Max Health Damage + 20% Per Bounce")
    );

    public LoreTeslaCore(Item.Properties properties) {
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
