package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreDarkZapper extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shocks a target that you are looking at."),
        Component.literal("Increases level of shock if target is already shocked."),
        Component.literal("Deals 10% Max Health Damage per stack of shock."),
        Component.literal("Deals 3% Health True Damage per stack of shock."),
        Component.literal("Alternate melee form spreads stacks of shock to nearby enemies on hit.")
    );

    public LoreDarkZapper(Item.Properties properties) {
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
