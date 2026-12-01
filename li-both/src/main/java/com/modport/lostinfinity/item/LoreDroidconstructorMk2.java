package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreDroidconstructorMk2 extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Summoned droids have the following:"),
        Component.literal("Increased Damage"),
        Component.literal("Increased Speed"),
        Component.literal("% Health Regeneration"),
        Component.literal("Dashing Ability")
    );

    public LoreDroidconstructorMk2(Item.Properties properties) {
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
