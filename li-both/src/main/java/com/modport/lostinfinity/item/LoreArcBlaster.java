package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreArcBlaster extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots an electric attack."),
        Component.literal("Attack deals 75% maximum health and applies shock."),
        Component.literal("If shock is already applied, deal 125% damage instead and consume the shock.")
    );

    public LoreArcBlaster(Item.Properties properties) {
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
