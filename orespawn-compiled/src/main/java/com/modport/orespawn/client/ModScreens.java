package com.modport.orespawn.client;

import com.modport.orespawn.NeoForgeMod;
import com.modport.orespawn.registry.ModMenus;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Inventory;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterMenuScreensEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModScreens {
    private ModScreens() {}

    @SubscribeEvent
    public static void register(RegisterMenuScreensEvent event) {
        event.register(ModMenus.MENU_ORESPAWN_CRYSTALFURNACEBLOCK_0.get(), ConvertedOrespawnCrystalfurnaceblock0Screen::new);
        event.register(ModMenus.MENU_ORESPAWN_CRYSTALFURNACEONBLOCK_0.get(), ConvertedOrespawnCrystalfurnaceonblock0Screen::new);
        event.register(ModMenus.MENU_ORESPAWN_CRYSTALWORKBENCHBLOCK_1.get(), ConvertedOrespawnCrystalworkbenchblock1Screen::new);
    }

    public static final class ConvertedOrespawnCrystalfurnaceblock0Screen extends AbstractContainerScreen<ModMenus.ConvertedOrespawnCrystalfurnaceblock0Menu> {
    private static final ResourceLocation TEXTURE_GUI_ORESPAWN_CRYSTALFURNACEBLOCK_0 = ResourceLocation.fromNamespaceAndPath("minecraft", "textures/gui/container/furnace.png");
        public ConvertedOrespawnCrystalfurnaceblock0Screen(ModMenus.ConvertedOrespawnCrystalfurnaceblock0Menu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_ORESPAWN_CRYSTALFURNACEBLOCK_0, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedOrespawnCrystalfurnaceonblock0Screen extends AbstractContainerScreen<ModMenus.ConvertedOrespawnCrystalfurnaceonblock0Menu> {
    private static final ResourceLocation TEXTURE_GUI_ORESPAWN_CRYSTALFURNACEONBLOCK_0 = ResourceLocation.fromNamespaceAndPath("minecraft", "textures/gui/container/furnace.png");
        public ConvertedOrespawnCrystalfurnaceonblock0Screen(ModMenus.ConvertedOrespawnCrystalfurnaceonblock0Menu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_ORESPAWN_CRYSTALFURNACEONBLOCK_0, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }

    public static final class ConvertedOrespawnCrystalworkbenchblock1Screen extends AbstractContainerScreen<ModMenus.ConvertedOrespawnCrystalworkbenchblock1Menu> {
    private static final ResourceLocation TEXTURE_GUI_ORESPAWN_CRYSTALWORKBENCHBLOCK_1 = ResourceLocation.fromNamespaceAndPath("minecraft", "textures/gui/container/crafting_table.png");
        public ConvertedOrespawnCrystalworkbenchblock1Screen(ModMenus.ConvertedOrespawnCrystalworkbenchblock1Menu menu, Inventory playerInventory, Component title) {
            super(menu, playerInventory, title);
            this.imageWidth = 176;
            this.imageHeight = 166;
        }

        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {
            graphics.blit(TEXTURE_GUI_ORESPAWN_CRYSTALWORKBENCHBLOCK_1, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);
        }
    }
}
