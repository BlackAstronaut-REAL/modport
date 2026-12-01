package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDroidconstructorMk3 extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Summoned droids are extremely powerful."),
        Component.literal("Shift-Activate To Cycle Modes"),
        Component.literal("Stored Droids: Stored"),
        Component.literal("Shoots a projectile that stores all nearby droids."),
        Component.literal("Can then shoot a projectile to deploy all stored droids."),
        Component.literal("Stored: Stored"),
        Component.literal("Ready to fire storage projectile!"),
        Component.literal("Normal Fire: Relocated Droids are Aggressive"),
        Component.literal("Shift Fire: Relocated Droids are Reactive"),
        Component.literal("Can be upgraded.")
    );

    public LoreDroidconstructorMk3(Item.Properties properties) {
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
