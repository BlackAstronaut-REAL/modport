package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreAxiomCelestarium extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held destroys incoming projectiles."),
        Component.literal("At maximum charge, activate to fire a ring of 50% max health damage attacks."),
        Component.literal("Charges: /25")
    );

    public LoreAxiomCelestarium(Item.Properties properties) {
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
