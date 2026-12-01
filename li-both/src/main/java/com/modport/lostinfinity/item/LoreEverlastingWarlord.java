package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreEverlastingWarlord extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 50% Health True Damage"),
        Component.literal("Lifesteals for 100% of (melee) Damage Dealt"),
        Component.literal("Right Click to dash to a target, dealing an instant ranged hit."),
        Component.literal("Killing a target heals you to full and reduces the level of negative effects.")
    );

    public LoreEverlastingWarlord(Tier tier, Item.Properties properties) {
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
