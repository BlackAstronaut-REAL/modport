package com.modport.lostinfinity.item;

import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class LegacyActionGalaxybeacon extends Item {
    private static final List<Component> LEGACY_LORE = List.of(
        Component.literal("Teleports you to the Galaxy Dungeon, located in Nonexistence."),
        Component.literal("The Galaxy Dungeon is where ancient warriors used to train."),
        Component.literal("Strength, Agility and Intelligence are all important in battle.")
    );

    public LegacyActionGalaxybeacon(Item.Properties properties) {
        super(properties);
    }

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {
        ItemStack stack = player.getItemInHand(hand);
        if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {
            String sourceDimension = serverPlayer.level().dimension().location().toString();
            if (sourceDimension.equals("lostinfinity:nonexistence") == false) {
                ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel(ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath("lostinfinity", "nonexistence")));
                if (destination != null) {
                    serverPlayer.teleportTo(destination, 776.0D, 41.0D, 348.0D, Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());
                    return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
                }
            }
            if (sourceDimension.equals("lostinfinity:nonexistence") == true) {
                ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel(Level.OVERWORLD);
                if (destination != null) {
                    serverPlayer.teleportTo(destination, serverPlayer.getX(), serverPlayer.getY(), serverPlayer.getZ(), Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());
                    return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
                }
            }
        }
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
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
