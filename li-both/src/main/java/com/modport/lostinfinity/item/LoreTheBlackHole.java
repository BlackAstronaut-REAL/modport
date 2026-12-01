package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheBlackHole extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held and activated, grants a charging buff."),
        Component.literal("While charging, take no max health damage and store damage prevented."),
        Component.literal("At the end of the charging duration, stored damage is dealt as true damage to all nearby creatures."),
        Component.literal("Damage dealt is split between the creatures."),
        Component.literal("Purple: Long Duration, 25% Of Damage Stored"),
        Component.literal("Red: Short Duration, 100% Of Damage Stored")
    );

    public LoreTheBlackHole(Item.Properties properties) {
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
