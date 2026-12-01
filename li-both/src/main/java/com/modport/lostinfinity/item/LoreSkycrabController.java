package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSkycrabController extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Summons a Sky Crab to defend an area."),
        Component.literal("Switch modes to control your Sky Crab."),
        Component.literal("The Sky Crab obliterates targets that it detects.")
    );

    public LoreSkycrabController(Item.Properties properties) {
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
