package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.SwordItem;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;

public final class LoreBladesofconvergence extends SwordItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("A weapon that switches sides when you attack."),
        Component.literal("Blade of Destiny: All nearby players are pulled into the air with you."),
        Component.literal("Blade of Ultimatum: Kills all nearby targets over 100 height.")
    );

    public LoreBladesofconvergence(Tier tier, Item.Properties properties) {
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
