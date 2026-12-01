package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreMirrorOfConsumption extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A very magical mirror that consumes enemies."),
        Component.literal("Slowly pull an enemy into the mirror to consume them."),
        Component.literal("Consuming an enemy deals true damage equal to their max health to all nearby creatures."),
        Component.literal("Can enable a mode which alters targets respawn location.")
    );

    public LoreMirrorOfConsumption(Item.Properties properties) {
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
