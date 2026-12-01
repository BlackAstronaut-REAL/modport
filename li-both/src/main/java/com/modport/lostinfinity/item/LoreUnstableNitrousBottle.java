package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreUnstableNitrousBottle extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, grants you Nitrous II"),
        Component.literal("Nitrous II deals 75% max health damage every second to nearby enemies."),
        Component.literal("Nitrous II deals true damage to very close targets.")
    );

    public LoreUnstableNitrousBottle(Item.Properties properties) {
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
