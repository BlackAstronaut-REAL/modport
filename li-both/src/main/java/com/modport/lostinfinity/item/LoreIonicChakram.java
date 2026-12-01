package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreIonicChakram extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Throws a Chakram that splits into several upon collision."),
        Component.literal("Deals 33% Health True Damage"),
        Component.literal("Deals 75% Health True Damage Once Split"),
        Component.literal("Split rings remove 5 lives from multi-life creatures"),
        Component.literal("Darkborn")
    );

    public LoreIonicChakram(Item.Properties properties) {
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
