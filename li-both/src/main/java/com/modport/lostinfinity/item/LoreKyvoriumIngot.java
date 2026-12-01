package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreKyvoriumIngot extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Created by right-clicking the Meta Materializer with a Clovinite Power Bank while a Vellorium Ingot, Kylaxium Ingot, and Xerovium Ingot is in the closest box, an Organic Plate, Corrupted Root, and Giant Tentacle in the middle box, as well as a sacrifice of 3 mobs or a single player in the farthest box.")
    );

    public LoreKyvoriumIngot(Item.Properties properties) {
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
