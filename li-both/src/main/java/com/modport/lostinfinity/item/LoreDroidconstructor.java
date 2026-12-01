package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDroidconstructor extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots a projectile that summons a droid where it lands."),
        Component.literal("Normal Fire: Relocated Droids are Aggressive"),
        Component.literal("Shift Fire: Relocated Droids are Reactive")
    );

    public LoreDroidconstructor(Item.Properties properties) {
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
