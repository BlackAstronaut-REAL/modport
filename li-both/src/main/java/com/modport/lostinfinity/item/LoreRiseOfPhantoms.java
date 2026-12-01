package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreRiseOfPhantoms extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Raises phantoms around you."),
        Component.literal("The longer you channel, the more phantoms that spawn."),
        Component.literal("Phantoms deal 150% Health True Damage."),
        Component.literal("Phantoms take an extra lives off of multi-life creatures."),
        Component.literal("The longer you channel, the more lives phantoms take (max 10)."),
        Component.literal("Darkborn")
    );

    public LoreRiseOfPhantoms(Item.Properties properties) {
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
