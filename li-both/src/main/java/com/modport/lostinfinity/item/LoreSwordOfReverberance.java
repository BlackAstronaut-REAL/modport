package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreSwordOfReverberance extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("When held, reduces max health damage taken by 10%."),
        Component.literal("Gain 1 charge per 1% of life taken as damage."),
        Component.literal("Charges: /250. This deals % health damage."),
        Component.literal("Damage is dealt in 10% increments. Deals 33% damage to non-players."),
        Component.literal("Greatly reduces damage from sonic attacks and doubles current charge.")
    );

    public LoreSwordOfReverberance(Tier tier, Item.Properties properties) {
        super(tier, properties);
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
