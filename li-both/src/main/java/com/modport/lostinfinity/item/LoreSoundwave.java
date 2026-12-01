package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.Item;

public final class LoreSoundwave extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Shoots echo projectiles."),
        Component.literal("Echo projectiles pierce entities, dealing damage periodically."),
        Component.literal("Echoes can bounce off terrain."),
        Component.literal("Deals 33% Max Health Damage Every 0.5 Seconds"),
        Component.literal("Projectiels Deal True Damage After Bouncing")
    );

    public LoreSoundwave(Item.Properties properties) {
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
