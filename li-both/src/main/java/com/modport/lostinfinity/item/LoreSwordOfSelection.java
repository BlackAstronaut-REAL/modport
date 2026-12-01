package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreSwordOfSelection extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Right Click: Toggle cycling through groups of characters."),
        Component.literal("When hitting an entity who's name begins with a character in the group:"),
        Component.literal("Deal 150% maximum life damage to the entity.")
    );

    public LoreSwordOfSelection(Tier tier, Item.Properties properties) {
        super(tier, properties);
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
