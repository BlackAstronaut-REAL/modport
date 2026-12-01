package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDeviantrelocator extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Fire: Shoots a projectile that stores all nearby deviants."),
        Component.literal("Shift-Fire: Shoots a projectile to deploy all stored deviants."),
        Component.literal("> If deployment hits a player, super-mutate all stored deviants."),
        Component.literal("Stored: ")
    );

    public LoreDeviantrelocator(Item.Properties properties) {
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
