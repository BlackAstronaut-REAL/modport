package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSniperOfSelection extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Right Click: Toggle cycling through groups of characters."),
        Component.literal("When shooting an entity who's name begins with a character in the group:"),
        Component.literal("Deal 150% maximum life damage to the entity."),
        Component.literal("Also removes 4 lives from creatures with multiple lives.")
    );

    public LoreSniperOfSelection(Item.Properties properties) {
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
