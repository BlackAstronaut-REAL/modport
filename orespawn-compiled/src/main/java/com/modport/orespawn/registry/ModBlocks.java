package com.modport.orespawn.registry;

import com.modport.orespawn.NeoForgeMod;
import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.EntityBlock;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredBlock;
import net.neoforged.neoforge.registries.DeferredRegister;


public final class ModBlocks {
    public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(NeoForgeMod.MOD_ID);
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ALIENSPAWNBLOCK = BLOCKS.register("orespawn_alienspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ALOSPAWNBLOCK = BLOCKS.register("orespawn_alospawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ANTBLOCK = BLOCKS.register("orespawn_antblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_APPLELEAVES = BLOCKS.register("orespawn_appleleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ATTACKSQUIDSPAWNBLOCK = BLOCKS.register("orespawn_attacksquidspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BARYONYXSPAWNBLOCK = BLOCKS.register("orespawn_baryonyxspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BASILSPAWNBLOCK = BLOCKS.register("orespawn_basilspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BATSPAWNBLOCK = BLOCKS.register("orespawn_batspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BEAVERSPAWNBLOCK = BLOCKS.register("orespawn_beaverspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BEESPAWNBLOCK = BLOCKS.register("orespawn_beespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLAZESPAWNBLOCK = BLOCKS.register("orespawn_blazespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLOCKAMETHYSTBLOCK = BLOCKS.register("orespawn_blockamethystblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLOCKMOBZILLASCALEBLOCK = BLOCKS.register("orespawn_blockmobzillascaleblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLOCKRUBYBLOCK = BLOCKS.register("orespawn_blockrubyblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLOCKTITANIUMBLOCK = BLOCKS.register("orespawn_blocktitaniumblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BLOCKURANIUMBLOCK = BLOCKS.register("orespawn_blockuraniumblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BOYFRIENDSPAWNBLOCK = BLOCKS.register("orespawn_boyfriendspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BRUTALFLYSPAWNBLOCK = BLOCKS.register("orespawn_brutalflyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_BUTTERFLYPLANT = BLOCKS.register("orespawn_butterflyplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CAMASPAWNBLOCK = BLOCKS.register("orespawn_camaspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CASSOWARYSPAWNBLOCK = BLOCKS.register("orespawn_cassowaryspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CATERKILLERSPAWNBLOCK = BLOCKS.register("orespawn_caterkillerspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CAVEFISHERSPAWNBLOCK = BLOCKS.register("orespawn_cavefisherspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CAVESPIDERSPAWNBLOCK = BLOCKS.register("orespawn_cavespiderspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CEPHADROMESPAWNBLOCK = BLOCKS.register("orespawn_cephadromespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CHERRYLEAVES = BLOCKS.register("orespawn_cherryleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CHICKENSPAWNBLOCK = BLOCKS.register("orespawn_chickenspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CHIPMUNKSPAWNBLOCK = BLOCKS.register("orespawn_chipmunkspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CLIFFRACERSPAWNBLOCK = BLOCKS.register("orespawn_cliffracerspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CLOUDSHARKSPAWNBLOCK = BLOCKS.register("orespawn_cloudsharkspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_COCKATEILSPAWNBLOCK = BLOCKS.register("orespawn_cockateilspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CORNPLANT1 = BLOCKS.register("orespawn_cornplant1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CORNPLANT2 = BLOCKS.register("orespawn_cornplant2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CORNPLANT3 = BLOCKS.register("orespawn_cornplant3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CORNPLANT4 = BLOCKS.register("orespawn_cornplant4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_COWSPAWNBLOCK = BLOCKS.register("orespawn_cowspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRABSPAWNBLOCK = BLOCKS.register("orespawn_crabspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CREEPERREPELLENT = BLOCKS.register("orespawn_creeperrepellent", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CREEPERSPAWNBLOCK = BLOCKS.register("orespawn_creeperspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CREEPINGHORRORSPAWNBLOCK = BLOCKS.register("orespawn_creepinghorrorspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRICKETSPAWNBLOCK = BLOCKS.register("orespawn_cricketspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRIMINALSPAWNBLOCK = BLOCKS.register("orespawn_criminalspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYOSPAWNBLOCK = BLOCKS.register("orespawn_cryospawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALCOWSPAWNBLOCK = BLOCKS.register("orespawn_crystalcowspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFLOWERBLUE = BLOCKS.register("orespawn_crystalflowerblue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFLOWERGREEN = BLOCKS.register("orespawn_crystalflowergreen", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFLOWERRED = BLOCKS.register("orespawn_crystalflowerred", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFLOWERYELLOW = BLOCKS.register("orespawn_crystalfloweryellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFURNACEBLOCK = BLOCKS.register("orespawn_crystalfurnaceblock", () -> new EntityBlockOrespawnCrystalfurnaceblock(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockOrespawnCrystalfurnaceblock extends Block implements EntityBlock {
        public EntityBlockOrespawnCrystalfurnaceblock(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.orespawn.blockentity.ConvertedGuiBlockEntityOrespawnCrystalfurnaceblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEBLOCK_CONTAINER.get(), pos, state);
        }

        @Override
        public InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }
    }
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALFURNACEONBLOCK = BLOCKS.register("orespawn_crystalfurnaceonblock", () -> new EntityBlockOrespawnCrystalfurnaceonblock(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockOrespawnCrystalfurnaceonblock extends Block implements EntityBlock {
        public EntityBlockOrespawnCrystalfurnaceonblock(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.orespawn.blockentity.ConvertedGuiBlockEntityOrespawnCrystalfurnaceonblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALFURNACEONBLOCK_CONTAINER.get(), pos, state);
        }

        @Override
        public InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }
    }
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALLEAVES = BLOCKS.register("orespawn_crystalleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALLEAVES2 = BLOCKS.register("orespawn_crystalleaves2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALLEAVES3 = BLOCKS.register("orespawn_crystalleaves3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALPINKBLOCK = BLOCKS.register("orespawn_crystalpinkblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALPLANKSBLOCK = BLOCKS.register("orespawn_crystalplanksblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALPLANT = BLOCKS.register("orespawn_crystalplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALPLANT2 = BLOCKS.register("orespawn_crystalplant2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALPLANT3 = BLOCKS.register("orespawn_crystalplant3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALTERMITEBLOCK = BLOCKS.register("orespawn_crystaltermiteblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALTORCH = BLOCKS.register("orespawn_crystaltorch", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALTREELOG = BLOCKS.register("orespawn_crystaltreelog", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_CRYSTALWORKBENCHBLOCK = BLOCKS.register("orespawn_crystalworkbenchblock", () -> new EntityBlockOrespawnCrystalworkbenchblock(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockOrespawnCrystalworkbenchblock extends Block implements EntityBlock {
        public EntityBlockOrespawnCrystalworkbenchblock(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.orespawn.blockentity.ConvertedGuiBlockEntityOrespawnCrystalworkbenchblock(ModBlockEntities.BLOCK_ENTITY_ORESPAWN_CRYSTALWORKBENCHBLOCK_CONTAINER.get(), pos, state);
        }

        @Override
        public InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }
    }
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DRAGONFLYSPAWNBLOCK = BLOCKS.register("orespawn_dragonflyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DRAGONSPAWNBLOCK = BLOCKS.register("orespawn_dragonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DUCTTAPEBLOCK = BLOCKS.register("orespawn_ducttapeblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DUNGEONBEASTSPAWNBLOCK = BLOCKS.register("orespawn_dungeonbeastspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DUNGEONSPAWNER = BLOCKS.register("orespawn_dungeonspawner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_DUPLICATORLOG = BLOCKS.register("orespawn_duplicatorlog", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EASTERBUNNYSPAWNBLOCK = BLOCKS.register("orespawn_easterbunnyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EMPERORSCORPIONSPAWNBLOCK = BLOCKS.register("orespawn_emperorscorpionspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENCHANTEDCOWSPAWNBLOCK = BLOCKS.register("orespawn_enchantedcowspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENDERDRAGONSPAWNBLOCK = BLOCKS.register("orespawn_enderdragonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENDERKNIGHTSPAWNBLOCK = BLOCKS.register("orespawn_enderknightspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENDERMANSPAWNBLOCK = BLOCKS.register("orespawn_endermanspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENDERPEARLBLOCK = BLOCKS.register("orespawn_enderpearlblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ENDERREAPERSPAWNBLOCK = BLOCKS.register("orespawn_enderreaperspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EXPERIENCELEAVES = BLOCKS.register("orespawn_experienceleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EXPERIENCEPLANT = BLOCKS.register("orespawn_experienceplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EXTREMETORCH = BLOCKS.register("orespawn_extremetorch", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_EYEOFENDERBLOCK = BLOCKS.register("orespawn_eyeofenderblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FAIRYSPAWNBLOCK = BLOCKS.register("orespawn_fairyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FIREFLYPLANT = BLOCKS.register("orespawn_fireflyplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FLOUNDERSPAWNBLOCK = BLOCKS.register("orespawn_flounderspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FLOWERBLACK = BLOCKS.register("orespawn_flowerblack", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FLOWERBLUE = BLOCKS.register("orespawn_flowerblue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FLOWERPINK = BLOCKS.register("orespawn_flowerpink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FLOWERSCARY = BLOCKS.register("orespawn_flowerscary", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_FROGSPAWNBLOCK = BLOCKS.register("orespawn_frogspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GAMMAMETROIDSPAWNBLOCK = BLOCKS.register("orespawn_gammametroidspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GAZELLESPAWNBLOCK = BLOCKS.register("orespawn_gazellespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GHASTSPAWNBLOCK = BLOCKS.register("orespawn_ghastspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GIRLFRIENDSPAWNBLOCK = BLOCKS.register("orespawn_girlfriendspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GODZILLAPARTSPAWNBLOCK = BLOCKS.register("orespawn_godzillapartspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GODZILLASPAWNBLOCK = BLOCKS.register("orespawn_godzillaspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GOLDCOWSPAWNBLOCK = BLOCKS.register("orespawn_goldcowspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_GOLDFISHSPAWNBLOCK = BLOCKS.register("orespawn_goldfishspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_HAMMERHEADSPAWNBLOCK = BLOCKS.register("orespawn_hammerheadspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_HERCULESSPAWNBLOCK = BLOCKS.register("orespawn_herculesspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_HORSESPAWNBLOCK = BLOCKS.register("orespawn_horsespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_HYDROSPAWNBLOCK = BLOCKS.register("orespawn_hydrospawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_IRONGOLEMSPAWNBLOCK = BLOCKS.register("orespawn_irongolemspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_IRUKANDJISPAWNBLOCK = BLOCKS.register("orespawn_irukandjispawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ISLAND = BLOCKS.register("orespawn_island", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_KINGSPAWNER = BLOCKS.register("orespawn_kingspawner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_KRAKENREPELLENT = BLOCKS.register("orespawn_krakenrepellent", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_KRAKENSPAWNBLOCK = BLOCKS.register("orespawn_krakenspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_KYUUBISPAWNBLOCK = BLOCKS.register("orespawn_kyuubispawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LARGEWORMSPAWNBLOCK = BLOCKS.register("orespawn_largewormspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LAVAFOAMBLOCK = BLOCKS.register("orespawn_lavafoamblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LEAFMONSTERSPAWNBLOCK = BLOCKS.register("orespawn_leafmonsterspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LEONSPAWNBLOCK = BLOCKS.register("orespawn_leonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LETTUCEPLANT1 = BLOCKS.register("orespawn_lettuceplant1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LETTUCEPLANT2 = BLOCKS.register("orespawn_lettuceplant2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LETTUCEPLANT3 = BLOCKS.register("orespawn_lettuceplant3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LETTUCEPLANT4 = BLOCKS.register("orespawn_lettuceplant4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LIZARDSPAWNBLOCK = BLOCKS.register("orespawn_lizardspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_LURKINGTERRORSPAWNBLOCK = BLOCKS.register("orespawn_lurkingterrorspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MAGMACUBESPAWNBLOCK = BLOCKS.register("orespawn_magmacubespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MANTISSPAWNBLOCK = BLOCKS.register("orespawn_mantisspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MEDIUMWORMSPAWNBLOCK = BLOCKS.register("orespawn_mediumwormspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOLEDIRTBLOCK = BLOCKS.register("orespawn_moledirtblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOLENOIDSPAWNBLOCK = BLOCKS.register("orespawn_molenoidspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOOSHROOMSPAWNBLOCK = BLOCKS.register("orespawn_mooshroomspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOSQUITOPLANT = BLOCKS.register("orespawn_mosquitoplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOTHPLANT = BLOCKS.register("orespawn_mothplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_MOTHRASPAWNBLOCK = BLOCKS.register("orespawn_mothraspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_NASTYSAURUSSPAWNBLOCK = BLOCKS.register("orespawn_nastysaurusspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_OCELOTSPAWNBLOCK = BLOCKS.register("orespawn_ocelotspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_OREAMETHYSTBLOCK = BLOCKS.register("orespawn_oreamethystblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALCOALBLOCK = BLOCKS.register("orespawn_orecrystalcoalblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALCRYSTALBLOCK = BLOCKS.register("orespawn_orecrystalcrystalblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALFAIRYBLOCK = BLOCKS.register("orespawn_orecrystalfairyblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALGRASSBLOCK = BLOCKS.register("orespawn_orecrystalgrassblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALRATBLOCK = BLOCKS.register("orespawn_orecrystalratblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORECRYSTALSTONEBLOCK = BLOCKS.register("orespawn_orecrystalstoneblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_OREREDANTTROLLBLOCK = BLOCKS.register("orespawn_oreredanttrollblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORERUBYBLOCK = BLOCKS.register("orespawn_orerubyblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORESALTBLOCK = BLOCKS.register("orespawn_oresaltblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORETERMITETROLLBLOCK = BLOCKS.register("orespawn_oretermitetrollblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORETIGERSEYEBLOCK = BLOCKS.register("orespawn_oretigerseyeblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ORETITANIUMBLOCK = BLOCKS.register("orespawn_oretitaniumblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_OREURANIUMBLOCK = BLOCKS.register("orespawn_oreuraniumblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_OSTRICHSPAWNBLOCK = BLOCKS.register("orespawn_ostrichspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_PEACHLEAVES = BLOCKS.register("orespawn_peachleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_PEACOCKSPAWNBLOCK = BLOCKS.register("orespawn_peacockspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_PIGSPAWNBLOCK = BLOCKS.register("orespawn_pigspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_PITCHBLACKSPAWNBLOCK = BLOCKS.register("orespawn_pitchblackspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_PIZZABLOCK = BLOCKS.register("orespawn_pizzablock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_POINTYSAURUSSPAWNBLOCK = BLOCKS.register("orespawn_pointysaurusspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_QUEENSPAWNER = BLOCKS.register("orespawn_queenspawner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_QUINOAPLANT1 = BLOCKS.register("orespawn_quinoaplant1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_QUINOAPLANT2 = BLOCKS.register("orespawn_quinoaplant2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_QUINOAPLANT3 = BLOCKS.register("orespawn_quinoaplant3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_QUINOAPLANT4 = BLOCKS.register("orespawn_quinoaplant4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RADISHPLANT = BLOCKS.register("orespawn_radishplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RAINBOWANTBLOCK = BLOCKS.register("orespawn_rainbowantblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RATSPAWNBLOCK = BLOCKS.register("orespawn_ratspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_REDANTBLOCK = BLOCKS.register("orespawn_redantblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_REDCOWSPAWNBLOCK = BLOCKS.register("orespawn_redcowspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RICEPLANT = BLOCKS.register("orespawn_riceplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ROTATORSPAWNBLOCK = BLOCKS.register("orespawn_rotatorspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RTPBLOCK = BLOCKS.register("orespawn_rtpblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_RUBBERDUCKYSPAWNBLOCK = BLOCKS.register("orespawn_rubberduckyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SCARYLEAVES = BLOCKS.register("orespawn_scaryleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SCORPIONSPAWNBLOCK = BLOCKS.register("orespawn_scorpionspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SEAMONSTERSPAWNBLOCK = BLOCKS.register("orespawn_seamonsterspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SEAVIPERSPAWNBLOCK = BLOCKS.register("orespawn_seaviperspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SHEEPSPAWNBLOCK = BLOCKS.register("orespawn_sheepspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SILVERFISHSPAWNBLOCK = BLOCKS.register("orespawn_silverfishspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SKATESPAWNBLOCK = BLOCKS.register("orespawn_skatespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SKELETONSPAWNBLOCK = BLOCKS.register("orespawn_skeletonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SKYTREELOG = BLOCKS.register("orespawn_skytreelog", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SLIMESPAWNBLOCK = BLOCKS.register("orespawn_slimespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SMALLWORMSPAWNBLOCK = BLOCKS.register("orespawn_smallwormspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SNOWGOLEMSPAWNBLOCK = BLOCKS.register("orespawn_snowgolemspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SPIDERDRIVERSPAWNBLOCK = BLOCKS.register("orespawn_spiderdriverspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SPIDERSPAWNBLOCK = BLOCKS.register("orespawn_spiderspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SPITBUGSPAWNBLOCK = BLOCKS.register("orespawn_spitbugspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SPYROSPAWNBLOCK = BLOCKS.register("orespawn_spyrospawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_SQUIDSPAWNBLOCK = BLOCKS.register("orespawn_squidspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_STINKBUGSPAWNBLOCK = BLOCKS.register("orespawn_stinkbugspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_STINKYSPAWNBLOCK = BLOCKS.register("orespawn_stinkyspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_STRAWBERRYPLANT = BLOCKS.register("orespawn_strawberryplant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TERMITEBLOCK = BLOCKS.register("orespawn_termiteblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TERRIBLETERRORSPAWNBLOCK = BLOCKS.register("orespawn_terribleterrorspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_THEKINGPARTSPAWNBLOCK = BLOCKS.register("orespawn_thekingpartspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_THEKINGSPAWNBLOCK = BLOCKS.register("orespawn_thekingspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_THEQUEENPARTSPAWNBLOCK = BLOCKS.register("orespawn_thequeenpartspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_THEQUEENSPAWNBLOCK = BLOCKS.register("orespawn_thequeenspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TIGERSEYEBLOCK = BLOCKS.register("orespawn_tigerseyeblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TOMATOPLANT1 = BLOCKS.register("orespawn_tomatoplant1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TOMATOPLANT2 = BLOCKS.register("orespawn_tomatoplant2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TOMATOPLANT3 = BLOCKS.register("orespawn_tomatoplant3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TOMATOPLANT4 = BLOCKS.register("orespawn_tomatoplant4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TREXSPAWNBLOCK = BLOCKS.register("orespawn_trexspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TRIFFIDSPAWNBLOCK = BLOCKS.register("orespawn_triffidspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TROOPERBUGSPAWNBLOCK = BLOCKS.register("orespawn_trooperbugspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_TSHIRTSPAWNBLOCK = BLOCKS.register("orespawn_tshirtspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_UNSTABLEANTBLOCK = BLOCKS.register("orespawn_unstableantblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_URCHINSPAWNBLOCK = BLOCKS.register("orespawn_urchinspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_VELOSPAWNBLOCK = BLOCKS.register("orespawn_velospawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_VILLAGERSPAWNBLOCK = BLOCKS.register("orespawn_villagerspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_VORTEXSPAWNBLOCK = BLOCKS.register("orespawn_vortexspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WATERDRAGONSPAWNBLOCK = BLOCKS.register("orespawn_waterdragonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WHALESPAWNBLOCK = BLOCKS.register("orespawn_whalespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WITCHSPAWNBLOCK = BLOCKS.register("orespawn_witchspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WITHERBOSSSPAWNBLOCK = BLOCKS.register("orespawn_witherbossspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WITHERSKELETONSPAWNBLOCK = BLOCKS.register("orespawn_witherskeletonspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_WOLFSPAWNBLOCK = BLOCKS.register("orespawn_wolfspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ZOMBIEPIGMANSPAWNBLOCK = BLOCKS.register("orespawn_zombiepigmanspawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ORESPAWN_ZOMBIESPAWNBLOCK = BLOCKS.register("orespawn_zombiespawnblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));

    private ModBlocks() {}

    public static void register(IEventBus modEventBus) {
        BLOCKS.register(modEventBus);
    }
}
