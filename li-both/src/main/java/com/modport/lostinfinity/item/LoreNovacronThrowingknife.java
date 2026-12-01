package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreNovacronThrowingknife extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While Above 80% Life:"),
        Component.literal("Deal 20% Max Health Damage"),
        Component.literal("To Targets Below 50% Health:"),
        Component.literal("Deal 15% Max Health Damage"),
        Component.literal("To Targets Above 50% Health:"),
        Component.literal("While Below 20% Life:"),
        Component.literal("Deal 25% Max Health Damage"),
        Component.literal("Knives Remaining: Knives")
    );

    public LoreNovacronThrowingknife(Tier tier, Item.Properties properties) {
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
