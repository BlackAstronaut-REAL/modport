package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreWormholeRifle extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots rapid fire wormhole travelling bullets."),
        Component.literal("Wormhole distance can be set by adjusting item mode."),
        Component.literal("Each bullet does 50% Max Health Damage"),
        Component.literal("Deals True Damage to targets below 25% Life."),
        Component.literal("Darkborn")
    );

    public LoreWormholeRifle(Item.Properties properties) {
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
