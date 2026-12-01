package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreTeslaTowers extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A scythe imbued with electric magic."),
        Component.literal("Places Tesla Towers that Deal True Damage"),
        Component.literal("Towers can be turned on to damage entities between them."),
        Component.literal("Towers last 60 seconds.")
    );

    public LoreTeslaTowers(Item.Properties properties) {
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
