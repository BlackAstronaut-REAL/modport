package com.modport.lostinfinity.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.core.Holder;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Item;

public final class LoreVampyreonPrimeChestplate extends ArmorItem {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Immune to normal hits.").withStyle(style -> style.withColor(ChatFormatting.GOLD)),
        Component.literal("2% Max HP Damage Reduction Per Piece").withStyle(style -> style.withColor(ChatFormatting.GREEN)),
        Component.literal("Set Bonuses:").withStyle(style -> style.withBold(true)),
        Component.literal("+22% Max HP Damage Reduction").withStyle(style -> style.withColor(ChatFormatting.GREEN)),
        Component.literal("Steal max life constantly from creatures in a large radius.").withStyle(style -> style.withColor(ChatFormatting.RED)),
        Component.literal("Drain heavily increases while you are below 50% life.").withStyle(style -> style.withBold(true))
    );

    public LoreVampyreonPrimeChestplate(Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties) {
        super(material, type, properties);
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
