package com.modport.lostinfinity.registry;

import com.modport.lostinfinity.NeoForgeMod;
import java.util.Map;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.crafting.Ingredient;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModArmorMaterials {
    public static final DeferredRegister<ArmorMaterial> ARMOR_MATERIALS =
        DeferredRegister.create(Registries.ARMOR_MATERIAL, NeoForgeMod.MOD_ID);
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_BIONIC_VEGGITRON_ARMOR =
        ARMOR_MATERIALS.register("bionic_veggitron_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "bionic_veggitron"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_BIONICVEGGITRON_ARMOR =
        ARMOR_MATERIALS.register("bionicveggitron_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "bionicveggitron"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_BLIGHTCYST_ARMOR =
        ARMOR_MATERIALS.register("blightcyst_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "blightcyst"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_BLIGHTCYST_PRIME_ARMOR =
        ARMOR_MATERIALS.register("blightcyst_prime_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "blightcyst_prime"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_CELESTIAL_HEADGUARD_ARMOR =
        ARMOR_MATERIALS.register("celestial_headguard_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "celestial_headguard"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_FILTRATION_MASK_ARMOR =
        ARMOR_MATERIALS.register("filtration_mask_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "filtration_mask"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_GRAVITERIUM_ARMOR =
        ARMOR_MATERIALS.register("graviterium_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "graviterium"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_PLASMYTHIC_ARMOR =
        ARMOR_MATERIALS.register("plasmythic_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "plasmythic"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_SPECTROS_ARMOR =
        ARMOR_MATERIALS.register("spectros_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "spectros"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_SPECTROS_PRIME_ARMOR =
        ARMOR_MATERIALS.register("spectros_prime_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "spectros_prime"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_VAMPYREON_ARMOR =
        ARMOR_MATERIALS.register("vampyreon_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "vampyreon"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_VAMPYREON_PRIME_ARMOR =
        ARMOR_MATERIALS.register("vampyreon_prime_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "vampyreon_prime"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_VITRALITON_ARMOR =
        ARMOR_MATERIALS.register("vitraliton_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "vitraliton"
            ))),
            0F,
            0F
        ));
    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> ARMOR_MATERIAL_VITRALITON_PRIME_ARMOR =
        ARMOR_MATERIALS.register("vitraliton_prime_armor", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, 2,
                ArmorItem.Type.LEGGINGS, 6,
                ArmorItem.Type.CHESTPLATE, 5,
                ArmorItem.Type.HELMET, 2
            ),
            10,
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> Ingredient.of(Items.IRON_INGOT),
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "vitraliton_prime"
            ))),
            0F,
            0F
        ));

    private ModArmorMaterials() {}

    public static void register(IEventBus modEventBus) {
        ARMOR_MATERIALS.register(modEventBus);
    }
}
