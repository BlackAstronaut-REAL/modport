package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;

public final class LoreWandOfSelfReflection extends BowItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Fires a projectile that explodes shortly after firing."),
        Component.literal("The explosion destroys nearby projectiles."),
        Component.literal("Deal 33% max health damage to the shooter."),
        Component.literal("Shift Fire: Projectile detonates much faster.")
    );

    public LoreWandOfSelfReflection(Item.Properties properties) {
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
