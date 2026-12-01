package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreBladeOfTheForbidden extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Purple Side: Sets All Nearby Creatures to the Health of the LOWEST Nearby Creatures"),
        Component.literal("Red Side: Deals Max Health Damage Based on Missing Health To ALL Nearby Creatures"),
        Component.literal("Red Side: Max 200% Health Damage")
    );

    public LoreBladeOfTheForbidden(Tier tier, Item.Properties properties) {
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
