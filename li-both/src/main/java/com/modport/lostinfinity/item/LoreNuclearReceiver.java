package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreNuclearReceiver extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Can place up to 3 Nuclear Bombs which can be detonated."),
        Component.literal("Deals 200% Health True Damage To Nearby Enemies"),
        Component.literal("Deals 400% Max Health Damage In a Giant Radius"),
        Component.literal("Nearby Multi-Life Creatures Lose 8 lives")
    );

    public LoreNuclearReceiver(Item.Properties properties) {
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
