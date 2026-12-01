package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreEmberstorm extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Can be channelled to summon fireballs around you."),
        Component.literal("When you finish channeling, unleash the fireballs where you are looking."),
        Component.literal("Each Fireball does 25% Health True Damage"),
        Component.literal("Fireballs Also Take Away 3 Lives From Multi-Life Creatures"),
        Component.literal("Darkborn")
    );

    public LoreEmberstorm(Item.Properties properties) {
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
