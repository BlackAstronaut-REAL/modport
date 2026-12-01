package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreHyperKnuckle extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 75% Max Health Damage"),
        Component.literal("Lifesteals for 100% of Damage Dealt"),
        Component.literal("If also wielding a Hyper Knuckle in the offhand:"),
        Component.literal("Right Click to execute a nearby target below 33% health, dashing to them."),
        Component.literal("Executing a target heals you to full.")
    );

    public LoreHyperKnuckle(Tier tier, Item.Properties properties) {
        super(tier, properties);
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
