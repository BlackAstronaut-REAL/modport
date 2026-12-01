package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreEidolon extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Melee hits create a mist."),
        Component.literal("The Mist Deals 300% Health True Damage"),
        Component.literal("The mist seeks out more targets beyond the first."),
        Component.literal("The Mist Unleashes Undead Phantoms"),
        Component.literal("Darkborn")
    );

    public LoreEidolon(Tier tier, Item.Properties properties) {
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
