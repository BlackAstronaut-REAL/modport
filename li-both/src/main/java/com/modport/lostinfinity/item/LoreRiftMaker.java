package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreRiftMaker extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held, blocks the next max health damage hit."),
        Component.literal("Upon blocking, this goes on a short cooldown."),
        Component.literal("While on cooldown, taking a hit causes you to lifesteal 10% max health from everything nearby.")
    );

    public LoreRiftMaker(Item.Properties properties) {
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
