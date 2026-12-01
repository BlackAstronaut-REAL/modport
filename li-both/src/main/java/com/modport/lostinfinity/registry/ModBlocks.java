package com.modport.lostinfinity.registry;

import com.modport.lostinfinity.NeoForgeMod;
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
    public static final DeferredBlock<Block> BLOCK_ACID_LANTERN = BLOCKS.register("acid_lantern", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ACID_POCKET = BLOCKS.register("acid_pocket", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ACIDBULBS = BLOCKS.register("acidbulbs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ACIDBULBS_STEM = BLOCKS.register("acidbulbs_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ACIDIC_CONCOCTION_GEL = BLOCKS.register("acidic_concoction_gel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ACIDICGEL = BLOCKS.register("acidicgel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ALIGNMENT_DIAL_GAME = BLOCKS.register("alignment_dial_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ALIGNMENT_TILE = BLOCKS.register("alignment_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ANCIENT_SYMBOL = BLOCKS.register("ancient_symbol", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ANCIENT_SYMBOL_INTERPRETER = BLOCKS.register("ancient_symbol_interpreter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHBLOOM = BLOCKS.register("archbloom", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHBLOOM_STEM = BLOCKS.register("archbloom_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHGRASS = BLOCKS.register("archgrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHLUMGRASS = BLOCKS.register("archlumgrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHLUMILIGHT = BLOCKS.register("archlumilight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHLUMIO_GATE = BLOCKS.register("archlumio_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHLUMIO_GATE_PASS = BLOCKS.register("archlumio_gate_pass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHLUMIO_ROCK = BLOCKS.register("archlumio_rock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHVINE = BLOCKS.register("archvine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARCHVINE_ROOT = BLOCKS.register("archvine_root", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_ANI_SLABS_BLUE = BLOCKS.register("arena_ani_slabs_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_ANI_SLABS_SEA = BLOCKS.register("arena_ani_slabs_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BARRIER = BLOCKS.register("arena_barrier", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_BLACK = BLOCKS.register("arena_brick_black", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_BLACK_STAIRS = BLOCKS.register("arena_brick_black_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_BLUE = BLOCKS.register("arena_brick_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_BLUE_STAIRS = BLOCKS.register("arena_brick_blue_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_RED = BLOCKS.register("arena_brick_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_RED_STAIRS = BLOCKS.register("arena_brick_red_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_YELLOW = BLOCKS.register("arena_brick_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_BRICK_YELLOW_STAIRS = BLOCKS.register("arena_brick_yellow_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_GLASS_BLUE = BLOCKS.register("arena_glass_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_GLASS_ORANGE = BLOCKS.register("arena_glass_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_GLASS_SEA = BLOCKS.register("arena_glass_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_GLASS_YELLOW = BLOCKS.register("arena_glass_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMP_BLUE = BLOCKS.register("arena_lamp_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMP_DARK = BLOCKS.register("arena_lamp_dark", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMP_RED = BLOCKS.register("arena_lamp_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMP_SEA = BLOCKS.register("arena_lamp_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMPRAZOR_BLUE = BLOCKS.register("arena_lamprazor_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMPRAZOR_RED = BLOCKS.register("arena_lamprazor_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_LAMPRAZOR_YELLOW = BLOCKS.register("arena_lamprazor_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_PILLAR_BLUE = BLOCKS.register("arena_pillar_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_PILLAR_SEA = BLOCKS.register("arena_pillar_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_PILLAR_YELLOW = BLOCKS.register("arena_pillar_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_SLABS_BLUE = BLOCKS.register("arena_slabs_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_SLABS_SEA = BLOCKS.register("arena_slabs_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_STEEL_BLACK = BLOCKS.register("arena_steel_black", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_STEEL_BLUE = BLOCKS.register("arena_steel_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ARENA_SUMMONER = BLOCKS.register("arena_summoner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTRALLIUM_ORE = BLOCKS.register("astrallium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROBARRIER_BLUE = BLOCKS.register("astrobarrier_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROBARRIER_GREEN = BLOCKS.register("astrobarrier_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROBARRIER_PURPLE = BLOCKS.register("astrobarrier_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROBARRIER_YELLOW = BLOCKS.register("astrobarrier_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROMOLT = BLOCKS.register("astromolt", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROMOLT_BUBBLE = BLOCKS.register("astromolt_bubble", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROMUD = BLOCKS.register("astromud", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK = BLOCKS.register("astrorock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_BLUE = BLOCKS.register("astrorock_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_CRYSTAL_BLUE = BLOCKS.register("astrorock_crystal_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_CRYSTAL_PINK = BLOCKS.register("astrorock_crystal_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_GLASS = BLOCKS.register("astrorock_glass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_GREEN = BLOCKS.register("astrorock_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_HARDENED = BLOCKS.register("astrorock_hardened", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_LAMP_BLUE = BLOCKS.register("astrorock_lamp_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_LAMP_GREEN = BLOCKS.register("astrorock_lamp_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_LAMP_PURPLE = BLOCKS.register("astrorock_lamp_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_LAMP_YELLOW = BLOCKS.register("astrorock_lamp_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_PURPLE = BLOCKS.register("astrorock_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_STAIRS = BLOCKS.register("astrorock_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROROCK_YELLOW = BLOCKS.register("astrorock_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ASTROSTEEL = BLOCKS.register("astrosteel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ATOMITE_ORE = BLOCKS.register("atomite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_AUGMENTICON_CREATOR = BLOCKS.register("augmenticon_creator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_AUGMENTOR = BLOCKS.register("augmentor", () -> new EntityBlockAugmentor(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockAugmentor extends Block implements EntityBlock {
        public EntityBlockAugmentor(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityAugmentor(ModBlockEntities.BLOCK_ENTITY_AUGMENTOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_AURADINE_ORE = BLOCKS.register("auradine_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_AZURE_ROOT = BLOCKS.register("azure_root", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BATTLE_SNAKE = BLOCKS.register("battle_snake", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BATTLE_SNAKE_HEAD = BLOCKS.register("battle_snake_head", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BATTLE_SNAKE_POWERUP = BLOCKS.register("battle_snake_powerup", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BEE_HIVE = BLOCKS.register("bee_hive", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLAZING_DAHILA_STEM = BLOCKS.register("blazing_dahila_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLAZING_DAHILA_TOP = BLOCKS.register("blazing_dahila_top", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHT_EYE = BLOCKS.register("blight_eye", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHT_EYE_EMPTY = BLOCKS.register("blight_eye_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHT_IDOL_SUMMONER = BLOCKS.register("blight_idol_summoner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHT_MOUTH = BLOCKS.register("blight_mouth", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTBLOOM = BLOCKS.register("blightbloom", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTBLOOM_STEM = BLOCKS.register("blightbloom_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTCUBES = BLOCKS.register("blightcubes", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTED_CORE = BLOCKS.register("blighted_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTGRASS = BLOCKS.register("blightgrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTLUMGRASS = BLOCKS.register("blightlumgrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTLUMIO_ROCK = BLOCKS.register("blightlumio_rock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTSTOCKS = BLOCKS.register("blightstocks", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTSTOCKS_TOP = BLOCKS.register("blightstocks_top", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTVINE = BLOCKS.register("blightvine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLIGHTVINE_ROOT = BLOCKS.register("blightvine_root", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLISTERBULB = BLOCKS.register("blisterbulb", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRACK = BLOCKS.register("block_track", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRACK_USED = BLOCKS.register("block_track_used", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRACK_WIN = BLOCKS.register("block_track_win", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_BLAZE = BLOCKS.register("block_trigger_blaze", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_CREEPER = BLOCKS.register("block_trigger_creeper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_DIMTRADER = BLOCKS.register("block_trigger_dimtrader", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_ENDERMAN = BLOCKS.register("block_trigger_enderman", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_INGOT = BLOCKS.register("block_trigger_ingot", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_MYSTERY = BLOCKS.register("block_trigger_mystery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_PIGLIN = BLOCKS.register("block_trigger_piglin", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_SKELETON = BLOCKS.register("block_trigger_skeleton", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_SPIDER = BLOCKS.register("block_trigger_spider", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BLOCK_TRIGGER_STRAY = BLOCKS.register("block_trigger_stray", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBER_WALL_FLOOR = BLOCKS.register("bomber_wall_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBER_WALL_HARD = BLOCKS.register("bomber_wall_hard", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBER_WALL_SOFT = BLOCKS.register("bomber_wall_soft", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBERS_POWERUP_CLOSED = BLOCKS.register("bombers_powerup_closed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBERS_POWERUP_COOLDOWN = BLOCKS.register("bombers_powerup_cooldown", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBERS_POWERUP_SHIELD = BLOCKS.register("bombers_powerup_shield", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBERS_POWERUP_SIZE = BLOCKS.register("bombers_powerup_size", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOMBERS_POWERUP_SPEED = BLOCKS.register("bombers_powerup_speed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BOSS_GATE = BLOCKS.register("boss_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_BUMBLEFRUIT = BLOCKS.register("bumblefruit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CATATONITE_ORE = BLOCKS.register("catatonite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CAVECRYSTAL_BLUE = BLOCKS.register("cavecrystal_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CAVECRYSTAL_PINK = BLOCKS.register("cavecrystal_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CAVECRYSTAL_RED = BLOCKS.register("cavecrystal_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CAVEVINE = BLOCKS.register("cavevine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_ARMOR_NAVY = BLOCKS.register("celestial_armor_navy", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_ARMOR_PINK = BLOCKS.register("celestial_armor_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_ARMOR_PURPLE = BLOCKS.register("celestial_armor_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_ARMOR_TEAL = BLOCKS.register("celestial_armor_teal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_BARRIER = BLOCKS.register("celestial_barrier", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_BODY_BLUE = BLOCKS.register("celestial_body_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_BODY_RED = BLOCKS.register("celestial_body_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_BODY_VIOLET = BLOCKS.register("celestial_body_violet", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_BODY_YELLOW = BLOCKS.register("celestial_body_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_CORE_BLUE = BLOCKS.register("celestial_core_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_CORE_GREEN = BLOCKS.register("celestial_core_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_CORE_ORANGE = BLOCKS.register("celestial_core_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_CORE_YELLOW = BLOCKS.register("celestial_core_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_EYE_BLUE = BLOCKS.register("celestial_eye_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_EYE_LIME = BLOCKS.register("celestial_eye_lime", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_EYE_PINK = BLOCKS.register("celestial_eye_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_EYE_YELLOW = BLOCKS.register("celestial_eye_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_OUTER_BLUE = BLOCKS.register("celestial_outer_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_OUTER_MAROON = BLOCKS.register("celestial_outer_maroon", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_OUTER_NAVY = BLOCKS.register("celestial_outer_navy", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_OUTER_PURPLE = BLOCKS.register("celestial_outer_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_TRIM_NAVY = BLOCKS.register("celestial_trim_navy", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_TRIM_PINK = BLOCKS.register("celestial_trim_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_TRIM_PURPLE = BLOCKS.register("celestial_trim_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELESTIAL_TRIM_TEAL = BLOCKS.register("celestial_trim_teal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_CHARGER = BLOCKS.register("cell_charger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_CONTAINER_3 = BLOCKS.register("cell_container_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_CONTAINER_5 = BLOCKS.register("cell_container_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_CONTAINER_7 = BLOCKS.register("cell_container_7", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_CONTAINER_9 = BLOCKS.register("cell_container_9", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELL_GAME = BLOCKS.register("cell_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CELLULAR_ORE = BLOCKS.register("cellular_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_BAY = BLOCKS.register("champion_bay", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_BAY_LIGHT = BLOCKS.register("champion_bay_light", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_BATTLESNAKES = BLOCKS.register("champion_carpet_battlesnakes", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_BATTLESNAKES_CUT = BLOCKS.register("champion_carpet_battlesnakes_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_BOMBERS = BLOCKS.register("champion_carpet_bombers", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_BOMBERS_CUT = BLOCKS.register("champion_carpet_bombers_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_CUT = BLOCKS.register("champion_carpet_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_DODGEBALL = BLOCKS.register("champion_carpet_dodgeball", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_DODGEBALL_CUT = BLOCKS.register("champion_carpet_dodgeball_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_DUEL = BLOCKS.register("champion_carpet_duel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_DUEL_CUT = BLOCKS.register("champion_carpet_duel_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_HOLODECK = BLOCKS.register("champion_carpet_holodeck", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_HOLODECK_CUT = BLOCKS.register("champion_carpet_holodeck_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_HUNTERS = BLOCKS.register("champion_carpet_hunters", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_HUNTERS_CUT = BLOCKS.register("champion_carpet_hunters_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_INKWARS = BLOCKS.register("champion_carpet_inkwars", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_INKWARS_CUT = BLOCKS.register("champion_carpet_inkwars_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_LASERWARZ = BLOCKS.register("champion_carpet_laserwarz", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_LASERWARZ_CUT = BLOCKS.register("champion_carpet_laserwarz_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_LIGHTBRIDGE = BLOCKS.register("champion_carpet_lightbridge", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_LIGHTBRIDGE_CUT = BLOCKS.register("champion_carpet_lightbridge_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_OBSTACLEALLEY = BLOCKS.register("champion_carpet_obstaclealley", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_OBSTACLEALLEY_CUT = BLOCKS.register("champion_carpet_obstaclealley_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_PARKOUR = BLOCKS.register("champion_carpet_parkour", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_PARKOUR_CUT = BLOCKS.register("champion_carpet_parkour_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_REDLIGHT = BLOCKS.register("champion_carpet_redlight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_REDLIGHT_CUT = BLOCKS.register("champion_carpet_redlight_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_TARGETS = BLOCKS.register("champion_carpet_targets", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_TARGETS_CUT = BLOCKS.register("champion_carpet_targets_cut", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_CARPET_WAITINGZONE = BLOCKS.register("champion_carpet_waitingzone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DOOR_AJAR = BLOCKS.register("champion_door_ajar", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DOOR_CLOSED = BLOCKS.register("champion_door_closed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DOOR_OPEN = BLOCKS.register("champion_door_open", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DUNGEON_BOX = BLOCKS.register("champion_dungeon_box", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DUNGEON_BRICK = BLOCKS.register("champion_dungeon_brick", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DUNGEON_PLATING = BLOCKS.register("champion_dungeon_plating", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DUNGEON_SELECTOR = BLOCKS.register("champion_dungeon_selector", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_DUNGEON_WINDOW = BLOCKS.register("champion_dungeon_window", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_ELIMINATOR = BLOCKS.register("champion_eliminator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_FOUNTAIN_TRAP = BLOCKS.register("champion_fountain_trap", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_GATE = BLOCKS.register("champion_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_GLASS = BLOCKS.register("champion_glass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_GLASS_DARK = BLOCKS.register("champion_glass_dark", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_GLOWING_TILE = BLOCKS.register("champion_glowing_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_HEAT_TRAP = BLOCKS.register("champion_heat_trap", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_LAUNCHER = BLOCKS.register("champion_launcher", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_LIGHT = BLOCKS.register("champion_light", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_LOGO_CORE = BLOCKS.register("champion_logo_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_LOGO_GOLD = BLOCKS.register("champion_logo_gold", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_LOGO_PURPLE = BLOCKS.register("champion_logo_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_PLATFORM = BLOCKS.register("champion_platform", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_PLATFORM_HIGHLIGHTED = BLOCKS.register("champion_platform_highlighted", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_REINFORCEMENT = BLOCKS.register("champion_reinforcement", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_SIGNAL_GREEN = BLOCKS.register("champion_signal_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_SIGNAL_RED = BLOCKS.register("champion_signal_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STEEL = BLOCKS.register("champion_steel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STEEL_BEAM = BLOCKS.register("champion_steel_beam", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STEEL_FLOOR = BLOCKS.register("champion_steel_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STEEL_STAIRS = BLOCKS.register("champion_steel_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STEEL_WIRING = BLOCKS.register("champion_steel_wiring", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STROBE_SYNC1 = BLOCKS.register("champion_strobe_sync1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STROBE_SYNC2 = BLOCKS.register("champion_strobe_sync2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STROBE_SYNC3 = BLOCKS.register("champion_strobe_sync3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STROBE_SYNC4 = BLOCKS.register("champion_strobe_sync4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_STROBE_SYNC5 = BLOCKS.register("champion_strobe_sync5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_TEMPEREDGLASS = BLOCKS.register("champion_temperedglass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_TEMPEREDGLASS_HIGHLIGHTED = BLOCKS.register("champion_temperedglass_highlighted", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHAMPION_WALL = BLOCKS.register("champion_wall", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHEMISTRY_TABLE = BLOCKS.register("chemistry_table", () -> new EntityBlockChemistryTable(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockChemistryTable extends Block implements EntityBlock {
        public EntityBlockChemistryTable(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityChemistryTable(ModBlockEntities.BLOCK_ENTITY_CHEMISTRY_TABLE_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_CHIP_FORMATTER = BLOCKS.register("chip_formatter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHIP_FORMATTER_POWER = BLOCKS.register("chip_formatter_power", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHROMA_GAME = BLOCKS.register("chroma_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CHROMA_TILE = BLOCKS.register("chroma_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CIRCUIT_CALIBRATOR = BLOCKS.register("circuit_calibrator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CIRCUIT_MONITOR = BLOCKS.register("circuit_monitor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CLOVINITE_ORE = BLOCKS.register("clovinite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_COMBUSTION_ENGINE = BLOCKS.register("combustion_engine", () -> new EntityBlockCombustionEngine(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockCombustionEngine extends Block implements EntityBlock {
        public EntityBlockCombustionEngine(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityCombustionEngine(ModBlockEntities.BLOCK_ENTITY_COMBUSTION_ENGINE_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_COMPRESSIONTABLE = BLOCKS.register("compressiontable", () -> new EntityBlockCompressiontable(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockCompressiontable extends Block implements EntityBlock {
        public EntityBlockCompressiontable(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityCompressiontable(ModBlockEntities.BLOCK_ENTITY_COMPRESSIONTABLE_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_CONCENTRATED_ACID = BLOCKS.register("concentrated_acid", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONNECT_BLOCK = BLOCKS.register("connect_block", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONNECT_BLOCK_RED = BLOCKS.register("connect_block_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONNECT_BLOCK_YELLOW = BLOCKS.register("connect_block_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONNECT_BUTTON = BLOCKS.register("connect_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONNECT_GAME = BLOCKS.register("connect_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CONTAINMENT_GATE = BLOCKS.register("containment_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_COSMIC_FRACTURE = BLOCKS.register("cosmic_fracture", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRUSHER_BUTTON = BLOCKS.register("crusher_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTAL_DEPOSIT = BLOCKS.register("crystal_deposit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTAL_LILY = BLOCKS.register("crystal_lily", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTALBLOSSOMS = BLOCKS.register("crystalblossoms", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTALBLOSSOMS_STEM = BLOCKS.register("crystalblossoms_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTALLIZED_SOIL = BLOCKS.register("crystallized_soil", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTALLIZED_SOIL_POWERED = BLOCKS.register("crystallized_soil_powered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTALLIZED_SOIL_UNPOWERED = BLOCKS.register("crystallized_soil_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CRYSTONIUM_ORE = BLOCKS.register("crystonium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_CTHULHU_SPAWNER = BLOCKS.register("cthulhu_spawner", () -> new EntityBlockCthulhuSpawner(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockCthulhuSpawner extends Block implements EntityBlock {
        public EntityBlockCthulhuSpawner(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityCthulhuSpawner(ModBlockEntities.BLOCK_ENTITY_CTHULHU_SPAWNER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_DARK_ROUGH_CORAL = BLOCKS.register("dark_rough_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DARKSTEEL_ORE = BLOCKS.register("darksteel_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DARKVINE = BLOCKS.register("darkvine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DARKWORLD_CONVERTER = BLOCKS.register("darkworld_converter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DECONSTRUCTOR = BLOCKS.register("deconstructor", () -> new EntityBlockDeconstructor(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockDeconstructor extends Block implements EntityBlock {
        public EntityBlockDeconstructor(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityDeconstructor(ModBlockEntities.BLOCK_ENTITY_DECONSTRUCTOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_DENSE_KELP = BLOCKS.register("dense_kelp", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DEPLETED_ORE = BLOCKS.register("depleted_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DEPTH_MODULE = BLOCKS.register("depth_module", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DETHERIUM_ORE = BLOCKS.register("detherium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DEVIANT_WEEDS = BLOCKS.register("deviant_weeds", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DEVIATION_FIELD = BLOCKS.register("deviation_field", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DIMENSIONALIZER = BLOCKS.register("dimensionalizer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DOOMGLOW = BLOCKS.register("doomglow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DRILL_BEAM = BLOCKS.register("drill_beam", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DRILL_CONSOLE = BLOCKS.register("drill_console", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DRILL_CONTROL = BLOCKS.register("drill_control", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DRILL_HEAD = BLOCKS.register("drill_head", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_DRILL_SHAFT = BLOCKS.register("drill_shaft", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EFFICIENCY_MODULE = BLOCKS.register("efficiency_module", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERGRASS = BLOCKS.register("embergrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERIUM_ORE = BLOCKS.register("emberium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERKELP = BLOCKS.register("emberkelp", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERLEAF = BLOCKS.register("emberleaf", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERSLAG = BLOCKS.register("emberslag", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMBERSLAG_DEPOSIT = BLOCKS.register("emberslag_deposit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EMPTY_HIVENITE = BLOCKS.register("empty_hivenite", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ENGHOULED_ASTROROCK = BLOCKS.register("enghouled_astrorock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EQUIVINE = BLOCKS.register("equivine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ETERNAL_BEACON = BLOCKS.register("eternal_beacon", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ETHERSTOCK = BLOCKS.register("etherstock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_EXOTHERMITE_ORE = BLOCKS.register("exothermite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FABRIC_REFORMULATOR = BLOCKS.register("fabric_reformulator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FABRICATION_BATTERY = BLOCKS.register("fabrication_battery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FABRICATION_TABLE = BLOCKS.register("fabrication_table", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_CHAIN = BLOCKS.register("factory_chain", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_CRATE = BLOCKS.register("factory_crate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_FLOOR = BLOCKS.register("factory_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_LANTERN = BLOCKS.register("factory_lantern", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_PLATFORM_DOUBLE = BLOCKS.register("factory_platform_double", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_PLATFORM_HALF = BLOCKS.register("factory_platform_half", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FACTORY_SCAFFOLD = BLOCKS.register("factory_scaffold", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FALL_BRIDGE = BLOCKS.register("fall_bridge", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FIRELILLY = BLOCKS.register("firelilly", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FISH_CHOW = BLOCKS.register("fish_chow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGE_STALACTITE = BLOCKS.register("forge_stalactite", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGEBLOOM = BLOCKS.register("forgebloom", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGEFIRE_LANTERN = BLOCKS.register("forgefire_lantern", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGEROCK = BLOCKS.register("forgerock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_BLUE = BLOCKS.register("forgeshroom_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_GREEN = BLOCKS.register("forgeshroom_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_PURPLE = BLOCKS.register("forgeshroom_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_RED = BLOCKS.register("forgeshroom_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_STEM = BLOCKS.register("forgeshroom_stem", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FORGESHROOM_YELLOW = BLOCKS.register("forgeshroom_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FOSSIL_COMBINER = BLOCKS.register("fossil_combiner", () -> new EntityBlockFossilCombiner(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockFossilCombiner extends Block implements EntityBlock {
        public EntityBlockFossilCombiner(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityFossilCombiner(ModBlockEntities.BLOCK_ENTITY_FOSSIL_COMBINER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_FOSSIL_TRACK = BLOCKS.register("fossil_track", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUNGAL_ASTROMUD = BLOCKS.register("fungal_astromud", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUNGAL_ASTROMUD_BLUE = BLOCKS.register("fungal_astromud_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUNGAL_ASTROMUD_TEAL = BLOCKS.register("fungal_astromud_teal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUNGAL_ASTROROCK = BLOCKS.register("fungal_astrorock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUNGAL_BLOCKAGE = BLOCKS.register("fungal_blockage", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_FUSION_TABLE = BLOCKS.register("fusion_table", () -> new EntityBlockFusionTable(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockFusionTable extends Block implements EntityBlock {
        public EntityBlockFusionTable(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityFusionTable(ModBlockEntities.BLOCK_ENTITY_FUSION_TABLE_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_GALACTIC_CHALLENGE = BLOCKS.register("galactic_challenge", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_GATE = BLOCKS.register("galaxy_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_ARC = BLOCKS.register("galaxy_portal_arc", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_BLIGHT = BLOCKS.register("galaxy_portal_blight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_HOME = BLOCKS.register("galaxy_portal_home", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_LUMIN = BLOCKS.register("galaxy_portal_lumin", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_MANU = BLOCKS.register("galaxy_portal_manu", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_PORTAL_MOLTEN = BLOCKS.register("galaxy_portal_molten", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_SPORE_BLUE = BLOCKS.register("galaxy_spore_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_SPORE_GREEN = BLOCKS.register("galaxy_spore_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_SPORE_PINK = BLOCKS.register("galaxy_spore_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_SPORE_YELLOW = BLOCKS.register("galaxy_spore_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_VINE_BLUE = BLOCKS.register("galaxy_vine_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_VINE_GREEN = BLOCKS.register("galaxy_vine_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_VINE_PINK = BLOCKS.register("galaxy_vine_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALAXY_VINE_YELLOW = BLOCKS.register("galaxy_vine_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALDUNGEONREWARD1 = BLOCKS.register("galdungeonreward1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALDUNGEONREWARD2 = BLOCKS.register("galdungeonreward2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALDUNGEONREWARD3 = BLOCKS.register("galdungeonreward3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALDUNGEONREWARD4 = BLOCKS.register("galdungeonreward4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GALDUNGEONTARGET = BLOCKS.register("galdungeontarget", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GEARBOX = BLOCKS.register("gearbox", () -> new EntityBlockGearbox(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockGearbox extends Block implements EntityBlock {
        public EntityBlockGearbox(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityGearbox(ModBlockEntities.BLOCK_ENTITY_GEARBOX_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_GLOGLOBES = BLOCKS.register("gloglobes", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GLOOMINESSENCE_ORE = BLOCKS.register("gloominessence_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GLOOMINESSENCE_ORE_EMPTY = BLOCKS.register("gloominessence_ore_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GLOWING_IGNEOUS_MURKSTONE = BLOCKS.register("glowing_igneous_murkstone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GLOWINGWEEDS = BLOCKS.register("glowingweeds", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GLOWVINE = BLOCKS.register("glowvine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GRINDER = BLOCKS.register("grinder", () -> new EntityBlockGrinder(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockGrinder extends Block implements EntityBlock {
        public EntityBlockGrinder(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityGrinder(ModBlockEntities.BLOCK_ENTITY_GRINDER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_GUIDE_BLOCK = BLOCKS.register("guide_block", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GUIDE_BUTTON = BLOCKS.register("guide_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_GUIDE_START = BLOCKS.register("guide_start", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HEATSAND = BLOCKS.register("heatsand", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HEATWEED = BLOCKS.register("heatweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HEXTORIUM_ORE = BLOCKS.register("hextorium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HIGH_POWERED_CHARGER = BLOCKS.register("high_powered_charger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HIVENITE_EMPTY = BLOCKS.register("hivenite_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HIVENITE_ORE = BLOCKS.register("hivenite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HONEY_GEL = BLOCKS.register("honey_gel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HONEY_GEL_EMPTY = BLOCKS.register("honey_gel_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HYPER_GENERATOR_POWERED = BLOCKS.register("hyper_generator_powered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HYPER_GENERATOR_UNPOWERED = BLOCKS.register("hyper_generator_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HYPER_MELDER_POWERED = BLOCKS.register("hyper_melder_powered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_HYPER_MELDER_UNPOWERED = BLOCKS.register("hyper_melder_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_IGNEOUS_MURKSTONE = BLOCKS.register("igneous_murkstone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_IGNEOUS_PEARL_ORE = BLOCKS.register("igneous_pearl_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_IGNEOUS_SEASTONE = BLOCKS.register("igneous_seastone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_INCADIUM_ORE = BLOCKS.register("incadium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_INCANDESCITE_ORE = BLOCKS.register("incandescite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_INKABLE_FLOOR = BLOCKS.register("inkable_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ION_BOMB = BLOCKS.register("ion_bomb", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_IONITE_ORE = BLOCKS.register("ionite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_BLANK = BLOCKS.register("item_challenge_blank", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_BONE = BLOCKS.register("item_challenge_bone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_BRANCH = BLOCKS.register("item_challenge_branch", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_BULB = BLOCKS.register("item_challenge_bulb", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_COLLECTOR = BLOCKS.register("item_challenge_collector", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_CRATE = BLOCKS.register("item_challenge_crate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_DUSKER = BLOCKS.register("item_challenge_dusker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_EXPLOSAC = BLOCKS.register("item_challenge_explosac", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_EYE = BLOCKS.register("item_challenge_eye", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_FANGS = BLOCKS.register("item_challenge_fangs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_FEATHER = BLOCKS.register("item_challenge_feather", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_FUSE = BLOCKS.register("item_challenge_fuse", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_GLOOP = BLOCKS.register("item_challenge_gloop", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_HEAVYCRYS = BLOCKS.register("item_challenge_heavycrys", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_MAGSTONE = BLOCKS.register("item_challenge_magstone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_NIGHTMARE = BLOCKS.register("item_challenge_nightmare", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_POLAR = BLOCKS.register("item_challenge_polar", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_REFLECTIVE = BLOCKS.register("item_challenge_reflective", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_SHADHIDE = BLOCKS.register("item_challenge_shadhide", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_SLIME = BLOCKS.register("item_challenge_slime", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_SPINE = BLOCKS.register("item_challenge_spine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_STICKY = BLOCKS.register("item_challenge_sticky", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_CHALLENGE_TONGUE = BLOCKS.register("item_challenge_tongue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ITEM_RIPPER = BLOCKS.register("item_ripper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_KELP = BLOCKS.register("kelp", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_KILLER_VINE = BLOCKS.register("killer_vine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_KYLAXIUM_ORE = BLOCKS.register("kylaxium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_GAME_BLUE = BLOCKS.register("lab_game_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_GAME_PURPLE = BLOCKS.register("lab_game_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_GAME_STARTER_ORANGE = BLOCKS.register("lab_game_starter_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_GAME_YELLOW = BLOCKS.register("lab_game_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_GATE = BLOCKS.register("lab_gate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAB_RELOCATOR = BLOCKS.register("lab_relocator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_CHARGER_CORE = BLOCKS.register("labyrinth_charger_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_CHARGER_LIT = BLOCKS.register("labyrinth_charger_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_CHARGER_UNPOWERED = BLOCKS.register("labyrinth_charger_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_ETERNAL_CORE = BLOCKS.register("labyrinth_eternal_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_FLOOR = BLOCKS.register("labyrinth_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_FLOOR_PURPLE = BLOCKS.register("labyrinth_floor_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_FLOOR_RED = BLOCKS.register("labyrinth_floor_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GEOLOCATOR_BLUE = BLOCKS.register("labyrinth_geolocator_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GEOLOCATOR_CORE = BLOCKS.register("labyrinth_geolocator_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GEOLOCATOR_GREEN = BLOCKS.register("labyrinth_geolocator_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GEOLOCATOR_RED = BLOCKS.register("labyrinth_geolocator_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GEOLOCATOR_YELLOW = BLOCKS.register("labyrinth_geolocator_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GLASS_BLUE = BLOCKS.register("labyrinth_glass_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GLASS_GREEN = BLOCKS.register("labyrinth_glass_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_GLASS_RED = BLOCKS.register("labyrinth_glass_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_LAMP = BLOCKS.register("labyrinth_lamp", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_LAMP_BLUE = BLOCKS.register("labyrinth_lamp_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_LAMP_GREEN = BLOCKS.register("labyrinth_lamp_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_METAL_BLACK = BLOCKS.register("labyrinth_metal_black", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_METAL_BLUE = BLOCKS.register("labyrinth_metal_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_METAL_PURPLE = BLOCKS.register("labyrinth_metal_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_METAL_RED = BLOCKS.register("labyrinth_metal_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_PORTAL_GREEN = BLOCKS.register("labyrinth_portal_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LABYRINTH_PORTAL_RED = BLOCKS.register("labyrinth_portal_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_BLUE_1 = BLOCKS.register("launch_coordinator_blue_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_BLUE_3 = BLOCKS.register("launch_coordinator_blue_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_BLUE_4 = BLOCKS.register("launch_coordinator_blue_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_BLUE_5 = BLOCKS.register("launch_coordinator_blue_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_EMPTY = BLOCKS.register("launch_coordinator_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_GREEN_1 = BLOCKS.register("launch_coordinator_green_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_GREEN_3 = BLOCKS.register("launch_coordinator_green_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_GREEN_4 = BLOCKS.register("launch_coordinator_green_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_GREEN_5 = BLOCKS.register("launch_coordinator_green_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_PURPLE_1 = BLOCKS.register("launch_coordinator_purple_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_PURPLE_3 = BLOCKS.register("launch_coordinator_purple_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_PURPLE_4 = BLOCKS.register("launch_coordinator_purple_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_PURPLE_5 = BLOCKS.register("launch_coordinator_purple_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_RED_1 = BLOCKS.register("launch_coordinator_red_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_RED_3 = BLOCKS.register("launch_coordinator_red_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_RED_4 = BLOCKS.register("launch_coordinator_red_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_COORDINATOR_RED_5 = BLOCKS.register("launch_coordinator_red_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_CORE = BLOCKS.register("launch_core", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_PAD = BLOCKS.register("launch_pad", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LAUNCH_PAD_UNPOWERED = BLOCKS.register("launch_pad_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_ARCHLUM = BLOCKS.register("leaves_archlum", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_BLIGHT = BLOCKS.register("leaves_blight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_CELESTIAL_BLUE = BLOCKS.register("leaves_celestial_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_CELESTIAL_PURPLE = BLOCKS.register("leaves_celestial_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_CELESTIAL_RED = BLOCKS.register("leaves_celestial_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_CELESTIAL_SEA = BLOCKS.register("leaves_celestial_sea", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_DARKBORN = BLOCKS.register("leaves_darkborn", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_LUMIO = BLOCKS.register("leaves_lumio", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_METALLOID = BLOCKS.register("leaves_metalloid", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_MURK = BLOCKS.register("leaves_murk", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_NITRO = BLOCKS.register("leaves_nitro", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_RADIANT = BLOCKS.register("leaves_radiant", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_REBIRTH = BLOCKS.register("leaves_rebirth", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LEAVES_SNARL = BLOCKS.register("leaves_snarl", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_BRIDGE = BLOCKS.register("light_bridge", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_EMITTER = BLOCKS.register("light_emitter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_RECEIVER = BLOCKS.register("light_receiver", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_REFLECTOR = BLOCKS.register("light_reflector", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_SMOOTH_CORAL = BLOCKS.register("light_smooth_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_SWITCH_GAME = BLOCKS.register("light_switch_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_SWITCH_OFF = BLOCKS.register("light_switch_off", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_SWITCH_ON = BLOCKS.register("light_switch_on", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_TILE_DARK = BLOCKS.register("light_tile_dark", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_TILE_LIT = BLOCKS.register("light_tile_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LIGHT_TILE_RANDOMIZER = BLOCKS.register("light_tile_randomizer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_ARCHBLIGHTED = BLOCKS.register("logs_archblighted", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_ARCHLUM = BLOCKS.register("logs_archlum", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_ARCHLUM_WRAPPED = BLOCKS.register("logs_archlum_wrapped", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_CELESTIAL = BLOCKS.register("logs_celestial", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_CELESTIAL_PURPLE = BLOCKS.register("logs_celestial_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_CELESTIAL_RED = BLOCKS.register("logs_celestial_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_METALLOID = BLOCKS.register("logs_metalloid", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_MURK = BLOCKS.register("logs_murk", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LOGS_NITRO = BLOCKS.register("logs_nitro", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUCIENT_ORE = BLOCKS.register("lucient_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMCUBES = BLOCKS.register("lumcubes", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMGLOW = BLOCKS.register("lumglow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMGRASS = BLOCKS.register("lumgrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMILIGHT = BLOCKS.register("lumilight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMIO_IDOL_SUMMONER = BLOCKS.register("lumio_idol_summoner", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMIO_ORE = BLOCKS.register("lumio_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMIO_ORE_EMPTY = BLOCKS.register("lumio_ore_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_LUMIO_ROCK = BLOCKS.register("lumio_rock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MAIN_POWER_TERMINAL = BLOCKS.register("main_power_terminal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MELODIC_SEQUENCER = BLOCKS.register("melodic_sequencer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MELODY_BUTTON = BLOCKS.register("melody_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_META_MATERIALIZER = BLOCKS.register("meta_materializer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MICRO_ROCKET = BLOCKS.register("micro_rocket", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MODULATION_BATTERY = BLOCKS.register("modulation_battery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MODULATOR = BLOCKS.register("modulator", () -> new EntityBlockModulator(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockModulator extends Block implements EntityBlock {
        public EntityBlockModulator(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityModulator(ModBlockEntities.BLOCK_ENTITY_MODULATOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_MODULE_CREATOR = BLOCKS.register("module_creator", () -> new EntityBlockModuleCreator(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockModuleCreator extends Block implements EntityBlock {
        public EntityBlockModuleCreator(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityModuleCreator(ModBlockEntities.BLOCK_ENTITY_MODULE_CREATOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_MOLDED_SEA_CLAY = BLOCKS.register("molded_sea_clay", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MOLTEN_SEASTONE = BLOCKS.register("molten_seastone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MOLTROCK = BLOCKS.register("moltrock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MONOMER_CUBE = BLOCKS.register("monomer_cube", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MONOMER_DEPOSIT = BLOCKS.register("monomer_deposit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MOON_FLOWER = BLOCKS.register("moon_flower", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MOSSY_ASTROROCK = BLOCKS.register("mossy_astrorock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MULTIVERSITE_MURK = BLOCKS.register("multiversite_murk", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MULTIVERSITE_OVERWORLD = BLOCKS.register("multiversite_overworld", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKBRICK_HALF = BLOCKS.register("murkbrick_half", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKBRICK_STAIRS = BLOCKS.register("murkbrick_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKBRICKS = BLOCKS.register("murkbricks", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKCORE = BLOCKS.register("murkcore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKDIRT = BLOCKS.register("murkdirt", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKGLASS = BLOCKS.register("murkglass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKICE = BLOCKS.register("murkice", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKPLANK_HALF = BLOCKS.register("murkplank_half", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKPLANK_STAIRS = BLOCKS.register("murkplank_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKPLANKS = BLOCKS.register("murkplanks", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKSOIL = BLOCKS.register("murksoil", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MURKSTONE = BLOCKS.register("murkstone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MUSHWEED = BLOCKS.register("mushweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MUTANT_BLOOM = BLOCKS.register("mutant_bloom", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MYRITE_ORE = BLOCKS.register("myrite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_MYRITE_ORE_DARK = BLOCKS.register("myrite_ore_dark", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NAVIGATION_DEVICE = BLOCKS.register("navigation_device", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NAVIGATION_NODULE = BLOCKS.register("navigation_nodule", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEBULOUS_BEACON = BLOCKS.register("nebulous_beacon", () -> new EntityBlockNebulousBeacon(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockNebulousBeacon extends Block implements EntityBlock {
        public EntityBlockNebulousBeacon(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityNebulousBeacon(ModBlockEntities.BLOCK_ENTITY_NEBULOUS_BEACON_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_NEO_LASERFIELD_1 = BLOCKS.register("neo_laserfield_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEO_LASERFIELD_2 = BLOCKS.register("neo_laserfield_2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEO_LASERFIELD_3 = BLOCKS.register("neo_laserfield_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEO_LASERFIELD_4 = BLOCKS.register("neo_laserfield_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEO_LASERFIELD_5 = BLOCKS.register("neo_laserfield_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_BLUE = BLOCKS.register("neocraft_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_BLUE = BLOCKS.register("neocraft_goal_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_EMPTY = BLOCKS.register("neocraft_goal_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_GREEN = BLOCKS.register("neocraft_goal_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_ORANGE = BLOCKS.register("neocraft_goal_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_PINK = BLOCKS.register("neocraft_goal_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GOAL_YELLOW = BLOCKS.register("neocraft_goal_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_GREEN = BLOCKS.register("neocraft_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_ORANGE = BLOCKS.register("neocraft_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_PINK = BLOCKS.register("neocraft_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_UNPOWERED = BLOCKS.register("neocraft_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFT_YELLOW = BLOCKS.register("neocraft_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOCRAFTING_STATION = BLOCKS.register("neocrafting_station", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_AQUA = BLOCKS.register("neon_bricks_aqua", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_BLUE = BLOCKS.register("neon_bricks_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_GREEN = BLOCKS.register("neon_bricks_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_ORANGE = BLOCKS.register("neon_bricks_orange", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_PINK = BLOCKS.register("neon_bricks_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_PURPLE = BLOCKS.register("neon_bricks_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_RED = BLOCKS.register("neon_bricks_red", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEON_BRICKS_YELLOW = BLOCKS.register("neon_bricks_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSHOCKER = BLOCKS.register("neoshocker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSTEEL = BLOCKS.register("neosteel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSTEEL_BEAM = BLOCKS.register("neosteel_beam", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSTEEL_BLACK = BLOCKS.register("neosteel_black", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSTEEL_POWER_BEAM = BLOCKS.register("neosteel_power_beam", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NEOSTEEL_STAIRS = BLOCKS.register("neosteel_stairs", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NICRONIUM_INFUSER = BLOCKS.register("nicronium_infuser", () -> new EntityBlockNicroniumInfuser(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockNicroniumInfuser extends Block implements EntityBlock {
        public EntityBlockNicroniumInfuser(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityNicroniumInfuser(ModBlockEntities.BLOCK_ENTITY_NICRONIUM_INFUSER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_NIGHTVINES = BLOCKS.register("nightvines", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NIGHTVINES_FLOWER = BLOCKS.register("nightvines_flower", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NOXERIUM_ORE = BLOCKS.register("noxerium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_NUCLEAR_BOMB = BLOCKS.register("nuclear_bomb", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_OLYSIUM_ORE = BLOCKS.register("olysium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_OMNI_POWER_BLOCK = BLOCKS.register("omni_power_block", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PARKOUR_PLATFORM = BLOCKS.register("parkour_platform", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PARKOUR_PLATFORM_SLIPPERY = BLOCKS.register("parkour_platform_slippery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PATTERNED_SMOOTH_CORAL = BLOCKS.register("patterned_smooth_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PHOTOTENZYTE_ORE = BLOCKS.register("phototenzyte_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PHYTROSIUM_ORE = BLOCKS.register("phytrosium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PICKCHARGINGTABLE = BLOCKS.register("pickchargingtable", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_CROSS = BLOCKS.register("pipe_cross", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_CROSS_LIT = BLOCKS.register("pipe_cross_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_ELBOW = BLOCKS.register("pipe_elbow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_ELBOW_LIT = BLOCKS.register("pipe_elbow_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_GAME = BLOCKS.register("pipe_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_L = BLOCKS.register("pipe_l", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_L_LIT = BLOCKS.register("pipe_l_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_NONE = BLOCKS.register("pipe_none", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_T = BLOCKS.register("pipe_t", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PIPE_T_LIT = BLOCKS.register("pipe_t_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PLASTERGLASS = BLOCKS.register("plasterglass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POLYMERIZATION_DEVICE = BLOCKS.register("polymerization_device", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PORTAL_NEXUS = BLOCKS.register("portal_nexus", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PORTAL_NODE = BLOCKS.register("portal_node", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_BLOCK_BLUE = BLOCKS.register("power_block_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_BLOCK_GREEN = BLOCKS.register("power_block_green", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_BLOCK_PURPLE = BLOCKS.register("power_block_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_BLOCK_YELLOW = BLOCKS.register("power_block_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_COLLIDER = BLOCKS.register("power_collider", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_COLLIDER_TRACK = BLOCKS.register("power_collider_track", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_CONDUIT = BLOCKS.register("power_conduit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_CONNECTOR = BLOCKS.register("power_connector", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_GENERATOR = BLOCKS.register("power_generator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_KEY_BLOCK = BLOCKS.register("power_key_block", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_MODULE = BLOCKS.register("power_module", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_POWER_NODULE = BLOCKS.register("power_nodule", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PRESENT = BLOCKS.register("present", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PRISMOSIS_ORE = BLOCKS.register("prismosis_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PUFF_SPORE = BLOCKS.register("puff_spore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PUZZLE_ARENA_FLOOR = BLOCKS.register("puzzle_arena_floor", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PUZZLE_KEY_BLOCK = BLOCKS.register("puzzle_key_block", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PUZZLE_LAVA = BLOCKS.register("puzzle_lava", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PUZZLE_MASTER_TURRET = BLOCKS.register("puzzle_master_turret", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_PYREVINES = BLOCKS.register("pyrevines", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RADION_ORE = BLOCKS.register("radion_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RADION_PILLAR = BLOCKS.register("radion_pillar", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RAINFALL_GENERATOR = BLOCKS.register("rainfall_generator", () -> new EntityBlockRainfallGenerator(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockRainfallGenerator extends Block implements EntityBlock {
        public EntityBlockRainfallGenerator(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityRainfallGenerator(ModBlockEntities.BLOCK_ENTITY_RAINFALL_GENERATOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_RANGE_MODULE = BLOCKS.register("range_module", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RHYTHM_BUTTON = BLOCKS.register("rhythm_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RHYTHM_GAME = BLOCKS.register("rhythm_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RHYTHM_TILE = BLOCKS.register("rhythm_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RIFT_ENTANGLED_TILE = BLOCKS.register("rift_entangled_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RING_GAME = BLOCKS.register("ring_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RING_SLIDE_BUTTON = BLOCKS.register("ring_slide_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_RING_TILE = BLOCKS.register("ring_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROCKWEEDS = BLOCKS.register("rockweeds", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROTATABLE_TILE = BLOCKS.register("rotatable_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROTATABLE_TILE_GAME = BLOCKS.register("rotatable_tile_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROUGH_CORAL = BLOCKS.register("rough_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_INCREMENT_BUTTON = BLOCKS.register("row_increment_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_INCREMENT_GAME = BLOCKS.register("row_increment_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_INCREMENT_TILE = BLOCKS.register("row_increment_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_SLIDE_BUTTON = BLOCKS.register("row_slide_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_SLIDE_GAME = BLOCKS.register("row_slide_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_SLIDE_TILE = BLOCKS.register("row_slide_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_TOGGLE_BUTTON = BLOCKS.register("row_toggle_button", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_TOGGLE_GAME = BLOCKS.register("row_toggle_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_ROW_TOGGLE_TILE = BLOCKS.register("row_toggle_tile", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SANDY_SEASTONE = BLOCKS.register("sandy_seastone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SAP_EVAPORATOR = BLOCKS.register("sap_evaporator", () -> new EntityBlockSapEvaporator(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockSapEvaporator extends Block implements EntityBlock {
        public EntityBlockSapEvaporator(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntitySapEvaporator(ModBlockEntities.BLOCK_ENTITY_SAP_EVAPORATOR_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_SCREEN_ARCHEOLOGIST = BLOCKS.register("screen_archeologist", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_BATTLESNAKES = BLOCKS.register("screen_battlesnakes", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_BLACKMARKET = BLOCKS.register("screen_blackmarket", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_BOMBERS = BLOCKS.register("screen_bombers", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_CHEMIST = BLOCKS.register("screen_chemist", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_DODGEBALL = BLOCKS.register("screen_dodgeball", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_DUEL = BLOCKS.register("screen_duel", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_HOLODECK = BLOCKS.register("screen_holodeck", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_HUNTERKILLER = BLOCKS.register("screen_hunterkiller", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_INKWARS = BLOCKS.register("screen_inkwars", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_LASERWARZ = BLOCKS.register("screen_laserwarz", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_LIGHTBRIDGE = BLOCKS.register("screen_lightbridge", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_LOBBYCHANGER = BLOCKS.register("screen_lobbychanger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_OBSTACLEALLEY = BLOCKS.register("screen_obstaclealley", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_PARKOUR = BLOCKS.register("screen_parkour", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_REDLIGHT = BLOCKS.register("screen_redlight", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SCREEN_TARGETS = BLOCKS.register("screen_targets", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEA_CLAY = BLOCKS.register("sea_clay", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEABUSH = BLOCKS.register("seabush", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEAROCK = BLOCKS.register("searock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEASAND = BLOCKS.register("seasand", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEASTONE = BLOCKS.register("seastone", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_1 = BLOCKS.register("security_gate_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_2 = BLOCKS.register("security_gate_2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_3 = BLOCKS.register("security_gate_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_4 = BLOCKS.register("security_gate_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_5 = BLOCKS.register("security_gate_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SECURITY_GATE_6 = BLOCKS.register("security_gate_6", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SELECTION_PREVIEW = BLOCKS.register("selection_preview", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SEPARATED_MATTER = BLOCKS.register("separated_matter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SERPENTINE_ORE = BLOCKS.register("serpentine_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SHIPMENT_FILLER = BLOCKS.register("shipment_filler", () -> new EntityBlockShipmentFiller(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockShipmentFiller extends Block implements EntityBlock {
        public EntityBlockShipmentFiller(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityShipmentFiller(ModBlockEntities.BLOCK_ENTITY_SHIPMENT_FILLER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_SHIVERGLOW = BLOCKS.register("shiverglow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SHOCKWAVE_GENERATOR = BLOCKS.register("shockwave_generator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SKY_STRIKER = BLOCKS.register("sky_striker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SKYLOOM = BLOCKS.register("skyloom", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLAGDEPOSIT = BLOCKS.register("slagdeposit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_0 = BLOCKS.register("slide_puzzle_alien_0", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_1 = BLOCKS.register("slide_puzzle_alien_1", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_10 = BLOCKS.register("slide_puzzle_alien_10", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_11 = BLOCKS.register("slide_puzzle_alien_11", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_12 = BLOCKS.register("slide_puzzle_alien_12", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_13 = BLOCKS.register("slide_puzzle_alien_13", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_14 = BLOCKS.register("slide_puzzle_alien_14", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_15 = BLOCKS.register("slide_puzzle_alien_15", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_16 = BLOCKS.register("slide_puzzle_alien_16", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_17 = BLOCKS.register("slide_puzzle_alien_17", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_18 = BLOCKS.register("slide_puzzle_alien_18", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_19 = BLOCKS.register("slide_puzzle_alien_19", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_2 = BLOCKS.register("slide_puzzle_alien_2", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_20 = BLOCKS.register("slide_puzzle_alien_20", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_21 = BLOCKS.register("slide_puzzle_alien_21", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_22 = BLOCKS.register("slide_puzzle_alien_22", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_23 = BLOCKS.register("slide_puzzle_alien_23", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_24 = BLOCKS.register("slide_puzzle_alien_24", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_3 = BLOCKS.register("slide_puzzle_alien_3", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_4 = BLOCKS.register("slide_puzzle_alien_4", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_5 = BLOCKS.register("slide_puzzle_alien_5", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_6 = BLOCKS.register("slide_puzzle_alien_6", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_7 = BLOCKS.register("slide_puzzle_alien_7", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_8 = BLOCKS.register("slide_puzzle_alien_8", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SLIDE_PUZZLE_ALIEN_9 = BLOCKS.register("slide_puzzle_alien_9", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SMOKEWEED = BLOCKS.register("smokeweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SMOOTH_CORAL = BLOCKS.register("smooth_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SNAKE_GUIDE_LEFT = BLOCKS.register("snake_guide_left", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SNAKE_GUIDE_RIGHT = BLOCKS.register("snake_guide_right", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SNARLVINE = BLOCKS.register("snarlvine", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPACE_PICKLE = BLOCKS.register("space_pickle", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_ACIDBACK = BLOCKS.register("spawner_acidback", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_BLISTERWEED = BLOCKS.register("spawner_blisterweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CHOMPER = BLOCKS.register("spawner_chomper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CLINGER = BLOCKS.register("spawner_clinger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CLUSTERWEED = BLOCKS.register("spawner_clusterweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CLYSTER = BLOCKS.register("spawner_clyster", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CRAWKER = BLOCKS.register("spawner_crawker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CRUSHER = BLOCKS.register("spawner_crusher", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_CYCLOS = BLOCKS.register("spawner_cyclos", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_DOOMDOG = BLOCKS.register("spawner_doomdog", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_DOUBLEJAW = BLOCKS.register("spawner_doublejaw", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_DRIPPLER = BLOCKS.register("spawner_drippler", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_DUSKER = BLOCKS.register("spawner_dusker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_EXPLOSECT = BLOCKS.register("spawner_explosect", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_EYE_SLUG = BLOCKS.register("spawner_eye_slug", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FLAPPER = BLOCKS.register("spawner_flapper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FLASHFLY = BLOCKS.register("spawner_flashfly", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FLURKY = BLOCKS.register("spawner_flurky", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FLUTTERBEE = BLOCKS.register("spawner_flutterbee", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FLUTTERFYRE = BLOCKS.register("spawner_flutterfyre", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FUNGFLY = BLOCKS.register("spawner_fungfly", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_FYREWEED = BLOCKS.register("spawner_fyreweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GALAXY_BEAST = BLOCKS.register("spawner_galaxy_beast", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GALAXY_GLADIATOR = BLOCKS.register("spawner_galaxy_gladiator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GALAXY_GULPER = BLOCKS.register("spawner_galaxy_gulper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GALAXY_SORCERER = BLOCKS.register("spawner_galaxy_sorcerer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GIANT_ROCKSLUG = BLOCKS.register("spawner_giant_rockslug", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GIANTFLAPPER = BLOCKS.register("spawner_giantflapper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GIANTFYREWEED = BLOCKS.register("spawner_giantfyreweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLANGLER = BLOCKS.register("spawner_glangler", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLOBOON = BLOCKS.register("spawner_globoon", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLOBRO = BLOCKS.register("spawner_globro", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLOCHIPPER = BLOCKS.register("spawner_glochipper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLOMITE = BLOCKS.register("spawner_glomite", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GLOOPMOTHER = BLOCKS.register("spawner_gloopmother", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GNAWER = BLOCKS.register("spawner_gnawer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GORGER = BLOCKS.register("spawner_gorger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GRAPPLER = BLOCKS.register("spawner_grappler", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GRAVHEAD = BLOCKS.register("spawner_gravhead", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_GRUBBER = BLOCKS.register("spawner_grubber", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_HANGER = BLOCKS.register("spawner_hanger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_HURLER = BLOCKS.register("spawner_hurler", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_HYPNOSAUR = BLOCKS.register("spawner_hypnosaur", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_LAB_WARRIOR = BLOCKS.register("spawner_lab_warrior", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_LAB_WIZARD = BLOCKS.register("spawner_lab_wizard", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_LEER = BLOCKS.register("spawner_leer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_LURCHER = BLOCKS.register("spawner_lurcher", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_MINIMITE = BLOCKS.register("spawner_minimite", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_MUSHMERRA = BLOCKS.register("spawner_mushmerra", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_NAT = BLOCKS.register("spawner_nat", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_NIGHTSHYRE = BLOCKS.register("spawner_nightshyre", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_ORBITER = BLOCKS.register("spawner_orbiter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_PHASER = BLOCKS.register("spawner_phaser", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_RAVAGER = BLOCKS.register("spawner_ravager", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_REFLECTAL = BLOCKS.register("spawner_reflectal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_RIBREX = BLOCKS.register("spawner_ribrex", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_ROCKPEST = BLOCKS.register("spawner_rockpest", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_ROCKSLUG = BLOCKS.register("spawner_rockslug", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_ROCKWORM = BLOCKS.register("spawner_rockworm", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SCREACHER = BLOCKS.register("spawner_screacher", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SENTRY = BLOCKS.register("spawner_sentry", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SHIMMER = BLOCKS.register("spawner_shimmer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SHROOMITE = BLOCKS.register("spawner_shroomite", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SIGHTWALKER = BLOCKS.register("spawner_sightwalker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SNAPPER = BLOCKS.register("spawner_snapper", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SPINOVERN = BLOCKS.register("spawner_spinovern", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_SPYKER = BLOCKS.register("spawner_spyker", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_STICKLER = BLOCKS.register("spawner_stickler", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_TENTACLON = BLOCKS.register("spawner_tentaclon", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_TERRORFLY = BLOCKS.register("spawner_terrorfly", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_TETHERBUG = BLOCKS.register("spawner_tetherbug", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_TITANOPOD = BLOCKS.register("spawner_titanopod", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_VECTOSECT = BLOCKS.register("spawner_vectosect", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_VILEBULB = BLOCKS.register("spawner_vilebulb", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_WEAVER = BLOCKS.register("spawner_weaver", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SPAWNER_WISP = BLOCKS.register("spawner_wisp", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STARBLOCK = BLOCKS.register("starblock", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STARFORGE_DECLOGGER = BLOCKS.register("starforge_declogger", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STARFORGE_MINERALINPUT = BLOCKS.register("starforge_mineralinput", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STARFORGE_TELEPORTER = BLOCKS.register("starforge_teleporter", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STRANGELASH = BLOCKS.register("strangelash", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STRANGLEWEED = BLOCKS.register("strangleweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_STRIPED_STEEL_YELLOW = BLOCKS.register("striped_steel_yellow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNDERLEAVES = BLOCKS.register("sunderleaves", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNDERWOOD = BLOCKS.register("sunderwood", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNDERWOOD_PLANKS = BLOCKS.register("sunderwood_planks", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNDERWOOD_SAP = BLOCKS.register("sunderwood_sap", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNDERWOOD_SAP_EMPTY = BLOCKS.register("sunderwood_sap_empty", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUNSTONE_ORE = BLOCKS.register("sunstone_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SUPER_ROUGH_CORAL = BLOCKS.register("super_rough_coral", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SWITCHABLE_LIGHT_OFF = BLOCKS.register("switchable_light_off", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SWITCHABLE_LIGHT_ON = BLOCKS.register("switchable_light_on", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SYNCHRONITE_ORE = BLOCKS.register("synchronite_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_SYNCHRONITE_SIGNAL = BLOCKS.register("synchronite_signal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TARGET = BLOCKS.register("target", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_BLUE = BLOCKS.register("tentacle_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_BLUE_EYE = BLOCKS.register("tentacle_blue_eye", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_EYE_EMPTY_BLUE = BLOCKS.register("tentacle_eye_empty_blue", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_EYE_EMPTY_PINK = BLOCKS.register("tentacle_eye_empty_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_EYE_EMPTY_PURPLE = BLOCKS.register("tentacle_eye_empty_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_PINK = BLOCKS.register("tentacle_pink", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_PINK_EYE = BLOCKS.register("tentacle_pink_eye", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_PURPLE = BLOCKS.register("tentacle_purple", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_PURPLE_EYE = BLOCKS.register("tentacle_purple_eye", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TENTACLE_SYNTHESIZER = BLOCKS.register("tentacle_synthesizer", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TERROR_GLOW = BLOCKS.register("terror_glow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TESLA_TOWER = BLOCKS.register("tesla_tower", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TETHER_CREATOR = BLOCKS.register("tether_creator", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TIMELINE_STABILIZER_ARROW = BLOCKS.register("timeline_stabilizer_arrow", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TIMELINE_STABILIZER_CAPSULE = BLOCKS.register("timeline_stabilizer_capsule", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TIMELINE_STABILIZER_CONSOLE = BLOCKS.register("timeline_stabilizer_console", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TIMELINE_STABILIZER_GOAL = BLOCKS.register("timeline_stabilizer_goal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TIMELINE_STABILIZER_PORTAL = BLOCKS.register("timeline_stabilizer_portal", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TRACK_WALL = BLOCKS.register("track_wall", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TREADMILL_TRACK = BLOCKS.register("treadmill_track", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_TRIALGATE = BLOCKS.register("trialgate", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_UNPOWERED_FABRICATION_BATTERY = BLOCKS.register("unpowered_fabrication_battery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_UNPOWERED_MODULATION_BATTERY = BLOCKS.register("unpowered_modulation_battery", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_VELLORIUM_ORE = BLOCKS.register("vellorium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_VIRAL_GROWTH = BLOCKS.register("viral_growth", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_VOID_FLOWER = BLOCKS.register("void_flower", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_VOID_VACUUM = BLOCKS.register("void_vacuum", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WATCHERWEEDS = BLOCKS.register("watcherweeds", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WATCHERWEEDS_TOP = BLOCKS.register("watcherweeds_top", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WEAVER_WEB = BLOCKS.register("weaver_web", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WELDING_CHAMBER = BLOCKS.register("welding_chamber", () -> new EntityBlockWeldingChamber(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final class EntityBlockWeldingChamber extends Block implements EntityBlock {
        public EntityBlockWeldingChamber(BlockBehaviour.Properties properties) { super(properties); }

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
            return new com.modport.lostinfinity.blockentity.ConvertedGuiBlockEntityWeldingChamber(ModBlockEntities.BLOCK_ENTITY_WELDING_CHAMBER_CONTAINER.get(), pos, state);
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
    public static final DeferredBlock<Block> BLOCK_WHACK_BLOCK_LIT = BLOCKS.register("whack_block_lit", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WHACK_BLOCK_UNPOWERED = BLOCKS.register("whack_block_unpowered", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WHACK_GAME = BLOCKS.register("whack_game", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WIGGLEWEED = BLOCKS.register("wiggleweed", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_WITHERGRASS = BLOCKS.register("withergrass", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).noCollission().noOcclusion().sound(SoundType.STONE)));
    public static final DeferredBlock<Block> BLOCK_XEROVIUM_ORE = BLOCKS.register("xerovium_ore", () -> new Block(BlockBehaviour.Properties.of().strength(1F, 1F).sound(SoundType.STONE)));

    private ModBlocks() {}

    public static void register(IEventBus modEventBus) {
        BLOCKS.register(modEventBus);
    }
}
