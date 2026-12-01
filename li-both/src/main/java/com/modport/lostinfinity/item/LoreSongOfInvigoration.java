package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreSongOfInvigoration extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Empower your nearby tames through with a battle song."),
        Component.literal("Your tames will periodically gain buffs as you play."),
        Component.literal("Buffs they already have, are extended and made stronger."),
        Component.literal("Buffs are Adrenaline, Planesplit, Ironheart & Transfusion")
    );

    public LoreSongOfInvigoration(Item.Properties properties) {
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
