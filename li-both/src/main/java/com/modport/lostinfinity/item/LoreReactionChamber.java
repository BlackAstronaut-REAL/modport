package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreReactionChamber extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When used or taking max health damage that would kill you, activate this instead."),
        Component.literal("Grants you Racing Heart"),
        Component.literal("Grants Nearby Enemies: Nullified"),
        Component.literal("Grants Nearby Enemies: Blighted"),
        Component.literal("Grants Nearby Enemies: Vulnerability")
    );

    public LoreReactionChamber(Item.Properties properties) {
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
