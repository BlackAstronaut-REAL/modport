package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreEternalEmberstarGenerator extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Obtained by right-clicking the Emberstar Charger starter block with an Unpowered Emberstar and winning the mini-game using Electrified Quartz in the Top Labyrinth")
    );

    public LoreEternalEmberstarGenerator(Item.Properties properties) {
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
