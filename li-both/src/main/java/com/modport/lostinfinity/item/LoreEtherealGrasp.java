package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreEtherealGrasp extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Can be channelled to pull all entities where you are looking."),
        Component.literal("Channeling can last forever."),
        Component.literal("Deals 12.5%-100% Max Health Damage twice per second."),
        Component.literal("Damage ramps up the longer you channel."),
        Component.literal("Aquatic")
    );

    public LoreEtherealGrasp(Item.Properties properties) {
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
