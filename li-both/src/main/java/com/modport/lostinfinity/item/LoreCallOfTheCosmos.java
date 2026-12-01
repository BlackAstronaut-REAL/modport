package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreCallOfTheCosmos extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Marks a location for a giant asteroid."),
        Component.literal("Activating again summons a giant asteroid to collide into the ground."),
        Component.literal("Asteroid deals 125% Health True Damage to very close enemies."),
        Component.literal("Asteroid deals 75% Health True Damage to close enemies."),
        Component.literal("Small meteors split off the asteroid, dealing 75% Maximum Health Damage"),
        Component.literal("Asteroid takes 8 additional lives away from multi-life creatures.")
    );

    public LoreCallOfTheCosmos(Item.Properties properties) {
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
