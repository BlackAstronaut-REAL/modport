package com.modport.orespawn.client;

import com.modport.orespawn.NeoForgeMod;
import com.modport.orespawn.entity.*;
import com.modport.orespawn.registry.ModEntities;
import com.modport.orespawn.client.model.*;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.ThrownItemRenderer;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModEntityRenderers {
    private ModEntityRenderers() {}

    // Legacy ModelBiped textures are 64x32; the vanilla player layer expects a 64x64 skin
    // and would sample empty space for the left limbs. Fallback humanoids bake one
    // of these layers, picked from the texture's real height.
    public static final ModelLayerLocation LEGACY_BIPED_64X32 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x32"), "main");
    public static final ModelLayerLocation LEGACY_BIPED_64X64 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x64"), "main");

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(LEGACY_BIPED_64X32, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 32));
        event.registerLayerDefinition(LEGACY_BIPED_64X64, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 64));
        event.registerLayerDefinition(ConvertedAlienModel.LAYER_LOCATION, ConvertedAlienModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedAlosaurusModel.LAYER_LOCATION, ConvertedAlosaurusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAntModel.LAYER_LOCATION, ConvertedEntityAntModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedAttackSquidModel.LAYER_LOCATION, ConvertedAttackSquidModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSpyroModel.LAYER_LOCATION, ConvertedSpyroModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedBaryonyxModel.LAYER_LOCATION, ConvertedBaryonyxModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedBasiliskModel.LAYER_LOCATION, ConvertedBasiliskModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedBeaverModel.LAYER_LOCATION, ConvertedBeaverModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedBeeModel.LAYER_LOCATION, ConvertedBeeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCockateilModel.LAYER_LOCATION, ConvertedCockateilModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRobot1Model.LAYER_LOCATION, ConvertedRobot1Model::createBodyLayer);
        event.registerLayerDefinition(ConvertedBrutalflyModel.LAYER_LOCATION, ConvertedBrutalflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityButterflyModel.LAYER_LOCATION, ConvertedEntityButterflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCamarasaurusModel.LAYER_LOCATION, ConvertedCamarasaurusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCassowaryModel.LAYER_LOCATION, ConvertedCassowaryModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCaterKillerModel.LAYER_LOCATION, ConvertedCaterKillerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCaveFisherModel.LAYER_LOCATION, ConvertedCaveFisherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCephadromeModel.LAYER_LOCATION, ConvertedCephadromeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedChipmunkModel.LAYER_LOCATION, ConvertedChipmunkModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCliffRacerModel.LAYER_LOCATION, ConvertedCliffRacerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCloudSharkModel.LAYER_LOCATION, ConvertedCloudSharkModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCoinModel.LAYER_LOCATION, ConvertedCoinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCrabModel.LAYER_LOCATION, ConvertedCrabModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCreepingHorrorModel.LAYER_LOCATION, ConvertedCreepingHorrorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCricketModel.LAYER_LOCATION, ConvertedCricketModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedBandPModel.LAYER_LOCATION, ConvertedBandPModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedCryolophosaurusModel.LAYER_LOCATION, ConvertedCryolophosaurusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedUrchinModel.LAYER_LOCATION, ConvertedUrchinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedDragonModel.LAYER_LOCATION, ConvertedDragonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedDragonflyModel.LAYER_LOCATION, ConvertedDragonflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedDungeonBeastModel.LAYER_LOCATION, ConvertedDungeonBeastModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEasterBunnyModel.LAYER_LOCATION, ConvertedEasterBunnyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEmperorScorpionModel.LAYER_LOCATION, ConvertedEmperorScorpionModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEnderKnightModel.LAYER_LOCATION, ConvertedEnderKnightModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEnderReaperModel.LAYER_LOCATION, ConvertedEnderReaperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedFairyModel.LAYER_LOCATION, ConvertedFairyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedFireflyModel.LAYER_LOCATION, ConvertedFireflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedFlounderModel.LAYER_LOCATION, ConvertedFlounderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedFrogModel.LAYER_LOCATION, ConvertedFrogModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGazelleModel.LAYER_LOCATION, ConvertedGazelleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGhostModel.LAYER_LOCATION, ConvertedGhostModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGhostSkellyModel.LAYER_LOCATION, ConvertedGhostSkellyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGoldFishModel.LAYER_LOCATION, ConvertedGoldFishModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedHammerheadModel.LAYER_LOCATION, ConvertedHammerheadModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedHerculesBeetleModel.LAYER_LOCATION, ConvertedHerculesBeetleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedElevatorModel.LAYER_LOCATION, ConvertedElevatorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedHydroliscModel.LAYER_LOCATION, ConvertedHydroliscModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedIrukandjiModel.LAYER_LOCATION, ConvertedIrukandjiModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedIslandModel.LAYER_LOCATION, ConvertedIslandModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedIslandTooModel.LAYER_LOCATION, ConvertedIslandTooModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGiantRobotModel.LAYER_LOCATION, ConvertedGiantRobotModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTrooperBugModel.LAYER_LOCATION, ConvertedTrooperBugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedKyuubiModel.LAYER_LOCATION, ConvertedKyuubiModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedWormLargeModel.LAYER_LOCATION, ConvertedWormLargeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedLeafMonsterModel.LAYER_LOCATION, ConvertedLeafMonsterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedLeonModel.LAYER_LOCATION, ConvertedLeonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedLizardModel.LAYER_LOCATION, ConvertedLizardModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedLurkingTerrorModel.LAYER_LOCATION, ConvertedLurkingTerrorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedMantisModel.LAYER_LOCATION, ConvertedMantisModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedWormMediumModel.LAYER_LOCATION, ConvertedWormMediumModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGodzillaModel.LAYER_LOCATION, ConvertedGodzillaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedMolenoidModel.LAYER_LOCATION, ConvertedMolenoidModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMosquitoModel.LAYER_LOCATION, ConvertedEntityMosquitoModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLunaMothModel.LAYER_LOCATION, ConvertedEntityLunaMothModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedMothraModel.LAYER_LOCATION, ConvertedMothraModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedNastysaurusModel.LAYER_LOCATION, ConvertedNastysaurusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedPitchBlackModel.LAYER_LOCATION, ConvertedPitchBlackModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedOstrichModel.LAYER_LOCATION, ConvertedOstrichModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedPeacockModel.LAYER_LOCATION, ConvertedPeacockModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedPointysaurusModel.LAYER_LOCATION, ConvertedPointysaurusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedPurplePowerModel.LAYER_LOCATION, ConvertedPurplePowerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRainbowAntModel.LAYER_LOCATION, ConvertedEntityRainbowAntModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRatModel.LAYER_LOCATION, ConvertedRatModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRedAntModel.LAYER_LOCATION, ConvertedEntityRedAntModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRobot3Model.LAYER_LOCATION, ConvertedRobot3Model::createBodyLayer);
        event.registerLayerDefinition(ConvertedRobot2Model.LAYER_LOCATION, ConvertedRobot2Model::createBodyLayer);
        event.registerLayerDefinition(ConvertedRobot5Model.LAYER_LOCATION, ConvertedRobot5Model::createBodyLayer);
        event.registerLayerDefinition(ConvertedRobot4Model.LAYER_LOCATION, ConvertedRobot4Model::createBodyLayer);
        event.registerLayerDefinition(ConvertedAntRobotModel.LAYER_LOCATION, ConvertedAntRobotModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSpiderRobotModel.LAYER_LOCATION, ConvertedSpiderRobotModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRockBaseModel.LAYER_LOCATION, ConvertedRockBaseModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRotatorModel.LAYER_LOCATION, ConvertedRotatorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRubberDuckyModel.LAYER_LOCATION, ConvertedRubberDuckyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedRubyBirdModel.LAYER_LOCATION, ConvertedRubyBirdModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedScorpionModel.LAYER_LOCATION, ConvertedScorpionModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSeaMonsterModel.LAYER_LOCATION, ConvertedSeaMonsterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSeaViperModel.LAYER_LOCATION, ConvertedSeaViperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSkateModel.LAYER_LOCATION, ConvertedSkateModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedWormSmallModel.LAYER_LOCATION, ConvertedWormSmallModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedSpitBugModel.LAYER_LOCATION, ConvertedSpitBugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedStinkBugModel.LAYER_LOCATION, ConvertedStinkBugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedStinkyModel.LAYER_LOCATION, ConvertedStinkyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTRexModel.LAYER_LOCATION, ConvertedTRexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTshirtModel.LAYER_LOCATION, ConvertedTshirtModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTermiteModel.LAYER_LOCATION, ConvertedTermiteModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTerribleTerrorModel.LAYER_LOCATION, ConvertedTerribleTerrorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTheKingModel.LAYER_LOCATION, ConvertedTheKingModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedKrakenModel.LAYER_LOCATION, ConvertedKrakenModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedThePrinceModel.LAYER_LOCATION, ConvertedThePrinceModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedThePrincessModel.LAYER_LOCATION, ConvertedThePrincessModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTheQueenModel.LAYER_LOCATION, ConvertedTheQueenModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedThePrinceAdultModel.LAYER_LOCATION, ConvertedThePrinceAdultModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedThePrinceTeenModel.LAYER_LOCATION, ConvertedThePrinceTeenModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedTriffidModel.LAYER_LOCATION, ConvertedTriffidModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityUnstableAntModel.LAYER_LOCATION, ConvertedEntityUnstableAntModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedVelocityRaptorModel.LAYER_LOCATION, ConvertedVelocityRaptorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedVortexModel.LAYER_LOCATION, ConvertedVortexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedWaterDragonModel.LAYER_LOCATION, ConvertedWaterDragonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedWhaleModel.LAYER_LOCATION, ConvertedWhaleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedGammaMetroidModel.LAYER_LOCATION, ConvertedGammaMetroidModel::createBodyLayer);
    }

    @SubscribeEvent
    public static void register(EntityRenderersEvent.RegisterRenderers event) {
        event.registerEntityRenderer(ModEntities.ENTITY_ACID.get(), context -> new MobRenderer<ConvertedAcid, HumanoidModel<ConvertedAcid>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedAcid entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ALIEN.get(), context -> new MobRenderer<ConvertedAlien, ConvertedAlienModel<ConvertedAlien>>(context, new ConvertedAlienModel<>(context.bakeLayer(ConvertedAlienModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedAlien entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ALOSAURUS.get(), context -> new MobRenderer<ConvertedAlosaurus, ConvertedAlosaurusModel<ConvertedAlosaurus>>(context, new ConvertedAlosaurusModel<>(context.bakeLayer(ConvertedAlosaurusModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedAlosaurus entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "alosaurus.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ANT.get(), context -> new MobRenderer<ConvertedEntityAnt, ConvertedEntityAntModel<ConvertedEntityAnt>>(context, new ConvertedEntityAntModel<>(context.bakeLayer(ConvertedEntityAntModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAnt entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_APPLE_COW.get(), context -> new MobRenderer<ConvertedRedCow, HumanoidModel<ConvertedRedCow>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRedCow entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "crystal_cow.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ATTACK_SQUID.get(), context -> new MobRenderer<ConvertedAttackSquid, ConvertedAttackSquidModel<ConvertedAttackSquid>>(context, new ConvertedAttackSquidModel<>(context.bakeLayer(ConvertedAttackSquidModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedAttackSquid entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BABY_DRAGON.get(), context -> new MobRenderer<ConvertedSpyro, ConvertedSpyroModel<ConvertedSpyro>>(context, new ConvertedSpyroModel<>(context.bakeLayer(ConvertedSpyroModel.LAYER_LOCATION)), 0.6499999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSpyro entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "spyrotexture.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BARYONYX.get(), context -> new MobRenderer<ConvertedBaryonyx, ConvertedBaryonyxModel<ConvertedBaryonyx>>(context, new ConvertedBaryonyxModel<>(context.bakeLayer(ConvertedBaryonyxModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBaryonyx entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BASILISK.get(), context -> new MobRenderer<ConvertedBasilisk, ConvertedBasiliskModel<ConvertedBasilisk>>(context, new ConvertedBasiliskModel<>(context.bakeLayer(ConvertedBasiliskModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBasilisk entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "basilisk.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BEAVER.get(), context -> new MobRenderer<ConvertedBeaver, ConvertedBeaverModel<ConvertedBeaver>>(context, new ConvertedBeaverModel<>(context.bakeLayer(ConvertedBeaverModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBeaver entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BEE.get(), context -> new MobRenderer<ConvertedBee, ConvertedBeeModel<ConvertedBee>>(context, new ConvertedBeeModel<>(context.bakeLayer(ConvertedBeeModel.LAYER_LOCATION)), 0.8999999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBee entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BIRD.get(), context -> new MobRenderer<ConvertedCockateil, ConvertedCockateilModel<ConvertedCockateil>>(context, new ConvertedCockateilModel<>(context.bakeLayer(ConvertedCockateilModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCockateil entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BOMB_OMB.get(), context -> new MobRenderer<ConvertedRobot1, ConvertedRobot1Model<ConvertedRobot1>>(context, new ConvertedRobot1Model<>(context.bakeLayer(ConvertedRobot1Model.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRobot1 entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BOYFRIEND.get(), context -> new MobRenderer<ConvertedBoyfriend, HumanoidModel<ConvertedBoyfriend>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBoyfriend entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BRUTALFLY.get(), context -> new MobRenderer<ConvertedBrutalfly, ConvertedBrutalflyModel<ConvertedBrutalfly>>(context, new ConvertedBrutalflyModel<>(context.bakeLayer(ConvertedBrutalflyModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBrutalfly entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BUTTERFLY.get(), context -> new MobRenderer<ConvertedEntityButterfly, ConvertedEntityButterflyModel<ConvertedEntityButterfly>>(context, new ConvertedEntityButterflyModel<>(context.bakeLayer(ConvertedEntityButterflyModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityButterfly entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CAMARASAURUS.get(), context -> new MobRenderer<ConvertedCamarasaurus, ConvertedCamarasaurusModel<ConvertedCamarasaurus>>(context, new ConvertedCamarasaurusModel<>(context.bakeLayer(ConvertedCamarasaurusModel.LAYER_LOCATION)), 0.6499999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCamarasaurus entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "camarasaurus.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CASSOWARY.get(), context -> new MobRenderer<ConvertedCassowary, ConvertedCassowaryModel<ConvertedCassowary>>(context, new ConvertedCassowaryModel<>(context.bakeLayer(ConvertedCassowaryModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCassowary entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CATERKILLER.get(), context -> new MobRenderer<ConvertedCaterKiller, ConvertedCaterKillerModel<ConvertedCaterKiller>>(context, new ConvertedCaterKillerModel<>(context.bakeLayer(ConvertedCaterKillerModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCaterKiller entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CAVEFISHER.get(), context -> new MobRenderer<ConvertedCaveFisher, ConvertedCaveFisherModel<ConvertedCaveFisher>>(context, new ConvertedCaveFisherModel<>(context.bakeLayer(ConvertedCaveFisherModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCaveFisher entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CEPHADROME.get(), context -> new MobRenderer<ConvertedCephadrome, ConvertedCephadromeModel<ConvertedCephadrome>>(context, new ConvertedCephadromeModel<>(context.bakeLayer(ConvertedCephadromeModel.LAYER_LOCATION)), 1.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCephadrome entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CHIPMUNK.get(), context -> new MobRenderer<ConvertedChipmunk, ConvertedChipmunkModel<ConvertedChipmunk>>(context, new ConvertedChipmunkModel<>(context.bakeLayer(ConvertedChipmunkModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedChipmunk entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "chipmunktexture.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLIFF_RACER.get(), context -> new MobRenderer<ConvertedCliffRacer, ConvertedCliffRacerModel<ConvertedCliffRacer>>(context, new ConvertedCliffRacerModel<>(context.bakeLayer(ConvertedCliffRacerModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCliffRacer entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLOUD_SHARK.get(), context -> new MobRenderer<ConvertedCloudShark, ConvertedCloudSharkModel<ConvertedCloudShark>>(context, new ConvertedCloudSharkModel<>(context.bakeLayer(ConvertedCloudSharkModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCloudShark entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_COIN.get(), context -> new MobRenderer<ConvertedCoin, ConvertedCoinModel<ConvertedCoin>>(context, new ConvertedCoinModel<>(context.bakeLayer(ConvertedCoinModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCoin entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRAB.get(), context -> new MobRenderer<ConvertedCrab, ConvertedCrabModel<ConvertedCrab>>(context, new ConvertedCrabModel<>(context.bakeLayer(ConvertedCrabModel.LAYER_LOCATION)), 0.9900000095367432F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCrab entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CREEPING_HORROR.get(), context -> new MobRenderer<ConvertedCreepingHorror, ConvertedCreepingHorrorModel<ConvertedCreepingHorror>>(context, new ConvertedCreepingHorrorModel<>(context.bakeLayer(ConvertedCreepingHorrorModel.LAYER_LOCATION)), 0.44999998807907104F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCreepingHorror entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRICKET.get(), context -> new MobRenderer<ConvertedCricket, ConvertedCricketModel<ConvertedCricket>>(context, new ConvertedCricketModel<>(context.bakeLayer(ConvertedCricketModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCricket entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRIMINAL.get(), context -> new MobRenderer<ConvertedBandP, ConvertedBandPModel<ConvertedBandP>>(context, new ConvertedBandPModel<>(context.bakeLayer(ConvertedBandPModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedBandP entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRYOLOPHOSAURUS.get(), context -> new MobRenderer<ConvertedCryolophosaurus, ConvertedCryolophosaurusModel<ConvertedCryolophosaurus>>(context, new ConvertedCryolophosaurusModel<>(context.bakeLayer(ConvertedCryolophosaurusModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCryolophosaurus entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "cryolophosaurus.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRYSTAL_APPLE_COW.get(), context -> new MobRenderer<ConvertedCrystalCow, HumanoidModel<ConvertedCrystalCow>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedCrystalCow entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "crystal_cow.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRYSTAL_URCHIN.get(), context -> new MobRenderer<ConvertedUrchin, ConvertedUrchinModel<ConvertedUrchin>>(context, new ConvertedUrchinModel<>(context.bakeLayer(ConvertedUrchinModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedUrchin entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEADIRUKANDJI.get(), context -> new MobRenderer<ConvertedDeadIrukandji, HumanoidModel<ConvertedDeadIrukandji>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedDeadIrukandji entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DRAGON.get(), context -> new MobRenderer<ConvertedDragon, ConvertedDragonModel<ConvertedDragon>>(context, new ConvertedDragonModel<>(context.bakeLayer(ConvertedDragonModel.LAYER_LOCATION)), 1.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedDragon entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DRAGONFLY.get(), context -> new MobRenderer<ConvertedDragonfly, ConvertedDragonflyModel<ConvertedDragonfly>>(context, new ConvertedDragonflyModel<>(context.bakeLayer(ConvertedDragonflyModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedDragonfly entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "dragonfly.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DUNGEON_BEAST.get(), context -> new MobRenderer<ConvertedDungeonBeast, ConvertedDungeonBeastModel<ConvertedDungeonBeast>>(context, new ConvertedDungeonBeastModel<>(context.bakeLayer(ConvertedDungeonBeastModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedDungeonBeast entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EASTER_BUNNY.get(), context -> new MobRenderer<ConvertedEasterBunny, ConvertedEasterBunnyModel<ConvertedEasterBunny>>(context, new ConvertedEasterBunnyModel<>(context.bakeLayer(ConvertedEasterBunnyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEasterBunny entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EMPEROR_SCORPION.get(), context -> new MobRenderer<ConvertedEmperorScorpion, ConvertedEmperorScorpionModel<ConvertedEmperorScorpion>>(context, new ConvertedEmperorScorpionModel<>(context.bakeLayer(ConvertedEmperorScorpionModel.LAYER_LOCATION)), 0.949999988079071F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEmperorScorpion entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "emperorscorpion.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ENCHANTED_GOLDEN_APPLE_COW.get(), context -> new MobRenderer<ConvertedEnchantedCow, HumanoidModel<ConvertedEnchantedCow>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEnchantedCow entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "crystal_cow.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ENDER_KNIGHT.get(), context -> new MobRenderer<ConvertedEnderKnight, ConvertedEnderKnightModel<ConvertedEnderKnight>>(context, new ConvertedEnderKnightModel<>(context.bakeLayer(ConvertedEnderKnightModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEnderKnight entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ENDER_REAPER.get(), context -> new MobRenderer<ConvertedEnderReaper, ConvertedEnderReaperModel<ConvertedEnderReaper>>(context, new ConvertedEnderReaperModel<>(context.bakeLayer(ConvertedEnderReaperModel.LAYER_LOCATION)), 0.20000000298023224F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEnderReaper entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FAIRY.get(), context -> new MobRenderer<ConvertedFairy, ConvertedFairyModel<ConvertedFairy>>(context, new ConvertedFairyModel<>(context.bakeLayer(ConvertedFairyModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedFairy entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FIREFLY.get(), context -> new MobRenderer<ConvertedFirefly, ConvertedFireflyModel<ConvertedFirefly>>(context, new ConvertedFireflyModel<>(context.bakeLayer(ConvertedFireflyModel.LAYER_LOCATION)), 0.20000000298023224F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedFirefly entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLOUNDER.get(), context -> new MobRenderer<ConvertedFlounder, ConvertedFlounderModel<ConvertedFlounder>>(context, new ConvertedFlounderModel<>(context.bakeLayer(ConvertedFlounderModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedFlounder entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FROG.get(), context -> new MobRenderer<ConvertedFrog, ConvertedFrogModel<ConvertedFrog>>(context, new ConvertedFrogModel<>(context.bakeLayer(ConvertedFrogModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedFrog entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GAZELLE.get(), context -> new MobRenderer<ConvertedGazelle, ConvertedGazelleModel<ConvertedGazelle>>(context, new ConvertedGazelleModel<>(context.bakeLayer(ConvertedGazelleModel.LAYER_LOCATION)), 0.44999998807907104F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGazelle entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GHOST.get(), context -> new MobRenderer<ConvertedGhost, ConvertedGhostModel<ConvertedGhost>>(context, new ConvertedGhostModel<>(context.bakeLayer(ConvertedGhostModel.LAYER_LOCATION)), 0F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGhost entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GHOST_PUMPKIN_SKELLY.get(), context -> new MobRenderer<ConvertedGhostSkelly, ConvertedGhostSkellyModel<ConvertedGhostSkelly>>(context, new ConvertedGhostSkellyModel<>(context.bakeLayer(ConvertedGhostSkellyModel.LAYER_LOCATION)), 0F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGhostSkelly entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GIRLFRIEND.get(), context -> new MobRenderer<ConvertedGirlfriend, HumanoidModel<ConvertedGirlfriend>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGirlfriend entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GOLD_FISH.get(), context -> new MobRenderer<ConvertedGoldFish, ConvertedGoldFishModel<ConvertedGoldFish>>(context, new ConvertedGoldFishModel<>(context.bakeLayer(ConvertedGoldFishModel.LAYER_LOCATION)), 0.20000000298023224F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGoldFish entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GOLDEN_APPLE_COW.get(), context -> new MobRenderer<ConvertedGoldCow, HumanoidModel<ConvertedGoldCow>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGoldCow entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "crystal_cow.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HAMMERHEAD.get(), context -> new MobRenderer<ConvertedHammerhead, ConvertedHammerheadModel<ConvertedHammerhead>>(context, new ConvertedHammerheadModel<>(context.bakeLayer(ConvertedHammerheadModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedHammerhead entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HERCULES_BEETLE.get(), context -> new MobRenderer<ConvertedHerculesBeetle, ConvertedHerculesBeetleModel<ConvertedHerculesBeetle>>(context, new ConvertedHerculesBeetleModel<>(context.bakeLayer(ConvertedHerculesBeetleModel.LAYER_LOCATION)), 0.9900000095367432F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedHerculesBeetle entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HOVERBOARD.get(), context -> new MobRenderer<ConvertedElevator, ConvertedElevatorModel<ConvertedElevator>>(context, new ConvertedElevatorModel<>(context.bakeLayer(ConvertedElevatorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedElevator entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HYDROLISC.get(), context -> new MobRenderer<ConvertedHydrolisc, ConvertedHydroliscModel<ConvertedHydrolisc>>(context, new ConvertedHydroliscModel<>(context.bakeLayer(ConvertedHydroliscModel.LAYER_LOCATION)), 0.6499999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedHydrolisc entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "hydrolisc.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ICEBALL.get(), context -> new MobRenderer<ConvertedIceBall, HumanoidModel<ConvertedIceBall>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedIceBall entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_IRUKANDJI.get(), context -> new MobRenderer<ConvertedIrukandji, ConvertedIrukandjiModel<ConvertedIrukandji>>(context, new ConvertedIrukandjiModel<>(context.bakeLayer(ConvertedIrukandjiModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedIrukandji entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ISLAND.get(), context -> new MobRenderer<ConvertedIsland, ConvertedIslandModel<ConvertedIsland>>(context, new ConvertedIslandModel<>(context.bakeLayer(ConvertedIslandModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedIsland entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ISLANDTOO.get(), context -> new MobRenderer<ConvertedIslandToo, ConvertedIslandTooModel<ConvertedIslandToo>>(context, new ConvertedIslandTooModel<>(context.bakeLayer(ConvertedIslandTooModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedIslandToo entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_JEFFERY.get(), context -> new MobRenderer<ConvertedGiantRobot, ConvertedGiantRobotModel<ConvertedGiantRobot>>(context, new ConvertedGiantRobotModel<>(context.bakeLayer(ConvertedGiantRobotModel.LAYER_LOCATION)), 0.9900000095367432F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGiantRobot entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_JUMPY_BUG.get(), context -> new MobRenderer<ConvertedTrooperBug, ConvertedTrooperBugModel<ConvertedTrooperBug>>(context, new ConvertedTrooperBugModel<>(context.bakeLayer(ConvertedTrooperBugModel.LAYER_LOCATION)), 0.949999988079071F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTrooperBug entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_KINGHEAD.get(), context -> new MobRenderer<ConvertedKingHead, HumanoidModel<ConvertedKingHead>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedKingHead entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_KYUUBI.get(), context -> new MobRenderer<ConvertedKyuubi, ConvertedKyuubiModel<ConvertedKyuubi>>(context, new ConvertedKyuubiModel<>(context.bakeLayer(ConvertedKyuubiModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedKyuubi entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LARGE_WORM.get(), context -> new MobRenderer<ConvertedWormLarge, ConvertedWormLargeModel<ConvertedWormLarge>>(context, new ConvertedWormLargeModel<>(context.bakeLayer(ConvertedWormLargeModel.LAYER_LOCATION)), 0.8999999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedWormLarge entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEAF_MONSTER.get(), context -> new MobRenderer<ConvertedLeafMonster, ConvertedLeafMonsterModel<ConvertedLeafMonster>>(context, new ConvertedLeafMonsterModel<>(context.bakeLayer(ConvertedLeafMonsterModel.LAYER_LOCATION)), 0.6499999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedLeafMonster entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEONOPTERYX.get(), context -> new MobRenderer<ConvertedLeon, ConvertedLeonModel<ConvertedLeon>>(context, new ConvertedLeonModel<>(context.bakeLayer(ConvertedLeonModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedLeon entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LIZARD.get(), context -> new MobRenderer<ConvertedLizard, ConvertedLizardModel<ConvertedLizard>>(context, new ConvertedLizardModel<>(context.bakeLayer(ConvertedLizardModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedLizard entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LURKING_TERROR.get(), context -> new MobRenderer<ConvertedLurkingTerror, ConvertedLurkingTerrorModel<ConvertedLurkingTerror>>(context, new ConvertedLurkingTerrorModel<>(context.bakeLayer(ConvertedLurkingTerrorModel.LAYER_LOCATION)), 0.44999998807907104F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedLurkingTerror entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MANTIS.get(), context -> new MobRenderer<ConvertedMantis, ConvertedMantisModel<ConvertedMantis>>(context, new ConvertedMantisModel<>(context.bakeLayer(ConvertedMantisModel.LAYER_LOCATION)), 0.8999999761581421F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedMantis entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MEDIUM_WORM.get(), context -> new MobRenderer<ConvertedWormMedium, ConvertedWormMediumModel<ConvertedWormMedium>>(context, new ConvertedWormMediumModel<>(context.bakeLayer(ConvertedWormMediumModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedWormMedium entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOBZILLA.get(), context -> new MobRenderer<ConvertedGodzilla, ConvertedGodzillaModel<ConvertedGodzilla>>(context, new ConvertedGodzillaModel<>(context.bakeLayer(ConvertedGodzillaModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGodzilla entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOBZILLAHEAD.get(), context -> new MobRenderer<ConvertedGodzillaHead, HumanoidModel<ConvertedGodzillaHead>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGodzillaHead entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOLENOID.get(), context -> new MobRenderer<ConvertedMolenoid, ConvertedMolenoidModel<ConvertedMolenoid>>(context, new ConvertedMolenoidModel<>(context.bakeLayer(ConvertedMolenoidModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedMolenoid entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOSQUITO.get(), context -> new MobRenderer<ConvertedEntityMosquito, ConvertedEntityMosquitoModel<ConvertedEntityMosquito>>(context, new ConvertedEntityMosquitoModel<>(context.bakeLayer(ConvertedEntityMosquitoModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMosquito entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "mosquito.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOTH.get(), context -> new MobRenderer<ConvertedEntityLunaMoth, ConvertedEntityLunaMothModel<ConvertedEntityLunaMoth>>(context, new ConvertedEntityLunaMothModel<>(context.bakeLayer(ConvertedEntityLunaMothModel.LAYER_LOCATION)), 0.4000000059604645F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLunaMoth entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MOTHRA.get(), context -> new MobRenderer<ConvertedMothra, ConvertedMothraModel<ConvertedMothra>>(context, new ConvertedMothraModel<>(context.bakeLayer(ConvertedMothraModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedMothra entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NASTYSAURUS.get(), context -> new MobRenderer<ConvertedNastysaurus, ConvertedNastysaurusModel<ConvertedNastysaurus>>(context, new ConvertedNastysaurusModel<>(context.bakeLayer(ConvertedNastysaurusModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedNastysaurus entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NIGHTMARE.get(), context -> new MobRenderer<ConvertedPitchBlack, ConvertedPitchBlackModel<ConvertedPitchBlack>>(context, new ConvertedPitchBlackModel<>(context.bakeLayer(ConvertedPitchBlackModel.LAYER_LOCATION)), 1.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedPitchBlack entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OSTRICH.get(), context -> new MobRenderer<ConvertedOstrich, ConvertedOstrichModel<ConvertedOstrich>>(context, new ConvertedOstrichModel<>(context.bakeLayer(ConvertedOstrichModel.LAYER_LOCATION)), 0.550000011920929F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedOstrich entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PEACOCK.get(), context -> new MobRenderer<ConvertedPeacock, ConvertedPeacockModel<ConvertedPeacock>>(context, new ConvertedPeacockModel<>(context.bakeLayer(ConvertedPeacockModel.LAYER_LOCATION)), 0.25F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedPeacock entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "peacocktexture.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_POINTYSAURUS.get(), context -> new MobRenderer<ConvertedPointysaurus, ConvertedPointysaurusModel<ConvertedPointysaurus>>(context, new ConvertedPointysaurusModel<>(context.bakeLayer(ConvertedPointysaurusModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedPointysaurus entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PURPLEPOWER.get(), context -> new MobRenderer<ConvertedPurplePower, ConvertedPurplePowerModel<ConvertedPurplePower>>(context, new ConvertedPurplePowerModel<>(context.bakeLayer(ConvertedPurplePowerModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedPurplePower entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_QUEENHEAD.get(), context -> new MobRenderer<ConvertedQueenHead, HumanoidModel<ConvertedQueenHead>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedQueenHead entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RAINBOW_ANT.get(), context -> new MobRenderer<ConvertedEntityRainbowAnt, ConvertedEntityRainbowAntModel<ConvertedEntityRainbowAnt>>(context, new ConvertedEntityRainbowAntModel<>(context.bakeLayer(ConvertedEntityRainbowAntModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRainbowAnt entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RAT.get(), context -> new MobRenderer<ConvertedRat, ConvertedRatModel<ConvertedRat>>(context, new ConvertedRatModel<>(context.bakeLayer(ConvertedRatModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRat entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RED_ANT.get(), context -> new MobRenderer<ConvertedEntityRedAnt, ConvertedEntityRedAntModel<ConvertedEntityRedAnt>>(context, new ConvertedEntityRedAntModel<>(context.bakeLayer(ConvertedEntityRedAntModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRedAnt entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBO_GUNNER.get(), context -> new MobRenderer<ConvertedRobot3, ConvertedRobot3Model<ConvertedRobot3>>(context, new ConvertedRobot3Model<>(context.bakeLayer(ConvertedRobot3Model.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRobot3 entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBO_POUNDER.get(), context -> new MobRenderer<ConvertedRobot2, ConvertedRobot2Model<ConvertedRobot2>>(context, new ConvertedRobot2Model<>(context.bakeLayer(ConvertedRobot2Model.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRobot2 entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBO_SNIPER.get(), context -> new MobRenderer<ConvertedRobot5, ConvertedRobot5Model<ConvertedRobot5>>(context, new ConvertedRobot5Model<>(context.bakeLayer(ConvertedRobot5Model.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRobot5 entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBO_WARRIOR.get(), context -> new MobRenderer<ConvertedRobot4, ConvertedRobot4Model<ConvertedRobot4>>(context, new ConvertedRobot4Model<>(context.bakeLayer(ConvertedRobot4Model.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRobot4 entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBOT_RED_ANT.get(), context -> new MobRenderer<ConvertedAntRobot, ConvertedAntRobotModel<ConvertedAntRobot>>(context, new ConvertedAntRobotModel<>(context.bakeLayer(ConvertedAntRobotModel.LAYER_LOCATION)), 0.9900000095367432F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedAntRobot entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROBOT_SPIDER.get(), context -> new MobRenderer<ConvertedSpiderRobot, ConvertedSpiderRobotModel<ConvertedSpiderRobot>>(context, new ConvertedSpiderRobotModel<>(context.bakeLayer(ConvertedSpiderRobotModel.LAYER_LOCATION)), 0.9900000095367432F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSpiderRobot entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROCK.get(), context -> new MobRenderer<ConvertedRockBase, ConvertedRockBaseModel<ConvertedRockBase>>(context, new ConvertedRockBaseModel<>(context.bakeLayer(ConvertedRockBaseModel.LAYER_LOCATION)), 0F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRockBase entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROTATOR.get(), context -> new MobRenderer<ConvertedRotator, ConvertedRotatorModel<ConvertedRotator>>(context, new ConvertedRotatorModel<>(context.bakeLayer(ConvertedRotatorModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRotator entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RUBBER_DUCKY.get(), context -> new MobRenderer<ConvertedRubberDucky, ConvertedRubberDuckyModel<ConvertedRubberDucky>>(context, new ConvertedRubberDuckyModel<>(context.bakeLayer(ConvertedRubberDuckyModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRubberDucky entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RUBY_BIRD.get(), context -> new MobRenderer<ConvertedRubyBird, ConvertedRubyBirdModel<ConvertedRubyBird>>(context, new ConvertedRubyBirdModel<>(context.bakeLayer(ConvertedRubyBirdModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedRubyBird entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SCORPION.get(), context -> new MobRenderer<ConvertedScorpion, ConvertedScorpionModel<ConvertedScorpion>>(context, new ConvertedScorpionModel<>(context.bakeLayer(ConvertedScorpionModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedScorpion entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_MONSTER.get(), context -> new MobRenderer<ConvertedSeaMonster, ConvertedSeaMonsterModel<ConvertedSeaMonster>>(context, new ConvertedSeaMonsterModel<>(context.bakeLayer(ConvertedSeaMonsterModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSeaMonster entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_VIPER.get(), context -> new MobRenderer<ConvertedSeaViper, ConvertedSeaViperModel<ConvertedSeaViper>>(context, new ConvertedSeaViperModel<>(context.bakeLayer(ConvertedSeaViperModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSeaViper entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SKATE.get(), context -> new MobRenderer<ConvertedSkate, ConvertedSkateModel<ConvertedSkate>>(context, new ConvertedSkateModel<>(context.bakeLayer(ConvertedSkateModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSkate entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SMALL_WORM.get(), context -> new MobRenderer<ConvertedWormSmall, ConvertedWormSmallModel<ConvertedWormSmall>>(context, new ConvertedWormSmallModel<>(context.bakeLayer(ConvertedWormSmallModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedWormSmall entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SPIDER_DRIVER.get(), context -> new MobRenderer<ConvertedSpiderDriver, HumanoidModel<ConvertedSpiderDriver>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSpiderDriver entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "spiderdriver.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SPIT_BUG.get(), context -> new MobRenderer<ConvertedSpitBug, ConvertedSpitBugModel<ConvertedSpitBug>>(context, new ConvertedSpitBugModel<>(context.bakeLayer(ConvertedSpitBugModel.LAYER_LOCATION)), 0.550000011920929F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedSpitBug entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STINK_BUG.get(), context -> new MobRenderer<ConvertedStinkBug, ConvertedStinkBugModel<ConvertedStinkBug>>(context, new ConvertedStinkBugModel<>(context.bakeLayer(ConvertedStinkBugModel.LAYER_LOCATION)), 0.3499999940395355F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedStinkBug entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STINKY.get(), context -> new MobRenderer<ConvertedStinky, ConvertedStinkyModel<ConvertedStinky>>(context, new ConvertedStinkyModel<>(context.bakeLayer(ConvertedStinkyModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedStinky entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_T_REX.get(), context -> new MobRenderer<ConvertedTRex, ConvertedTRexModel<ConvertedTRex>>(context, new ConvertedTRexModel<>(context.bakeLayer(ConvertedTRexModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTRex entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_T_SHIRT.get(), context -> new MobRenderer<ConvertedTshirt, ConvertedTshirtModel<ConvertedTshirt>>(context, new ConvertedTshirtModel<>(context.bakeLayer(ConvertedTshirtModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTshirt entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TERMITE.get(), context -> new MobRenderer<ConvertedTermite, ConvertedTermiteModel<ConvertedTermite>>(context, new ConvertedTermiteModel<>(context.bakeLayer(ConvertedTermiteModel.LAYER_LOCATION)), 0.15000000596046448F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTermite entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TERRIBLE_TERROR.get(), context -> new MobRenderer<ConvertedTerribleTerror, ConvertedTerribleTerrorModel<ConvertedTerribleTerror>>(context, new ConvertedTerribleTerrorModel<>(context.bakeLayer(ConvertedTerribleTerrorModel.LAYER_LOCATION)), 0.44999998807907104F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTerribleTerror entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_KING.get(), context -> new MobRenderer<ConvertedTheKing, ConvertedTheKingModel<ConvertedTheKing>>(context, new ConvertedTheKingModel<>(context.bakeLayer(ConvertedTheKingModel.LAYER_LOCATION)), 1.899999976158142F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTheKing entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_KRAKEN.get(), context -> new MobRenderer<ConvertedKraken, ConvertedKrakenModel<ConvertedKraken>>(context, new ConvertedKrakenModel<>(context.bakeLayer(ConvertedKrakenModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedKraken entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_PRINCE.get(), context -> new MobRenderer<ConvertedThePrince, ConvertedThePrinceModel<ConvertedThePrince>>(context, new ConvertedThePrinceModel<>(context.bakeLayer(ConvertedThePrinceModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedThePrince entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_PRINCESS.get(), context -> new MobRenderer<ConvertedThePrincess, ConvertedThePrincessModel<ConvertedThePrincess>>(context, new ConvertedThePrincessModel<>(context.bakeLayer(ConvertedThePrincessModel.LAYER_LOCATION)), 0.699999988079071F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedThePrincess entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_QUEEN.get(), context -> new MobRenderer<ConvertedTheQueen, ConvertedTheQueenModel<ConvertedTheQueen>>(context, new ConvertedTheQueenModel<>(context.bakeLayer(ConvertedTheQueenModel.LAYER_LOCATION)), 1.899999976158142F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTheQueen entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_YOUNG_ADULT_PRINCE.get(), context -> new MobRenderer<ConvertedThePrinceAdult, ConvertedThePrinceAdultModel<ConvertedThePrinceAdult>>(context, new ConvertedThePrinceAdultModel<>(context.bakeLayer(ConvertedThePrinceAdultModel.LAYER_LOCATION)), 1.2000000476837158F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedThePrinceAdult entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THE_YOUNG_PRINCE.get(), context -> new MobRenderer<ConvertedThePrinceTeen, ConvertedThePrinceTeenModel<ConvertedThePrinceTeen>>(context, new ConvertedThePrinceTeenModel<>(context.bakeLayer(ConvertedThePrinceTeenModel.LAYER_LOCATION)), 1F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedThePrinceTeen entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TILEENTITYCRYSTALFURNACE.get(), context -> new MobRenderer<ConvertedTileEntityCrystalFurnace, HumanoidModel<ConvertedTileEntityCrystalFurnace>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTileEntityCrystalFurnace entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TRIFFID.get(), context -> new MobRenderer<ConvertedTriffid, ConvertedTriffidModel<ConvertedTriffid>>(context, new ConvertedTriffidModel<>(context.bakeLayer(ConvertedTriffidModel.LAYER_LOCATION)), 0.30000001192092896F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedTriffid entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ULTIMATEFISHHOOK.get(), context -> new MobRenderer<ConvertedUltimateFishHook, HumanoidModel<ConvertedUltimateFishHook>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedUltimateFishHook entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_UNSTABLE_ANT.get(), context -> new MobRenderer<ConvertedEntityUnstableAnt, ConvertedEntityUnstableAntModel<ConvertedEntityUnstableAnt>>(context, new ConvertedEntityUnstableAntModel<>(context.bakeLayer(ConvertedEntityUnstableAntModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityUnstableAnt entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VELOCITY_RAPTOR.get(), context -> new MobRenderer<ConvertedVelocityRaptor, ConvertedVelocityRaptorModel<ConvertedVelocityRaptor>>(context, new ConvertedVelocityRaptorModel<>(context.bakeLayer(ConvertedVelocityRaptorModel.LAYER_LOCATION)), 0.550000011920929F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedVelocityRaptor entity) {
                return ResourceLocation.fromNamespaceAndPath("orespawn", "velocityraptor.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VORTEX.get(), context -> new MobRenderer<ConvertedVortex, ConvertedVortexModel<ConvertedVortex>>(context, new ConvertedVortexModel<>(context.bakeLayer(ConvertedVortexModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedVortex entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WATER_DRAGON.get(), context -> new MobRenderer<ConvertedWaterDragon, ConvertedWaterDragonModel<ConvertedWaterDragon>>(context, new ConvertedWaterDragonModel<>(context.bakeLayer(ConvertedWaterDragonModel.LAYER_LOCATION)), 0.8500000238418579F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedWaterDragon entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WHALE.get(), context -> new MobRenderer<ConvertedWhale, ConvertedWhaleModel<ConvertedWhale>>(context, new ConvertedWhaleModel<>(context.bakeLayer(ConvertedWhaleModel.LAYER_LOCATION)), 0.10000000149011612F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedWhale entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WTF.get(), context -> new MobRenderer<ConvertedGammaMetroid, ConvertedGammaMetroidModel<ConvertedGammaMetroid>>(context, new ConvertedGammaMetroidModel<>(context.bakeLayer(ConvertedGammaMetroidModel.LAYER_LOCATION)), 0.75F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedGammaMetroid entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.PROJECTILE_BERTHAHIT.get(), ThrownItemRenderer<ConvertedProjectileBerthaHit>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_ENTITYCAGE.get(), ThrownItemRenderer<ConvertedProjectileEntityCage>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_ENTITYTHROWNROCK.get(), ThrownItemRenderer<ConvertedProjectileEntityThrownRock>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_INKSACK.get(), ThrownItemRenderer<ConvertedProjectileInkSack>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_LASERBALL.get(), ThrownItemRenderer<ConvertedProjectileLaserBall>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_SHOES.get(), ThrownItemRenderer<ConvertedProjectileShoes>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_SUNSPOTURCHIN.get(), ThrownItemRenderer<ConvertedProjectileSunspotUrchin>::new);
        event.registerEntityRenderer(ModEntities.PROJECTILE_WATERBALL.get(), ThrownItemRenderer<ConvertedProjectileWaterBall>::new);
    }
}
