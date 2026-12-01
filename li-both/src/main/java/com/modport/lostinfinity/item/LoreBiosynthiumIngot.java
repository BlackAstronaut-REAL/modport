package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreBiosynthiumIngot extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Created by right-clicking the Meta Materializer with an Adhesive Fibre while an Olysium Ingot, Detherium Ingot, and Phytrosium Ingot is in the closest box, a Gloom Bulb, Pickle, and Anthocite in the middle box, as well as a sacrifice of 3 mobs or a single player in the farthest box.")
    );

    public LoreBiosynthiumIngot(Item.Properties properties) {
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
