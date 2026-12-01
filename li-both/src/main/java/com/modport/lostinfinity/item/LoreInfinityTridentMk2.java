package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreInfinityTridentMk2 extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Throws out a returning trident."),
        Component.literal("Deals 100% Health True Damage"),
        Component.literal("Builds up essence on each hit. At full essence, the next attack will chain between all nearby enemies"),
        Component.literal("%d essence storedessence"),
        Component.literal("Aquatic")
    );

    public LoreInfinityTridentMk2(Item.Properties properties) {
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
