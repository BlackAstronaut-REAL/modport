package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSuperChargedInjection extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Inject another player to grant them Super-Charged."),
        Component.literal("Grants the player 10 lives, 50% dodge change, rapid healing, and a damage aura that deals 25% max health twice a second.")
    );

    public LoreSuperChargedInjection(Item.Properties properties) {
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
