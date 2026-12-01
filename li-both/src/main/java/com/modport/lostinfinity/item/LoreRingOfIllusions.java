package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreRingOfIllusions extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("While this is in your hotbar:"),
        Component.literal("When taking lethal max health damage, teleport home and heal."),
        Component.literal("The damage you would have taken is reflected to the attacker as true damage."),
        Component.literal("Activate this item to teleport back, cursing everything nearby with vulnerability.")
    );

    public LoreRingOfIllusions(Item.Properties properties) {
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
