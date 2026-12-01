package com.modport.lostinfinity.client;

import com.modport.lostinfinity.NeoForgeMod;
import com.modport.lostinfinity.entity.*;
import com.modport.lostinfinity.registry.ModEntities;
import com.modport.lostinfinity.client.model.*;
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
        event.registerLayerDefinition(ConvertedEntityAcidbackModel.LAYER_LOCATION, ConvertedEntityAcidbackModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAlestriaModel.LAYER_LOCATION, ConvertedEntityAlestriaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAndromedaSegmentModel.LAYER_LOCATION, ConvertedEntityAndromedaSegmentModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityArashModel.LAYER_LOCATION, ConvertedEntityArashModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityArcheologistModel.LAYER_LOCATION, ConvertedEntityArcheologistModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityArenaEventModel.LAYER_LOCATION, ConvertedEntityArenaEventModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAspectModel.LAYER_LOCATION, ConvertedEntityAspectModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAtlasCrystalModel.LAYER_LOCATION, ConvertedEntityAtlasCrystalModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAtlasSpireModel.LAYER_LOCATION, ConvertedEntityAtlasSpireModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAugmenticonModel.LAYER_LOCATION, ConvertedEntityAugmenticonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAuraOfAllegianceModel.LAYER_LOCATION, ConvertedEntityAuraOfAllegianceModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAzrossModel.LAYER_LOCATION, ConvertedEntityAzrossModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityBarulModel.LAYER_LOCATION, ConvertedEntityBarulModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityBlisterweedModel.LAYER_LOCATION, ConvertedEntityBlisterweedModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityBloodhunterModel.LAYER_LOCATION, ConvertedEntityBloodhunterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityBombDroneModel.LAYER_LOCATION, ConvertedEntityBombDroneModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityBomberBombModel.LAYER_LOCATION, ConvertedEntityBomberBombModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCaveTerrorModel.LAYER_LOCATION, ConvertedEntityCaveTerrorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCelestialStatueModel.LAYER_LOCATION, ConvertedEntityCelestialStatueModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCellGameMerchantModel.LAYER_LOCATION, ConvertedEntityCellGameMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityChemistModel.LAYER_LOCATION, ConvertedEntityChemistModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityChomperModel.LAYER_LOCATION, ConvertedEntityChomperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityClingerModel.LAYER_LOCATION, ConvertedEntityClingerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityClusterCannonModel.LAYER_LOCATION, ConvertedEntityClusterCannonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityClusterweedModel.LAYER_LOCATION, ConvertedEntityClusterweedModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityClysterModel.LAYER_LOCATION, ConvertedEntityClysterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityConnectGameMerchantModel.LAYER_LOCATION, ConvertedEntityConnectGameMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContestHologramModel.LAYER_LOCATION, ConvertedEntityContestHologramModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderBattleSnakesModel.LAYER_LOCATION, ConvertedEntityContraderBattleSnakesModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderBombersModel.LAYER_LOCATION, ConvertedEntityContraderBombersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderHolodeckModel.LAYER_LOCATION, ConvertedEntityContraderHolodeckModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderHuntersModel.LAYER_LOCATION, ConvertedEntityContraderHuntersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderInkBattleModel.LAYER_LOCATION, ConvertedEntityContraderInkBattleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderLaserTagModel.LAYER_LOCATION, ConvertedEntityContraderLaserTagModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderLightbridgeModel.LAYER_LOCATION, ConvertedEntityContraderLightbridgeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderMarketModel.LAYER_LOCATION, ConvertedEntityContraderMarketModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderParkourModel.LAYER_LOCATION, ConvertedEntityContraderParkourModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderRedlightModel.LAYER_LOCATION, ConvertedEntityContraderRedlightModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderTargetsModel.LAYER_LOCATION, ConvertedEntityContraderTargetsModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderTrampolineDodgeballModel.LAYER_LOCATION, ConvertedEntityContraderTrampolineDodgeballModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityContraderTreadmillModel.LAYER_LOCATION, ConvertedEntityContraderTreadmillModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerBattleSnakesModel.LAYER_LOCATION, ConvertedEntityControllerBattleSnakesModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerBombersModel.LAYER_LOCATION, ConvertedEntityControllerBombersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerDuelArenaModel.LAYER_LOCATION, ConvertedEntityControllerDuelArenaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerHolodeckModel.LAYER_LOCATION, ConvertedEntityControllerHolodeckModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerHuntersModel.LAYER_LOCATION, ConvertedEntityControllerHuntersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerInkBattleModel.LAYER_LOCATION, ConvertedEntityControllerInkBattleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerLaserTagModel.LAYER_LOCATION, ConvertedEntityControllerLaserTagModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerLightBridgeModel.LAYER_LOCATION, ConvertedEntityControllerLightBridgeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerParkourModel.LAYER_LOCATION, ConvertedEntityControllerParkourModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerRedlightModel.LAYER_LOCATION, ConvertedEntityControllerRedlightModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerTargetsModel.LAYER_LOCATION, ConvertedEntityControllerTargetsModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerTrampolineDodgeballModel.LAYER_LOCATION, ConvertedEntityControllerTrampolineDodgeballModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityControllerTreadmillModel.LAYER_LOCATION, ConvertedEntityControllerTreadmillModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCrabulonModel.LAYER_LOCATION, ConvertedEntityCrabulonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCrawkerModel.LAYER_LOCATION, ConvertedEntityCrawkerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCrusherModel.LAYER_LOCATION, ConvertedEntityCrusherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCryonusModel.LAYER_LOCATION, ConvertedEntityCryonusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCthulhuModel.LAYER_LOCATION, ConvertedEntityCthulhuModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCthulhuHealingOrbModel.LAYER_LOCATION, ConvertedEntityCthulhuHealingOrbModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCthulhuRiftModel.LAYER_LOCATION, ConvertedEntityCthulhuRiftModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCthulhuTentacleModel.LAYER_LOCATION, ConvertedEntityCthulhuTentacleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCthulhuTurretModel.LAYER_LOCATION, ConvertedEntityCthulhuTurretModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityCyclosModel.LAYER_LOCATION, ConvertedEntityCyclosModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDarrioModel.LAYER_LOCATION, ConvertedEntityDarrioModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantHuskModel.LAYER_LOCATION, ConvertedEntityDeviantHuskModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantWitherModel.LAYER_LOCATION, ConvertedEntityDeviantWitherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantWolfModel.LAYER_LOCATION, ConvertedEntityDeviantWolfModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantAmalgamModel.LAYER_LOCATION, ConvertedEntityDeviantAmalgamModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantBatModel.LAYER_LOCATION, ConvertedEntityDeviantBatModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantBearModel.LAYER_LOCATION, ConvertedEntityDeviantBearModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantBlazeModel.LAYER_LOCATION, ConvertedEntityDeviantBlazeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantCaveSpiderModel.LAYER_LOCATION, ConvertedEntityDeviantCaveSpiderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantChickenModel.LAYER_LOCATION, ConvertedEntityDeviantChickenModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantCowModel.LAYER_LOCATION, ConvertedEntityDeviantCowModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantCreeperModel.LAYER_LOCATION, ConvertedEntityDeviantCreeperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantCrystalModel.LAYER_LOCATION, ConvertedEntityDeviantCrystalModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantDimTraderModel.LAYER_LOCATION, ConvertedEntityDeviantDimTraderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantEndermanModel.LAYER_LOCATION, ConvertedEntityDeviantEndermanModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantEvokerModel.LAYER_LOCATION, ConvertedEntityDeviantEvokerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantEvokerVexModel.LAYER_LOCATION, ConvertedEntityDeviantEvokerVexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantEvokerFangsModel.LAYER_LOCATION, ConvertedEntityDeviantEvokerFangsModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantGhastModel.LAYER_LOCATION, ConvertedEntityDeviantGhastModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantGolemModel.LAYER_LOCATION, ConvertedEntityDeviantGolemModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantGuardianModel.LAYER_LOCATION, ConvertedEntityDeviantGuardianModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantHorseModel.LAYER_LOCATION, ConvertedEntityDeviantHorseModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantLlamaModel.LAYER_LOCATION, ConvertedEntityDeviantLlamaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantMagmacubeModel.LAYER_LOCATION, ConvertedEntityDeviantMagmacubeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantMooshroomModel.LAYER_LOCATION, ConvertedEntityDeviantMooshroomModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantOceloteModel.LAYER_LOCATION, ConvertedEntityDeviantOceloteModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantPigModel.LAYER_LOCATION, ConvertedEntityDeviantPigModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantPiglinModel.LAYER_LOCATION, ConvertedEntityDeviantPiglinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSheepModel.LAYER_LOCATION, ConvertedEntityDeviantSheepModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantShulkerModel.LAYER_LOCATION, ConvertedEntityDeviantShulkerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSkeletonModel.LAYER_LOCATION, ConvertedEntityDeviantSkeletonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSkywormModel.LAYER_LOCATION, ConvertedEntityDeviantSkywormModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSlimeModel.LAYER_LOCATION, ConvertedEntityDeviantSlimeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSlimeStriderModel.LAYER_LOCATION, ConvertedEntityDeviantSlimeStriderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSnowmanModel.LAYER_LOCATION, ConvertedEntityDeviantSnowmanModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSpiderModel.LAYER_LOCATION, ConvertedEntityDeviantSpiderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantSquidModel.LAYER_LOCATION, ConvertedEntityDeviantSquidModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantStrayModel.LAYER_LOCATION, ConvertedEntityDeviantStrayModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantVexModel.LAYER_LOCATION, ConvertedEntityDeviantVexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantWitchModel.LAYER_LOCATION, ConvertedEntityDeviantWitchModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantWitherSkeletonModel.LAYER_LOCATION, ConvertedEntityDeviantWitherSkeletonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDeviantZombieModel.LAYER_LOCATION, ConvertedEntityDeviantZombieModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDimensionalMerchantModel.LAYER_LOCATION, ConvertedEntityDimensionalMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDoomDogModel.LAYER_LOCATION, ConvertedEntityDoomDogModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDoomsdayModel.LAYER_LOCATION, ConvertedEntityDoomsdayModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDoublejawModel.LAYER_LOCATION, ConvertedEntityDoublejawModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDoublerangModel.LAYER_LOCATION, ConvertedEntityDoublerangModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDripplerModel.LAYER_LOCATION, ConvertedEntityDripplerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDroidModel.LAYER_LOCATION, ConvertedEntityDroidModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDroidBossModel.LAYER_LOCATION, ConvertedEntityDroidBossModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDuskerModel.LAYER_LOCATION, ConvertedEntityDuskerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityDuskerQueenModel.LAYER_LOCATION, ConvertedEntityDuskerQueenModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityEelSharkModel.LAYER_LOCATION, ConvertedEntityEelSharkModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityElaraModel.LAYER_LOCATION, ConvertedEntityElaraModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityEssenceDwellerModel.LAYER_LOCATION, ConvertedEntityEssenceDwellerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityEssenceIdolModel.LAYER_LOCATION, ConvertedEntityEssenceIdolModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityExplosectModel.LAYER_LOCATION, ConvertedEntityExplosectModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityEyeSlugModel.LAYER_LOCATION, ConvertedEntityEyeSlugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFeralMerchantModel.LAYER_LOCATION, ConvertedEntityFeralMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFlapperModel.LAYER_LOCATION, ConvertedEntityFlapperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFlashflyModel.LAYER_LOCATION, ConvertedEntityFlashflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFlurkyModel.LAYER_LOCATION, ConvertedEntityFlurkyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFlutterbeeModel.LAYER_LOCATION, ConvertedEntityFlutterbeeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFlutterfyreModel.LAYER_LOCATION, ConvertedEntityFlutterfyreModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFungflyModel.LAYER_LOCATION, ConvertedEntityFungflyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityFyreweedModel.LAYER_LOCATION, ConvertedEntityFyreweedModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalacticTerrorModel.LAYER_LOCATION, ConvertedEntityGalacticTerrorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxyDragonModel.LAYER_LOCATION, ConvertedEntityGalaxyDragonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxyBeastModel.LAYER_LOCATION, ConvertedEntityGalaxyBeastModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxyGladiatorModel.LAYER_LOCATION, ConvertedEntityGalaxyGladiatorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxyGulperModel.LAYER_LOCATION, ConvertedEntityGalaxyGulperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxySorcererModel.LAYER_LOCATION, ConvertedEntityGalaxySorcererModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGalaxySpireModel.LAYER_LOCATION, ConvertedEntityGalaxySpireModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGhostCopyModel.LAYER_LOCATION, ConvertedEntityGhostCopyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGiantRockslugModel.LAYER_LOCATION, ConvertedEntityGiantRockslugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGiantFlapperModel.LAYER_LOCATION, ConvertedEntityGiantFlapperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGiantFyreweedModel.LAYER_LOCATION, ConvertedEntityGiantFyreweedModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGlanglerModel.LAYER_LOCATION, ConvertedEntityGlanglerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGloboonModel.LAYER_LOCATION, ConvertedEntityGloboonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGlobroModel.LAYER_LOCATION, ConvertedEntityGlobroModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGlochipperModel.LAYER_LOCATION, ConvertedEntityGlochipperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGlomiteModel.LAYER_LOCATION, ConvertedEntityGlomiteModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGloopModel.LAYER_LOCATION, ConvertedEntityGloopModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGloopMotherModel.LAYER_LOCATION, ConvertedEntityGloopMotherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGlowfishModel.LAYER_LOCATION, ConvertedEntityGlowfishModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGnawerModel.LAYER_LOCATION, ConvertedEntityGnawerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGorgerModel.LAYER_LOCATION, ConvertedEntityGorgerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGrapplerModel.LAYER_LOCATION, ConvertedEntityGrapplerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGravheadModel.LAYER_LOCATION, ConvertedEntityGravheadModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityGrubberModel.LAYER_LOCATION, ConvertedEntityGrubberModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityHangerModel.LAYER_LOCATION, ConvertedEntityHangerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityHurlerModel.LAYER_LOCATION, ConvertedEntityHurlerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityHypnosaurModel.LAYER_LOCATION, ConvertedEntityHypnosaurModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityInfinityStoneModel.LAYER_LOCATION, ConvertedEntityInfinityStoneModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityIonExplosionModel.LAYER_LOCATION, ConvertedEntityIonExplosionModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityJetMountModel.LAYER_LOCATION, ConvertedEntityJetMountModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityKalikosModel.LAYER_LOCATION, ConvertedEntityKalikosModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLabWarriorModel.LAYER_LOCATION, ConvertedEntityLabWarriorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLabWizardModel.LAYER_LOCATION, ConvertedEntityLabWizardModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLaserSpireModel.LAYER_LOCATION, ConvertedEntityLaserSpireModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLeerModel.LAYER_LOCATION, ConvertedEntityLeerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLeviathanHeadModel.LAYER_LOCATION, ConvertedEntityLeviathanHeadModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLeviathanSegmentModel.LAYER_LOCATION, ConvertedEntityLeviathanSegmentModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLeviathanTailModel.LAYER_LOCATION, ConvertedEntityLeviathanTailModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLightGameModel.LAYER_LOCATION, ConvertedEntityLightGameModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLivoraxModel.LAYER_LOCATION, ConvertedEntityLivoraxModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLongfinModel.LAYER_LOCATION, ConvertedEntityLongfinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLostBladeModel.LAYER_LOCATION, ConvertedEntityLostBladeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLostDeviantModel.LAYER_LOCATION, ConvertedEntityLostDeviantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLuminousGuardianModel.LAYER_LOCATION, ConvertedEntityLuminousGuardianModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityLurcherModel.LAYER_LOCATION, ConvertedEntityLurcherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMemPuzzleMerchantModel.LAYER_LOCATION, ConvertedEntityMemPuzzleMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMinimiteModel.LAYER_LOCATION, ConvertedEntityMinimiteModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMirrorZombieModel.LAYER_LOCATION, ConvertedEntityMirrorZombieModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMortarCannonModel.LAYER_LOCATION, ConvertedEntityMortarCannonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMultiverseGhostModel.LAYER_LOCATION, ConvertedEntityMultiverseGhostModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMushmerraModel.LAYER_LOCATION, ConvertedEntityMushmerraModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityMushmerraCloneModel.LAYER_LOCATION, ConvertedEntityMushmerraCloneModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNatModel.LAYER_LOCATION, ConvertedEntityNatModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNebulaGiantModel.LAYER_LOCATION, ConvertedEntityNebulaGiantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNebulaGruntModel.LAYER_LOCATION, ConvertedEntityNebulaGruntModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNebulaWizardModel.LAYER_LOCATION, ConvertedEntityNebulaWizardModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNightshyreModel.LAYER_LOCATION, ConvertedEntityNightshyreModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityNuxuroModel.LAYER_LOCATION, ConvertedEntityNuxuroModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOctobrellaModel.LAYER_LOCATION, ConvertedEntityOctobrellaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorBattleSnakesModel.LAYER_LOCATION, ConvertedEntityOperatorBattleSnakesModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorBombersModel.LAYER_LOCATION, ConvertedEntityOperatorBombersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorDuelArenaModel.LAYER_LOCATION, ConvertedEntityOperatorDuelArenaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorHolodeckModel.LAYER_LOCATION, ConvertedEntityOperatorHolodeckModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorHuntersModel.LAYER_LOCATION, ConvertedEntityOperatorHuntersModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorInkBattleModel.LAYER_LOCATION, ConvertedEntityOperatorInkBattleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorLaserTagModel.LAYER_LOCATION, ConvertedEntityOperatorLaserTagModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorLightBridgeModel.LAYER_LOCATION, ConvertedEntityOperatorLightBridgeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorParkourModel.LAYER_LOCATION, ConvertedEntityOperatorParkourModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorRedlightModel.LAYER_LOCATION, ConvertedEntityOperatorRedlightModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorTargetsModel.LAYER_LOCATION, ConvertedEntityOperatorTargetsModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorTrampolineDodgeballModel.LAYER_LOCATION, ConvertedEntityOperatorTrampolineDodgeballModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOperatorTreadmillModel.LAYER_LOCATION, ConvertedEntityOperatorTreadmillModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOrbiterModel.LAYER_LOCATION, ConvertedEntityOrbiterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOzorModel.LAYER_LOCATION, ConvertedEntityOzorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityOzorDecoyModel.LAYER_LOCATION, ConvertedEntityOzorDecoyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityParticleTrojanModel.LAYER_LOCATION, ConvertedEntityParticleTrojanModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPearlCollectorModel.LAYER_LOCATION, ConvertedEntityPearlCollectorModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPhaserModel.LAYER_LOCATION, ConvertedEntityPhaserModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPickleManModel.LAYER_LOCATION, ConvertedEntityPickleManModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPipeGameMerchantModel.LAYER_LOCATION, ConvertedEntityPipeGameMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPlasmaExplosionModel.LAYER_LOCATION, ConvertedEntityPlasmaExplosionModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPlayerLimbModel.LAYER_LOCATION, ConvertedEntityPlayerLimbModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityPuzzleMasterModel.LAYER_LOCATION, ConvertedEntityPuzzleMasterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRavagerModel.LAYER_LOCATION, ConvertedEntityRavagerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRayfishModel.LAYER_LOCATION, ConvertedEntityRayfishModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityReflectalModel.LAYER_LOCATION, ConvertedEntityReflectalModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRestorationCrystalModel.LAYER_LOCATION, ConvertedEntityRestorationCrystalModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRhythmGameMerchantModel.LAYER_LOCATION, ConvertedEntityRhythmGameMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRibrexModel.LAYER_LOCATION, ConvertedEntityRibrexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRibsharkModel.LAYER_LOCATION, ConvertedEntityRibsharkModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRiftModel.LAYER_LOCATION, ConvertedEntityRiftModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRikarusModel.LAYER_LOCATION, ConvertedEntityRikarusModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRisingPhantomModel.LAYER_LOCATION, ConvertedEntityRisingPhantomModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRockpestModel.LAYER_LOCATION, ConvertedEntityRockpestModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRockslugModel.LAYER_LOCATION, ConvertedEntityRockslugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityRockwormModel.LAYER_LOCATION, ConvertedEntityRockwormModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySandAttackModel.LAYER_LOCATION, ConvertedEntitySandAttackModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityScorpwingModel.LAYER_LOCATION, ConvertedEntityScorpwingModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityScreacherModel.LAYER_LOCATION, ConvertedEntityScreacherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityScreamerModel.LAYER_LOCATION, ConvertedEntityScreamerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySeaSerpentHeadModel.LAYER_LOCATION, ConvertedEntitySeaSerpentHeadModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySeaSerpentSegmentModel.LAYER_LOCATION, ConvertedEntitySeaSerpentSegmentModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySeaSerpentTailModel.LAYER_LOCATION, ConvertedEntitySeaSerpentTailModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySentryModel.LAYER_LOCATION, ConvertedEntitySentryModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySentryCrystalModel.LAYER_LOCATION, ConvertedEntitySentryCrystalModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityShimmerModel.LAYER_LOCATION, ConvertedEntityShimmerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityShroomiteModel.LAYER_LOCATION, ConvertedEntityShroomiteModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySightwalkerModel.LAYER_LOCATION, ConvertedEntitySightwalkerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySkyboosterModel.LAYER_LOCATION, ConvertedEntitySkyboosterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySkycrabModel.LAYER_LOCATION, ConvertedEntitySkycrabModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySkyreModel.LAYER_LOCATION, ConvertedEntitySkyreModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySlimeStriderModel.LAYER_LOCATION, ConvertedEntitySlimeStriderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySnapperModel.LAYER_LOCATION, ConvertedEntitySnapperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySpectreModel.LAYER_LOCATION, ConvertedEntitySpectreModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySpinovernModel.LAYER_LOCATION, ConvertedEntitySpinovernModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySpykerModel.LAYER_LOCATION, ConvertedEntitySpykerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityStarfiendModel.LAYER_LOCATION, ConvertedEntityStarfiendModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySticklerModel.LAYER_LOCATION, ConvertedEntitySticklerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityStickyBombModel.LAYER_LOCATION, ConvertedEntityStickyBombModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityStormBombModel.LAYER_LOCATION, ConvertedEntityStormBombModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntitySupplyTraderModel.LAYER_LOCATION, ConvertedEntitySupplyTraderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityAbyssalCrabulonModel.LAYER_LOCATION, ConvertedEntityAbyssalCrabulonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTentacleTrapModel.LAYER_LOCATION, ConvertedEntityTentacleTrapModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTentaclonModel.LAYER_LOCATION, ConvertedEntityTentaclonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTerrorFlyModel.LAYER_LOCATION, ConvertedEntityTerrorFlyModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTetherbugModel.LAYER_LOCATION, ConvertedEntityTetherbugModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityThunderBombModel.LAYER_LOCATION, ConvertedEntityThunderBombModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityThundyronModel.LAYER_LOCATION, ConvertedEntityThundyronModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanBlazeModel.LAYER_LOCATION, ConvertedEntityTitanBlazeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanCreeperModel.LAYER_LOCATION, ConvertedEntityTitanCreeperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanEndermanModel.LAYER_LOCATION, ConvertedEntityTitanEndermanModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanLlamaModel.LAYER_LOCATION, ConvertedEntityTitanLlamaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanMagmacubeModel.LAYER_LOCATION, ConvertedEntityTitanMagmacubeModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanopodModel.LAYER_LOCATION, ConvertedEntityTitanopodModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanPiglinModel.LAYER_LOCATION, ConvertedEntityTitanPiglinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanShulkerModel.LAYER_LOCATION, ConvertedEntityTitanShulkerModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanSkeletonModel.LAYER_LOCATION, ConvertedEntityTitanSkeletonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanSpiderModel.LAYER_LOCATION, ConvertedEntityTitanSpiderModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanStrayModel.LAYER_LOCATION, ConvertedEntityTitanStrayModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanVexModel.LAYER_LOCATION, ConvertedEntityTitanVexModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTitanZombieModel.LAYER_LOCATION, ConvertedEntityTitanZombieModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTNTZombieModel.LAYER_LOCATION, ConvertedEntityTNTZombieModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTornIndividualModel.LAYER_LOCATION, ConvertedEntityTornIndividualModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTorpedonModel.LAYER_LOCATION, ConvertedEntityTorpedonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTotemMoonModel.LAYER_LOCATION, ConvertedEntityTotemMoonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTotemPylonModel.LAYER_LOCATION, ConvertedEntityTotemPylonModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTotemSplitterModel.LAYER_LOCATION, ConvertedEntityTotemSplitterModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTreadmillObstacleModel.LAYER_LOCATION, ConvertedEntityTreadmillObstacleModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTreadmillObstacleJumpableModel.LAYER_LOCATION, ConvertedEntityTreadmillObstacleJumpableModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityTrialObserverModel.LAYER_LOCATION, ConvertedEntityTrialObserverModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityUnderfinModel.LAYER_LOCATION, ConvertedEntityUnderfinModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityUnstableMerchantModel.LAYER_LOCATION, ConvertedEntityUnstableMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityUnstableRiftModel.LAYER_LOCATION, ConvertedEntityUnstableRiftModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityUrogoModel.LAYER_LOCATION, ConvertedEntityUrogoModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityVectosectModel.LAYER_LOCATION, ConvertedEntityVectosectModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityVeloModel.LAYER_LOCATION, ConvertedEntityVeloModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityVilebulbModel.LAYER_LOCATION, ConvertedEntityVilebulbModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityVycelliaModel.LAYER_LOCATION, ConvertedEntityVycelliaModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityWeaverModel.LAYER_LOCATION, ConvertedEntityWeaverModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityWhackGameMerchantModel.LAYER_LOCATION, ConvertedEntityWhackGameMerchantModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityWhisperModel.LAYER_LOCATION, ConvertedEntityWhisperModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityWispModel.LAYER_LOCATION, ConvertedEntityWispModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityWitherSkulllingModel.LAYER_LOCATION, ConvertedEntityWitherSkulllingModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityXScreacherModel.LAYER_LOCATION, ConvertedEntityXScreacherModel::createBodyLayer);
        event.registerLayerDefinition(ConvertedEntityZenonModel.LAYER_LOCATION, ConvertedEntityZenonModel::createBodyLayer);
    }

    @SubscribeEvent
    public static void register(EntityRenderersEvent.RegisterRenderers event) {
        event.registerEntityRenderer(ModEntities.ENTITY_ACIDBACK.get(), context -> new MobRenderer<ConvertedEntityAcidback, ConvertedEntityAcidbackModel<ConvertedEntityAcidback>>(context, new ConvertedEntityAcidbackModel<>(context.bakeLayer(ConvertedEntityAcidbackModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAcidback entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/acidback.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ALESTRIA.get(), context -> new MobRenderer<ConvertedEntityAlestria, ConvertedEntityAlestriaModel<ConvertedEntityAlestria>>(context, new ConvertedEntityAlestriaModel<>(context.bakeLayer(ConvertedEntityAlestriaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAlestria entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/alestria.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ANDROMEDA.get(), context -> new MobRenderer<ConvertedEntityAndromedaController, HumanoidModel<ConvertedEntityAndromedaController>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAndromedaController entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/andromeda.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ANDROMEDA_SEGMENT.get(), context -> new MobRenderer<ConvertedEntityAndromedaSegment, ConvertedEntityAndromedaSegmentModel<ConvertedEntityAndromedaSegment>>(context, new ConvertedEntityAndromedaSegmentModel<>(context.bakeLayer(ConvertedEntityAndromedaSegmentModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAndromedaSegment entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/andromeda.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ARASH.get(), context -> new MobRenderer<ConvertedEntityArash, ConvertedEntityArashModel<ConvertedEntityArash>>(context, new ConvertedEntityArashModel<>(context.bakeLayer(ConvertedEntityArashModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityArash entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/arash.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ARCHEOLOGIST.get(), context -> new MobRenderer<ConvertedEntityArcheologist, ConvertedEntityArcheologistModel<ConvertedEntityArcheologist>>(context, new ConvertedEntityArcheologistModel<>(context.bakeLayer(ConvertedEntityArcheologistModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityArcheologist entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/archeologist.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ARENAEVENT.get(), context -> new MobRenderer<ConvertedEntityArenaEvent, ConvertedEntityArenaEventModel<ConvertedEntityArenaEvent>>(context, new ConvertedEntityArenaEventModel<>(context.bakeLayer(ConvertedEntityArenaEventModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityArenaEvent entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/arenaevent.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ASPECT.get(), context -> new MobRenderer<ConvertedEntityAspect, ConvertedEntityAspectModel<ConvertedEntityAspect>>(context, new ConvertedEntityAspectModel<>(context.bakeLayer(ConvertedEntityAspectModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAspect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/aspect_red.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ATLASCRYSTAL.get(), context -> new MobRenderer<ConvertedEntityAtlasCrystal, ConvertedEntityAtlasCrystalModel<ConvertedEntityAtlasCrystal>>(context, new ConvertedEntityAtlasCrystalModel<>(context.bakeLayer(ConvertedEntityAtlasCrystalModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAtlasCrystal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/crystal_atlas.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ATLASSPIRE.get(), context -> new MobRenderer<ConvertedEntityAtlasSpire, ConvertedEntityAtlasSpireModel<ConvertedEntityAtlasSpire>>(context, new ConvertedEntityAtlasSpireModel<>(context.bakeLayer(ConvertedEntityAtlasSpireModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAtlasSpire entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/atlasspire.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_AUGMENTICON.get(), context -> new MobRenderer<ConvertedEntityAugmenticon, ConvertedEntityAugmenticonModel<ConvertedEntityAugmenticon>>(context, new ConvertedEntityAugmenticonModel<>(context.bakeLayer(ConvertedEntityAugmenticonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAugmenticon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/augmenticon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_AURA_OF_ALLEGIANCE.get(), context -> new MobRenderer<ConvertedEntityAuraOfAllegiance, ConvertedEntityAuraOfAllegianceModel<ConvertedEntityAuraOfAllegiance>>(context, new ConvertedEntityAuraOfAllegianceModel<>(context.bakeLayer(ConvertedEntityAuraOfAllegianceModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAuraOfAllegiance entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/stone/cube_resolve.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_AVENGERLIGHTNING.get(), context -> new MobRenderer<ConvertedEntityAvengerLightning, HumanoidModel<ConvertedEntityAvengerLightning>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAvengerLightning entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/lightning_bolt.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_AZROSS.get(), context -> new MobRenderer<ConvertedEntityAzross, ConvertedEntityAzrossModel<ConvertedEntityAzross>>(context, new ConvertedEntityAzrossModel<>(context.bakeLayer(ConvertedEntityAzrossModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAzross entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/azross.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BARUL.get(), context -> new MobRenderer<ConvertedEntityBarul, ConvertedEntityBarulModel<ConvertedEntityBarul>>(context, new ConvertedEntityBarulModel<>(context.bakeLayer(ConvertedEntityBarulModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBarul entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/barul.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BARULCHAIN.get(), context -> new MobRenderer<ConvertedEntityBarulChain, HumanoidModel<ConvertedEntityBarulChain>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBarulChain entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/barul_chain.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BLISTERWEED.get(), context -> new MobRenderer<ConvertedEntityBlisterweed, ConvertedEntityBlisterweedModel<ConvertedEntityBlisterweed>>(context, new ConvertedEntityBlisterweedModel<>(context.bakeLayer(ConvertedEntityBlisterweedModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBlisterweed entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/blisterweed.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BLOODHUNTER.get(), context -> new MobRenderer<ConvertedEntityBloodhunter, ConvertedEntityBloodhunterModel<ConvertedEntityBloodhunter>>(context, new ConvertedEntityBloodhunterModel<>(context.bakeLayer(ConvertedEntityBloodhunterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBloodhunter entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/bloodhunter.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BOMB_DRONE.get(), context -> new MobRenderer<ConvertedEntityBombDrone, ConvertedEntityBombDroneModel<ConvertedEntityBombDrone>>(context, new ConvertedEntityBombDroneModel<>(context.bakeLayer(ConvertedEntityBombDroneModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBombDrone entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/bomb_drone.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BOMBERBOMB.get(), context -> new MobRenderer<ConvertedEntityBomberBomb, ConvertedEntityBomberBombModel<ConvertedEntityBomberBomb>>(context, new ConvertedEntityBomberBombModel<>(context.bakeLayer(ConvertedEntityBomberBombModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBomberBomb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/bombers_bomb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_BOSSPORTALEFFECT.get(), context -> new MobRenderer<ConvertedEntityBossPortalEffect, HumanoidModel<ConvertedEntityBossPortalEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityBossPortalEffect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/tentacle_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CAVETERROR.get(), context -> new MobRenderer<ConvertedEntityCaveTerror, ConvertedEntityCaveTerrorModel<ConvertedEntityCaveTerror>>(context, new ConvertedEntityCaveTerrorModel<>(context.bakeLayer(ConvertedEntityCaveTerrorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCaveTerror entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/caveterror.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CELESTIAL_STATUE.get(), context -> new MobRenderer<ConvertedEntityCelestialStatue, ConvertedEntityCelestialStatueModel<ConvertedEntityCelestialStatue>>(context, new ConvertedEntityCelestialStatueModel<>(context.bakeLayer(ConvertedEntityCelestialStatueModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCelestialStatue entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/projectiles/cthulhu/celestial_beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CELLGAMEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityCellGameMerchant, ConvertedEntityCellGameMerchantModel<ConvertedEntityCellGameMerchant>>(context, new ConvertedEntityCellGameMerchantModel<>(context.bakeLayer(ConvertedEntityCellGameMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCellGameMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_cellgame.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CHEMIST.get(), context -> new MobRenderer<ConvertedEntityChemist, ConvertedEntityChemistModel<ConvertedEntityChemist>>(context, new ConvertedEntityChemistModel<>(context.bakeLayer(ConvertedEntityChemistModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityChemist entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/chemist.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CHOMPER.get(), context -> new MobRenderer<ConvertedEntityChomper, ConvertedEntityChomperModel<ConvertedEntityChomper>>(context, new ConvertedEntityChomperModel<>(context.bakeLayer(ConvertedEntityChomperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityChomper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/chomper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLINGER.get(), context -> new MobRenderer<ConvertedEntityClinger, ConvertedEntityClingerModel<ConvertedEntityClinger>>(context, new ConvertedEntityClingerModel<>(context.bakeLayer(ConvertedEntityClingerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityClinger entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/clinger.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLUSTERCANNON.get(), context -> new MobRenderer<ConvertedEntityClusterCannon, ConvertedEntityClusterCannonModel<ConvertedEntityClusterCannon>>(context, new ConvertedEntityClusterCannonModel<>(context.bakeLayer(ConvertedEntityClusterCannonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityClusterCannon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cluster_cannon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLUSTERWEED.get(), context -> new MobRenderer<ConvertedEntityClusterweed, ConvertedEntityClusterweedModel<ConvertedEntityClusterweed>>(context, new ConvertedEntityClusterweedModel<>(context.bakeLayer(ConvertedEntityClusterweedModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityClusterweed entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/clusterweed.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CLYSTER.get(), context -> new MobRenderer<ConvertedEntityClyster, ConvertedEntityClysterModel<ConvertedEntityClyster>>(context, new ConvertedEntityClysterModel<>(context.bakeLayer(ConvertedEntityClysterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityClyster entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/clyster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONNECTGAMEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityConnectGameMerchant, ConvertedEntityConnectGameMerchantModel<ConvertedEntityConnectGameMerchant>>(context, new ConvertedEntityConnectGameMerchantModel<>(context.bakeLayer(ConvertedEntityConnectGameMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityConnectGameMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_connectgame.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTEST_HOLOGRAM.get(), context -> new MobRenderer<ConvertedEntityContestHologram, ConvertedEntityContestHologramModel<ConvertedEntityContestHologram>>(context, new ConvertedEntityContestHologramModel<>(context.bakeLayer(ConvertedEntityContestHologramModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContestHologram entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_BATTLE_SNAKES.get(), context -> new MobRenderer<ConvertedEntityContraderBattleSnakes, ConvertedEntityContraderBattleSnakesModel<ConvertedEntityContraderBattleSnakes>>(context, new ConvertedEntityContraderBattleSnakesModel<>(context.bakeLayer(ConvertedEntityContraderBattleSnakesModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderBattleSnakes entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_BOMBERS.get(), context -> new MobRenderer<ConvertedEntityContraderBombers, ConvertedEntityContraderBombersModel<ConvertedEntityContraderBombers>>(context, new ConvertedEntityContraderBombersModel<>(context.bakeLayer(ConvertedEntityContraderBombersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderBombers entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_HOLODECK.get(), context -> new MobRenderer<ConvertedEntityContraderHolodeck, ConvertedEntityContraderHolodeckModel<ConvertedEntityContraderHolodeck>>(context, new ConvertedEntityContraderHolodeckModel<>(context.bakeLayer(ConvertedEntityContraderHolodeckModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderHolodeck entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_HUNTERS.get(), context -> new MobRenderer<ConvertedEntityContraderHunters, ConvertedEntityContraderHuntersModel<ConvertedEntityContraderHunters>>(context, new ConvertedEntityContraderHuntersModel<>(context.bakeLayer(ConvertedEntityContraderHuntersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderHunters entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_INK_BATTLE.get(), context -> new MobRenderer<ConvertedEntityContraderInkBattle, ConvertedEntityContraderInkBattleModel<ConvertedEntityContraderInkBattle>>(context, new ConvertedEntityContraderInkBattleModel<>(context.bakeLayer(ConvertedEntityContraderInkBattleModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderInkBattle entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_LASER_TAG.get(), context -> new MobRenderer<ConvertedEntityContraderLaserTag, ConvertedEntityContraderLaserTagModel<ConvertedEntityContraderLaserTag>>(context, new ConvertedEntityContraderLaserTagModel<>(context.bakeLayer(ConvertedEntityContraderLaserTagModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderLaserTag entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_LIGHTBRIDGE.get(), context -> new MobRenderer<ConvertedEntityContraderLightbridge, ConvertedEntityContraderLightbridgeModel<ConvertedEntityContraderLightbridge>>(context, new ConvertedEntityContraderLightbridgeModel<>(context.bakeLayer(ConvertedEntityContraderLightbridgeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderLightbridge entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_MARKET.get(), context -> new MobRenderer<ConvertedEntityContraderMarket, ConvertedEntityContraderMarketModel<ConvertedEntityContraderMarket>>(context, new ConvertedEntityContraderMarketModel<>(context.bakeLayer(ConvertedEntityContraderMarketModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderMarket entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_PARKOUR.get(), context -> new MobRenderer<ConvertedEntityContraderParkour, ConvertedEntityContraderParkourModel<ConvertedEntityContraderParkour>>(context, new ConvertedEntityContraderParkourModel<>(context.bakeLayer(ConvertedEntityContraderParkourModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderParkour entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_REDLIGHT.get(), context -> new MobRenderer<ConvertedEntityContraderRedlight, ConvertedEntityContraderRedlightModel<ConvertedEntityContraderRedlight>>(context, new ConvertedEntityContraderRedlightModel<>(context.bakeLayer(ConvertedEntityContraderRedlightModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderRedlight entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_TARGETS.get(), context -> new MobRenderer<ConvertedEntityContraderTargets, ConvertedEntityContraderTargetsModel<ConvertedEntityContraderTargets>>(context, new ConvertedEntityContraderTargetsModel<>(context.bakeLayer(ConvertedEntityContraderTargetsModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderTargets entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_TRAMPOLINE_DODGEBALL.get(), context -> new MobRenderer<ConvertedEntityContraderTrampolineDodgeball, ConvertedEntityContraderTrampolineDodgeballModel<ConvertedEntityContraderTrampolineDodgeball>>(context, new ConvertedEntityContraderTrampolineDodgeballModel<>(context.bakeLayer(ConvertedEntityContraderTrampolineDodgeballModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderTrampolineDodgeball entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTRADER_TREADMILL.get(), context -> new MobRenderer<ConvertedEntityContraderTreadmill, ConvertedEntityContraderTreadmillModel<ConvertedEntityContraderTreadmill>>(context, new ConvertedEntityContraderTreadmillModel<>(context.bakeLayer(ConvertedEntityContraderTreadmillModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityContraderTreadmill entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_BATTLE_SNAKES.get(), context -> new MobRenderer<ConvertedEntityControllerBattleSnakes, ConvertedEntityControllerBattleSnakesModel<ConvertedEntityControllerBattleSnakes>>(context, new ConvertedEntityControllerBattleSnakesModel<>(context.bakeLayer(ConvertedEntityControllerBattleSnakesModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerBattleSnakes entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_BOMBERS.get(), context -> new MobRenderer<ConvertedEntityControllerBombers, ConvertedEntityControllerBombersModel<ConvertedEntityControllerBombers>>(context, new ConvertedEntityControllerBombersModel<>(context.bakeLayer(ConvertedEntityControllerBombersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerBombers entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_DUEL_ARENA.get(), context -> new MobRenderer<ConvertedEntityControllerDuelArena, ConvertedEntityControllerDuelArenaModel<ConvertedEntityControllerDuelArena>>(context, new ConvertedEntityControllerDuelArenaModel<>(context.bakeLayer(ConvertedEntityControllerDuelArenaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerDuelArena entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_HOLODECK.get(), context -> new MobRenderer<ConvertedEntityControllerHolodeck, ConvertedEntityControllerHolodeckModel<ConvertedEntityControllerHolodeck>>(context, new ConvertedEntityControllerHolodeckModel<>(context.bakeLayer(ConvertedEntityControllerHolodeckModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerHolodeck entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_HUNTERS.get(), context -> new MobRenderer<ConvertedEntityControllerHunters, ConvertedEntityControllerHuntersModel<ConvertedEntityControllerHunters>>(context, new ConvertedEntityControllerHuntersModel<>(context.bakeLayer(ConvertedEntityControllerHuntersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerHunters entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_INK_BATTLE.get(), context -> new MobRenderer<ConvertedEntityControllerInkBattle, ConvertedEntityControllerInkBattleModel<ConvertedEntityControllerInkBattle>>(context, new ConvertedEntityControllerInkBattleModel<>(context.bakeLayer(ConvertedEntityControllerInkBattleModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerInkBattle entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_LASER_TAG.get(), context -> new MobRenderer<ConvertedEntityControllerLaserTag, ConvertedEntityControllerLaserTagModel<ConvertedEntityControllerLaserTag>>(context, new ConvertedEntityControllerLaserTagModel<>(context.bakeLayer(ConvertedEntityControllerLaserTagModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerLaserTag entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_LIGHTBRIDGE.get(), context -> new MobRenderer<ConvertedEntityControllerLightBridge, ConvertedEntityControllerLightBridgeModel<ConvertedEntityControllerLightBridge>>(context, new ConvertedEntityControllerLightBridgeModel<>(context.bakeLayer(ConvertedEntityControllerLightBridgeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerLightBridge entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_PARKOUR.get(), context -> new MobRenderer<ConvertedEntityControllerParkour, ConvertedEntityControllerParkourModel<ConvertedEntityControllerParkour>>(context, new ConvertedEntityControllerParkourModel<>(context.bakeLayer(ConvertedEntityControllerParkourModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerParkour entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_REDLIGHT.get(), context -> new MobRenderer<ConvertedEntityControllerRedlight, ConvertedEntityControllerRedlightModel<ConvertedEntityControllerRedlight>>(context, new ConvertedEntityControllerRedlightModel<>(context.bakeLayer(ConvertedEntityControllerRedlightModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerRedlight entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_TARGETS.get(), context -> new MobRenderer<ConvertedEntityControllerTargets, ConvertedEntityControllerTargetsModel<ConvertedEntityControllerTargets>>(context, new ConvertedEntityControllerTargetsModel<>(context.bakeLayer(ConvertedEntityControllerTargetsModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerTargets entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_TRAMPOLINE_DODGEBALL.get(), context -> new MobRenderer<ConvertedEntityControllerTrampolineDodgeball, ConvertedEntityControllerTrampolineDodgeballModel<ConvertedEntityControllerTrampolineDodgeball>>(context, new ConvertedEntityControllerTrampolineDodgeballModel<>(context.bakeLayer(ConvertedEntityControllerTrampolineDodgeballModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerTrampolineDodgeball entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CONTROLLER_TREADMILL.get(), context -> new MobRenderer<ConvertedEntityControllerTreadmill, ConvertedEntityControllerTreadmillModel<ConvertedEntityControllerTreadmill>>(context, new ConvertedEntityControllerTreadmillModel<>(context.bakeLayer(ConvertedEntityControllerTreadmillModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityControllerTreadmill entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/grandmaster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_COURSERING.get(), context -> new MobRenderer<ConvertedEntityCourseRing, HumanoidModel<ConvertedEntityCourseRing>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCourseRing entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRABULON.get(), context -> new MobRenderer<ConvertedEntityCrabulon, ConvertedEntityCrabulonModel<ConvertedEntityCrabulon>>(context, new ConvertedEntityCrabulonModel<>(context.bakeLayer(ConvertedEntityCrabulonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCrabulon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/crabulon1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRAWKER.get(), context -> new MobRenderer<ConvertedEntityCrawker, ConvertedEntityCrawkerModel<ConvertedEntityCrawker>>(context, new ConvertedEntityCrawkerModel<>(context.bakeLayer(ConvertedEntityCrawkerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCrawker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/crawker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRUSHER.get(), context -> new MobRenderer<ConvertedEntityCrusher, ConvertedEntityCrusherModel<ConvertedEntityCrusher>>(context, new ConvertedEntityCrusherModel<>(context.bakeLayer(ConvertedEntityCrusherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCrusher entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/crusher.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRYOBEAM.get(), context -> new MobRenderer<ConvertedEntityCryoBeamEffect, HumanoidModel<ConvertedEntityCryoBeamEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCryoBeamEffect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/cryo_beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CRYONUS.get(), context -> new MobRenderer<ConvertedEntityCryonus, ConvertedEntityCryonusModel<ConvertedEntityCryonus>>(context, new ConvertedEntityCryonusModel<>(context.bakeLayer(ConvertedEntityCryonusModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCryonus entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cryonus.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU.get(), context -> new MobRenderer<ConvertedEntityCthulhu, ConvertedEntityCthulhuModel<ConvertedEntityCthulhu>>(context, new ConvertedEntityCthulhuModel<>(context.bakeLayer(ConvertedEntityCthulhuModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhu entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cthulhu/cthulhu.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_BEAM.get(), context -> new MobRenderer<ConvertedEntityCthulhuBeam, HumanoidModel<ConvertedEntityCthulhuBeam>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuBeam entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/projectiles/cthulhu/beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_BLACK_HOLE.get(), context -> new MobRenderer<ConvertedEntityCthulhuBlackHole, HumanoidModel<ConvertedEntityCthulhuBlackHole>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuBlackHole entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/blackhole_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_CLOUD.get(), context -> new MobRenderer<ConvertedEntityCthulhuCloud, HumanoidModel<ConvertedEntityCthulhuCloud>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuCloud entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_DEATH_FX.get(), context -> new MobRenderer<ConvertedEntityCthulhuDeathFX, HumanoidModel<ConvertedEntityCthulhuDeathFX>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuDeathFX entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/cthulhu/death_explosion.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_HEALING_ORB.get(), context -> new MobRenderer<ConvertedEntityCthulhuHealingOrb, ConvertedEntityCthulhuHealingOrbModel<ConvertedEntityCthulhuHealingOrb>>(context, new ConvertedEntityCthulhuHealingOrbModel<>(context.bakeLayer(ConvertedEntityCthulhuHealingOrbModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuHealingOrb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cthulhu/healing_orb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_PART.get(), context -> new MobRenderer<ConvertedEntityCthulhuPart, HumanoidModel<ConvertedEntityCthulhuPart>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuPart entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_RIFT.get(), context -> new MobRenderer<ConvertedEntityCthulhuRift, ConvertedEntityCthulhuRiftModel<ConvertedEntityCthulhuRift>>(context, new ConvertedEntityCthulhuRiftModel<>(context.bakeLayer(ConvertedEntityCthulhuRiftModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuRift entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rift/boss_rift1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_SPEAR.get(), context -> new MobRenderer<ConvertedEntityCthulhuSpear, HumanoidModel<ConvertedEntityCthulhuSpear>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuSpear entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/projectiles/cthulhu/beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_TENTACLE.get(), context -> new MobRenderer<ConvertedEntityCthulhuTentacle, ConvertedEntityCthulhuTentacleModel<ConvertedEntityCthulhuTentacle>>(context, new ConvertedEntityCthulhuTentacleModel<>(context.bakeLayer(ConvertedEntityCthulhuTentacleModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuTentacle entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cthulhu/tentacle.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_TENTACLE_PERSIST.get(), context -> new MobRenderer<ConvertedEntityCthulhuTentaclePersist, HumanoidModel<ConvertedEntityCthulhuTentaclePersist>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuTentaclePersist entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CTHULHU_TURRET.get(), context -> new MobRenderer<ConvertedEntityCthulhuTurret, ConvertedEntityCthulhuTurretModel<ConvertedEntityCthulhuTurret>>(context, new ConvertedEntityCthulhuTurretModel<>(context.bakeLayer(ConvertedEntityCthulhuTurretModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCthulhuTurret entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/cthulhu/turret.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_CYCLOS.get(), context -> new MobRenderer<ConvertedEntityCyclos, ConvertedEntityCyclosModel<ConvertedEntityCyclos>>(context, new ConvertedEntityCyclosModel<>(context.bakeLayer(ConvertedEntityCyclosModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityCyclos entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/cyclos.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DARRIO.get(), context -> new MobRenderer<ConvertedEntityDarrio, ConvertedEntityDarrioModel<ConvertedEntityDarrio>>(context, new ConvertedEntityDarrioModel<>(context.bakeLayer(ConvertedEntityDarrioModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDarrio entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/darrio.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEBTCOLLECTOR.get(), context -> new MobRenderer<ConvertedEntityDebtCollectorEffect, HumanoidModel<ConvertedEntityDebtCollectorEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDebtCollectorEffect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/debt_scythe.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANT_HUSK.get(), context -> new MobRenderer<ConvertedEntityDeviantHusk, ConvertedEntityDeviantHuskModel<ConvertedEntityDeviantHusk>>(context, new ConvertedEntityDeviantHuskModel<>(context.bakeLayer(ConvertedEntityDeviantHuskModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantHusk entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/devianthusk.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANT_WITHER.get(), context -> new MobRenderer<ConvertedEntityDeviantWither, ConvertedEntityDeviantWitherModel<ConvertedEntityDeviantWither>>(context, new ConvertedEntityDeviantWitherModel<>(context.bakeLayer(ConvertedEntityDeviantWitherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantWither entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant_wither.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANT_WOLF.get(), context -> new MobRenderer<ConvertedEntityDeviantWolf, ConvertedEntityDeviantWolfModel<ConvertedEntityDeviantWolf>>(context, new ConvertedEntityDeviantWolfModel<>(context.bakeLayer(ConvertedEntityDeviantWolfModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantWolf entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantwolf.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTAMALGAM.get(), context -> new MobRenderer<ConvertedEntityDeviantAmalgam, ConvertedEntityDeviantAmalgamModel<ConvertedEntityDeviantAmalgam>>(context, new ConvertedEntityDeviantAmalgamModel<>(context.bakeLayer(ConvertedEntityDeviantAmalgamModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantAmalgam entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantamalgam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTBAT.get(), context -> new MobRenderer<ConvertedEntityDeviantBat, ConvertedEntityDeviantBatModel<ConvertedEntityDeviantBat>>(context, new ConvertedEntityDeviantBatModel<>(context.bakeLayer(ConvertedEntityDeviantBatModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantBat entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantbat.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTBEAR.get(), context -> new MobRenderer<ConvertedEntityDeviantBear, ConvertedEntityDeviantBearModel<ConvertedEntityDeviantBear>>(context, new ConvertedEntityDeviantBearModel<>(context.bakeLayer(ConvertedEntityDeviantBearModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantBear entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantbear.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTBLAZE.get(), context -> new MobRenderer<ConvertedEntityDeviantBlaze, ConvertedEntityDeviantBlazeModel<ConvertedEntityDeviantBlaze>>(context, new ConvertedEntityDeviantBlazeModel<>(context.bakeLayer(ConvertedEntityDeviantBlazeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantBlaze entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantblaze.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTCAVESPIDER.get(), context -> new MobRenderer<ConvertedEntityDeviantCaveSpider, ConvertedEntityDeviantCaveSpiderModel<ConvertedEntityDeviantCaveSpider>>(context, new ConvertedEntityDeviantCaveSpiderModel<>(context.bakeLayer(ConvertedEntityDeviantCaveSpiderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantCaveSpider entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantcavespider.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTCHICKEN.get(), context -> new MobRenderer<ConvertedEntityDeviantChicken, ConvertedEntityDeviantChickenModel<ConvertedEntityDeviantChicken>>(context, new ConvertedEntityDeviantChickenModel<>(context.bakeLayer(ConvertedEntityDeviantChickenModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantChicken entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantchicken.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTCOW.get(), context -> new MobRenderer<ConvertedEntityDeviantCow, ConvertedEntityDeviantCowModel<ConvertedEntityDeviantCow>>(context, new ConvertedEntityDeviantCowModel<>(context.bakeLayer(ConvertedEntityDeviantCowModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantCow entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantcow.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTCREEPER.get(), context -> new MobRenderer<ConvertedEntityDeviantCreeper, ConvertedEntityDeviantCreeperModel<ConvertedEntityDeviantCreeper>>(context, new ConvertedEntityDeviantCreeperModel<>(context.bakeLayer(ConvertedEntityDeviantCreeperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantCreeper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantcreeper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTCRYSTAL.get(), context -> new MobRenderer<ConvertedEntityDeviantCrystal, ConvertedEntityDeviantCrystalModel<ConvertedEntityDeviantCrystal>>(context, new ConvertedEntityDeviantCrystalModel<>(context.bakeLayer(ConvertedEntityDeviantCrystalModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantCrystal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/crystal_deviant.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTDIMTRADER.get(), context -> new MobRenderer<ConvertedEntityDeviantDimTrader, ConvertedEntityDeviantDimTraderModel<ConvertedEntityDeviantDimTrader>>(context, new ConvertedEntityDeviantDimTraderModel<>(context.bakeLayer(ConvertedEntityDeviantDimTraderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantDimTrader entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantdimtrader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTENDERMAN.get(), context -> new MobRenderer<ConvertedEntityDeviantEnderman, ConvertedEntityDeviantEndermanModel<ConvertedEntityDeviantEnderman>>(context, new ConvertedEntityDeviantEndermanModel<>(context.bakeLayer(ConvertedEntityDeviantEndermanModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantEnderman entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantenderman.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTEVOKER.get(), context -> new MobRenderer<ConvertedEntityDeviantEvoker, ConvertedEntityDeviantEvokerModel<ConvertedEntityDeviantEvoker>>(context, new ConvertedEntityDeviantEvokerModel<>(context.bakeLayer(ConvertedEntityDeviantEvokerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantEvoker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantevoker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTEVOKERVEX.get(), context -> new MobRenderer<ConvertedEntityDeviantEvokerVex, ConvertedEntityDeviantEvokerVexModel<ConvertedEntityDeviantEvokerVex>>(context, new ConvertedEntityDeviantEvokerVexModel<>(context.bakeLayer(ConvertedEntityDeviantEvokerVexModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantEvokerVex entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantvex.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTFANG.get(), context -> new MobRenderer<ConvertedEntityDeviantEvokerFangs, ConvertedEntityDeviantEvokerFangsModel<ConvertedEntityDeviantEvokerFangs>>(context, new ConvertedEntityDeviantEvokerFangsModel<>(context.bakeLayer(ConvertedEntityDeviantEvokerFangsModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantEvokerFangs entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/projectiles/deviantevokerfangs.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTGHAST.get(), context -> new MobRenderer<ConvertedEntityDeviantGhast, ConvertedEntityDeviantGhastModel<ConvertedEntityDeviantGhast>>(context, new ConvertedEntityDeviantGhastModel<>(context.bakeLayer(ConvertedEntityDeviantGhastModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantGhast entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantghast.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTGOLEM.get(), context -> new MobRenderer<ConvertedEntityDeviantGolem, ConvertedEntityDeviantGolemModel<ConvertedEntityDeviantGolem>>(context, new ConvertedEntityDeviantGolemModel<>(context.bakeLayer(ConvertedEntityDeviantGolemModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantGolem entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantgolem.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTGUARDIAN.get(), context -> new MobRenderer<ConvertedEntityDeviantGuardian, ConvertedEntityDeviantGuardianModel<ConvertedEntityDeviantGuardian>>(context, new ConvertedEntityDeviantGuardianModel<>(context.bakeLayer(ConvertedEntityDeviantGuardianModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantGuardian entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantguardian.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTHORSE.get(), context -> new MobRenderer<ConvertedEntityDeviantHorse, ConvertedEntityDeviantHorseModel<ConvertedEntityDeviantHorse>>(context, new ConvertedEntityDeviantHorseModel<>(context.bakeLayer(ConvertedEntityDeviantHorseModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantHorse entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/devianthorse.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTLLAMA.get(), context -> new MobRenderer<ConvertedEntityDeviantLlama, ConvertedEntityDeviantLlamaModel<ConvertedEntityDeviantLlama>>(context, new ConvertedEntityDeviantLlamaModel<>(context.bakeLayer(ConvertedEntityDeviantLlamaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantLlama entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantllama.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTMAGMACUBE.get(), context -> new MobRenderer<ConvertedEntityDeviantMagmacube, ConvertedEntityDeviantMagmacubeModel<ConvertedEntityDeviantMagmacube>>(context, new ConvertedEntityDeviantMagmacubeModel<>(context.bakeLayer(ConvertedEntityDeviantMagmacubeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantMagmacube entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantmagmacube.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTMOOSHROOM.get(), context -> new MobRenderer<ConvertedEntityDeviantMooshroom, ConvertedEntityDeviantMooshroomModel<ConvertedEntityDeviantMooshroom>>(context, new ConvertedEntityDeviantMooshroomModel<>(context.bakeLayer(ConvertedEntityDeviantMooshroomModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantMooshroom entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantmooshroom.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTOCELOTE.get(), context -> new MobRenderer<ConvertedEntityDeviantOcelote, ConvertedEntityDeviantOceloteModel<ConvertedEntityDeviantOcelote>>(context, new ConvertedEntityDeviantOceloteModel<>(context.bakeLayer(ConvertedEntityDeviantOceloteModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantOcelote entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantocelote.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTPIG.get(), context -> new MobRenderer<ConvertedEntityDeviantPig, ConvertedEntityDeviantPigModel<ConvertedEntityDeviantPig>>(context, new ConvertedEntityDeviantPigModel<>(context.bakeLayer(ConvertedEntityDeviantPigModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantPig entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantpig.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTPIGLIN.get(), context -> new MobRenderer<ConvertedEntityDeviantPiglin, ConvertedEntityDeviantPiglinModel<ConvertedEntityDeviantPiglin>>(context, new ConvertedEntityDeviantPiglinModel<>(context.bakeLayer(ConvertedEntityDeviantPiglinModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantPiglin entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantpiglin.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSHEEP.get(), context -> new MobRenderer<ConvertedEntityDeviantSheep, ConvertedEntityDeviantSheepModel<ConvertedEntityDeviantSheep>>(context, new ConvertedEntityDeviantSheepModel<>(context.bakeLayer(ConvertedEntityDeviantSheepModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSheep entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantsheep.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSHULKER.get(), context -> new MobRenderer<ConvertedEntityDeviantShulker, ConvertedEntityDeviantShulkerModel<ConvertedEntityDeviantShulker>>(context, new ConvertedEntityDeviantShulkerModel<>(context.bakeLayer(ConvertedEntityDeviantShulkerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantShulker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantshulker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSHULKERBULLET.get(), context -> new MobRenderer<ConvertedEntityDeviantShulkerBullet, HumanoidModel<ConvertedEntityDeviantShulkerBullet>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantShulkerBullet entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSKELETON.get(), context -> new MobRenderer<ConvertedEntityDeviantSkeleton, ConvertedEntityDeviantSkeletonModel<ConvertedEntityDeviantSkeleton>>(context, new ConvertedEntityDeviantSkeletonModel<>(context.bakeLayer(ConvertedEntityDeviantSkeletonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSkeleton entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantskeleton.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSKYWORM.get(), context -> new MobRenderer<ConvertedEntityDeviantSkyworm, ConvertedEntityDeviantSkywormModel<ConvertedEntityDeviantSkyworm>>(context, new ConvertedEntityDeviantSkywormModel<>(context.bakeLayer(ConvertedEntityDeviantSkywormModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSkyworm entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantskyworm.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSLIME.get(), context -> new MobRenderer<ConvertedEntityDeviantSlime, ConvertedEntityDeviantSlimeModel<ConvertedEntityDeviantSlime>>(context, new ConvertedEntityDeviantSlimeModel<>(context.bakeLayer(ConvertedEntityDeviantSlimeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSlime entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantslime.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSLIMESTRIDER.get(), context -> new MobRenderer<ConvertedEntityDeviantSlimeStrider, ConvertedEntityDeviantSlimeStriderModel<ConvertedEntityDeviantSlimeStrider>>(context, new ConvertedEntityDeviantSlimeStriderModel<>(context.bakeLayer(ConvertedEntityDeviantSlimeStriderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSlimeStrider entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantslimestrider.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSNOWMAN.get(), context -> new MobRenderer<ConvertedEntityDeviantSnowman, ConvertedEntityDeviantSnowmanModel<ConvertedEntityDeviantSnowman>>(context, new ConvertedEntityDeviantSnowmanModel<>(context.bakeLayer(ConvertedEntityDeviantSnowmanModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSnowman entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantsnowman.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSPIDER.get(), context -> new MobRenderer<ConvertedEntityDeviantSpider, ConvertedEntityDeviantSpiderModel<ConvertedEntityDeviantSpider>>(context, new ConvertedEntityDeviantSpiderModel<>(context.bakeLayer(ConvertedEntityDeviantSpiderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSpider entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantspider.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSQUID.get(), context -> new MobRenderer<ConvertedEntityDeviantSquid, ConvertedEntityDeviantSquidModel<ConvertedEntityDeviantSquid>>(context, new ConvertedEntityDeviantSquidModel<>(context.bakeLayer(ConvertedEntityDeviantSquidModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantSquid entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantsquid.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTSTRAY.get(), context -> new MobRenderer<ConvertedEntityDeviantStray, ConvertedEntityDeviantStrayModel<ConvertedEntityDeviantStray>>(context, new ConvertedEntityDeviantStrayModel<>(context.bakeLayer(ConvertedEntityDeviantStrayModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantStray entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantstray.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTVEX.get(), context -> new MobRenderer<ConvertedEntityDeviantVex, ConvertedEntityDeviantVexModel<ConvertedEntityDeviantVex>>(context, new ConvertedEntityDeviantVexModel<>(context.bakeLayer(ConvertedEntityDeviantVexModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantVex entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantvex.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTWITCH.get(), context -> new MobRenderer<ConvertedEntityDeviantWitch, ConvertedEntityDeviantWitchModel<ConvertedEntityDeviantWitch>>(context, new ConvertedEntityDeviantWitchModel<>(context.bakeLayer(ConvertedEntityDeviantWitchModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantWitch entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantwitch.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTWITHERSKELETON.get(), context -> new MobRenderer<ConvertedEntityDeviantWitherSkeleton, ConvertedEntityDeviantWitherSkeletonModel<ConvertedEntityDeviantWitherSkeleton>>(context, new ConvertedEntityDeviantWitherSkeletonModel<>(context.bakeLayer(ConvertedEntityDeviantWitherSkeletonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantWitherSkeleton entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantwitherskeleton.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DEVIANTZOMBIE.get(), context -> new MobRenderer<ConvertedEntityDeviantZombie, ConvertedEntityDeviantZombieModel<ConvertedEntityDeviantZombie>>(context, new ConvertedEntityDeviantZombieModel<>(context.bakeLayer(ConvertedEntityDeviantZombieModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDeviantZombie entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/deviant/deviantzombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DIMENSIONALMERCHANT.get(), context -> new MobRenderer<ConvertedEntityDimensionalMerchant, ConvertedEntityDimensionalMerchantModel<ConvertedEntityDimensionalMerchant>>(context, new ConvertedEntityDimensionalMerchantModel<>(context.bakeLayer(ConvertedEntityDimensionalMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDimensionalMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_default.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DOOMDOG.get(), context -> new MobRenderer<ConvertedEntityDoomDog, ConvertedEntityDoomDogModel<ConvertedEntityDoomDog>>(context, new ConvertedEntityDoomDogModel<>(context.bakeLayer(ConvertedEntityDoomDogModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDoomDog entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/doomdog.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DOOMSDAY.get(), context -> new MobRenderer<ConvertedEntityDoomsday, ConvertedEntityDoomsdayModel<ConvertedEntityDoomsday>>(context, new ConvertedEntityDoomsdayModel<>(context.bakeLayer(ConvertedEntityDoomsdayModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDoomsday entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/doomsday.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DOUBLEJAW.get(), context -> new MobRenderer<ConvertedEntityDoublejaw, ConvertedEntityDoublejawModel<ConvertedEntityDoublejaw>>(context, new ConvertedEntityDoublejawModel<>(context.bakeLayer(ConvertedEntityDoublejawModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDoublejaw entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/doublejaw.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DOUBLERANG.get(), context -> new MobRenderer<ConvertedEntityDoublerang, ConvertedEntityDoublerangModel<ConvertedEntityDoublerang>>(context, new ConvertedEntityDoublerangModel<>(context.bakeLayer(ConvertedEntityDoublerangModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDoublerang entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/doublerang1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DRIPPLER.get(), context -> new MobRenderer<ConvertedEntityDrippler, ConvertedEntityDripplerModel<ConvertedEntityDrippler>>(context, new ConvertedEntityDripplerModel<>(context.bakeLayer(ConvertedEntityDripplerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDrippler entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/drippler.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DROID.get(), context -> new MobRenderer<ConvertedEntityDroid, ConvertedEntityDroidModel<ConvertedEntityDroid>>(context, new ConvertedEntityDroidModel<>(context.bakeLayer(ConvertedEntityDroidModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDroid entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/droid_mk1_aggressive.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DROIDBOSS.get(), context -> new MobRenderer<ConvertedEntityDroidBoss, ConvertedEntityDroidBossModel<ConvertedEntityDroidBoss>>(context, new ConvertedEntityDroidBossModel<>(context.bakeLayer(ConvertedEntityDroidBossModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDroidBoss entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/droid_mk1_aggressive.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DUSKER.get(), context -> new MobRenderer<ConvertedEntityDusker, ConvertedEntityDuskerModel<ConvertedEntityDusker>>(context, new ConvertedEntityDuskerModel<>(context.bakeLayer(ConvertedEntityDuskerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDusker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/dusker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DUSKERQUEEN.get(), context -> new MobRenderer<ConvertedEntityDuskerQueen, ConvertedEntityDuskerQueenModel<ConvertedEntityDuskerQueen>>(context, new ConvertedEntityDuskerQueenModel<>(context.bakeLayer(ConvertedEntityDuskerQueenModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDuskerQueen entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/duskerqueen.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_DUSKERQUEENWEB.get(), context -> new MobRenderer<ConvertedEntityDuskerQueenWeb, HumanoidModel<ConvertedEntityDuskerQueenWeb>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityDuskerQueenWeb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/queen_web.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EELSHARK.get(), context -> new MobRenderer<ConvertedEntityEelShark, ConvertedEntityEelSharkModel<ConvertedEntityEelShark>>(context, new ConvertedEntityEelSharkModel<>(context.bakeLayer(ConvertedEntityEelSharkModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityEelShark entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/eelshark1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EFFIGYEFFECT.get(), context -> new MobRenderer<ConvertedEntityEffigyEffect, HumanoidModel<ConvertedEntityEffigyEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityEffigyEffect entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ELARA.get(), context -> new MobRenderer<ConvertedEntityElara, ConvertedEntityElaraModel<ConvertedEntityElara>>(context, new ConvertedEntityElaraModel<>(context.bakeLayer(ConvertedEntityElaraModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityElara entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/elarasiren.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ESSENCEDWELLER.get(), context -> new MobRenderer<ConvertedEntityEssenceDweller, ConvertedEntityEssenceDwellerModel<ConvertedEntityEssenceDweller>>(context, new ConvertedEntityEssenceDwellerModel<>(context.bakeLayer(ConvertedEntityEssenceDwellerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityEssenceDweller entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/essencedweller.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ESSENCEIDOL.get(), context -> new MobRenderer<ConvertedEntityEssenceIdol, ConvertedEntityEssenceIdolModel<ConvertedEntityEssenceIdol>>(context, new ConvertedEntityEssenceIdolModel<>(context.bakeLayer(ConvertedEntityEssenceIdolModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityEssenceIdol entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/essenceidol.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EXPLOSECT.get(), context -> new MobRenderer<ConvertedEntityExplosect, ConvertedEntityExplosectModel<ConvertedEntityExplosect>>(context, new ConvertedEntityExplosectModel<>(context.bakeLayer(ConvertedEntityExplosectModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityExplosect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/explosect.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_EYESLUG.get(), context -> new MobRenderer<ConvertedEntityEyeSlug, ConvertedEntityEyeSlugModel<ConvertedEntityEyeSlug>>(context, new ConvertedEntityEyeSlugModel<>(context.bakeLayer(ConvertedEntityEyeSlugModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityEyeSlug entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/eyeslug.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FERALMERCHANT.get(), context -> new MobRenderer<ConvertedEntityFeralMerchant, ConvertedEntityFeralMerchantModel<ConvertedEntityFeralMerchant>>(context, new ConvertedEntityFeralMerchantModel<>(context.bakeLayer(ConvertedEntityFeralMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFeralMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/feralmerchant.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLAPPER.get(), context -> new MobRenderer<ConvertedEntityFlapper, ConvertedEntityFlapperModel<ConvertedEntityFlapper>>(context, new ConvertedEntityFlapperModel<>(context.bakeLayer(ConvertedEntityFlapperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFlapper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/flapper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLASHFLY.get(), context -> new MobRenderer<ConvertedEntityFlashfly, ConvertedEntityFlashflyModel<ConvertedEntityFlashfly>>(context, new ConvertedEntityFlashflyModel<>(context.bakeLayer(ConvertedEntityFlashflyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFlashfly entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/flashfly.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLURKY.get(), context -> new MobRenderer<ConvertedEntityFlurky, ConvertedEntityFlurkyModel<ConvertedEntityFlurky>>(context, new ConvertedEntityFlurkyModel<>(context.bakeLayer(ConvertedEntityFlurkyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFlurky entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/flurky.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLUTTERBEE.get(), context -> new MobRenderer<ConvertedEntityFlutterbee, ConvertedEntityFlutterbeeModel<ConvertedEntityFlutterbee>>(context, new ConvertedEntityFlutterbeeModel<>(context.bakeLayer(ConvertedEntityFlutterbeeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFlutterbee entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/flutterbee.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FLUTTERFYRE.get(), context -> new MobRenderer<ConvertedEntityFlutterfyre, ConvertedEntityFlutterfyreModel<ConvertedEntityFlutterfyre>>(context, new ConvertedEntityFlutterfyreModel<>(context.bakeLayer(ConvertedEntityFlutterfyreModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFlutterfyre entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/flutterfyre.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FORBIDDENBRAND.get(), context -> new MobRenderer<ConvertedEntityForbiddenBrand, HumanoidModel<ConvertedEntityForbiddenBrand>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityForbiddenBrand entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FUNGFLY.get(), context -> new MobRenderer<ConvertedEntityFungfly, ConvertedEntityFungflyModel<ConvertedEntityFungfly>>(context, new ConvertedEntityFungflyModel<>(context.bakeLayer(ConvertedEntityFungflyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFungfly entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/fungal/fungfly_red.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_FYREWEED.get(), context -> new MobRenderer<ConvertedEntityFyreweed, ConvertedEntityFyreweedModel<ConvertedEntityFyreweed>>(context, new ConvertedEntityFyreweedModel<>(context.bakeLayer(ConvertedEntityFyreweedModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityFyreweed entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/fyreweed.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALACTICTERROR.get(), context -> new MobRenderer<ConvertedEntityGalacticTerror, ConvertedEntityGalacticTerrorModel<ConvertedEntityGalacticTerror>>(context, new ConvertedEntityGalacticTerrorModel<>(context.bakeLayer(ConvertedEntityGalacticTerrorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalacticTerror entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/galacticterror.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXY_DRAGON.get(), context -> new MobRenderer<ConvertedEntityGalaxyDragon, ConvertedEntityGalaxyDragonModel<ConvertedEntityGalaxyDragon>>(context, new ConvertedEntityGalaxyDragonModel<>(context.bakeLayer(ConvertedEntityGalaxyDragonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxyDragon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/galaxy_dragon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXYBEAST.get(), context -> new MobRenderer<ConvertedEntityGalaxyBeast, ConvertedEntityGalaxyBeastModel<ConvertedEntityGalaxyBeast>>(context, new ConvertedEntityGalaxyBeastModel<>(context.bakeLayer(ConvertedEntityGalaxyBeastModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxyBeast entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/galaxybeast_blue.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXYGLADIATOR.get(), context -> new MobRenderer<ConvertedEntityGalaxyGladiator, ConvertedEntityGalaxyGladiatorModel<ConvertedEntityGalaxyGladiator>>(context, new ConvertedEntityGalaxyGladiatorModel<>(context.bakeLayer(ConvertedEntityGalaxyGladiatorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxyGladiator entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/galaxygladiator_blue.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXYGULPER.get(), context -> new MobRenderer<ConvertedEntityGalaxyGulper, ConvertedEntityGalaxyGulperModel<ConvertedEntityGalaxyGulper>>(context, new ConvertedEntityGalaxyGulperModel<>(context.bakeLayer(ConvertedEntityGalaxyGulperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxyGulper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/galaxygulper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXYSORCERER.get(), context -> new MobRenderer<ConvertedEntityGalaxySorcerer, ConvertedEntityGalaxySorcererModel<ConvertedEntityGalaxySorcerer>>(context, new ConvertedEntityGalaxySorcererModel<>(context.bakeLayer(ConvertedEntityGalaxySorcererModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxySorcerer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/galaxysorcerer_blue.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GALAXYSPIRE.get(), context -> new MobRenderer<ConvertedEntityGalaxySpire, ConvertedEntityGalaxySpireModel<ConvertedEntityGalaxySpire>>(context, new ConvertedEntityGalaxySpireModel<>(context.bakeLayer(ConvertedEntityGalaxySpireModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGalaxySpire entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/galaxyspire.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GHOSTCOPY.get(), context -> new MobRenderer<ConvertedEntityGhostCopy, ConvertedEntityGhostCopyModel<ConvertedEntityGhostCopy>>(context, new ConvertedEntityGhostCopyModel<>(context.bakeLayer(ConvertedEntityGhostCopyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGhostCopy entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GIANT_ROCKSLUG.get(), context -> new MobRenderer<ConvertedEntityGiantRockslug, ConvertedEntityGiantRockslugModel<ConvertedEntityGiantRockslug>>(context, new ConvertedEntityGiantRockslugModel<>(context.bakeLayer(ConvertedEntityGiantRockslugModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGiantRockslug entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/giant_rockslug.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GIANTFLAPPER.get(), context -> new MobRenderer<ConvertedEntityGiantFlapper, ConvertedEntityGiantFlapperModel<ConvertedEntityGiantFlapper>>(context, new ConvertedEntityGiantFlapperModel<>(context.bakeLayer(ConvertedEntityGiantFlapperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGiantFlapper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/giantflapper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GIANTFYREWEED.get(), context -> new MobRenderer<ConvertedEntityGiantFyreweed, ConvertedEntityGiantFyreweedModel<ConvertedEntityGiantFyreweed>>(context, new ConvertedEntityGiantFyreweedModel<>(context.bakeLayer(ConvertedEntityGiantFyreweedModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGiantFyreweed entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/giantfyreweed.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLANGLER.get(), context -> new MobRenderer<ConvertedEntityGlangler, ConvertedEntityGlanglerModel<ConvertedEntityGlangler>>(context, new ConvertedEntityGlanglerModel<>(context.bakeLayer(ConvertedEntityGlanglerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGlangler entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/glangler.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOBOON.get(), context -> new MobRenderer<ConvertedEntityGloboon, ConvertedEntityGloboonModel<ConvertedEntityGloboon>>(context, new ConvertedEntityGloboonModel<>(context.bakeLayer(ConvertedEntityGloboonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGloboon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/globoon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOBRO.get(), context -> new MobRenderer<ConvertedEntityGlobro, ConvertedEntityGlobroModel<ConvertedEntityGlobro>>(context, new ConvertedEntityGlobroModel<>(context.bakeLayer(ConvertedEntityGlobroModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGlobro entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/globro.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOCHIPPER.get(), context -> new MobRenderer<ConvertedEntityGlochipper, ConvertedEntityGlochipperModel<ConvertedEntityGlochipper>>(context, new ConvertedEntityGlochipperModel<>(context.bakeLayer(ConvertedEntityGlochipperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGlochipper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/glochipper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOMITE.get(), context -> new MobRenderer<ConvertedEntityGlomite, ConvertedEntityGlomiteModel<ConvertedEntityGlomite>>(context, new ConvertedEntityGlomiteModel<>(context.bakeLayer(ConvertedEntityGlomiteModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGlomite entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/glomite.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOOP.get(), context -> new MobRenderer<ConvertedEntityGloop, ConvertedEntityGloopModel<ConvertedEntityGloop>>(context, new ConvertedEntityGloopModel<>(context.bakeLayer(ConvertedEntityGloopModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGloop entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/gloop.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOOPMOTHER.get(), context -> new MobRenderer<ConvertedEntityGloopMother, ConvertedEntityGloopMotherModel<ConvertedEntityGloopMother>>(context, new ConvertedEntityGloopMotherModel<>(context.bakeLayer(ConvertedEntityGloopMotherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGloopMother entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/gloopmother.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GLOWFISH.get(), context -> new MobRenderer<ConvertedEntityGlowfish, ConvertedEntityGlowfishModel<ConvertedEntityGlowfish>>(context, new ConvertedEntityGlowfishModel<>(context.bakeLayer(ConvertedEntityGlowfishModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGlowfish entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/glowfish1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GNAWER.get(), context -> new MobRenderer<ConvertedEntityGnawer, ConvertedEntityGnawerModel<ConvertedEntityGnawer>>(context, new ConvertedEntityGnawerModel<>(context.bakeLayer(ConvertedEntityGnawerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGnawer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/gnawer.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GORGER.get(), context -> new MobRenderer<ConvertedEntityGorger, ConvertedEntityGorgerModel<ConvertedEntityGorger>>(context, new ConvertedEntityGorgerModel<>(context.bakeLayer(ConvertedEntityGorgerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGorger entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/gorger.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GRAPPLER.get(), context -> new MobRenderer<ConvertedEntityGrappler, ConvertedEntityGrapplerModel<ConvertedEntityGrappler>>(context, new ConvertedEntityGrapplerModel<>(context.bakeLayer(ConvertedEntityGrapplerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGrappler entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/grappler.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GRAVHEAD.get(), context -> new MobRenderer<ConvertedEntityGravhead, ConvertedEntityGravheadModel<ConvertedEntityGravhead>>(context, new ConvertedEntityGravheadModel<>(context.bakeLayer(ConvertedEntityGravheadModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGravhead entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/gravhead.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_GRUBBER.get(), context -> new MobRenderer<ConvertedEntityGrubber, ConvertedEntityGrubberModel<ConvertedEntityGrubber>>(context, new ConvertedEntityGrubberModel<>(context.bakeLayer(ConvertedEntityGrubberModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityGrubber entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/grubber.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HANGER.get(), context -> new MobRenderer<ConvertedEntityHanger, ConvertedEntityHangerModel<ConvertedEntityHanger>>(context, new ConvertedEntityHangerModel<>(context.bakeLayer(ConvertedEntityHangerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityHanger entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/hanger.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HURLER.get(), context -> new MobRenderer<ConvertedEntityHurler, ConvertedEntityHurlerModel<ConvertedEntityHurler>>(context, new ConvertedEntityHurlerModel<>(context.bakeLayer(ConvertedEntityHurlerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityHurler entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/hurler.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_HYPNOSAUR.get(), context -> new MobRenderer<ConvertedEntityHypnosaur, ConvertedEntityHypnosaurModel<ConvertedEntityHypnosaur>>(context, new ConvertedEntityHypnosaurModel<>(context.bakeLayer(ConvertedEntityHypnosaurModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityHypnosaur entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/hypnosaur.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_INFINITYSTONE.get(), context -> new MobRenderer<ConvertedEntityInfinityStone, ConvertedEntityInfinityStoneModel<ConvertedEntityInfinityStone>>(context, new ConvertedEntityInfinityStoneModel<>(context.bakeLayer(ConvertedEntityInfinityStoneModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityInfinityStone entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/stone/cube_duality.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_IONEXPLOSION.get(), context -> new MobRenderer<ConvertedEntityIonExplosion, ConvertedEntityIonExplosionModel<ConvertedEntityIonExplosion>>(context, new ConvertedEntityIonExplosionModel<>(context.bakeLayer(ConvertedEntityIonExplosionModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityIonExplosion entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_JET_MOUNT.get(), context -> new MobRenderer<ConvertedEntityJetMount, ConvertedEntityJetMountModel<ConvertedEntityJetMount>>(context, new ConvertedEntityJetMountModel<>(context.bakeLayer(ConvertedEntityJetMountModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityJetMount entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rocket_mount.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_KALIKOS.get(), context -> new MobRenderer<ConvertedEntityKalikos, ConvertedEntityKalikosModel<ConvertedEntityKalikos>>(context, new ConvertedEntityKalikosModel<>(context.bakeLayer(ConvertedEntityKalikosModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityKalikos entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/kalikos.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LABWARRIOR.get(), context -> new MobRenderer<ConvertedEntityLabWarrior, ConvertedEntityLabWarriorModel<ConvertedEntityLabWarrior>>(context, new ConvertedEntityLabWarriorModel<>(context.bakeLayer(ConvertedEntityLabWarriorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLabWarrior entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/labwarrior.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LABWIZARD.get(), context -> new MobRenderer<ConvertedEntityLabWizard, ConvertedEntityLabWizardModel<ConvertedEntityLabWizard>>(context, new ConvertedEntityLabWizardModel<>(context.bakeLayer(ConvertedEntityLabWizardModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLabWizard entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/labwizard.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LASERGUNBEAM.get(), context -> new MobRenderer<ConvertedEntityLaserGunBeam, HumanoidModel<ConvertedEntityLaserGunBeam>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLaserGunBeam entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/laser_beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LASERSPIRE.get(), context -> new MobRenderer<ConvertedEntityLaserSpire, ConvertedEntityLaserSpireModel<ConvertedEntityLaserSpire>>(context, new ConvertedEntityLaserSpireModel<>(context.bakeLayer(ConvertedEntityLaserSpireModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLaserSpire entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/laser_spire.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEER.get(), context -> new MobRenderer<ConvertedEntityLeer, ConvertedEntityLeerModel<ConvertedEntityLeer>>(context, new ConvertedEntityLeerModel<>(context.bakeLayer(ConvertedEntityLeerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/leer.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEVIATHAN.get(), context -> new MobRenderer<ConvertedEntityLeviathanController, HumanoidModel<ConvertedEntityLeviathanController>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeviathanController entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/leviathan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEVIATHAN_BREATH.get(), context -> new MobRenderer<ConvertedEntityLeviathanBreath, HumanoidModel<ConvertedEntityLeviathanBreath>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeviathanBreath entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/laser_beam_bright.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEVIATHAN_HEAD.get(), context -> new MobRenderer<ConvertedEntityLeviathanHead, ConvertedEntityLeviathanHeadModel<ConvertedEntityLeviathanHead>>(context, new ConvertedEntityLeviathanHeadModel<>(context.bakeLayer(ConvertedEntityLeviathanHeadModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeviathanHead entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/leviathan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEVIATHAN_SEGMENT.get(), context -> new MobRenderer<ConvertedEntityLeviathanSegment, ConvertedEntityLeviathanSegmentModel<ConvertedEntityLeviathanSegment>>(context, new ConvertedEntityLeviathanSegmentModel<>(context.bakeLayer(ConvertedEntityLeviathanSegmentModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeviathanSegment entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/leviathan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LEVIATHAN_TAIL.get(), context -> new MobRenderer<ConvertedEntityLeviathanTail, ConvertedEntityLeviathanTailModel<ConvertedEntityLeviathanTail>>(context, new ConvertedEntityLeviathanTailModel<>(context.bakeLayer(ConvertedEntityLeviathanTailModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLeviathanTail entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/leviathan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LIGHTPUZZLEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityLightGame, ConvertedEntityLightGameModel<ConvertedEntityLightGame>>(context, new ConvertedEntityLightGameModel<>(context.bakeLayer(ConvertedEntityLightGameModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLightGame entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_lightpuzzle.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LIVORAX.get(), context -> new MobRenderer<ConvertedEntityLivorax, ConvertedEntityLivoraxModel<ConvertedEntityLivorax>>(context, new ConvertedEntityLivoraxModel<>(context.bakeLayer(ConvertedEntityLivoraxModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLivorax entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/livorax.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LIVORAXBULLET.get(), context -> new MobRenderer<ConvertedEntityLivoraxBullet, HumanoidModel<ConvertedEntityLivoraxBullet>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLivoraxBullet entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LONGFIN.get(), context -> new MobRenderer<ConvertedEntityLongfin, ConvertedEntityLongfinModel<ConvertedEntityLongfin>>(context, new ConvertedEntityLongfinModel<>(context.bakeLayer(ConvertedEntityLongfinModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLongfin entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/longfin1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LOST_BLADE.get(), context -> new MobRenderer<ConvertedEntityLostBlade, ConvertedEntityLostBladeModel<ConvertedEntityLostBlade>>(context, new ConvertedEntityLostBladeModel<>(context.bakeLayer(ConvertedEntityLostBladeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLostBlade entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/lost_blade.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LOSTDEVIANT.get(), context -> new MobRenderer<ConvertedEntityLostDeviant, ConvertedEntityLostDeviantModel<ConvertedEntityLostDeviant>>(context, new ConvertedEntityLostDeviantModel<>(context.bakeLayer(ConvertedEntityLostDeviantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLostDeviant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/lostdeviant.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LUMINOUSGUARDIAN.get(), context -> new MobRenderer<ConvertedEntityLuminousGuardian, ConvertedEntityLuminousGuardianModel<ConvertedEntityLuminousGuardian>>(context, new ConvertedEntityLuminousGuardianModel<>(context.bakeLayer(ConvertedEntityLuminousGuardianModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLuminousGuardian entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/luminous_guardian.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LUMINOUSGUARDIANLASER.get(), context -> new MobRenderer<ConvertedEntityLuminousGuardianLaser, HumanoidModel<ConvertedEntityLuminousGuardianLaser>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLuminousGuardianLaser entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/luminous_beam.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_LURCHER.get(), context -> new MobRenderer<ConvertedEntityLurcher, ConvertedEntityLurcherModel<ConvertedEntityLurcher>>(context, new ConvertedEntityLurcherModel<>(context.bakeLayer(ConvertedEntityLurcherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityLurcher entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/lurcher.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MARK_OF_DESPAIR.get(), context -> new MobRenderer<ConvertedEntityMarkOfInfiniteDespair, HumanoidModel<ConvertedEntityMarkOfInfiniteDespair>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMarkOfInfiniteDespair entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MEMPUZZLEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityMemPuzzleMerchant, ConvertedEntityMemPuzzleMerchantModel<ConvertedEntityMemPuzzleMerchant>>(context, new ConvertedEntityMemPuzzleMerchantModel<>(context.bakeLayer(ConvertedEntityMemPuzzleMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMemPuzzleMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_mempuzzle.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MINIMITE.get(), context -> new MobRenderer<ConvertedEntityMinimite, ConvertedEntityMinimiteModel<ConvertedEntityMinimite>>(context, new ConvertedEntityMinimiteModel<>(context.bakeLayer(ConvertedEntityMinimiteModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMinimite entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/minimite.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MIRRORZOMBIE.get(), context -> new MobRenderer<ConvertedEntityMirrorZombie, ConvertedEntityMirrorZombieModel<ConvertedEntityMirrorZombie>>(context, new ConvertedEntityMirrorZombieModel<>(context.bakeLayer(ConvertedEntityMirrorZombieModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMirrorZombie entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/mirrorzombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MORTARCANNON.get(), context -> new MobRenderer<ConvertedEntityMortarCannon, ConvertedEntityMortarCannonModel<ConvertedEntityMortarCannon>>(context, new ConvertedEntityMortarCannonModel<>(context.bakeLayer(ConvertedEntityMortarCannonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMortarCannon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/mortar_cannon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MULTIVERSEGHOST.get(), context -> new MobRenderer<ConvertedEntityMultiverseGhost, ConvertedEntityMultiverseGhostModel<ConvertedEntityMultiverseGhost>>(context, new ConvertedEntityMultiverseGhostModel<>(context.bakeLayer(ConvertedEntityMultiverseGhostModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMultiverseGhost entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MUSHMERRA.get(), context -> new MobRenderer<ConvertedEntityMushmerra, ConvertedEntityMushmerraModel<ConvertedEntityMushmerra>>(context, new ConvertedEntityMushmerraModel<>(context.bakeLayer(ConvertedEntityMushmerraModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMushmerra entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/fungal/mushmerra.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_MUSHMERRA_CLONE.get(), context -> new MobRenderer<ConvertedEntityMushmerraClone, ConvertedEntityMushmerraCloneModel<ConvertedEntityMushmerraClone>>(context, new ConvertedEntityMushmerraCloneModel<>(context.bakeLayer(ConvertedEntityMushmerraCloneModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityMushmerraClone entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/fungal/mushmerra.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NAT.get(), context -> new MobRenderer<ConvertedEntityNat, ConvertedEntityNatModel<ConvertedEntityNat>>(context, new ConvertedEntityNatModel<>(context.bakeLayer(ConvertedEntityNatModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNat entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/nat.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NEBULA_GIANT.get(), context -> new MobRenderer<ConvertedEntityNebulaGiant, ConvertedEntityNebulaGiantModel<ConvertedEntityNebulaGiant>>(context, new ConvertedEntityNebulaGiantModel<>(context.bakeLayer(ConvertedEntityNebulaGiantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNebulaGiant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/nebula_giant.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NEBULA_GRUNT.get(), context -> new MobRenderer<ConvertedEntityNebulaGrunt, ConvertedEntityNebulaGruntModel<ConvertedEntityNebulaGrunt>>(context, new ConvertedEntityNebulaGruntModel<>(context.bakeLayer(ConvertedEntityNebulaGruntModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNebulaGrunt entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/nebula_grunt.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NEBULA_WIZARD.get(), context -> new MobRenderer<ConvertedEntityNebulaWizard, ConvertedEntityNebulaWizardModel<ConvertedEntityNebulaWizard>>(context, new ConvertedEntityNebulaWizardModel<>(context.bakeLayer(ConvertedEntityNebulaWizardModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNebulaWizard entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/nebula_wizard.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NIGHTSHYRE.get(), context -> new MobRenderer<ConvertedEntityNightshyre, ConvertedEntityNightshyreModel<ConvertedEntityNightshyre>>(context, new ConvertedEntityNightshyreModel<>(context.bakeLayer(ConvertedEntityNightshyreModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNightshyre entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/nightshyre.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NITROEXPLOSION.get(), context -> new MobRenderer<ConvertedEntityNitroExplosion, HumanoidModel<ConvertedEntityNitroExplosion>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNitroExplosion entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NUCLEAR_EXPLOSION.get(), context -> new MobRenderer<ConvertedEntityNuclearExplosion, HumanoidModel<ConvertedEntityNuclearExplosion>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNuclearExplosion entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/nuclear_ring.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_NUXURO.get(), context -> new MobRenderer<ConvertedEntityNuxuro, ConvertedEntityNuxuroModel<ConvertedEntityNuxuro>>(context, new ConvertedEntityNuxuroModel<>(context.bakeLayer(ConvertedEntityNuxuroModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityNuxuro entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/nuxuro.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OCTOBRELLA.get(), context -> new MobRenderer<ConvertedEntityOctobrella, ConvertedEntityOctobrellaModel<ConvertedEntityOctobrella>>(context, new ConvertedEntityOctobrellaModel<>(context.bakeLayer(ConvertedEntityOctobrellaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOctobrella entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/octobrella1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_BATTLE_SNAKES.get(), context -> new MobRenderer<ConvertedEntityOperatorBattleSnakes, ConvertedEntityOperatorBattleSnakesModel<ConvertedEntityOperatorBattleSnakes>>(context, new ConvertedEntityOperatorBattleSnakesModel<>(context.bakeLayer(ConvertedEntityOperatorBattleSnakesModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorBattleSnakes entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_BOMBERS.get(), context -> new MobRenderer<ConvertedEntityOperatorBombers, ConvertedEntityOperatorBombersModel<ConvertedEntityOperatorBombers>>(context, new ConvertedEntityOperatorBombersModel<>(context.bakeLayer(ConvertedEntityOperatorBombersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorBombers entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_DUELARENA.get(), context -> new MobRenderer<ConvertedEntityOperatorDuelArena, ConvertedEntityOperatorDuelArenaModel<ConvertedEntityOperatorDuelArena>>(context, new ConvertedEntityOperatorDuelArenaModel<>(context.bakeLayer(ConvertedEntityOperatorDuelArenaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorDuelArena entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_HOLODECK.get(), context -> new MobRenderer<ConvertedEntityOperatorHolodeck, ConvertedEntityOperatorHolodeckModel<ConvertedEntityOperatorHolodeck>>(context, new ConvertedEntityOperatorHolodeckModel<>(context.bakeLayer(ConvertedEntityOperatorHolodeckModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorHolodeck entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_HUNTERS.get(), context -> new MobRenderer<ConvertedEntityOperatorHunters, ConvertedEntityOperatorHuntersModel<ConvertedEntityOperatorHunters>>(context, new ConvertedEntityOperatorHuntersModel<>(context.bakeLayer(ConvertedEntityOperatorHuntersModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorHunters entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_INK_BATTLE.get(), context -> new MobRenderer<ConvertedEntityOperatorInkBattle, ConvertedEntityOperatorInkBattleModel<ConvertedEntityOperatorInkBattle>>(context, new ConvertedEntityOperatorInkBattleModel<>(context.bakeLayer(ConvertedEntityOperatorInkBattleModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorInkBattle entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_LASER_TAG.get(), context -> new MobRenderer<ConvertedEntityOperatorLaserTag, ConvertedEntityOperatorLaserTagModel<ConvertedEntityOperatorLaserTag>>(context, new ConvertedEntityOperatorLaserTagModel<>(context.bakeLayer(ConvertedEntityOperatorLaserTagModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorLaserTag entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_LIGHTBRIDGE.get(), context -> new MobRenderer<ConvertedEntityOperatorLightBridge, ConvertedEntityOperatorLightBridgeModel<ConvertedEntityOperatorLightBridge>>(context, new ConvertedEntityOperatorLightBridgeModel<>(context.bakeLayer(ConvertedEntityOperatorLightBridgeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorLightBridge entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_PARKOUR.get(), context -> new MobRenderer<ConvertedEntityOperatorParkour, ConvertedEntityOperatorParkourModel<ConvertedEntityOperatorParkour>>(context, new ConvertedEntityOperatorParkourModel<>(context.bakeLayer(ConvertedEntityOperatorParkourModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorParkour entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_REDLIGHT.get(), context -> new MobRenderer<ConvertedEntityOperatorRedlight, ConvertedEntityOperatorRedlightModel<ConvertedEntityOperatorRedlight>>(context, new ConvertedEntityOperatorRedlightModel<>(context.bakeLayer(ConvertedEntityOperatorRedlightModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorRedlight entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_TARGETS.get(), context -> new MobRenderer<ConvertedEntityOperatorTargets, ConvertedEntityOperatorTargetsModel<ConvertedEntityOperatorTargets>>(context, new ConvertedEntityOperatorTargetsModel<>(context.bakeLayer(ConvertedEntityOperatorTargetsModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorTargets entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_TRAMPOLINE_DODGEBALL.get(), context -> new MobRenderer<ConvertedEntityOperatorTrampolineDodgeball, ConvertedEntityOperatorTrampolineDodgeballModel<ConvertedEntityOperatorTrampolineDodgeball>>(context, new ConvertedEntityOperatorTrampolineDodgeballModel<>(context.bakeLayer(ConvertedEntityOperatorTrampolineDodgeballModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorTrampolineDodgeball entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OPERATOR_TREADMILL.get(), context -> new MobRenderer<ConvertedEntityOperatorTreadmill, ConvertedEntityOperatorTreadmillModel<ConvertedEntityOperatorTreadmill>>(context, new ConvertedEntityOperatorTreadmillModel<>(context.bakeLayer(ConvertedEntityOperatorTreadmillModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOperatorTreadmill entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/contest_npc_operator.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ORBITER.get(), context -> new MobRenderer<ConvertedEntityOrbiter, ConvertedEntityOrbiterModel<ConvertedEntityOrbiter>>(context, new ConvertedEntityOrbiterModel<>(context.bakeLayer(ConvertedEntityOrbiterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOrbiter entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/orbiter.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OZOR.get(), context -> new MobRenderer<ConvertedEntityOzor, ConvertedEntityOzorModel<ConvertedEntityOzor>>(context, new ConvertedEntityOzorModel<>(context.bakeLayer(ConvertedEntityOzorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOzor entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/ozor.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_OZORDECOY.get(), context -> new MobRenderer<ConvertedEntityOzorDecoy, ConvertedEntityOzorDecoyModel<ConvertedEntityOzorDecoy>>(context, new ConvertedEntityOzorDecoyModel<>(context.bakeLayer(ConvertedEntityOzorDecoyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityOzorDecoy entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/ozor.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PARTICLETROJAN.get(), context -> new MobRenderer<ConvertedEntityParticleTrojan, ConvertedEntityParticleTrojanModel<ConvertedEntityParticleTrojan>>(context, new ConvertedEntityParticleTrojanModel<>(context.bakeLayer(ConvertedEntityParticleTrojanModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityParticleTrojan entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PEARLCOLLECTOR.get(), context -> new MobRenderer<ConvertedEntityPearlCollector, ConvertedEntityPearlCollectorModel<ConvertedEntityPearlCollector>>(context, new ConvertedEntityPearlCollectorModel<>(context.bakeLayer(ConvertedEntityPearlCollectorModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPearlCollector entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/treasure_hunter.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PHASER.get(), context -> new MobRenderer<ConvertedEntityPhaser, ConvertedEntityPhaserModel<ConvertedEntityPhaser>>(context, new ConvertedEntityPhaserModel<>(context.bakeLayer(ConvertedEntityPhaserModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPhaser entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/phaser.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PICKLEMAN.get(), context -> new MobRenderer<ConvertedEntityPickleMan, ConvertedEntityPickleManModel<ConvertedEntityPickleMan>>(context, new ConvertedEntityPickleManModel<>(context.bakeLayer(ConvertedEntityPickleManModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPickleMan entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/pickleman.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PICKLEPORTAL.get(), context -> new MobRenderer<ConvertedEntityPicklePortal, HumanoidModel<ConvertedEntityPicklePortal>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPicklePortal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/pickle_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PIPEGAMEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityPipeGameMerchant, ConvertedEntityPipeGameMerchantModel<ConvertedEntityPipeGameMerchant>>(context, new ConvertedEntityPipeGameMerchantModel<>(context.bakeLayer(ConvertedEntityPipeGameMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPipeGameMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_pipegame.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PLASMA_BOMB.get(), context -> new MobRenderer<ConvertedEntityPlasmaBomb, HumanoidModel<ConvertedEntityPlasmaBomb>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPlasmaBomb entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PLASMAEXPLOSION.get(), context -> new MobRenderer<ConvertedEntityPlasmaExplosion, ConvertedEntityPlasmaExplosionModel<ConvertedEntityPlasmaExplosion>>(context, new ConvertedEntityPlasmaExplosionModel<>(context.bakeLayer(ConvertedEntityPlasmaExplosionModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPlasmaExplosion entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/plasma_explosion.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PLASMASLICER.get(), context -> new MobRenderer<ConvertedEntityPlasmaSlicer, HumanoidModel<ConvertedEntityPlasmaSlicer>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPlasmaSlicer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/stable_plasma.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PLAYER_LIMB.get(), context -> new MobRenderer<ConvertedEntityPlayerLimb, ConvertedEntityPlayerLimbModel<ConvertedEntityPlayerLimb>>(context, new ConvertedEntityPlayerLimbModel<>(context.bakeLayer(ConvertedEntityPlayerLimbModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPlayerLimb entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PORTALEFFECT.get(), context -> new MobRenderer<ConvertedEntityPortalEffect, HumanoidModel<ConvertedEntityPortalEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPortalEffect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/tentacle_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_PUZZLEMASTER.get(), context -> new MobRenderer<ConvertedEntityPuzzleMaster, ConvertedEntityPuzzleMasterModel<ConvertedEntityPuzzleMaster>>(context, new ConvertedEntityPuzzleMasterModel<>(context.bakeLayer(ConvertedEntityPuzzleMasterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityPuzzleMaster entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/puzzle_master.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RAVAGER.get(), context -> new MobRenderer<ConvertedEntityRavager, ConvertedEntityRavagerModel<ConvertedEntityRavager>>(context, new ConvertedEntityRavagerModel<>(context.bakeLayer(ConvertedEntityRavagerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRavager entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/ravager.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RAYFISH.get(), context -> new MobRenderer<ConvertedEntityRayfish, ConvertedEntityRayfishModel<ConvertedEntityRayfish>>(context, new ConvertedEntityRayfishModel<>(context.bakeLayer(ConvertedEntityRayfishModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRayfish entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/rayfish1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_REFLECTAL.get(), context -> new MobRenderer<ConvertedEntityReflectal, ConvertedEntityReflectalModel<ConvertedEntityReflectal>>(context, new ConvertedEntityReflectalModel<>(context.bakeLayer(ConvertedEntityReflectalModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityReflectal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/reflectal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RESTORATIONCRYSTAL.get(), context -> new MobRenderer<ConvertedEntityRestorationCrystal, ConvertedEntityRestorationCrystalModel<ConvertedEntityRestorationCrystal>>(context, new ConvertedEntityRestorationCrystalModel<>(context.bakeLayer(ConvertedEntityRestorationCrystalModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRestorationCrystal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/crystal_restoration.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RHYTHMGAMEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityRhythmGameMerchant, ConvertedEntityRhythmGameMerchantModel<ConvertedEntityRhythmGameMerchant>>(context, new ConvertedEntityRhythmGameMerchantModel<>(context.bakeLayer(ConvertedEntityRhythmGameMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRhythmGameMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_rhythmgame.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RIBREX.get(), context -> new MobRenderer<ConvertedEntityRibrex, ConvertedEntityRibrexModel<ConvertedEntityRibrex>>(context, new ConvertedEntityRibrexModel<>(context.bakeLayer(ConvertedEntityRibrexModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRibrex entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/ribrex.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RIBSHARK.get(), context -> new MobRenderer<ConvertedEntityRibshark, ConvertedEntityRibsharkModel<ConvertedEntityRibshark>>(context, new ConvertedEntityRibsharkModel<>(context.bakeLayer(ConvertedEntityRibsharkModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRibshark entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/ribshark1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RIFT.get(), context -> new MobRenderer<ConvertedEntityRift, ConvertedEntityRiftModel<ConvertedEntityRift>>(context, new ConvertedEntityRiftModel<>(context.bakeLayer(ConvertedEntityRiftModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRift entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rift/rift1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RIKARUS.get(), context -> new MobRenderer<ConvertedEntityRikarus, ConvertedEntityRikarusModel<ConvertedEntityRikarus>>(context, new ConvertedEntityRikarusModel<>(context.bakeLayer(ConvertedEntityRikarusModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRikarus entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rikarus.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_RISINGPHANTOM.get(), context -> new MobRenderer<ConvertedEntityRisingPhantom, ConvertedEntityRisingPhantomModel<ConvertedEntityRisingPhantom>>(context, new ConvertedEntityRisingPhantomModel<>(context.bakeLayer(ConvertedEntityRisingPhantomModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRisingPhantom entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rising_phantom.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROCKET_STRAPPED_EXPLOSIVE.get(), context -> new MobRenderer<ConvertedEntityRocketStrappedExplosive, HumanoidModel<ConvertedEntityRocketStrappedExplosive>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRocketStrappedExplosive entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROCKPEST.get(), context -> new MobRenderer<ConvertedEntityRockpest, ConvertedEntityRockpestModel<ConvertedEntityRockpest>>(context, new ConvertedEntityRockpestModel<>(context.bakeLayer(ConvertedEntityRockpestModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRockpest entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/rockpest.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROCKSLUG.get(), context -> new MobRenderer<ConvertedEntityRockslug, ConvertedEntityRockslugModel<ConvertedEntityRockslug>>(context, new ConvertedEntityRockslugModel<>(context.bakeLayer(ConvertedEntityRockslugModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRockslug entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/rockslug.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ROCKWORM.get(), context -> new MobRenderer<ConvertedEntityRockworm, ConvertedEntityRockwormModel<ConvertedEntityRockworm>>(context, new ConvertedEntityRockwormModel<>(context.bakeLayer(ConvertedEntityRockwormModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityRockworm entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/rockworm.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SANDATTACK.get(), context -> new MobRenderer<ConvertedEntitySandAttack, ConvertedEntitySandAttackModel<ConvertedEntitySandAttack>>(context, new ConvertedEntitySandAttackModel<>(context.bakeLayer(ConvertedEntitySandAttackModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySandAttack entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sand_attack.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SCORPWING.get(), context -> new MobRenderer<ConvertedEntityScorpwing, ConvertedEntityScorpwingModel<ConvertedEntityScorpwing>>(context, new ConvertedEntityScorpwingModel<>(context.bakeLayer(ConvertedEntityScorpwingModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityScorpwing entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/scorpwing.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SCREACHER.get(), context -> new MobRenderer<ConvertedEntityScreacher, ConvertedEntityScreacherModel<ConvertedEntityScreacher>>(context, new ConvertedEntityScreacherModel<>(context.bakeLayer(ConvertedEntityScreacherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityScreacher entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/screacher.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SCREAMER.get(), context -> new MobRenderer<ConvertedEntityScreamer, ConvertedEntityScreamerModel<ConvertedEntityScreamer>>(context, new ConvertedEntityScreamerModel<>(context.bakeLayer(ConvertedEntityScreamerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityScreamer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/screamer.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SCREAMERPORTALEFFECT.get(), context -> new MobRenderer<ConvertedEntityScreamerPortalEffect, HumanoidModel<ConvertedEntityScreamerPortalEffect>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityScreamerPortalEffect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/screamer_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_SERPENT.get(), context -> new MobRenderer<ConvertedEntitySeaSerpentController, HumanoidModel<ConvertedEntitySeaSerpentController>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X32)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySeaSerpentController entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/sea_serpent.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_SERPENT_HEAD.get(), context -> new MobRenderer<ConvertedEntitySeaSerpentHead, ConvertedEntitySeaSerpentHeadModel<ConvertedEntitySeaSerpentHead>>(context, new ConvertedEntitySeaSerpentHeadModel<>(context.bakeLayer(ConvertedEntitySeaSerpentHeadModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySeaSerpentHead entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/sea_serpent.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_SERPENT_SEGMENT.get(), context -> new MobRenderer<ConvertedEntitySeaSerpentSegment, ConvertedEntitySeaSerpentSegmentModel<ConvertedEntitySeaSerpentSegment>>(context, new ConvertedEntitySeaSerpentSegmentModel<>(context.bakeLayer(ConvertedEntitySeaSerpentSegmentModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySeaSerpentSegment entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/sea_serpent.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SEA_SERPENT_TAIL.get(), context -> new MobRenderer<ConvertedEntitySeaSerpentTail, ConvertedEntitySeaSerpentTailModel<ConvertedEntitySeaSerpentTail>>(context, new ConvertedEntitySeaSerpentTailModel<>(context.bakeLayer(ConvertedEntitySeaSerpentTailModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySeaSerpentTail entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/sea_serpent.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SELECTOR.get(), context -> new MobRenderer<ConvertedEntitySelectorAttack, HumanoidModel<ConvertedEntitySelectorAttack>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySelectorAttack entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/lightning_bolt.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SENTRY.get(), context -> new MobRenderer<ConvertedEntitySentry, ConvertedEntitySentryModel<ConvertedEntitySentry>>(context, new ConvertedEntitySentryModel<>(context.bakeLayer(ConvertedEntitySentryModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySentry entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/sentry.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SENTRYCRYSTAL.get(), context -> new MobRenderer<ConvertedEntitySentryCrystal, ConvertedEntitySentryCrystalModel<ConvertedEntitySentryCrystal>>(context, new ConvertedEntitySentryCrystalModel<>(context.bakeLayer(ConvertedEntitySentryCrystalModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySentryCrystal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/crystal_sentry.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SHIMMER.get(), context -> new MobRenderer<ConvertedEntityShimmer, ConvertedEntityShimmerModel<ConvertedEntityShimmer>>(context, new ConvertedEntityShimmerModel<>(context.bakeLayer(ConvertedEntityShimmerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityShimmer entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/shimmer.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SHROOMITE.get(), context -> new MobRenderer<ConvertedEntityShroomite, ConvertedEntityShroomiteModel<ConvertedEntityShroomite>>(context, new ConvertedEntityShroomiteModel<>(context.bakeLayer(ConvertedEntityShroomiteModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityShroomite entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/fungal/shroomite.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SIGHTWALKER.get(), context -> new MobRenderer<ConvertedEntitySightwalker, ConvertedEntitySightwalkerModel<ConvertedEntitySightwalker>>(context, new ConvertedEntitySightwalkerModel<>(context.bakeLayer(ConvertedEntitySightwalkerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySightwalker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/sightwalker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SKYBOOSTER.get(), context -> new MobRenderer<ConvertedEntitySkybooster, ConvertedEntitySkyboosterModel<ConvertedEntitySkybooster>>(context, new ConvertedEntitySkyboosterModel<>(context.bakeLayer(ConvertedEntitySkyboosterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySkybooster entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/skybooster.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SKYCRAB.get(), context -> new MobRenderer<ConvertedEntitySkycrab, ConvertedEntitySkycrabModel<ConvertedEntitySkycrab>>(context, new ConvertedEntitySkycrabModel<>(context.bakeLayer(ConvertedEntitySkycrabModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySkycrab entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/skycrab.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SKYRE.get(), context -> new MobRenderer<ConvertedEntitySkyre, ConvertedEntitySkyreModel<ConvertedEntitySkyre>>(context, new ConvertedEntitySkyreModel<>(context.bakeLayer(ConvertedEntitySkyreModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySkyre entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/skyre.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SLIMESTRIDER.get(), context -> new MobRenderer<ConvertedEntitySlimeStrider, ConvertedEntitySlimeStriderModel<ConvertedEntitySlimeStrider>>(context, new ConvertedEntitySlimeStriderModel<>(context.bakeLayer(ConvertedEntitySlimeStriderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySlimeStrider entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/slimestrider.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SNAPPER.get(), context -> new MobRenderer<ConvertedEntitySnapper, ConvertedEntitySnapperModel<ConvertedEntitySnapper>>(context, new ConvertedEntitySnapperModel<>(context.bakeLayer(ConvertedEntitySnapperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySnapper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/snapper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SPECTRE.get(), context -> new MobRenderer<ConvertedEntitySpectre, ConvertedEntitySpectreModel<ConvertedEntitySpectre>>(context, new ConvertedEntitySpectreModel<>(context.bakeLayer(ConvertedEntitySpectreModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySpectre entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/spectre.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SPINOVERN.get(), context -> new MobRenderer<ConvertedEntitySpinovern, ConvertedEntitySpinovernModel<ConvertedEntitySpinovern>>(context, new ConvertedEntitySpinovernModel<>(context.bakeLayer(ConvertedEntitySpinovernModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySpinovern entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/spinovern.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SPYKER.get(), context -> new MobRenderer<ConvertedEntitySpyker, ConvertedEntitySpykerModel<ConvertedEntitySpyker>>(context, new ConvertedEntitySpykerModel<>(context.bakeLayer(ConvertedEntitySpykerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySpyker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/spyker.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STARFIEND.get(), context -> new MobRenderer<ConvertedEntityStarfiend, ConvertedEntityStarfiendModel<ConvertedEntityStarfiend>>(context, new ConvertedEntityStarfiendModel<>(context.bakeLayer(ConvertedEntityStarfiendModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityStarfiend entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starfiend.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STICKLER.get(), context -> new MobRenderer<ConvertedEntityStickler, ConvertedEntitySticklerModel<ConvertedEntityStickler>>(context, new ConvertedEntitySticklerModel<>(context.bakeLayer(ConvertedEntitySticklerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityStickler entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/stickler.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STICKYBOMB.get(), context -> new MobRenderer<ConvertedEntityStickyBomb, ConvertedEntityStickyBombModel<ConvertedEntityStickyBomb>>(context, new ConvertedEntityStickyBombModel<>(context.bakeLayer(ConvertedEntityStickyBombModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityStickyBomb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sticky_bomb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_STORMBOMB.get(), context -> new MobRenderer<ConvertedEntityStormBomb, ConvertedEntityStormBombModel<ConvertedEntityStormBomb>>(context, new ConvertedEntityStormBombModel<>(context.bakeLayer(ConvertedEntityStormBombModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityStormBomb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/storm_bomb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_SUPPLY_TRADER.get(), context -> new MobRenderer<ConvertedEntitySupplyTrader, ConvertedEntitySupplyTraderModel<ConvertedEntitySupplyTrader>>(context, new ConvertedEntitySupplyTraderModel<>(context.bakeLayer(ConvertedEntitySupplyTraderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntitySupplyTrader entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/supply_trader.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TENTACLELANTERN.get(), context -> new MobRenderer<ConvertedEntityAbyssalCrabulon, ConvertedEntityAbyssalCrabulonModel<ConvertedEntityAbyssalCrabulon>>(context, new ConvertedEntityAbyssalCrabulonModel<>(context.bakeLayer(ConvertedEntityAbyssalCrabulonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityAbyssalCrabulon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/abyssal_crabulon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TENTACLETRAP.get(), context -> new MobRenderer<ConvertedEntityTentacleTrap, ConvertedEntityTentacleTrapModel<ConvertedEntityTentacleTrap>>(context, new ConvertedEntityTentacleTrapModel<>(context.bakeLayer(ConvertedEntityTentacleTrapModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTentacleTrap entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/tentacle_trap.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TENTACLON.get(), context -> new MobRenderer<ConvertedEntityTentaclon, ConvertedEntityTentaclonModel<ConvertedEntityTentaclon>>(context, new ConvertedEntityTentaclonModel<>(context.bakeLayer(ConvertedEntityTentaclonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTentaclon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/tentaclon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TERRORFLY.get(), context -> new MobRenderer<ConvertedEntityTerrorFly, ConvertedEntityTerrorFlyModel<ConvertedEntityTerrorFly>>(context, new ConvertedEntityTerrorFlyModel<>(context.bakeLayer(ConvertedEntityTerrorFlyModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTerrorFly entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/terrorfly.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TETHERBUG.get(), context -> new MobRenderer<ConvertedEntityTetherbug, ConvertedEntityTetherbugModel<ConvertedEntityTetherbug>>(context, new ConvertedEntityTetherbugModel<>(context.bakeLayer(ConvertedEntityTetherbugModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTetherbug entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/tetherbug.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THUNDERBOMB.get(), context -> new MobRenderer<ConvertedEntityThunderBomb, ConvertedEntityThunderBombModel<ConvertedEntityThunderBomb>>(context, new ConvertedEntityThunderBombModel<>(context.bakeLayer(ConvertedEntityThunderBombModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityThunderBomb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/thunder_bomb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_THUNDYRON.get(), context -> new MobRenderer<ConvertedEntityThundyron, ConvertedEntityThundyronModel<ConvertedEntityThundyron>>(context, new ConvertedEntityThundyronModel<>(context.bakeLayer(ConvertedEntityThundyronModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityThundyron entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/thundyron.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANBLAZE.get(), context -> new MobRenderer<ConvertedEntityTitanBlaze, ConvertedEntityTitanBlazeModel<ConvertedEntityTitanBlaze>>(context, new ConvertedEntityTitanBlazeModel<>(context.bakeLayer(ConvertedEntityTitanBlazeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanBlaze entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantblaze_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANCREEPER.get(), context -> new MobRenderer<ConvertedEntityTitanCreeper, ConvertedEntityTitanCreeperModel<ConvertedEntityTitanCreeper>>(context, new ConvertedEntityTitanCreeperModel<>(context.bakeLayer(ConvertedEntityTitanCreeperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanCreeper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantcreeper_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANENDERMAN.get(), context -> new MobRenderer<ConvertedEntityTitanEnderman, ConvertedEntityTitanEndermanModel<ConvertedEntityTitanEnderman>>(context, new ConvertedEntityTitanEndermanModel<>(context.bakeLayer(ConvertedEntityTitanEndermanModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanEnderman entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantenderman_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANLLAMA.get(), context -> new MobRenderer<ConvertedEntityTitanLlama, ConvertedEntityTitanLlamaModel<ConvertedEntityTitanLlama>>(context, new ConvertedEntityTitanLlamaModel<>(context.bakeLayer(ConvertedEntityTitanLlamaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanLlama entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantllama_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANMAGMACUBE.get(), context -> new MobRenderer<ConvertedEntityTitanMagmacube, ConvertedEntityTitanMagmacubeModel<ConvertedEntityTitanMagmacube>>(context, new ConvertedEntityTitanMagmacubeModel<>(context.bakeLayer(ConvertedEntityTitanMagmacubeModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanMagmacube entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantmagmacube_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANOPOD.get(), context -> new MobRenderer<ConvertedEntityTitanopod, ConvertedEntityTitanopodModel<ConvertedEntityTitanopod>>(context, new ConvertedEntityTitanopodModel<>(context.bakeLayer(ConvertedEntityTitanopodModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanopod entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/titanopod.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANPIGLIN.get(), context -> new MobRenderer<ConvertedEntityTitanPiglin, ConvertedEntityTitanPiglinModel<ConvertedEntityTitanPiglin>>(context, new ConvertedEntityTitanPiglinModel<>(context.bakeLayer(ConvertedEntityTitanPiglinModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanPiglin entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantpiglin_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANSHULKER.get(), context -> new MobRenderer<ConvertedEntityTitanShulker, ConvertedEntityTitanShulkerModel<ConvertedEntityTitanShulker>>(context, new ConvertedEntityTitanShulkerModel<>(context.bakeLayer(ConvertedEntityTitanShulkerModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanShulker entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantshulker_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANSKELETON.get(), context -> new MobRenderer<ConvertedEntityTitanSkeleton, ConvertedEntityTitanSkeletonModel<ConvertedEntityTitanSkeleton>>(context, new ConvertedEntityTitanSkeletonModel<>(context.bakeLayer(ConvertedEntityTitanSkeletonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanSkeleton entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantskeleton_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANSPIDER.get(), context -> new MobRenderer<ConvertedEntityTitanSpider, ConvertedEntityTitanSpiderModel<ConvertedEntityTitanSpider>>(context, new ConvertedEntityTitanSpiderModel<>(context.bakeLayer(ConvertedEntityTitanSpiderModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanSpider entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantspider_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANSTRAY.get(), context -> new MobRenderer<ConvertedEntityTitanStray, ConvertedEntityTitanStrayModel<ConvertedEntityTitanStray>>(context, new ConvertedEntityTitanStrayModel<>(context.bakeLayer(ConvertedEntityTitanStrayModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanStray entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantstray_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANVEX.get(), context -> new MobRenderer<ConvertedEntityTitanVex, ConvertedEntityTitanVexModel<ConvertedEntityTitanVex>>(context, new ConvertedEntityTitanVexModel<>(context.bakeLayer(ConvertedEntityTitanVexModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanVex entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantvex_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TITANZOMBIE.get(), context -> new MobRenderer<ConvertedEntityTitanZombie, ConvertedEntityTitanZombieModel<ConvertedEntityTitanZombie>>(context, new ConvertedEntityTitanZombieModel<>(context.bakeLayer(ConvertedEntityTitanZombieModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTitanZombie entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/titan/deviantzombie_titan.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TNTZOMBIE.get(), context -> new MobRenderer<ConvertedEntityTNTZombie, ConvertedEntityTNTZombieModel<ConvertedEntityTNTZombie>>(context, new ConvertedEntityTNTZombieModel<>(context.bakeLayer(ConvertedEntityTNTZombieModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTNTZombie entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/tnt_zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TORMENTORCHAIN.get(), context -> new MobRenderer<ConvertedEntityTormentorChain, HumanoidModel<ConvertedEntityTormentorChain>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTormentorChain entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/mirror_chain.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TORNINDIVIDUAL.get(), context -> new MobRenderer<ConvertedEntityTornIndividual, ConvertedEntityTornIndividualModel<ConvertedEntityTornIndividual>>(context, new ConvertedEntityTornIndividualModel<>(context.bakeLayer(ConvertedEntityTornIndividualModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTornIndividual entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/tornindividual.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TORPEDON.get(), context -> new MobRenderer<ConvertedEntityTorpedon, ConvertedEntityTorpedonModel<ConvertedEntityTorpedon>>(context, new ConvertedEntityTorpedonModel<>(context.bakeLayer(ConvertedEntityTorpedonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTorpedon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/torpedon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TOTEMMOON.get(), context -> new MobRenderer<ConvertedEntityTotemMoon, ConvertedEntityTotemMoonModel<ConvertedEntityTotemMoon>>(context, new ConvertedEntityTotemMoonModel<>(context.bakeLayer(ConvertedEntityTotemMoonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTotemMoon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/totem/totem_moon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TOTEMPYLON.get(), context -> new MobRenderer<ConvertedEntityTotemPylon, ConvertedEntityTotemPylonModel<ConvertedEntityTotemPylon>>(context, new ConvertedEntityTotemPylonModel<>(context.bakeLayer(ConvertedEntityTotemPylonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTotemPylon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/totem/totem_pylon.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TOTEMSPLITTER.get(), context -> new MobRenderer<ConvertedEntityTotemSplitter, ConvertedEntityTotemSplitterModel<ConvertedEntityTotemSplitter>>(context, new ConvertedEntityTotemSplitterModel<>(context.bakeLayer(ConvertedEntityTotemSplitterModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTotemSplitter entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/totem/totem_splitter.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TREADMILLOBSTACLE.get(), context -> new MobRenderer<ConvertedEntityTreadmillObstacle, ConvertedEntityTreadmillObstacleModel<ConvertedEntityTreadmillObstacle>>(context, new ConvertedEntityTreadmillObstacleModel<>(context.bakeLayer(ConvertedEntityTreadmillObstacleModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTreadmillObstacle entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/treadmill_obstacle_1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TREADMILLOBSTACLEJUMPABLE.get(), context -> new MobRenderer<ConvertedEntityTreadmillObstacleJumpable, ConvertedEntityTreadmillObstacleJumpableModel<ConvertedEntityTreadmillObstacleJumpable>>(context, new ConvertedEntityTreadmillObstacleJumpableModel<>(context.bakeLayer(ConvertedEntityTreadmillObstacleJumpableModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTreadmillObstacleJumpable entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/jumpable_obstacle_1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_TRIALOBSERVER.get(), context -> new MobRenderer<ConvertedEntityTrialObserver, ConvertedEntityTrialObserverModel<ConvertedEntityTrialObserver>>(context, new ConvertedEntityTrialObserverModel<>(context.bakeLayer(ConvertedEntityTrialObserverModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityTrialObserver entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/trialobserver.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_UNDERFIN.get(), context -> new MobRenderer<ConvertedEntityUnderfin, ConvertedEntityUnderfinModel<ConvertedEntityUnderfin>>(context, new ConvertedEntityUnderfinModel<>(context.bakeLayer(ConvertedEntityUnderfinModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityUnderfin entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/sea/underfin1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_UNSTABLEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityUnstableMerchant, ConvertedEntityUnstableMerchantModel<ConvertedEntityUnstableMerchant>>(context, new ConvertedEntityUnstableMerchantModel<>(context.bakeLayer(ConvertedEntityUnstableMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityUnstableMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/unstablemerchant.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_UNSTABLERIFT.get(), context -> new MobRenderer<ConvertedEntityUnstableRift, ConvertedEntityUnstableRiftModel<ConvertedEntityUnstableRift>>(context, new ConvertedEntityUnstableRiftModel<>(context.bakeLayer(ConvertedEntityUnstableRiftModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityUnstableRift entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/rift/unstable_rift1.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_UROGO.get(), context -> new MobRenderer<ConvertedEntityUrogo, ConvertedEntityUrogoModel<ConvertedEntityUrogo>>(context, new ConvertedEntityUrogoModel<>(context.bakeLayer(ConvertedEntityUrogoModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityUrogo entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/urogo.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VECTOSECT.get(), context -> new MobRenderer<ConvertedEntityVectosect, ConvertedEntityVectosectModel<ConvertedEntityVectosect>>(context, new ConvertedEntityVectosectModel<>(context.bakeLayer(ConvertedEntityVectosectModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityVectosect entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/labyrinth/vectosect.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VELO.get(), context -> new MobRenderer<ConvertedEntityVelo, ConvertedEntityVeloModel<ConvertedEntityVelo>>(context, new ConvertedEntityVeloModel<>(context.bakeLayer(ConvertedEntityVeloModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityVelo entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/velo.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VENOMCHAIN.get(), context -> new MobRenderer<ConvertedEntityChainOfVenomsAttack, HumanoidModel<ConvertedEntityChainOfVenomsAttack>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityChainOfVenomsAttack entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/venom_chain.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VILEBULB.get(), context -> new MobRenderer<ConvertedEntityVilebulb, ConvertedEntityVilebulbModel<ConvertedEntityVilebulb>>(context, new ConvertedEntityVilebulbModel<>(context.bakeLayer(ConvertedEntityVilebulbModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityVilebulb entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/vilebulb.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VOLTAICIONIZER.get(), context -> new MobRenderer<ConvertedEntityVoltaicIonizerAttack, HumanoidModel<ConvertedEntityVoltaicIonizerAttack>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityVoltaicIonizerAttack entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/lightning_bolt.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_VYCELLIA.get(), context -> new MobRenderer<ConvertedEntityVycellia, ConvertedEntityVycelliaModel<ConvertedEntityVycellia>>(context, new ConvertedEntityVycelliaModel<>(context.bakeLayer(ConvertedEntityVycelliaModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityVycellia entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/vycellia.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WANDATTACK.get(), context -> new MobRenderer<ConvertedEntityWandAttack, HumanoidModel<ConvertedEntityWandAttack>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWandAttack entity) {
                return ResourceLocation.withDefaultNamespace("textures/entity/zombie/zombie.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WEAVER.get(), context -> new MobRenderer<ConvertedEntityWeaver, ConvertedEntityWeaverModel<ConvertedEntityWeaver>>(context, new ConvertedEntityWeaverModel<>(context.bakeLayer(ConvertedEntityWeaverModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWeaver entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/weaver.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WHACKGAMEMERCHANT.get(), context -> new MobRenderer<ConvertedEntityWhackGameMerchant, ConvertedEntityWhackGameMerchantModel<ConvertedEntityWhackGameMerchant>>(context, new ConvertedEntityWhackGameMerchantModel<>(context.bakeLayer(ConvertedEntityWhackGameMerchantModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWhackGameMerchant entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/dim_merchant/dimensionalmerchant_whackgame.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WHIRLPOOL.get(), context -> new MobRenderer<ConvertedEntityWhirlpool, HumanoidModel<ConvertedEntityWhirlpool>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWhirlpool entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/whirlpool.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WHISPER.get(), context -> new MobRenderer<ConvertedEntityWhisper, ConvertedEntityWhisperModel<ConvertedEntityWhisper>>(context, new ConvertedEntityWhisperModel<>(context.bakeLayer(ConvertedEntityWhisperModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWhisper entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/murk/whisper.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WISP.get(), context -> new MobRenderer<ConvertedEntityWisp, ConvertedEntityWispModel<ConvertedEntityWisp>>(context, new ConvertedEntityWispModel<>(context.bakeLayer(ConvertedEntityWispModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWisp entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/starforge/wisp.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WITHER_SKULLLING.get(), context -> new MobRenderer<ConvertedEntityWitherSkullling, ConvertedEntityWitherSkulllingModel<ConvertedEntityWitherSkullling>>(context, new ConvertedEntityWitherSkulllingModel<>(context.bakeLayer(ConvertedEntityWitherSkulllingModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWitherSkullling entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/wither_skullling.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_WORMHOLEPORTAL.get(), context -> new MobRenderer<ConvertedEntityWormholePortal, HumanoidModel<ConvertedEntityWormholePortal>>(context, new HumanoidModel<>(context.bakeLayer(LEGACY_BIPED_64X64)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityWormholePortal entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/particles/wormhole_portal.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_X_SCREACHER.get(), context -> new MobRenderer<ConvertedEntityXScreacher, ConvertedEntityXScreacherModel<ConvertedEntityXScreacher>>(context, new ConvertedEntityXScreacherModel<>(context.bakeLayer(ConvertedEntityXScreacherModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityXScreacher entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/xscreacher.png");
            }
        });
        event.registerEntityRenderer(ModEntities.ENTITY_ZENON.get(), context -> new MobRenderer<ConvertedEntityZenon, ConvertedEntityZenonModel<ConvertedEntityZenon>>(context, new ConvertedEntityZenonModel<>(context.bakeLayer(ConvertedEntityZenonModel.LAYER_LOCATION)), 0.5F) {
            @Override
            public ResourceLocation getTextureLocation(ConvertedEntityZenon entity) {
                return ResourceLocation.fromNamespaceAndPath("lostinfinity", "textures/entity/zenon.png");
            }
        });
    }
}
