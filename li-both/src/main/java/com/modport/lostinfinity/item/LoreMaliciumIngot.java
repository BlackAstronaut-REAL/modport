package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreMaliciumIngot extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Created by right-clicking the Meta Materializer with an External Clovinite Battery while a Noxerium Ingot, Incadium Ingot, and Emberium Ingot is in the closest box, a Ghostly Husk, Flexible Husk, and Corrupted Root in the middle box, as well as a sacrifice of 3 mobs or a single player in the farthest box.")
    );

    public LoreMaliciumIngot(Item.Properties properties) {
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
