package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreCaneOfVenoms extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Per Potion Effect on Target:"),
        Component.literal("Deals 20% Max Health Damage"),
        Component.literal("Fires a projectile that deals damage based on potion effects."),
        Component.literal("Deals 10% Max Health Damage"),
        Component.literal("Shift Right-Click: Swap between Cane & Bane")
    );

    public LoreCaneOfVenoms(Tier tier, Item.Properties properties) {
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
