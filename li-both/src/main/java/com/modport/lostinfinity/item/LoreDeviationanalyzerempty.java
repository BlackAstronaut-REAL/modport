package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDeviationanalyzerempty extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Use near the following all at once to charge it:"),
        Component.literal("Deviant Creeper"),
        Component.literal("Deviant Skeleton"),
        Component.literal("Deviant Shulker"),
        Component.literal("Deviant Enderman")
    );

    public LoreDeviationanalyzerempty(Item.Properties properties) {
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
