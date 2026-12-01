package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreLifevessel extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While in hotbar this charges when you take max health damage."),
        Component.literal("Current Charge: 0%"),
        Component.literal("Right Click: Heal to full."),
        Component.literal("Shift Right Click: Deal 70% max hp to anything in range, uses all charge."),
        Component.literal("Attack: Bind a player. They take damage on your behalf until their untimely passing."),
        Component.literal("Currently Bound To: Nobody")
    );

    public LoreLifevessel(Item.Properties properties) {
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
