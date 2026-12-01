package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreRampageInjection extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants the Rampaging buff."),
        Component.literal("Gain Rampage stacks when you kill a creature."),
        Component.literal("Per Rampage Stack:"),
        Component.literal("Deal 5% Increased Max Health Damage"),
        Component.literal("Take 6% Reduced Max Health Damage")
    );

    public LoreRampageInjection(Item.Properties properties) {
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
