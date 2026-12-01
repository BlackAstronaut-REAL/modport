package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreDominator extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 75% max health damage per hit."),
        Component.literal("Deals up 150% max health damage depending on your target's missing health."),
        Component.literal("(Lower health deals more damage)"),
        Component.literal("Deals true damage while you are on full life.")
    );

    public LoreDominator(Tier tier, Item.Properties properties) {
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
