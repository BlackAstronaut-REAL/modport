package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreSaberClaw extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Deals 20% Max Health Damage"),
        Component.literal("If also wielding a Saber Claw in the offhand:"),
        Component.literal("Deals 60% Max Health Damage Instead"),
        Component.literal("Lifesteals for 100% of Damage Dealt")
    );

    public LoreSaberClaw(Tier tier, Item.Properties properties) {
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
