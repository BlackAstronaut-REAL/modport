package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTheSelector extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Right Click: Toggle cycling through groups of characters."),
        Component.literal("When shooting an entity who's name begins with a character in the group:"),
        Component.literal("Can spread to nearby entity with the same letter group."),
        Component.literal("Single-Hit: Deals 75% Health True Damage"),
        Component.literal("Multi-Hit: Deals 25% Health True Damage"),
        Component.literal("Also removes 4 lives from creatures with multiple lives.")
    );

    public LoreTheSelector(Item.Properties properties) {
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
