package com.modport.lostinfinity.registry;

import com.modport.lostinfinity.NeoForgeMod;
import com.mojang.brigadier.CommandDispatcher;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.RegisterCommandsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ModGuiCommands {
    private ModGuiCommands() {}

    @SubscribeEvent
    public static void register(RegisterCommandsEvent event) {
        CommandDispatcher<CommandSourceStack> dispatcher = event.getDispatcher();
        var root = Commands.literal("lostinfinity_gui").requires(source -> source.hasPermission(2));
        root = root.then(Commands.literal("fabrication_station_fabrication_station").executes(context -> {
ServerPlayer player = context.getSource().getPlayerOrException();
player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.ConvertedFabricationStationFabricationStationMenu(id, inventory, new SimpleContainer(7), ContainerLevelAccess.NULL), Component.literal("FABRICATION_STATION")));
return 1;
}));
        root = root.then(Commands.literal("item_charger_item_charger").executes(context -> {
ServerPlayer player = context.getSource().getPlayerOrException();
player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.ConvertedItemChargerItemChargerMenu(id, inventory, new SimpleContainer(4), ContainerLevelAccess.NULL), Component.literal("ITEM_CHARGER")));
return 1;
}));
        root = root.then(Commands.literal("portable_beacon_portable_beacon").executes(context -> {
ServerPlayer player = context.getSource().getPlayerOrException();
player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.ConvertedPortableBeaconPortableBeaconMenu(id, inventory, new SimpleContainer(2), ContainerLevelAccess.NULL), Component.literal("PORTABLE_BEACON")));
return 1;
}));
        root = root.then(Commands.literal("supply_deposit_supply_deposit").executes(context -> {
ServerPlayer player = context.getSource().getPlayerOrException();
player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.ConvertedSupplyDepositSupplyDepositMenu(id, inventory, new SimpleContainer(1), ContainerLevelAccess.NULL), Component.literal("SUPPLY_DEPOSIT")));
return 1;
}));
        root = root.then(Commands.literal("supply_store_supply_store").executes(context -> {
ServerPlayer player = context.getSource().getPlayerOrException();
player.openMenu(new SimpleMenuProvider((id, inventory, ignored) -> new ModMenus.ConvertedSupplyStoreSupplyStoreMenu(id, inventory, new SimpleContainer(1), ContainerLevelAccess.NULL), Component.literal("SUPPLY_STORE")));
return 1;
}));
        dispatcher.register(root);
    }
}
