package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreArcOfTheForbidden extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Reflects 70% of Max Health Damage Taken"),
        Component.literal("Ocasionally Blocks a Full Max Health Hit"),
        Component.literal("Fires a Ring of Arc Blasts When Blocking a Hit"),
        Component.literal("Counts as an Arc Blaster"),
        Component.literal("Grants 30% Max Health Damage Reduction While on Cooldown")
    );

    public LoreArcOfTheForbidden(Item.Properties properties) {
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
