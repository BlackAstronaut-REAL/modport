package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreRapierOfRevenge extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 80% max health damage per hit."),
        Component.literal("When taking max health damage that would kill you:"),
        Component.literal("Heal to full."),
        Component.literal("Grant the Racing Heart buff."),
        Component.literal("Deal true damage while the cooldown bar is below 33%.")
    );

    public LoreRapierOfRevenge(Tier tier, Item.Properties properties) {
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
