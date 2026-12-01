package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreContainerOfCollectionEmpty extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Collects the souls of creatures you slay."),
        Component.literal("Mobs grant 1 soul, Players Grant 50"),
        Component.literal("Collection Progress: charge / 250")
    );

    public LoreContainerOfCollectionEmpty(Item.Properties properties) {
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
