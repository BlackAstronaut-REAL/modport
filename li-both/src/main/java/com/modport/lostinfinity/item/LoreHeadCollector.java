package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreHeadCollector extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 10% Max Health Damage"),
        Component.literal("Current Charge: Charge / "),
        Component.literal("With charge:"),
        Component.literal("Collects the head of a player on kill, using a charge."),
        Component.literal("Wearing the collected head is honestly pretty morbid")
    );

    public LoreHeadCollector(Tier tier, Item.Properties properties) {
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
