package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreSabreOfThePickleLord extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 200% max health damage per hit."),
        Component.literal("When taking max health damage that would kill you, block it and:"),
        Component.literal("Heal to full."),
        Component.literal("Store the stacks of pickle power in your sword."),
        Component.literal("Gain a stack for each 5% of your max life blocked."),
        Component.literal("You can consume stacks by buffing a Pickle Man:"),
        Component.literal("Per Stack: Adds 2.5% Health As True Damage on hit."),
        Component.literal("Per Stack: Gain an extra life."),
        Component.literal("Per Stack: Increase in size.")
    );

    public LoreSabreOfThePickleLord(Tier tier, Item.Properties properties) {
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
