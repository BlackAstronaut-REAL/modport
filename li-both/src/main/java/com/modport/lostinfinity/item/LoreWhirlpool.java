package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreWhirlpool extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Right-Click to spawn a whirlpool at your targeted location."),
        Component.literal("The whirlpool will slowly grow and pull enemies towards it's center."),
        Component.literal("It deals massive damage to enemies that get too close."),
        Component.literal("Aquatic")
    );

    public LoreWhirlpool(Item.Properties properties) {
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
