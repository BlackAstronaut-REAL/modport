package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreEnergeticHeart extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants Unleashing IV."),
        Component.literal("Unleashing releases bursts of energy from your body."),
        Component.literal("Bursts deal 33% Max Health. Deals True damage to targets below 33% health.")
    );

    public LoreEnergeticHeart(Item.Properties properties) {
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
