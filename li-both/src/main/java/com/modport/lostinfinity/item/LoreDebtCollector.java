package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDebtCollector extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A very magical scythe."),
        Component.literal("When taking lethal damage, if there is a close enemy make them pay your debt instead."),
        Component.literal("Paying a debt deals 200% life as true damage."),
        Component.literal("Paying a debt takes 5 lives off creatures with multiple lives."),
        Component.literal("When a debt is paid, you heal to full health."),
        Component.literal("Gain 3 seconds of immunity while a debt is paid.")
    );

    public LoreDebtCollector(Item.Properties properties) {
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
