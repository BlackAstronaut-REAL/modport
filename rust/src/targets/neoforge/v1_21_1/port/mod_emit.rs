//! NeoForge 1.21.1 mod entrypoint and fluid Java emitters.
//!
//! The parent port pipeline supplies normalized fluid records and registration
//! plans; this module owns their target-side mod bootstrap and fluid source.

use super::*;

pub(super) fn generate_mod_entrypoint(
    package: &str,
    mod_id: &str,
    has_armors: bool,
    has_entities: bool,
    has_entity_registry: bool,
    has_block_entities: bool,
    has_guis: bool,
    has_fluids: bool,
    has_multi_life: bool,
    has_damage_policy_bootstrap: bool,
    has_held_item_hooks: bool,
    has_legacy_particles: bool,
    has_creative_tabs: bool,
    has_flammable_blocks: bool,
) -> String {
    let mut body = format!(r#"package {package};

import {package}.registry.ModBlocks;
import {package}.registry.ModItems;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.fml.common.Mod;
"#);
    if has_entity_registry {
        body.push_str(&format!("import {package}.registry.ModEntities;\n"));
    }
    if has_block_entities {
        body.push_str(&format!("import {package}.registry.ModBlockEntities;\n"));
    }
    if has_armors {
        body.push_str(&format!("import {package}.registry.ModArmorMaterials;\n"));
    }
    if has_entities {
        body.push_str(&format!("import {package}.entity.ModEntityAttributes;\n"));
    }
    if has_guis {
        body.push_str(&format!("import {package}.registry.ModMenus;\n"));
    }
    if has_creative_tabs {
        body.push_str(&format!("import {package}.registry.ModCreativeTabs;\n"));
    }
    if has_fluids {
        body.push_str(&format!("import {package}.registry.ModFluids;\n"));
    }
    if has_multi_life {
        body.push_str(&format!("import {package}.combat.MultiLifeEvents;\n"));
    }
    if has_damage_policy_bootstrap {
        body.push_str(&format!("import {package}.combat.DamagePolicyBootstrap;\n"));
    }
    if has_held_item_hooks {
        body.push_str(&format!("import {package}.item.LegacyHeldItemEvents;\n"));
    }
    if has_legacy_particles {
        body.push_str(&format!("import {package}.combat.LegacyParticleRegistry;\n"));
    }
    if has_flammable_blocks {
        body.push_str(&format!("import {package}.registry.ModBlockFlammability;\n"));
    }
    body.push_str(&format!(r#"
@Mod("{mod_id}")
public final class NeoForgeMod {{
    public static final String MOD_ID = "{mod_id}";

    public NeoForgeMod(IEventBus modEventBus) {{
        ModBlocks.register(modEventBus);
"#));
    if has_fluids {
        body.push_str("        ModFluids.register(modEventBus);\n");
    }
    if has_armors {
        body.push_str("        ModArmorMaterials.register(modEventBus);\n");
    }
    body.push_str("        ModItems.register(modEventBus);\n");
    if has_creative_tabs {
        body.push_str("        ModCreativeTabs.register(modEventBus);\n");
    }
    if has_entity_registry {
        body.push_str("        ModEntities.register(modEventBus);\n");
    }
    if has_block_entities {
        body.push_str("        ModBlockEntities.register(modEventBus);\n");
    }
    if has_entities {
        body.push_str("        modEventBus.addListener(ModEntityAttributes::createAttributes);\n");
    }
    if has_guis {
        body.push_str("        ModMenus.register(modEventBus);\n");
    }
    if has_multi_life {
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(MultiLifeEvents::onLivingDeath);\n");
    }
    if has_damage_policy_bootstrap {
        body.push_str("        DamagePolicyBootstrap.register();\n");
    }
    if has_held_item_hooks {
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(LegacyHeldItemEvents::onPlayerTick);\n");
        body.push_str("        net.neoforged.neoforge.common.NeoForge.EVENT_BUS.addListener(LegacyHeldItemEvents::onEntityTick);\n");
    }
    if has_legacy_particles {
        body.push_str("        LegacyParticleRegistry.register(modEventBus);\n");
    }
    if has_flammable_blocks {
        body.push_str("        modEventBus.addListener(ModBlockFlammability::setup);\n");
    }
    body.push_str("    }\n}\n");
    body
}


pub(super) fn generate_mod_fluids_java(package: &str, mod_id: &str, fluids: &[NativeFluidSource]) -> String {
    let mut body = format!(r#"package {package}.registry;

import net.minecraft.core.registries.Registries;
import net.minecraft.world.item.BucketItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.block.LiquidBlock;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.level.material.MapColor;
import net.minecraft.world.level.material.PushReaction;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.fluids.BaseFlowingFluid;
import net.neoforged.neoforge.fluids.FluidType;
import net.neoforged.neoforge.registries.DeferredBlock;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;
import net.neoforged.neoforge.registries.NeoForgeRegistries;

import {package}.NeoForgeMod;

public final class ModFluids {{
    public static final DeferredRegister<FluidType> FLUID_TYPES =
        DeferredRegister.create(NeoForgeRegistries.FLUID_TYPES, NeoForgeMod.MOD_ID);
    public static final DeferredRegister<Fluid> FLUIDS =
        DeferredRegister.create(Registries.FLUID, NeoForgeMod.MOD_ID);
    public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(NeoForgeMod.MOD_ID);
    public static final DeferredRegister.Items ITEMS = DeferredRegister.createItems(NeoForgeMod.MOD_ID);
"#);
    for fluid in fluids {
        let type_field = java_field_name(&fluid.registry_name, "FLUID_TYPE");
        let source_field = java_field_name(&fluid.registry_name, "FLUID");
        let flowing_field = java_field_name(&fluid.registry_name, "FLOWING_FLUID");
        let block_field = java_field_name(&fluid.block_registry_name, "FLUID_BLOCK");
        let bucket_field = java_field_name(&fluid.registry_name, "FLUID_BUCKET");
        let flowing_id = format!("flowing_{}", fluid.registry_name);
        body.push_str(&format!(r#"
    public static final DeferredHolder<FluidType, FluidType> {type_field};
    public static final DeferredHolder<Fluid, BaseFlowingFluid.Source> {source_field};
    public static final DeferredHolder<Fluid, BaseFlowingFluid.Flowing> {flowing_field};
    public static final DeferredBlock<LiquidBlock> {block_field};
    public static final DeferredItem<BucketItem> {bucket_field};
    public static final BaseFlowingFluid.Properties {properties_field};

    static {{
        {type_field} = FLUID_TYPES.register("{fluid_id}", () -> new FluidType(
            FluidType.Properties.create()
                .descriptionId("fluid.{mod_id}.{fluid_id}")
                .canConvertToSource(true)
        ));
        {source_field} = FLUIDS.register("{fluid_id}", ModFluids::{source_factory});
        {flowing_field} = FLUIDS.register("{flowing_id}", ModFluids::{flowing_factory});
        {block_field} = BLOCKS.register("{block_id}", () -> new LiquidBlock(
            ModFluids.{source_field}.get(),
            BlockBehaviour.Properties.of()
                .mapColor(MapColor.WATER)
                .replaceable()
                .noCollission()
                .strength(100.0F)
                .pushReaction(PushReaction.DESTROY)
                .noLootTable()
        ));
        {bucket_field} = ITEMS.register("{bucket_id}", () -> new BucketItem(
            ModFluids.{source_field}.get(),
            new Item.Properties().stacksTo(1).craftRemainder(Items.BUCKET)
        ));
        {properties_field} = new BaseFlowingFluid.Properties(
            ModFluids.{type_field},
            () -> ModFluids.{source_field}.get(),
            () -> ModFluids.{flowing_field}.get()
        ).block(() -> ModFluids.{block_field}.get())
         .bucket(() -> ModFluids.{bucket_field}.get());
    }}

    private static BaseFlowingFluid.Source {source_factory}() {{
        return new BaseFlowingFluid.Source({properties_field});
    }}

    private static BaseFlowingFluid.Flowing {flowing_factory}() {{
        return new BaseFlowingFluid.Flowing({properties_field});
    }}
"#,
            properties_field = format!("{}_PROPERTIES", java_field_name(&fluid.registry_name, "FLUID")),
            source_factory = format!("createSource_{}", java_field_name(&fluid.registry_name, "FLUID")),
            flowing_factory = format!("createFlowing_{}", java_field_name(&fluid.registry_name, "FLUID")),
            fluid_id = fluid.registry_name,
            block_id = fluid.block_registry_name,
            bucket_id = fluid.bucket_registry_name,
        ));
    }
    body.push_str(r#"
    private ModFluids() {}

    public static void register(IEventBus modEventBus) {
        FLUID_TYPES.register(modEventBus);
        FLUIDS.register(modEventBus);
        BLOCKS.register(modEventBus);
        ITEMS.register(modEventBus);
    }
}
"#);
    body
}

pub(super) fn generate_mod_fluid_client_java(package: &str, fluids: &[NativeFluidSource]) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.registry.ModFluids;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.extensions.common.IClientFluidTypeExtensions;
import net.neoforged.neoforge.client.extensions.common.RegisterClientExtensionsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModFluidClient {{
    private ModFluidClient() {{}}

    @SubscribeEvent
    public static void registerFluidExtensions(RegisterClientExtensionsEvent event) {{
"#);
    for fluid in fluids {
        let type_field = java_field_name(&fluid.registry_name, "FLUID_TYPE");
        body.push_str(&format!(r#"
        event.registerFluidType(new IClientFluidTypeExtensions() {{
            @Override
            public ResourceLocation getStillTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{still}");
            }}

            @Override
            public ResourceLocation getFlowingTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{flowing}");
            }}
"#,
            still = fluid.still_texture,
            flowing = fluid.flowing_texture
        ));
        if let Some(overlay) = fluid.overlay_texture.as_deref() {
            body.push_str(&format!(r#"
            @Override
            public ResourceLocation getOverlayTexture() {{
                return ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "{overlay}");
            }}
"#, overlay = overlay));
        }
        body.push_str(&format!(r#"
        }}, ModFluids.{type_field});
"#));
    }
    body.push_str(r#"    }
}
"#);
    body
}
