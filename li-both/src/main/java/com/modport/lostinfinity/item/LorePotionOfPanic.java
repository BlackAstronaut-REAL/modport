package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LorePotionOfPanic extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When drunk, creates a cloud of fear around you."),
        Component.literal("The cloud causes enemies to fear you and your tames."),
        Component.literal("Entities who are afraid of another entity cannot go near them."),
        Component.literal("Entities who are afraid of another entity have a 50% chance to miss attacks on them.")
    );

    public LorePotionOfPanic(Item.Properties properties) {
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
